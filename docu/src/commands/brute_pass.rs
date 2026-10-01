use std::error::Error;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use docu_core::crypto::OfficePasswordVerifier;
use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};

use crate::args::BrutePassArgs;

type CliResult<T> = std::result::Result<T, Box<dyn Error>>;

pub(crate) fn run(args: &BrutePassArgs) -> CliResult<()> {
    if !args.file.exists() {
        return Err("input file does not exist".into());
    }
    let plan = BruteForcePlan::from_args(args)?;
    let verifier = Arc::new(OfficePasswordVerifier::open(&args.file)?);
    let scheme = verifier.password_scheme()?;
    let hashcat = verifier.hashcat_hash()?;
    print_brute_pass_params(args, &plan, scheme, hashcat.as_ref());
    for candidate in &args.words {
        if verifier.verify_loads(candidate)? {
            println!("found password: {candidate}");
            return Ok(());
        }
    }

    match brute_force_charset(verifier, &plan)? {
        Some(password) => {
            println!("found password: {password}");
            Ok(())
        }
        None => Err(format!("no password found in {} candidates", plan.total_candidates).into()),
    }
}

#[derive(Clone, Debug)]
struct BruteForcePlan {
    charset: Vec<char>,
    min_len: usize,
    max_len: usize,
    threads: usize,
    total_candidates: u64,
    progress: bool,
    length_ranges: Vec<LengthRange>,
}

#[derive(Clone, Debug)]
struct LengthRange {
    len: usize,
    start: u64,
    count: u64,
}

impl BruteForcePlan {
    fn from_args(args: &BrutePassArgs) -> CliResult<Self> {
        if args.min_len == 0 {
            return Err("--min-len must be at least 1".into());
        }
        if args.max_len < args.min_len {
            return Err("--max-len must be greater than or equal to --min-len".into());
        }
        let charset = unique_charset_chars(&args.charset);
        if charset.is_empty() {
            return Err("--charset cannot be empty".into());
        }
        let threads = args.threads.unwrap_or_else(default_thread_count).max(1);
        let length_ranges = length_ranges(charset.len(), args.min_len, args.max_len)?;
        let total_candidates = length_ranges
            .last()
            .map(|range| range.start.saturating_add(range.count))
            .unwrap_or(0);
        Ok(Self {
            charset,
            min_len: args.min_len,
            max_len: args.max_len,
            threads,
            total_candidates,
            progress: !args.no_progress,
            length_ranges,
        })
    }
}

fn print_brute_pass_params(
    args: &BrutePassArgs,
    plan: &BruteForcePlan,
    scheme: &str,
    hashcat: Option<&(u32, String)>,
) {
    println!("== Brute Force ==");
    println!("file: {}", args.file.display());
    println!("scheme: {scheme}");
    println!("explicit words: {}", args.words.len());
    println!(
        "charset: {} len {}..{} ({} candidates)",
        plan.charset.iter().collect::<String>(),
        plan.min_len,
        plan.max_len,
        plan.total_candidates
    );
    println!("threads: {}", plan.threads);
    println!(
        "progress: {}",
        if plan.progress { "enabled" } else { "disabled" }
    );
    println!("hit validation: format verifier + available decrypted sanity checks");
    println!();

    println!("== Hashcat Export ==");
    if let Some((mode, hash)) = hashcat {
        println!("mode: {mode}");
        println!("hash: {hash}");
        if let Some(collider) = hashcat_collider_info(*mode) {
            println!(
                "collider stage 1: mode {} mask ?b?b?b?b?b",
                collider.stage1_mode
            );
            println!(
                "collider stage 2: mode {} hash {hash}:<stage1-hex>",
                collider.stage2_mode
            );
            println!("collider note: stage 1 output is key material, not the workbook password");
        }
    } else {
        println!("mode: unavailable for this encryption scheme");
    }
    println!();
}

#[derive(Clone, Copy, Debug)]
struct HashcatColliderInfo {
    stage1_mode: u32,
    stage2_mode: u32,
}

fn hashcat_collider_info(mode: u32) -> Option<HashcatColliderInfo> {
    match mode {
        9700 => Some(HashcatColliderInfo {
            stage1_mode: 9710,
            stage2_mode: 9720,
        }),
        9800 => Some(HashcatColliderInfo {
            stage1_mode: 9810,
            stage2_mode: 9820,
        }),
        _ => None,
    }
}

fn brute_force_charset(
    verifier: Arc<OfficePasswordVerifier>,
    plan: &BruteForcePlan,
) -> CliResult<Option<String>> {
    if plan.total_candidates == 0 {
        return Ok(None);
    }

    let progress = progress_bar(plan.total_candidates, plan.progress);
    let cursor = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let found = Arc::new(Mutex::new(None::<String>));
    let first_error = Arc::new(Mutex::new(None::<String>));
    let charset = Arc::new(plan.charset.clone());
    let length_ranges = Arc::new(plan.length_ranges.clone());
    let mut handles = Vec::new();

    for _ in 0..plan.threads {
        let verifier = Arc::clone(&verifier);
        let progress = progress.clone();
        let cursor = Arc::clone(&cursor);
        let stop = Arc::clone(&stop);
        let found = Arc::clone(&found);
        let first_error = Arc::clone(&first_error);
        let charset = Arc::clone(&charset);
        let length_ranges = Arc::clone(&length_ranges);
        let total_candidates = plan.total_candidates;

        handles.push(thread::spawn(move || {
            loop {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                let index = cursor.fetch_add(1, Ordering::Relaxed);
                if index >= total_candidates {
                    break;
                }
                let candidate = candidate_at_index(&charset, &length_ranges, index);
                match verifier.verify_loads(&candidate) {
                    Ok(true) => {
                        if let Ok(mut password) = found.lock() {
                            *password = Some(candidate);
                        }
                        stop.store(true, Ordering::Relaxed);
                        progress.inc(1);
                        break;
                    }
                    Ok(false) => {
                        progress.inc(1);
                    }
                    Err(error) => {
                        if let Ok(mut stored) = first_error.lock()
                            && stored.is_none()
                        {
                            *stored = Some(error.to_string());
                        }
                        stop.store(true, Ordering::Relaxed);
                        progress.inc(1);
                        break;
                    }
                }
            }
        }));
    }

    for handle in handles {
        if handle.join().is_err() {
            return Err("password worker thread panicked".into());
        }
    }
    progress.finish_and_clear();

    if let Some(error) = first_error.lock().ok().and_then(|error| error.clone()) {
        return Err(error.into());
    }
    Ok(found.lock().ok().and_then(|password| password.clone()))
}

fn progress_bar(total: u64, enabled: bool) -> ProgressBar {
    if !enabled {
        return ProgressBar::hidden();
    }
    let progress = ProgressBar::new(total);
    progress.set_draw_target(ProgressDrawTarget::stderr());
    if let Ok(style) = ProgressStyle::with_template(
        "{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos}/{len} ({per_sec}, eta {eta})",
    ) {
        progress.set_style(style.progress_chars("#>-"));
    }
    progress
}

fn candidate_at_index(chars: &[char], ranges: &[LengthRange], index: u64) -> String {
    let range = ranges
        .iter()
        .find(|range| index >= range.start && index < range.start + range.count)
        .expect("candidate index must be inside a length range");
    let mut value = index - range.start;
    let base = chars.len() as u64;
    let mut output = vec![chars[0]; range.len];
    for pos in (0..range.len).rev() {
        let digit = (value % base) as usize;
        output[pos] = chars[digit];
        value /= base;
    }
    output.into_iter().collect()
}

fn length_ranges(base: usize, min_len: usize, max_len: usize) -> CliResult<Vec<LengthRange>> {
    let mut ranges = Vec::new();
    let mut start = 0u64;
    for len in min_len..=max_len {
        let count = pow_u64(base as u64, len)?;
        ranges.push(LengthRange { len, start, count });
        start = start
            .checked_add(count)
            .ok_or("charset search space is too large")?;
    }
    Ok(ranges)
}

fn pow_u64(base: u64, exponent: usize) -> CliResult<u64> {
    let mut value = 1u64;
    for _ in 0..exponent {
        value = value
            .checked_mul(base)
            .ok_or("charset search space is too large")?;
    }
    Ok(value)
}

fn unique_charset_chars(charset: &str) -> Vec<char> {
    let mut chars = Vec::new();
    for ch in charset.chars() {
        if !chars.contains(&ch) {
            chars.push(ch);
        }
    }
    chars
}

fn default_thread_count() -> usize {
    thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::{candidate_at_index, length_ranges, unique_charset_chars};

    #[test]
    fn charset_chars_are_unique_and_ordered() {
        assert_eq!(
            unique_charset_chars("encrypted"),
            vec!['e', 'n', 'c', 'r', 'y', 'p', 't', 'd']
        );
    }

    #[test]
    fn charset_ranges_map_flat_indices_to_candidates() {
        let chars = unique_charset_chars("abc");
        let ranges = length_ranges(chars.len(), 1, 2).unwrap();

        assert_eq!(
            ranges.last().unwrap().start + ranges.last().unwrap().count,
            12
        );
        assert_eq!(candidate_at_index(&chars, &ranges, 0), "a");
        assert_eq!(candidate_at_index(&chars, &ranges, 2), "c");
        assert_eq!(candidate_at_index(&chars, &ranges, 3), "aa");
        assert_eq!(candidate_at_index(&chars, &ranges, 11), "cc");
    }
}
