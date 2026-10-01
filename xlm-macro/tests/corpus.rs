use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use xlm_macro::{AnalyzeOptions, DiagnosticFlag, EnvironmentConfig, LoadOptions};

const ARCHIVE_PASSWORD: &str = "infected";
const CASE_TIMEOUT_SECONDS: u64 = 0;

#[derive(Clone, Debug)]
struct Case {
    dir: PathBuf,
    sha256: String,
    password: Option<String>,
    environment: EnvironmentConfig,
    max_emulation_steps: Option<usize>,
    strict_semantics: bool,
}

#[test]
#[ignore = "requires docu-set/tests/public; see tests/README.md"]
fn public_xlm_cases_are_processable() {
    for output in run_cases_parallel(load_cases(), |case| {
        let output = render_case(&case);
        (case.sha256, output)
    }) {
        let (sha256, output) = output;
        assert!(
            !is_environment_blocked_output(&output),
            "host blocked sample read for {}",
            sha256
        );
        assert!(
            !output.contains("strict semantics stopped on a semantic violation"),
            "public XLM case {sha256} hit a strict semantic violation:\n{output}",
        );
    }
}

fn render_case(case: &Case) -> String {
    match process_case(case) {
        Ok(line_count) => format!("status: ok\nline_count: {line_count}\n"),
        Err(error) => format!("status: error\nerror: {error}\n"),
    }
}

fn process_case(case: &Case) -> Result<usize, String> {
    let sample = read_sample_bytes(case)?;
    let load_options = LoadOptions {
        password: case.password.clone(),
    };
    let options = AnalyzeOptions {
        environment: case.environment.clone(),
        timeout: CASE_TIMEOUT_SECONDS,
        rng_seed: Some(0),
        max_emulation_steps: case.max_emulation_steps,
        strict_semantics: case.strict_semantics,
        ..AnalyzeOptions::default()
    };

    let result = xlm_macro::analyze_bytes(&case.sha256, &sample, &load_options, options)
        .map_err(|error| error.to_string())?;
    if case.strict_semantics
        && result
            .diagnostics()
            .has_flag(DiagnosticFlag::SemanticViolation)
    {
        return Err("strict semantics stopped on a semantic violation".to_string());
    }
    Ok(result.records().len())
}

fn read_sample_bytes(case: &Case) -> Result<Vec<u8>, String> {
    let archive_path = case.dir.join("sample.zip");
    let archive_bytes = fs::read(&archive_path)
        .map_err(|error| format!("unable to read {}: {error}", archive_path.display()))?;
    let mut archive = zip::ZipArchive::new(Cursor::new(archive_bytes))
        .map_err(|error| format!("unable to open {}: {error}", archive_path.display()))?;
    let mut entry = archive
        .by_name_decrypt(&case.sha256, ARCHIVE_PASSWORD.as_bytes())
        .map_err(|error| {
            format!(
                "unable to decrypt entry {} in {}: {error}",
                case.sha256,
                archive_path.display()
            )
        })?;
    let mut sample = Vec::new();
    entry.read_to_end(&mut sample).map_err(|error| {
        format!(
            "unable to read entry {} in {}: {error}",
            case.sha256,
            archive_path.display()
        )
    })?;
    if sample.is_empty() {
        return Err(format!(
            "zip entry {} in {} is empty",
            case.sha256,
            archive_path.display(),
        ));
    }

    Ok(sample)
}

fn load_cases() -> Vec<Case> {
    let root = corpus_root();
    assert!(
        root.is_dir(),
        "public corpus is missing: {}",
        root.display()
    );
    let filter = std::env::var("DOCU_TEST_CASE").ok();
    let mut cases = fs::read_dir(&root)
        .unwrap_or_else(|error| {
            panic!(
                "unable to read corpus directory {}: {error}",
                root.display()
            )
        })
        .filter_map(|entry| {
            let entry =
                entry.unwrap_or_else(|error| panic!("unable to read corpus entry: {error}"));
            let path = entry.path();
            if !path.is_dir() || path.join("scripts").exists() {
                return None;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if !is_sha256(&name) {
                return None;
            }
            if filter.as_ref().is_some_and(|filter| !name.contains(filter)) {
                return None;
            }
            load_case(path, name)
        })
        .collect::<Vec<_>>();
    cases.sort_by(|left, right| left.sha256.cmp(&right.sha256));
    assert!(
        !cases.is_empty(),
        "no public XLM cases selected; check DOCU_TEST_CASE"
    );
    cases
}

fn load_case(dir: PathBuf, dir_sha256: String) -> Option<Case> {
    let metadata_path = dir.join("case.yml");
    let metadata = fs::read_to_string(&metadata_path)
        .unwrap_or_else(|error| panic!("unable to read {}: {error}", metadata_path.display()));
    let sha256 = yaml_scalar(&metadata, "sha256")
        .unwrap_or_else(|| panic!("{} is missing sha256", metadata_path.display()));
    assert_eq!(
        sha256,
        dir_sha256,
        "case.yml sha256 must match directory name for {}",
        dir.display(),
    );
    let format = yaml_scalar(&metadata, "format")?;
    if !matches!(format.as_str(), "xls" | "xlsb" | "xlsm" | "xlsx") {
        return None;
    }
    assert!(
        dir.join("sample.zip").is_file(),
        "sample.zip is missing in {}",
        dir.display()
    );
    let password =
        yaml_mapping_value(&metadata, "passwords", &sha256).filter(|value| !value.is_empty());
    let environment = yaml_environment(&metadata, &metadata_path);
    let max_emulation_steps = yaml_scalar(&metadata, "max_emulation_steps").map(|value| {
        value.parse::<usize>().unwrap_or_else(|error| {
            panic!(
                "{} has invalid max_emulation_steps value {:?}: {error}",
                metadata_path.display(),
                value
            )
        })
    });
    let strict_semantics = yaml_bool(&metadata, "strict_semantics").unwrap_or(true);

    Some(Case {
        dir,
        sha256,
        password,
        environment,
        max_emulation_steps,
        strict_semantics,
    })
}

fn yaml_environment(metadata: &str, metadata_path: &Path) -> EnvironmentConfig {
    let mut environment = EnvironmentConfig::default();
    if let Some(day) = yaml_scalar(metadata, "day") {
        environment.day = Some(day.parse::<u32>().unwrap_or_else(|error| {
            panic!(
                "{} has invalid day value {:?}: {error}",
                metadata_path.display(),
                day
            )
        }));
    }
    for assignment in yaml_mapping_assignments(metadata, "environment") {
        environment
            .apply_assignment(&assignment)
            .unwrap_or_else(|error| {
                panic!(
                    "{} has invalid environment setting {:?}: {error}",
                    metadata_path.display(),
                    assignment
                )
            });
    }
    environment
}

fn yaml_mapping_assignments(text: &str, key: &str) -> Vec<String> {
    let mut assignments = Vec::new();
    let mut in_mapping = false;
    let prefix = format!("{key}:");
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !in_mapping {
            in_mapping = trimmed == prefix;
            continue;
        }
        if !line.starts_with(' ') && !line.starts_with('\t') {
            break;
        }
        let Some((name, value)) = trimmed.split_once(':') else {
            continue;
        };
        assignments.push(format!(
            "{}={}",
            name.trim(),
            unquote_yaml_scalar(value.trim())
        ));
    }
    assignments
}

fn yaml_mapping_value(text: &str, key: &str, wanted_name: &str) -> Option<String> {
    let mut in_mapping = false;
    let prefix = format!("{key}:");
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !in_mapping {
            in_mapping = trimmed == prefix;
            continue;
        }
        if !line.starts_with(' ') && !line.starts_with('\t') {
            break;
        }
        let Some((name, value)) = trimmed.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case(wanted_name) {
            return Some(unquote_yaml_scalar(value.trim()));
        }
    }
    None
}

fn corpus_root() -> PathBuf {
    workspace_root()
        .join("docu-set")
        .join("tests")
        .join("public")
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xlm-macro crate should have a workspace parent")
        .to_path_buf()
}

fn yaml_scalar(text: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    text.lines().find_map(|line| {
        let trimmed = line.trim().trim_start_matches('\u{feff}');
        trimmed
            .strip_prefix(&prefix)
            .map(|value| unquote_yaml_scalar(value.trim()))
    })
}

fn yaml_bool(text: &str, key: &str) -> Option<bool> {
    yaml_scalar(text, key).map(|value| match value.as_str() {
        "true" => true,
        "false" => false,
        _ => panic!("{key} must be true or false, got {value:?}"),
    })
}

fn unquote_yaml_scalar(value: &str) -> String {
    if value == "[]" {
        return String::new();
    }
    if value.len() >= 2 {
        let bytes = value.as_bytes();
        if (bytes[0] == b'"' && bytes[value.len() - 1] == b'"')
            || (bytes[0] == b'\'' && bytes[value.len() - 1] == b'\'')
        {
            return value[1..value.len() - 1].replace("\\\"", "\"");
        }
    }
    value.to_string()
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.as_bytes().iter().all(u8::is_ascii_hexdigit)
}

fn is_environment_blocked_output(output: &str) -> bool {
    output
        .to_ascii_lowercase()
        .contains("operation did not complete successfully because the file contains a virus")
}

fn run_cases_parallel<F, R>(cases: Vec<Case>, worker: F) -> Vec<R>
where
    F: Fn(Case) -> R + Send + Sync + 'static,
    R: Send + 'static,
{
    let jobs = test_jobs().max(1).min(cases.len().max(1));
    if jobs == 1 || cases.len() <= 1 {
        return cases.into_iter().map(worker).collect();
    }

    let worker = Arc::new(worker);
    let mut buckets = vec![Vec::new(); jobs];
    for (index, case) in cases.into_iter().enumerate() {
        buckets[index % jobs].push(case);
    }

    let mut handles = Vec::new();
    for bucket in buckets {
        if bucket.is_empty() {
            continue;
        }
        let worker = Arc::clone(&worker);
        handles.push(thread::spawn(move || {
            bucket
                .into_iter()
                .map(|case| worker(case))
                .collect::<Vec<_>>()
        }));
    }

    let mut results = Vec::new();
    for handle in handles {
        results.extend(handle.join().expect("XLM corpus worker panicked"));
    }
    results
}

fn test_jobs() -> usize {
    std::env::var("DOCU_TEST_JOBS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or_else(|| {
            thread::available_parallelism()
                .map(usize::from)
                .unwrap_or(1)
        })
}
