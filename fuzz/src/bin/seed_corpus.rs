use std::collections::HashSet;
use std::env;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use docu_core::cfb::looks_like_cfb;
use docu_core::ole::{parse_ole_object, parse_ole_object_candidate};

const ARCHIVE_PASSWORD: &[u8] = b"infected";
const DEFAULT_PUBLIC_DIR: &str = "docu-set/tests/public";
const DEFAULT_OUT_DIR: &str = "fuzz/corpus";
const MAX_DOCUMENT_SEED_BYTES: usize = 8 * 1024 * 1024;
const MAX_TEXT_SEED_BYTES: usize = 64 * 1024;
const DEFAULT_MAX_XLM_FORMULAS: usize = 4096;

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let options = Options::parse(env::args().skip(1))?;
    fs::create_dir_all(&options.out_dir).map_err(|error| error.to_string())?;

    let mut stats = SeedStats::default();
    let mut seen_xlm_formulas = HashSet::new();
    for case_dir in public_case_dirs(&options.public_dir)? {
        let Some(case_name) = case_dir.file_name().and_then(OsStr::to_str) else {
            continue;
        };
        let sample_zip = case_dir.join("sample.zip");
        if sample_zip.is_file() {
            seed_public_sample(case_name, &sample_zip, &options.out_dir, &mut stats)?;
        }
        seed_vba_scripts(case_name, &case_dir, &options.out_dir, &mut stats)?;
        seed_xlm_trace_formulas(
            case_name,
            &case_dir,
            &options.out_dir,
            options.max_xlm_formulas,
            &mut seen_xlm_formulas,
            &mut stats,
        )?;
    }

    println!("seeded document_bytes: {}", stats.document_bytes);
    println!("seeded cfb_container: {}", stats.cfb_container);
    println!("seeded ole_object: {}", stats.ole_object);
    println!("seeded xlm_formula: {}", stats.xlm_formula);
    println!("seeded vba_module: {}", stats.vba_module);
    println!("skipped oversized samples: {}", stats.oversized);
    Ok(())
}

#[derive(Debug)]
struct Options {
    public_dir: PathBuf,
    out_dir: PathBuf,
    max_xlm_formulas: usize,
}

impl Options {
    fn parse(args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut public_dir = PathBuf::from(DEFAULT_PUBLIC_DIR);
        let mut out_dir = PathBuf::from(DEFAULT_OUT_DIR);
        let mut max_xlm_formulas = DEFAULT_MAX_XLM_FORMULAS;

        let mut args = args.peekable();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-h" | "--help" => {
                    print_help();
                    std::process::exit(0);
                }
                "--public" => public_dir = PathBuf::from(next_value(&mut args, "--public")?),
                "--out" => out_dir = PathBuf::from(next_value(&mut args, "--out")?),
                "--max-xlm-formulas" => {
                    max_xlm_formulas = parse_usize(&mut args, "--max-xlm-formulas")?
                }
                _ => return Err(format!("unknown argument {arg:?}")),
            }
        }

        Ok(Self {
            public_dir,
            out_dir,
            max_xlm_formulas,
        })
    }
}

fn next_value(
    args: &mut std::iter::Peekable<impl Iterator<Item = String>>,
    option: &str,
) -> Result<String, String> {
    args.next()
        .ok_or_else(|| format!("{option} requires a value"))
}

fn parse_usize(
    args: &mut std::iter::Peekable<impl Iterator<Item = String>>,
    option: &str,
) -> Result<usize, String> {
    let value = next_value(args, option)?;
    value
        .parse()
        .map_err(|error| format!("{option} has invalid value {value:?}: {error}"))
}

fn print_help() {
    println!(
        "\
Seed cargo-fuzz corpora from public corpus samples.

Usage:
  cargo run --manifest-path fuzz/Cargo.toml --bin seed_corpus -- [options]

Options:
  --public DIR              public corpus root, default docu-set/tests/public
  --out DIR                 fuzz corpus root, default fuzz/corpus
  --max-xlm-formulas N      maximum deduplicated trace formulas, default 4096
"
    );
}

#[derive(Default)]
struct SeedStats {
    document_bytes: usize,
    cfb_container: usize,
    ole_object: usize,
    xlm_formula: usize,
    vba_module: usize,
    oversized: usize,
}

fn public_case_dirs(public_dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir(public_dir).map_err(|error| {
        format!(
            "unable to read public corpus directory {}: {error}",
            public_dir.display()
        )
    })? {
        let entry = entry.map_err(|error| error.to_string())?;
        let path = entry.path();
        if path.is_dir() && path.join("case.yml").is_file() {
            dirs.push(path);
        }
    }
    dirs.sort();
    Ok(dirs)
}

fn seed_public_sample(
    case_name: &str,
    sample_zip: &Path,
    out_dir: &Path,
    stats: &mut SeedStats,
) -> Result<(), String> {
    let sample = read_public_sample(case_name, sample_zip)?;
    if sample.len() > MAX_DOCUMENT_SEED_BYTES {
        stats.oversized += 1;
        return Ok(());
    }

    write_seed(out_dir, "document_bytes", case_name, &sample)?;
    stats.document_bytes += 1;

    if looks_like_cfb(&sample) {
        write_seed(out_dir, "cfb_container", case_name, &sample)?;
        stats.cfb_container += 1;
    }

    if parse_ole_object(&sample).is_some() || parse_ole_object_candidate(&sample).is_some() {
        write_seed(out_dir, "ole_object", case_name, &sample)?;
        stats.ole_object += 1;
    }

    Ok(())
}

fn read_public_sample(case_name: &str, sample_zip: &Path) -> Result<Vec<u8>, String> {
    let archive_bytes = fs::read(sample_zip)
        .map_err(|error| format!("unable to read {}: {error}", sample_zip.display()))?;
    let mut archive = zip::ZipArchive::new(Cursor::new(archive_bytes))
        .map_err(|error| format!("unable to open {}: {error}", sample_zip.display()))?;
    let mut entry = archive
        .by_name_decrypt(case_name, ARCHIVE_PASSWORD)
        .map_err(|error| {
            format!(
                "unable to decrypt {} entry {}: {error}",
                sample_zip.display(),
                case_name
            )
        })?;
    let mut sample = Vec::new();
    entry.read_to_end(&mut sample).map_err(|error| {
        format!(
            "unable to read {} entry {}: {error}",
            sample_zip.display(),
            case_name
        )
    })?;
    Ok(sample)
}

fn seed_vba_scripts(
    case_name: &str,
    case_dir: &Path,
    out_dir: &Path,
    stats: &mut SeedStats,
) -> Result<(), String> {
    let scripts_dir = case_dir.join("vba-macro").join("scripts");
    if !scripts_dir.is_dir() {
        return Ok(());
    }

    for script in collect_files(&scripts_dir)? {
        let bytes = fs::read(&script)
            .map_err(|error| format!("unable to read {}: {error}", script.display()))?;
        if bytes.is_empty() || bytes.len() > MAX_TEXT_SEED_BYTES {
            continue;
        }
        let file_name = script
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or("module");
        let seed_name = format!("{case_name}_{}", sanitize_seed_name(file_name));
        write_seed(out_dir, "vba_module", &seed_name, &bytes)?;
        stats.vba_module += 1;
    }

    Ok(())
}

fn seed_xlm_trace_formulas(
    case_name: &str,
    case_dir: &Path,
    out_dir: &Path,
    max_xlm_formulas: usize,
    seen: &mut HashSet<String>,
    stats: &mut SeedStats,
) -> Result<(), String> {
    if stats.xlm_formula >= max_xlm_formulas {
        return Ok(());
    }
    let trace_path = case_dir.join("trace.txt");
    if !trace_path.is_file() {
        return Ok(());
    }
    let text = fs::read_to_string(&trace_path)
        .map_err(|error| format!("unable to read {}: {error}", trace_path.display()))?;
    for (index, line) in text.lines().enumerate() {
        let Some(formula) = trace_formula(line) else {
            continue;
        };
        if formula.is_empty() || formula.len() > MAX_TEXT_SEED_BYTES {
            continue;
        }
        if !seen.insert(formula.to_string()) {
            continue;
        }
        let seed_name = format!("{case_name}_{index:06}");
        write_seed(out_dir, "xlm_formula", &seed_name, formula.as_bytes())?;
        stats.xlm_formula += 1;
        if stats.xlm_formula >= max_xlm_formulas {
            break;
        }
    }
    Ok(())
}

fn trace_formula(line: &str) -> Option<&str> {
    if !line.starts_with("XLM:") {
        return None;
    }
    let mut parts = line.splitn(3, ',');
    let _location = parts.next()?;
    let status = parts.next()?.trim();
    if !matches!(
        status,
        "FullEvaluation" | "PartialEvaluation" | "ParseError"
    ) {
        return None;
    }
    let formula = parts.next()?.trim();
    if formula.contains("error: deobfuscation emitted") {
        return None;
    }
    Some(formula)
}

fn collect_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut pending = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(path) = pending.pop() {
        for entry in fs::read_dir(&path)
            .map_err(|error| format!("unable to read {}: {error}", path.display()))?
        {
            let entry = entry.map_err(|error| error.to_string())?;
            let child = entry.path();
            if child.is_dir() {
                pending.push(child);
            } else if child.is_file() {
                files.push(child);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn write_seed(root: &Path, target: &str, name: &str, bytes: &[u8]) -> Result<(), String> {
    let target_dir = root.join(target);
    fs::create_dir_all(&target_dir)
        .map_err(|error| format!("unable to create {}: {error}", target_dir.display()))?;
    let path = target_dir.join(sanitize_seed_name(name));
    let mut file = File::create(&path)
        .map_err(|error| format!("unable to create {}: {error}", path.display()))?;
    file.write_all(bytes)
        .map_err(|error| format!("unable to write {}: {error}", path.display()))
}

fn sanitize_seed_name(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect()
}
