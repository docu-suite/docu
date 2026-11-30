use std::env::var;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, thread};

use docu_core::excel::{DefinedNameValue, Value};
use docu_core::report::escape_report_text;
use xlm_macro::{
    AnalysisDiagnostics, AnalyzeOptions, DiagnosticFlag, EnvironmentConfig, EvalStatus,
    InterpretationRecord, LoadOptions,
};

const TRACE_FILE: &str = "trace.txt";
const CASE_TIMEOUT_SECONDS: u64 = 0;
const PARSE_ERROR_MARKER: &str = "PARSE.ERROR";
const DEOBFUSCATION_ERROR_HEADER: &str = "error: deobfuscation emitted ";
const STRICT_SEMANTICS_ERROR: &str = "error: strict semantics stopped on a semantic violation";
const OUTPUT_FORMULA_FORMAT: &str = "CELL:[[CELL-ADDR]], [[STATUS]], [[INT-FORMULA]]";

#[derive(Clone, Debug)]
struct GeneratedCase {
    dir: PathBuf,
    name: String,
    format: String,
    workbook: PathBuf,
    password: Option<String>,
    excel_check: bool,
    interactive: bool,
    excel_check_category: Option<String>,
    strict_semantics: bool,
    environment: EnvironmentConfig,
    success_flags: Vec<String>,
    fail_flags: Vec<String>,
}

#[test]
#[ignore = "requires generated XLM workbooks; see tests/README.md"]
fn generated_outputs_match_expected() {
    let cases = load_generated_cases();
    assert_generated_workbooks_present(&cases);
    for result in run_cases_parallel(cases, assert_generated_case_matches) {
        result.unwrap_or_else(|error| panic!("{error}"));
    }
}

#[test]
fn generated_excel_check_metadata_is_inventoried() {
    let cases = load_generated_cases();
    assert!(!cases.is_empty(), "no generated XLM case metadata found");
    let mut errors = Vec::new();
    for case in &cases {
        if case.interactive && !case.excel_check {
            errors.push(format!(
                "{} sets interactive: true while excel_check is false",
                case.name
            ));
        }
        match (!case.excel_check, case.excel_check_category.as_deref()) {
            (true, Some(category)) if generated_excel_check_category_is_known(category) => {}
            (true, Some(category)) => errors.push(format!(
                "{} has unknown excel_check_category {:?}",
                case.name, category
            )),
            (true, None) => errors.push(format!(
                "{} has excel_check: false without excel_check_category",
                case.name
            )),
            (false, Some(category)) => errors.push(format!(
                "{} has excel_check_category {:?} but is still Excel-checked",
                case.name, category
            )),
            (false, None) => {}
        }
    }
    assert!(
        errors.is_empty(),
        "generated fixture Excel-check metadata needs inventory:\n{}",
        errors.join("\n")
    );
}

fn generated_excel_check_category_is_known(category: &str) -> bool {
    matches!(
        category,
        "emulator-only" | "excel-incompatible" | "host-backend" | "host-effect" | "loader-only"
    )
}

fn assert_generated_case_matches(case: GeneratedCase) -> Result<(), String> {
    let expected_path = case.dir.join(TRACE_FILE);
    let expected = fs::read_to_string(&expected_path).map_err(|error| {
        format!(
            "unable to read {} for generated case {}: {error}\nrun `cargo test -p xlm-macro --test generated generate_generated_reference_outputs -- --ignored --nocapture` to refresh snapshots",
            expected_path.display(),
            case.name,
        )
    })?;
    assert_no_deobfuscation_error_marker(&case, &expected, "expected snapshot");
    let actual = render_case(&case);
    assert_eq!(actual, expected, "generated case {}", case.name);
    Ok(())
}

#[test]
#[ignore = "updates xlm-macro/tests/<group>/<name>/trace.txt snapshots from current Rust output"]
fn generate_generated_reference_outputs() {
    let cases = load_generated_cases();
    assert_generated_workbooks_present(&cases);
    for result in run_cases_parallel(cases, render_generated_case_output) {
        let (case, output) = result.unwrap_or_else(|error| panic!("{error}"));
        write_generated_case_output(&case, output);
    }
}

fn render_generated_case_output(case: GeneratedCase) -> Result<(GeneratedCase, String), String> {
    let output = render_case(&case);
    assert_no_deobfuscation_error_marker(&case, &output, "generated output");
    Ok((case, output))
}

fn write_generated_case_output(case: &GeneratedCase, output: String) {
    let expected_path = case.dir.join(TRACE_FILE);
    if fs::read_to_string(&expected_path).is_ok_and(|current| current == output) {
        return;
    }
    fs::write(&expected_path, output).unwrap_or_else(|error| {
        panic!(
            "unable to write expected output for generated case {}: {error}",
            case.name
        )
    });
}

fn render_case(case: &GeneratedCase) -> String {
    match process_case(case) {
        Ok(output_case) => {
            let mut output = String::new();
            push_case_header(&mut output, case);
            if output_case.error_count == 0 {
                output.push_str("status: ok\n");
            } else {
                output.push_str("status: error\n");
                output.push_str(&format!(
                    "error: deobfuscation emitted {} error marker(s)\n",
                    output_case.error_count
                ));
            }
            push_diagnostics(&mut output, &output_case.diagnostics);
            output.push_str(&format!("line_count: {}\n", output_case.lines.len()));
            output.push_str("output:\n");
            for line in output_case.lines {
                output.push_str(&normalize_line(&line));
                output.push('\n');
            }
            output
        }
        Err(error) => {
            let mut output = String::new();
            push_case_header(&mut output, case);
            output.push_str("status: error\n");
            output.push_str("error: ");
            output.push_str(&normalize_line(&error));
            output.push('\n');
            output
        }
    }
}

fn process_case(case: &GeneratedCase) -> Result<GeneratedCaseOutput, String> {
    if !case.workbook.exists() {
        return Err(format!(
            "generated workbook is missing: {}; run `powershell -ExecutionPolicy Bypass -File xlm-macro/tests/generic/Generate.ps1` or the case-specific special generator",
            case.workbook.display()
        ));
    }
    let load_options = LoadOptions {
        password: case.password.clone(),
    };
    let options = AnalyzeOptions {
        environment: case.environment.clone(),
        timeout: CASE_TIMEOUT_SECONDS,
        rng_seed: Some(0),
        strict_semantics: case.strict_semantics,
        ..AnalyzeOptions::default()
    };
    let result = xlm_macro::analyze_file(&case.workbook, &load_options, options)
        .map_err(|error| error.to_string())?;
    assert_generated_verdict(case, result.workbook());
    if case.strict_semantics
        && result
            .diagnostics()
            .has_flag(DiagnosticFlag::SemanticViolation)
    {
        return Err("strict semantics stopped on a semantic violation".to_string());
    }
    let error_count = result
        .records()
        .iter()
        .filter(|record| is_deobfuscation_error(record))
        .count();
    let lines = result
        .records()
        .iter()
        .map(format_interpretation_record)
        .collect::<Vec<_>>();
    Ok(GeneratedCaseOutput {
        lines,
        error_count,
        diagnostics: result.diagnostics().clone(),
    })
}

fn assert_generated_workbooks_present(cases: &[GeneratedCase]) {
    assert!(!cases.is_empty(), "no generated XLM cases selected");
    let missing = cases
        .iter()
        .filter(|case| !case.workbook.exists())
        .collect::<Vec<_>>();
    if missing.is_empty() {
        return;
    }

    let mut message = format!(
        "{} generated workbook artifact(s) are missing:\n",
        missing.len()
    );
    for case in missing {
        message.push_str("  - ");
        message.push_str(&case.name);
        message.push_str(": ");
        message.push_str(&case.workbook.display().to_string());
        message.push('\n');
    }
    message.push_str(
        "Regenerate generic fixtures with:\n  powershell -ExecutionPolicy Bypass -File xlm-macro/tests/generic/Generate.ps1\n",
    );
    message.push_str(
        "Regenerate special fixtures with:\n  powershell -ExecutionPolicy Bypass -File xlm-macro/tests/special/Generate.ps1\n",
    );
    panic!("{message}");
}

fn assert_generated_verdict(case: &GeneratedCase, workbook: &xlm_macro::Workbook) {
    for fail_flag in &case.fail_flags {
        if let Some(fail) = workbook.defined_name(&fail_flag.to_ascii_lowercase()) {
            panic!(
                "generated case {} set failure flag {}={}",
                case.name,
                fail_flag,
                fail.display_text()
            );
        }
    }
    for success_flag in &case.success_flags {
        let Some(value) = workbook.defined_name(&success_flag.to_ascii_lowercase()) else {
            panic!(
                "generated case {} did not set required success flag {}",
                case.name, success_flag
            );
        };
        if !defined_name_is_truthy(value) {
            panic!(
                "generated case {} set success flag {} to non-truthy value {}",
                case.name,
                success_flag,
                value.display_text()
            );
        }
    }
}

fn defined_name_is_truthy(value: &DefinedNameValue) -> bool {
    match value {
        DefinedNameValue::Value(value) => value_is_truthy(value),
        DefinedNameValue::Text(text) => {
            let trimmed = text.trim();
            !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("false") && trimmed != "0"
        }
        DefinedNameValue::Cell(_) => true,
    }
}

fn value_is_truthy(value: &Value) -> bool {
    match value {
        Value::Bool(value) => *value,
        Value::Number(value) => *value != 0.0,
        _ => {
            let text = value.display_text();
            !text.is_empty() && !text.eq_ignore_ascii_case("false") && text != "0"
        }
    }
}

fn assert_no_deobfuscation_error_marker(case: &GeneratedCase, output: &str, context: &str) {
    if output.contains(DEOBFUSCATION_ERROR_HEADER) {
        panic!(
            "{context} for generated case {} contains `{DEOBFUSCATION_ERROR_HEADER}...`; fix the emitted deobfuscation error before accepting regenerated output",
            case.name
        );
    }
    if output.contains(STRICT_SEMANTICS_ERROR) {
        panic!(
            "{context} for generated case {} contains `{STRICT_SEMANTICS_ERROR}`; fix the semantic violation before accepting regenerated output",
            case.name
        );
    }
}

fn push_case_header(output: &mut String, case: &GeneratedCase) {
    output.push_str("name: ");
    output.push_str(&case.name);
    output.push('\n');
    output.push_str("format: ");
    output.push_str(&case.format);
    output.push('\n');
}

fn push_diagnostics(output: &mut String, diagnostics: &AnalysisDiagnostics) {
    if !diagnostics.flags().is_empty() {
        output.push_str("flags:\n");
        for flag in diagnostics.flags() {
            output.push_str("  - ");
            output.push_str(flag.name());
            output.push('\n');
        }
    }
    if !diagnostics.warnings().is_empty() {
        output.push_str("warnings:\n");
        for warning in diagnostics.warnings() {
            output.push_str("  - ");
            output.push_str(&yaml_single_quoted(&normalize_line(warning)));
            output.push('\n');
        }
    }
}

fn is_deobfuscation_error(record: &InterpretationRecord) -> bool {
    record.status() == EvalStatus::Error || record.formula().contains(PARSE_ERROR_MARKER)
}

fn format_interpretation_record(record: &InterpretationRecord) -> String {
    let indent = "\t".repeat(record.indent());
    let formula = escape_report_text(record.formula());
    OUTPUT_FORMULA_FORMAT
        .replace(
            "[[CELL-ADDR]]",
            &format!("{:10}", record.cell().local_addr()),
        )
        .replace("[[STATUS]]", &format!("{:20}", record.status().name()))
        .replace("[[INT-FORMULA]]", &format!("{indent}{formula}"))
}

struct GeneratedCaseOutput {
    lines: Vec<String>,
    error_count: usize,
    diagnostics: AnalysisDiagnostics,
}

fn load_generated_cases() -> Vec<GeneratedCase> {
    let root = fixture_root();
    if !root.exists() {
        return Vec::new();
    }
    let mut cases = Vec::new();
    collect_generated_cases(&root, &mut cases);
    cases.sort_by(|left, right| left.name.cmp(&right.name));
    cases
}

fn collect_generated_cases(dir: &Path, cases: &mut Vec<GeneratedCase>) {
    let metadata_path = dir.join("case.yml");
    if metadata_path.exists() {
        cases.push(load_generated_case(dir.to_path_buf()));
        return;
    }
    for entry in fs::read_dir(dir).unwrap_or_else(|error| {
        panic!(
            "unable to read generated directory {}: {error}",
            dir.display()
        )
    }) {
        let entry = entry
            .unwrap_or_else(|error| panic!("unable to read generated directory entry: {error}"));
        let path = entry.path();
        if path.is_dir() {
            collect_generated_cases(&path, cases);
        }
    }
}

fn load_generated_case(dir: PathBuf) -> GeneratedCase {
    let metadata_path = dir.join("case.yml");
    let metadata = fs::read_to_string(&metadata_path)
        .unwrap_or_else(|error| panic!("unable to read {}: {error}", metadata_path.display()));
    let dir_name = dir
        .file_name()
        .expect("generated case path should have a directory name")
        .to_string_lossy()
        .into_owned();
    let name = yaml_scalar(&metadata, "name").unwrap_or_else(|| dir_name.clone());
    assert_eq!(
        name,
        dir_name,
        "case.yml name must match generated case directory name for {}",
        dir.display(),
    );
    let format = yaml_scalar(&metadata, "format")
        .unwrap_or_else(|| panic!("{} is missing format", metadata_path.display()));
    let workbook = yaml_scalar(&metadata, "workbook")
        .unwrap_or_else(|| panic!("{} is missing workbook", metadata_path.display()));
    let password = yaml_scalar(&metadata, "password");
    let excel_check = yaml_bool(&metadata, "excel_check").unwrap_or(true);
    let interactive = yaml_bool(&metadata, "interactive").unwrap_or(false);
    let excel_check_category = yaml_scalar(&metadata, "excel_check_category");
    let strict_semantics = yaml_bool(&metadata, "strict_semantics").unwrap_or(true);
    let environment = yaml_environment(&metadata, &metadata_path);
    let success_flags = yaml_list(&metadata, "success_flags");
    let fail_flags = yaml_list(&metadata, "fail_flags");
    GeneratedCase {
        dir: dir.clone(),
        name,
        format,
        workbook: dir.join(workbook),
        password,
        excel_check,
        interactive,
        excel_check_category,
        strict_semantics,
        environment,
        success_flags,
        fail_flags,
    }
}

fn yaml_environment(metadata: &str, metadata_path: &Path) -> EnvironmentConfig {
    let mut environment = EnvironmentConfig::default();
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

fn fixture_root() -> PathBuf {
    crate_root().join("tests")
}

fn crate_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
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
    yaml_scalar(text, key).map(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "true" | "1" | "yes"
        )
    })
}

fn yaml_list(text: &str, key: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut in_list = false;
    let prefix = format!("{key}:");
    for line in text.lines() {
        let trimmed = line.trim().trim_start_matches('\u{feff}');
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !in_list {
            in_list = trimmed == prefix;
            continue;
        }
        if !line.starts_with(' ') && !line.starts_with('\t') {
            break;
        }
        let Some(value) = trimmed.strip_prefix('-') else {
            continue;
        };
        let value = unquote_yaml_scalar(value.trim());
        if !value.is_empty() {
            values.push(value);
        }
    }
    values
}

fn unquote_yaml_scalar(value: &str) -> String {
    if value.len() >= 2 {
        let bytes = value.as_bytes();
        if (bytes[0] == b'"' && value.as_bytes()[value.len() - 1] == b'"')
            || (bytes[0] == b'\'' && value.as_bytes()[value.len() - 1] == b'\'')
        {
            return value[1..value.len() - 1].replace("\\\"", "\"");
        }
    }
    value.to_string()
}

fn normalize_line(line: &str) -> String {
    escape_report_text(&line.replace("\r\n", "\n").replace('\r', "\n"))
}

fn run_cases_parallel<F, R>(cases: Vec<GeneratedCase>, worker: F) -> Vec<R>
where
    F: Fn(GeneratedCase) -> R + Send + Sync + 'static,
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
        results.extend(handle.join().expect("generated fixture worker panicked"));
    }
    results
}

fn test_jobs() -> usize {
    var("DOCU_TEST_JOBS")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or_else(|| {
            thread::available_parallelism()
                .map(usize::from)
                .unwrap_or(1)
        })
}

fn yaml_single_quoted(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}
