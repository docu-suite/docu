use std::collections::HashSet;
use std::error::Error;
use std::path::PathBuf;

use docu_core::excel::{CellRef, format_cell_ref};
use serde_json::Value;
use xlm_macro::{AnalyzeOptions, DiagnosticFlag, LoadOptions, load_workbook};
use xlm_macro::{EnvironmentConfig, Workbook, collect_extract_records};

use crate::args::TraceArgs;
use crate::report::{
    extract_json_report, format_extract_record, format_interpretation_record, json_report,
};

type CliResult<T> = std::result::Result<T, Box<dyn Error>>;

pub(crate) fn run(args: &mut TraceArgs, present_flags: &HashSet<String>) -> CliResult<()> {
    if let Some(config_file) = &args.config_file {
        match std::fs::read_to_string(config_file) {
            Ok(text) => match serde_json::from_str::<Value>(&text) {
                Ok(config) => apply_config(args, present_flags, &config),
                Err(_) => eprintln!("Config file cannot be parsed (must be a valid JSON file)"),
            },
            Err(error) => eprintln!("Unable to read config file: {error}"),
        }
    }

    if !args.file.exists() {
        return Err("input file does not exist".into());
    }

    let environment = build_environment_config(args)?;
    let options = CliProcessOptions {
        file: args.file.clone(),
        extract_only: args.extract_only,
        sort_formulas: args.sort_formulas,
        defined_names: args.defined_names,
        day: args.day,
        environment,
        output_formula_format: args.output_formula_format.clone(),
        extract_formula_format: args.extract_formula_format.clone(),
        no_indent: args.no_indent,
        export_json: args.export_json.clone(),
        start_point: args.start_point.clone(),
        password: args.password.clone(),
        output_level: args.output_level,
        timeout: args.timeout,
        max_emulation_steps: args.max_emulation_steps,
        rng_seed: None,
        strict_semantics: args.strict_semantics,
    };

    let result = process_file(options)?;
    if !args.silent {
        for line in result.lines {
            println!("{line}");
        }
    }
    Ok(())
}

#[derive(Clone, Debug)]
struct CliProcessOptions {
    file: PathBuf,
    extract_only: bool,
    sort_formulas: bool,
    defined_names: bool,
    day: Option<u32>,
    environment: EnvironmentConfig,
    output_formula_format: String,
    extract_formula_format: String,
    no_indent: bool,
    export_json: Option<PathBuf>,
    start_point: String,
    password: Option<String>,
    output_level: u8,
    timeout: u64,
    max_emulation_steps: Option<usize>,
    rng_seed: Option<u64>,
    strict_semantics: bool,
}

#[derive(Clone, Debug, Default)]
struct CliProcessResult {
    lines: Vec<String>,
}

fn process_file(options: CliProcessOptions) -> CliResult<CliProcessResult> {
    let load_options = LoadOptions {
        password: options.password.clone(),
    };
    let workbook = load_workbook(&options.file, &load_options)?;

    let mut lines = Vec::new();

    if options.extract_only {
        let records = collect_extract_records(&workbook, options.sort_formulas);
        push_section(&mut lines, "Analysis");
        lines.push(format!("file: {}", options.file.display()));
        push_password_summary(&mut lines, workbook.applied_password());
        lines.push("mode: extract".to_string());
        lines.push(format!(
            "formulas: {}",
            records
                .iter()
                .filter(|record| record.cell_addr().is_some())
                .count()
        ));
        push_defined_names(&mut lines, &workbook, options.defined_names);
        push_section(&mut lines, "Formula Listing");
        for record in &records {
            if let Some(line) = format_extract_record(record, &options.extract_formula_format) {
                lines.push(line);
            }
        }
        if let Some(path) = &options.export_json {
            let report = extract_json_report(&options.file, &workbook, &records)?;
            std::fs::write(path, serde_json::to_string_pretty(&report)?)?;
        }
        return Ok(CliProcessResult { lines });
    }

    let analysis = xlm_macro::analyze_workbook(
        workbook,
        AnalyzeOptions {
            start_point: options.start_point,
            environment: options.environment,
            day: options.day,
            output_level: options.output_level,
            timeout: options.timeout,
            rng_seed: options.rng_seed,
            max_emulation_steps: options.max_emulation_steps,
            strict_semantics: options.strict_semantics,
        },
    );
    if options.strict_semantics
        && analysis
            .diagnostics()
            .has_flag(DiagnosticFlag::SemanticViolation)
    {
        return Err("strict semantics stopped on a semantic violation".into());
    }
    push_section(&mut lines, "Analysis");
    lines.push(format!("file: {}", options.file.display()));
    push_password_summary(&mut lines, analysis.workbook().applied_password());
    push_entry_point_summary(&mut lines, analysis.entry_point());
    lines.push(format!("records: {}", analysis.records().len()));
    if !analysis.diagnostics().flags().is_empty() {
        let flags = analysis
            .diagnostics()
            .flags()
            .iter()
            .map(|flag| flag.name())
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("diagnostic flags: {flags}"));
    }
    push_diagnostic_warnings(&mut lines, analysis.diagnostics().warnings());
    push_defined_names(&mut lines, analysis.workbook(), options.defined_names);
    push_section(&mut lines, "Script Trace");
    for record in analysis.records() {
        lines.push(format_interpretation_record(
            record,
            &options.output_formula_format,
            !options.no_indent,
        ));
    }

    if let Some(path) = &options.export_json {
        let report = json_report(
            &options.file,
            analysis.workbook(),
            analysis.records(),
            analysis.memory(),
            analysis.files(),
            analysis.diagnostics(),
        )?;
        std::fs::write(path, serde_json::to_string_pretty(&report)?)?;
    }

    Ok(CliProcessResult { lines })
}

fn push_section(lines: &mut Vec<String>, title: &str) {
    if !lines.is_empty() {
        lines.push(String::new());
    }
    lines.push(format!("== {title} =="));
}

fn push_password_summary(lines: &mut Vec<String>, password: Option<&str>) {
    lines.push(format!("password: {}", password.unwrap_or("unknown")));
}

fn push_entry_point_summary(lines: &mut Vec<String>, entry_point: Option<&CellRef>) {
    let value = entry_point
        .map(format_cell_ref)
        .unwrap_or_else(|| "unknown".to_string());
    lines.push(format!("entry point: {value}"));
}

fn push_diagnostic_warnings(lines: &mut Vec<String>, warnings: &[String]) {
    if warnings.is_empty() {
        return;
    }
    lines.push(format!("warnings: {}", warnings.len()));
    for warning in warnings {
        lines.push(format!("  - {warning}"));
    }
}

fn push_defined_names(lines: &mut Vec<String>, workbook: &Workbook, enabled: bool) {
    if !enabled {
        return;
    }
    push_section(lines, "Defined Names");
    if workbook.defined_name_count() == 0 {
        lines.push("(none)".to_string());
        return;
    }
    for (name, value) in workbook.defined_names() {
        lines.push(format!("{name} --> {}", value.display_text()));
    }
}

fn apply_config(args: &mut TraceArgs, present: &HashSet<String>, config: &Value) {
    let get = |key: &str| {
        config
            .get(key)
            .or_else(|| config.get(key.replace('_', "-")))
    };

    if !present.contains("-n") && !present.contains("--noninteractive") {
        args.noninteractive = get("noninteractive")
            .and_then(Value::as_bool)
            .unwrap_or(args.noninteractive);
    }
    if !present.contains("-x") && !present.contains("--extract-only") {
        args.extract_only = get("extract_only")
            .and_then(Value::as_bool)
            .unwrap_or(args.extract_only);
    }
    if !present.contains("--sort-formulas") {
        args.sort_formulas = get("sort_formulas")
            .and_then(Value::as_bool)
            .unwrap_or(args.sort_formulas);
    }
    if !present.contains("--defined-names") {
        args.defined_names = get("defined_names")
            .and_then(Value::as_bool)
            .unwrap_or(args.defined_names);
    }
    if !present.contains("--output-formula-format") {
        if let Some(value) = get("output_formula_format").and_then(Value::as_str) {
            args.output_formula_format = value.to_string();
        }
    }
    if !present.contains("--extract-formula-format") {
        if let Some(value) = get("extract_formula_format").and_then(Value::as_str) {
            args.extract_formula_format = value.to_string();
        }
    }
    if !present.contains("--no-indent") {
        args.no_indent = get("no_indent")
            .and_then(Value::as_bool)
            .unwrap_or(args.no_indent);
    }
    if !present.contains("--silent") {
        args.silent = get("silent")
            .and_then(Value::as_bool)
            .unwrap_or(args.silent);
    }
    if !present.contains("-o") && !present.contains("--output-level") {
        if let Some(value) = get("output_level").and_then(Value::as_u64) {
            args.output_level = value as u8;
        }
    }
    if !present.contains("--timeout") {
        if let Some(value) = get("timeout").and_then(Value::as_u64) {
            args.timeout = value;
        }
    }
    if !present.contains("--max-emulation-steps") {
        if let Some(value) = get("max_emulation_steps").and_then(Value::as_u64) {
            args.max_emulation_steps = Some(value as usize);
        }
    }
    if !present.contains("-d") && !present.contains("--day") {
        if let Some(value) = get("day").and_then(Value::as_u64) {
            args.day = Some(value as u32);
        }
    }
    if !present.contains("--trace-environment") {
        args.trace_environment = get("trace_environment")
            .and_then(Value::as_bool)
            .unwrap_or(args.trace_environment);
    }
    if !present.contains("--strict-semantics") {
        args.strict_semantics = get("strict_semantics")
            .and_then(Value::as_bool)
            .unwrap_or(args.strict_semantics);
    }
    if !present.contains("--env")
        && let Some(environment) = get("environment").and_then(Value::as_object)
    {
        collect_environment_config_entries("", environment, &mut args.environment);
    }
}

fn build_environment_config(args: &TraceArgs) -> Result<EnvironmentConfig, String> {
    let mut environment = EnvironmentConfig::default();
    if let Some(day) = args.day {
        environment.day = Some(day);
    }
    for assignment in &args.environment {
        environment.apply_assignment(assignment)?;
    }
    if args.trace_environment {
        environment.trace = true;
    }
    Ok(environment)
}

fn collect_environment_config_entries(
    prefix: &str,
    object: &serde_json::Map<String, Value>,
    output: &mut Vec<String>,
) {
    for (key, value) in object {
        let key = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        match value {
            Value::Object(object) => collect_environment_config_entries(&key, object, output),
            Value::Array(values) => {
                let joined = values
                    .iter()
                    .filter_map(environment_value_to_string)
                    .collect::<Vec<_>>()
                    .join(",");
                output.push(format!("{key}={joined}"));
            }
            _ => {
                if let Some(value) = environment_value_to_string(value) {
                    output.push(format!("{key}={value}"));
                }
            }
        }
    }
}

fn environment_value_to_string(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        Value::Bool(value) => Some(value.to_string()),
        Value::Null | Value::Array(_) | Value::Object(_) => None,
    }
}
