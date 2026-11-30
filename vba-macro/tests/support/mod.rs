#![allow(dead_code)]

use std::collections::BTreeMap;
use std::env::var;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::str::from_utf8;
use std::sync::Arc;
use std::{fs, thread};

use docu_core::crypto::decrypt_ooxml_package;
use docu_core::spreadsheet::extract_ooxml_workbook_cells_bytes;
use docu_core::vba::{
    VbaExtractionOptions, extract_vba_projects_bytes_with_options, safe_module_file_name,
};
use docu_core::word::extract_word_document_text_bytes;
use docu_core::{ContainerKind, DocumentMetadata};
use serde::{Deserialize, Serialize};
use vba_macro::ast::{
    CaseClause, FileRecordRange, FileSystemOperation, ForControl, LoopCondition, SettingsOperation,
    StatementKind,
};
use vba_macro::{
    EmulationOptions, Expression, HostData, Module, ModuleRuntimeSource, ParseOptions, Statement,
    emulate, parse_expression, parse_module,
};

const ARCHIVE_PASSWORD: &str = "infected";
const PUBLIC_CASE_FILTER_ENV: &str = "DOCU_TEST_CASE";
const VBA_MACRO_DIR: &str = "vba-macro";
const SCRIPTS_DIR: &str = "scripts";
const AST_FILE: &str = "ast.yml";
const TRACE_FILE: &str = "trace.txt";

#[derive(Serialize)]
pub struct CorpusSnapshot {
    case: String,
    modules: Vec<ModuleSnapshot>,
}

#[derive(Serialize)]
struct ModuleSnapshot {
    path: String,
    ast: Module,
    expressions: Vec<ExpressionSnapshot>,
}

#[derive(Serialize)]
struct ExpressionSnapshot {
    line: usize,
    context: String,
    expression: Expression,
}

pub fn case_dirs(kind: &str) -> Vec<PathBuf> {
    let root = case_root(kind);
    assert!(
        root.is_dir(),
        "{kind} fixture directory is missing: {}",
        root.display()
    );
    let mut dirs = Vec::new();
    collect_case_dirs(&root, kind, &mut dirs);
    if let Ok(filter) = var(PUBLIC_CASE_FILTER_ENV) {
        dirs.retain(|dir| {
            dir.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.contains(&filter))
        });
    }
    dirs.sort();
    assert!(
        !dirs.is_empty(),
        "no {kind} VBA cases selected; check DOCU_TEST_CASE"
    );
    dirs
}

pub fn parser_snapshot_case_dirs(kind: &str) -> Vec<PathBuf> {
    let mut dirs = case_dirs(kind);
    dirs.retain(|dir| scripts_dir(dir).is_dir() || ast_snapshot_path(dir).is_file());
    assert!(
        !dirs.is_empty(),
        "no {kind} VBA parser snapshots selected; check DOCU_TEST_CASE"
    );
    dirs
}

pub fn run_case_dirs_parallel<F, R>(case_dirs: Vec<PathBuf>, worker: F) -> Vec<R>
where
    F: Fn(PathBuf) -> R + Send + Sync + 'static,
    R: Send + 'static,
{
    let jobs = test_jobs().max(1).min(case_dirs.len().max(1));
    if jobs == 1 || case_dirs.len() <= 1 {
        return case_dirs.into_iter().map(worker).collect();
    }

    let worker = Arc::new(worker);
    let mut buckets = vec![Vec::new(); jobs];
    for (index, case_dir) in case_dirs.into_iter().enumerate() {
        buckets[index % jobs].push(case_dir);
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
                .map(|case_dir| worker(case_dir))
                .collect::<Vec<_>>()
        }));
    }

    let mut results = Vec::new();
    for handle in handles {
        results.extend(handle.join().expect("VBA fixture worker panicked"));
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

fn case_root(kind: &str) -> PathBuf {
    if kind == "public" {
        return public_corpus_root();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join(kind)
}

fn public_corpus_root() -> PathBuf {
    workspace_root()
        .join("docu-set")
        .join("tests")
        .join("public")
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("vba-macro crate should have a workspace parent")
        .to_path_buf()
}

pub fn parse_case(case_dir: &Path) -> CorpusSnapshot {
    let asset_dir = vba_asset_dir(case_dir);
    let scripts_dir = scripts_dir(case_dir);
    let mut paths = script_paths(&scripts_dir);
    paths.sort();
    let modules = paths
        .into_iter()
        .map(|path| {
            let source = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("unable to read {}: {error}", path.display()));
            let ast = parse_module(&source, &ParseOptions::default());
            ModuleSnapshot {
                path: path
                    .strip_prefix(&asset_dir)
                    .or_else(|_| path.strip_prefix(case_dir))
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/"),
                expressions: collect_module_expressions(&ast),
                ast,
            }
        })
        .collect();
    CorpusSnapshot {
        case: case_dir
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("case")
            .to_string(),
        modules,
    }
}

pub fn render_snapshot(snapshot: &CorpusSnapshot) -> String {
    serde_yaml::to_string(snapshot).expect("snapshot should serialize")
}

pub fn trace_case(case_dir: &Path) -> String {
    let metadata = case_metadata(case_dir);
    let codepage = metadata.as_ref().and_then(|metadata| metadata.codepage);
    let scripts_dir = scripts_dir(case_dir);
    let mut paths = script_paths(&scripts_dir);
    paths.sort();
    let modules = paths
        .into_iter()
        .map(|path| {
            let source = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("unable to read {}: {error}", path.display()));
            let relative = path
                .strip_prefix(&scripts_dir)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            ModuleRuntimeSource::parse(relative, source, codepage)
        })
        .collect::<Vec<_>>();
    let mut options = EmulationOptions::default();
    if let Some(entrypoints) = metadata.and_then(|metadata| metadata.emulator_entrypoints) {
        options.entrypoints = entrypoints;
    }
    options.host_data = host_data_from_case(case_dir);
    let result = emulate(&modules, &options);
    let mut rendered = result.render();
    if !rendered.is_empty() {
        rendered.push('\n');
    }
    for warning in result.warnings {
        rendered.push_str("warning: ");
        rendered.push_str(&warning);
        rendered.push('\n');
    }
    rendered
}

pub fn assert_trace_has_no_semantic_violation(case_dir: &Path, trace: &str) {
    assert!(
        !trace.contains("SemanticViolation"),
        "VBA trace for {} contains SemanticViolation; fix the emulator semantics before accepting this snapshot",
        case_dir.display()
    );
}

fn host_data_from_case(case_dir: &Path) -> HostData {
    if !case_dir.join("sample.zip").is_file() {
        return HostData::new();
    }
    let (case_name, sample) = read_sample_bytes(case_dir);
    let mut host_data = HostData::new();
    if let Ok(summary) = docu_core::analyze_document_bytes(&case_name, &sample) {
        insert_document_metadata(&mut host_data, &summary.metadata);
    }

    if let Ok(workbook) = extract_ooxml_workbook_cells_bytes(&sample) {
        for (sheet, addr, value) in workbook.value_cells() {
            host_data.insert_cell(sheet.to_string(), addr.to_string(), value.to_string());
        }
    }

    if let Ok(document_text) = extract_word_document_text_bytes(&sample)
        && let Some(text) = document_text.text
    {
        host_data.set_document_text(text);
    }

    let vba_options = vba_extraction_options(&case_name, &sample);
    if let Ok(projects) = extract_vba_projects_bytes_with_options(&case_name, &sample, &vba_options)
    {
        for project in projects {
            for control in project.form_controls {
                host_data.insert_form_control_property(
                    &control.form,
                    control.index,
                    "Text",
                    control.value.clone(),
                );
                host_data.insert_form_control_property(
                    &control.form,
                    control.index,
                    "Value",
                    control.value,
                );
            }
        }
    }

    host_data
}

fn insert_document_metadata(host_data: &mut HostData, metadata: &DocumentMetadata) {
    if let Some(value) = &metadata.title {
        host_data.insert_document_property("Title", value.clone());
    }
    if let Some(value) = &metadata.subject {
        host_data.insert_document_property("Subject", value.clone());
    }
    if let Some(value) = &metadata.author {
        host_data.insert_document_property("Author", value.clone());
    }
    if let Some(value) = &metadata.last_saved_by {
        host_data.insert_document_property("Last Author", value.clone());
    }
    if let Some(value) = &metadata.company {
        host_data.insert_document_property("Company", value.clone());
    }
    if let Some(value) = &metadata.manager {
        host_data.insert_document_property("Manager", value.clone());
    }
    if let Some(value) = &metadata.application {
        host_data.insert_document_property("Application Name", value.clone());
    }
    if let Some(value) = &metadata.created {
        host_data.insert_document_property("Creation Date", value.clone());
    }
    if let Some(value) = &metadata.modified {
        host_data.insert_document_property("Last Save Time", value.clone());
    }
}

#[allow(dead_code)]
pub fn assert_public_case_layout(case_dir: &Path) {
    let case_name = case_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("case");
    assert!(
        is_sha256(case_name),
        "public VBA parser case directory must be the original body SHA-256: {}",
        case_dir.display()
    );
    assert!(
        case_dir.join("sample.zip").is_file(),
        "public VBA parser case must store the original body in {}",
        case_dir.join("sample.zip").display()
    );
    let case_yml = case_dir.join("case.yml");
    let metadata = fs::read_to_string(&case_yml)
        .unwrap_or_else(|error| panic!("unable to read {}: {error}", case_yml.display()));
    let metadata: serde_yaml::Value = serde_yaml::from_str(&metadata)
        .unwrap_or_else(|error| panic!("unable to parse {}: {error}", case_yml.display()));
    assert_eq!(
        metadata["sha256"].as_str(),
        Some(case_name),
        "public VBA case hash must match its directory in {}",
        case_yml.display()
    );
}

fn script_paths(root: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    collect_script_paths(root, &mut paths);
    paths
}

fn collect_case_dirs(root: &Path, kind: &str, dirs: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(root)
        .unwrap_or_else(|error| panic!("unable to read {}: {error}", root.display()))
    {
        let path = entry
            .unwrap_or_else(|error| panic!("unable to read entry in {}: {error}", root.display()))
            .path();
        if path.is_dir() {
            if is_vba_case_dir(&path, kind) {
                dirs.push(path);
            } else {
                collect_case_dirs(&path, kind, dirs);
            }
        }
    }
}

fn is_vba_case_dir(path: &Path, kind: &str) -> bool {
    if !path.join("case.yml").is_file() {
        return false;
    }
    if kind == "public" {
        return scripts_dir(path).is_dir()
            || ast_snapshot_path(path).is_file()
            || path.join(SCRIPTS_DIR).is_dir()
            || path.join(AST_FILE).is_file()
            || public_struct_has_vba_project(path);
    }
    scripts_dir(path).is_dir() || ast_snapshot_path(path).is_file()
}

fn public_struct_has_vba_project(path: &Path) -> bool {
    fs::read_to_string(path.join("file-info.yml"))
        .is_ok_and(|text| text.contains("vba_project: true"))
}

pub fn regenerate_scripts(case_dir: &Path) {
    let (case_name, mut sample) = read_sample_bytes(case_dir);
    if docu_core::analyze_document_bytes(&case_name, &sample)
        .is_ok_and(|summary| summary.container == ContainerKind::OoxmlEncryptedPackage)
    {
        let metadata = case_metadata(case_dir);
        let password = metadata
            .as_ref()
            .and_then(|metadata| metadata.passwords.as_ref())
            .and_then(|passwords| passwords.get(&case_name))
            .map(String::as_str);
        sample = decrypt_ooxml_package(&sample, password)
            .unwrap_or_else(|error| panic!("unable to decrypt VBA input {case_name}: {error}"))
            .expect("encrypted package was identified")
            .package;
    }
    let vba_options = vba_extraction_options(&case_name, &sample);
    let projects = extract_vba_projects_bytes_with_options(&case_name, &sample, &vba_options)
        .unwrap_or_else(|error| panic!("unable to extract VBA from {case_name}: {error}"));
    let scripts_dir = scripts_dir(case_dir);
    let standalone = if projects.is_empty() {
        from_utf8(&sample).ok().filter(|source| {
            !source.contains('\0')
                && parse_module(source, &ParseOptions::default())
                    .items
                    .iter()
                    .any(|item| matches!(item, vba_macro::ModuleItem::Procedure { .. }))
        })
    } else {
        None
    };
    let previous_scripts = script_paths(&scripts_dir);
    let standalone_path = if standalone.is_some() && previous_scripts.len() == 1 {
        previous_scripts[0]
            .strip_prefix(&scripts_dir)
            .unwrap()
            .to_path_buf()
    } else {
        standalone_script_path(case_dir)
    };
    if scripts_dir.exists() {
        fs::remove_dir_all(&scripts_dir)
            .unwrap_or_else(|error| panic!("unable to remove {}: {error}", scripts_dir.display()));
    }
    let legacy_scripts_dir = case_dir.join(SCRIPTS_DIR);
    if public_case_uses_nested_assets(case_dir) && legacy_scripts_dir.exists() {
        fs::remove_dir_all(&legacy_scripts_dir).unwrap_or_else(|error| {
            panic!("unable to remove {}: {error}", legacy_scripts_dir.display())
        });
    }
    if projects.is_empty() {
        let Some(source) = standalone else {
            return;
        };
        let path = scripts_dir.join(standalone_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .unwrap_or_else(|error| panic!("unable to create {}: {error}", parent.display()));
        }
        fs::write(&path, source)
            .unwrap_or_else(|error| panic!("unable to write {}: {error}", path.display()));
        return;
    }
    for (project_index, project) in projects.iter().enumerate() {
        let project_dir = scripts_dir.join(safe_project_path(&project.source_path, project_index));
        fs::create_dir_all(&project_dir)
            .unwrap_or_else(|error| panic!("unable to create {}: {error}", project_dir.display()));
        for (module_index, module) in project.modules.iter().enumerate() {
            let path = project_dir.join(safe_module_file_name(module_index + 1, module));
            fs::write(&path, module.source.as_bytes())
                .unwrap_or_else(|error| panic!("unable to write {}: {error}", path.display()));
        }
    }
}

pub fn ast_snapshot_path(case_dir: &Path) -> PathBuf {
    vba_asset_dir(case_dir).join(AST_FILE)
}

pub fn trace_snapshot_path(case_dir: &Path) -> PathBuf {
    vba_asset_dir(case_dir).join(TRACE_FILE)
}

pub fn ensure_vba_asset_dir(case_dir: &Path) {
    let asset_dir = vba_asset_dir(case_dir);
    fs::create_dir_all(&asset_dir)
        .unwrap_or_else(|error| panic!("unable to create {}: {error}", asset_dir.display()));
}

pub fn cleanup_legacy_public_vba_assets(case_dir: &Path) {
    if !public_case_uses_nested_assets(case_dir) {
        return;
    }
    let legacy_ast = case_dir.join(AST_FILE);
    if legacy_ast.exists() {
        fs::remove_file(&legacy_ast)
            .unwrap_or_else(|error| panic!("unable to remove {}: {error}", legacy_ast.display()));
    }
}

fn scripts_dir(case_dir: &Path) -> PathBuf {
    vba_asset_dir(case_dir).join(SCRIPTS_DIR)
}

fn vba_asset_dir(case_dir: &Path) -> PathBuf {
    if public_case_uses_nested_assets(case_dir) {
        case_dir.join(VBA_MACRO_DIR)
    } else {
        case_dir.to_path_buf()
    }
}

fn public_case_uses_nested_assets(case_dir: &Path) -> bool {
    case_dir.join("sample.zip").is_file()
}

fn vba_extraction_options(case_name: &str, sample: &[u8]) -> VbaExtractionOptions {
    VbaExtractionOptions {
        project_codepage_hint: docu_core::analyze_document_bytes(case_name, sample)
            .ok()
            .and_then(|summary| summary.metadata.codepage),
    }
}

fn read_sample_bytes(case_dir: &Path) -> (String, Vec<u8>) {
    let case_name = case_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("case")
        .to_string();
    let archive_path = case_dir.join("sample.zip");
    let archive_bytes = fs::read(&archive_path)
        .unwrap_or_else(|error| panic!("unable to read {}: {error}", archive_path.display()));
    let mut archive = zip::ZipArchive::new(Cursor::new(archive_bytes))
        .unwrap_or_else(|error| panic!("unable to open {}: {error}", archive_path.display()));
    let mut entry = archive
        .by_name_decrypt(&case_name, ARCHIVE_PASSWORD.as_bytes())
        .unwrap_or_else(|error| {
            panic!(
                "unable to decrypt entry {} in {}: {error}",
                case_name,
                archive_path.display()
            )
        });
    let mut sample = Vec::new();
    entry.read_to_end(&mut sample).unwrap_or_else(|error| {
        panic!(
            "unable to read entry {} in {}: {error}",
            case_name,
            archive_path.display()
        )
    });
    (case_name, sample)
}

fn standalone_script_path(case_dir: &Path) -> PathBuf {
    let metadata = case_metadata(case_dir);
    if let Some(source) = metadata.and_then(|metadata| metadata.source) {
        let source = source.replace('\\', "/");
        let source_path = Path::new(&source);
        let parent = source_path
            .parent()
            .and_then(|parent| parent.file_name())
            .and_then(|name| name.to_str())
            .map(safe_path_segment)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "standalone".to_string());
        let stem = source_path
            .file_stem()
            .and_then(|name| name.to_str())
            .map(safe_path_segment)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "module".to_string());
        return PathBuf::from(parent).join(format!("{stem}.bas"));
    }
    PathBuf::from("standalone").join("module.bas")
}

fn safe_project_path(source_path: &str, project_index: usize) -> PathBuf {
    let mut output = PathBuf::new();
    for part in source_path.split(['/', '\\']) {
        let safe = safe_path_segment(part);
        if !safe.is_empty() {
            output.push(safe);
        }
    }
    if output.as_os_str().is_empty() {
        output.push(format!("project{}", project_index + 1));
    }
    output
}

fn safe_path_segment(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.') {
                ch
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('.')
        .to_string()
}

fn collect_script_paths(root: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(root)
        .unwrap_or_else(|error| panic!("unable to read {}: {error}", root.display()))
    {
        let path = entry
            .unwrap_or_else(|error| panic!("unable to read entry in {}: {error}", root.display()))
            .path();
        if path.is_dir() {
            collect_script_paths(&path, paths);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| matches_ignore_ascii_case(ext, &["bas", "cls", "frm", "vba"]))
        {
            paths.push(path);
        }
    }
}

fn matches_ignore_ascii_case(value: &str, options: &[&str]) -> bool {
    options
        .iter()
        .any(|option| value.eq_ignore_ascii_case(option))
}

#[derive(Debug, Deserialize)]
struct CaseMetadata {
    source: Option<String>,
    codepage: Option<u16>,
    emulator_entrypoints: Option<Vec<String>>,
    passwords: Option<BTreeMap<String, String>>,
}

fn case_metadata(case_dir: &Path) -> Option<CaseMetadata> {
    let metadata = fs::read_to_string(case_dir.join("case.yml")).ok()?;
    serde_yaml::from_str(&metadata).ok()
}

fn collect_module_expressions(module: &Module) -> Vec<ExpressionSnapshot> {
    let mut expressions = Vec::new();
    for item in &module.items {
        match item {
            vba_macro::ModuleItem::Procedure { procedure } => {
                collect_statements(&procedure.body, &mut expressions);
            }
            vba_macro::ModuleItem::Statement(statement) => {
                collect_statement(statement, &mut expressions);
            }
            _ => {}
        }
    }
    expressions
}

fn collect_statements(statements: &[Statement], expressions: &mut Vec<ExpressionSnapshot>) {
    for statement in statements {
        collect_statement(statement, expressions);
    }
}

fn collect_statement(statement: &Statement, expressions: &mut Vec<ExpressionSnapshot>) {
    match &statement.kind {
        StatementKind::Assignment { target, value, .. } => {
            push_expression_node(expressions, statement.line, "assignment.target", target);
            push_expression_node(expressions, statement.line, "assignment.value", value);
        }
        StatementKind::StringAssignment { target, value, .. } => {
            push_expression_node(
                expressions,
                statement.line,
                "string_assignment.target",
                target,
            );
            push_expression_node(
                expressions,
                statement.line,
                "string_assignment.value",
                value,
            );
        }
        StatementKind::MidAssignment {
            target,
            start,
            length,
            value,
            ..
        } => {
            push_expression_node(expressions, statement.line, "mid_assignment.target", target);
            push_expression_node(expressions, statement.line, "mid_assignment.start", start);
            if let Some(length) = length {
                push_expression_node(expressions, statement.line, "mid_assignment.length", length);
            }
            push_expression_node(expressions, statement.line, "mid_assignment.value", value);
        }
        StatementKind::ReDim { declarators, .. }
        | StatementKind::Declaration { declarators, .. } => {
            for declarator in declarators {
                if let Some(value) = &declarator.value {
                    push_expression_node(expressions, statement.line, "declarator.value", value);
                }
            }
        }
        StatementKind::Call { callee, args, .. } => {
            push_expression_node(expressions, statement.line, "call.callee", callee);
            for arg in args {
                push_expression_node(expressions, statement.line, "call.arg", arg);
            }
        }
        StatementKind::RaiseEvent { args, .. } => {
            for arg in args {
                push_expression_node(expressions, statement.line, "raise_event.arg", arg);
            }
        }
        StatementKind::Erase { targets } => {
            for target in targets {
                push_expression_node(expressions, statement.line, "erase.target", target);
            }
        }
        StatementKind::FileOpen {
            path,
            record_length,
            ..
        } => {
            push_expression_node(expressions, statement.line, "file_open.path", path);
            if let Some(record_length) = record_length {
                push_expression_node(
                    expressions,
                    statement.line,
                    "file_open.record_length",
                    record_length,
                );
            }
        }
        StatementKind::FileStatement {
            file_number, args, ..
        } => {
            if let Some(file_number) = file_number {
                push_expression_node(
                    expressions,
                    statement.line,
                    "file_statement.file_number",
                    file_number,
                );
            }
            for arg in args {
                push_expression_node(expressions, statement.line, "file_statement.arg", arg);
            }
        }
        StatementKind::FileLock {
            file_number,
            record_range,
            ..
        } => {
            if let Some(file_number) = file_number {
                push_expression_node(
                    expressions,
                    statement.line,
                    "file_lock.file_number",
                    file_number,
                );
            }
            if let Some(record_range) = record_range {
                collect_file_record_range(statement.line, record_range, expressions);
            }
        }
        StatementKind::FileSystem { operation } => {
            collect_file_system_expressions(statement.line, operation, expressions);
        }
        StatementKind::Settings { operation } => {
            collect_settings_expressions(statement.line, operation, expressions);
        }
        StatementKind::ObjectLifecycle { target, .. } => {
            push_expression_node(
                expressions,
                statement.line,
                "object_lifecycle.target",
                target,
            );
        }
        StatementKind::IfBlock {
            condition,
            then_branch,
            else_if_branches,
            else_branch,
        } => {
            push_expression_node(expressions, statement.line, "if.condition", condition);
            collect_statements(then_branch, expressions);
            for branch in else_if_branches {
                push_expression_node(
                    expressions,
                    branch.line,
                    "elseif.condition",
                    &branch.condition,
                );
                collect_statements(&branch.body, expressions);
            }
            collect_statements(else_branch, expressions);
        }
        StatementKind::IfSingleLine {
            condition,
            then_branch,
            else_branch,
        } => {
            push_expression_node(
                expressions,
                statement.line,
                "if_single.condition",
                condition,
            );
            collect_statements(then_branch, expressions);
            collect_statements(else_branch, expressions);
        }
        StatementKind::ForBlock { control, body } => {
            match control {
                ForControl::Counter {
                    start, end, step, ..
                } => {
                    push_expression_node(expressions, statement.line, "for.start", start);
                    push_expression_node(expressions, statement.line, "for.end", end);
                    if let Some(step) = step {
                        push_expression_node(expressions, statement.line, "for.step", step);
                    }
                }
                ForControl::Each { collection, .. } => {
                    push_expression_node(
                        expressions,
                        statement.line,
                        "for_each.collection",
                        collection,
                    );
                }
                ForControl::Raw { header } => {
                    push_expression(expressions, statement.line, "for.raw", header);
                }
            }
            collect_statements(body, expressions);
        }
        StatementKind::DoLoopBlock { start, end, body } => {
            if let Some(condition) = start {
                collect_loop_condition(statement.line, "do.start", condition, expressions);
            }
            if let Some(condition) = end {
                collect_loop_condition(statement.line, "do.end", condition, expressions);
            }
            collect_statements(body, expressions);
        }
        StatementKind::WhileBlock { condition, body } => {
            push_expression_node(expressions, statement.line, "while.condition", condition);
            collect_statements(body, expressions);
        }
        StatementKind::SelectCaseBlock { expression, cases } => {
            push_expression_node(expressions, statement.line, "select.expression", expression);
            for case in cases {
                for clause in &case.clauses {
                    collect_case_clause(case.line, clause, expressions);
                }
                collect_statements(&case.body, expressions);
            }
        }
        StatementKind::WithBlock { expression, body } => {
            push_expression_node(expressions, statement.line, "with.expression", expression);
            collect_statements(body, expressions);
        }
        StatementKind::OnError { mode: _ } => {}
        StatementKind::OnBranch { selector, .. } => {
            push_expression_node(expressions, statement.line, "on_branch.selector", selector);
        }
        StatementKind::Resume { .. }
        | StatementKind::GoTo { .. }
        | StatementKind::GoSub { .. }
        | StatementKind::Exit { .. } => {}
        _ => {}
    }
}

fn collect_loop_condition(
    line: usize,
    context: &str,
    condition: &LoopCondition,
    expressions: &mut Vec<ExpressionSnapshot>,
) {
    match condition {
        LoopCondition::While { condition } | LoopCondition::Until { condition } => {
            push_expression_node(expressions, line, context, condition);
        }
        LoopCondition::Raw { text } => {
            push_expression(expressions, line, context, text);
        }
    }
}

fn collect_case_clause(
    line: usize,
    clause: &CaseClause,
    expressions: &mut Vec<ExpressionSnapshot>,
) {
    match clause {
        CaseClause::Expression { value } => {
            push_expression_node(expressions, line, "case.expression", value);
        }
        CaseClause::Range { start, end } => {
            push_expression_node(expressions, line, "case.range.start", start);
            push_expression_node(expressions, line, "case.range.end", end);
        }
        CaseClause::Comparison { value, .. } => {
            push_expression_node(expressions, line, "case.comparison.value", value);
        }
        CaseClause::Raw { text } => {
            push_expression(expressions, line, "case.raw", text);
        }
        CaseClause::Else => {}
    }
}

fn collect_file_record_range(
    line: usize,
    range: &FileRecordRange,
    expressions: &mut Vec<ExpressionSnapshot>,
) {
    match range {
        FileRecordRange::Single { value } => {
            push_expression_node(expressions, line, "file_lock.range", value);
        }
        FileRecordRange::Range { start, end } => {
            push_expression_node(expressions, line, "file_lock.range.start", start);
            push_expression_node(expressions, line, "file_lock.range.end", end);
        }
    }
}

fn collect_file_system_expressions(
    line: usize,
    operation: &FileSystemOperation,
    expressions: &mut Vec<ExpressionSnapshot>,
) {
    match operation {
        FileSystemOperation::NameAs { old_path, new_path } => {
            push_expression_node(expressions, line, "filesystem.old_path", old_path);
            push_expression_node(expressions, line, "filesystem.new_path", new_path);
        }
        FileSystemOperation::Kill { path }
        | FileSystemOperation::MkDir { path }
        | FileSystemOperation::RmDir { path }
        | FileSystemOperation::ChDir { path }
        | FileSystemOperation::SetAttr { path, .. } => {
            push_expression_node(expressions, line, "filesystem.path", path);
        }
        FileSystemOperation::ChDrive { drive } => {
            push_expression_node(expressions, line, "filesystem.drive", drive);
        }
        FileSystemOperation::FileCopy {
            source,
            destination,
        } => {
            push_expression_node(expressions, line, "filesystem.source", source);
            push_expression_node(expressions, line, "filesystem.destination", destination);
        }
        FileSystemOperation::Reset => {}
    }
}

fn collect_settings_expressions(
    line: usize,
    operation: &SettingsOperation,
    expressions: &mut Vec<ExpressionSnapshot>,
) {
    match operation {
        SettingsOperation::SaveSetting {
            app_name,
            section,
            key,
            setting,
        } => {
            push_expression_node(expressions, line, "settings.app_name", app_name);
            push_expression_node(expressions, line, "settings.section", section);
            push_expression_node(expressions, line, "settings.key", key);
            push_expression_node(expressions, line, "settings.setting", setting);
        }
        SettingsOperation::DeleteSetting {
            app_name,
            section,
            key,
        } => {
            push_expression_node(expressions, line, "settings.app_name", app_name);
            if let Some(section) = section {
                push_expression_node(expressions, line, "settings.section", section);
            }
            if let Some(key) = key {
                push_expression_node(expressions, line, "settings.key", key);
            }
        }
    }
}

fn push_expression(
    expressions: &mut Vec<ExpressionSnapshot>,
    line: usize,
    context: &str,
    source: &str,
) {
    let source = source.trim();
    if source.is_empty() {
        return;
    }
    expressions.push(ExpressionSnapshot {
        line,
        context: context.to_string(),
        expression: parse_expression(source),
    });
}

fn push_expression_node(
    expressions: &mut Vec<ExpressionSnapshot>,
    line: usize,
    context: &str,
    expression: &Expression,
) {
    expressions.push(ExpressionSnapshot {
        line,
        context: context.to_string(),
        expression: expression.clone(),
    });
}

#[allow(dead_code)]
fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|ch| ch.is_ascii_hexdigit())
}
