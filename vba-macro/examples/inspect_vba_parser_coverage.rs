use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use std::{env, fs};

use docu_core::vba::extract_vba_projects;
use vba_macro::ast::{
    CaseClause, FileAccessMode, FileLockMode, FileOpenMode, ForControl, FormControl, FormProperty,
    LoopCondition, OnErrorMode, OptionKind, Statement, StatementKind,
};
use vba_macro::{ModuleItem, ParseOptions, parse_module};

fn main() {
    let root = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let mut files = Vec::new();
    collect_files(&root, &mut files);
    files.sort();

    println!("scanning {} files under {}", files.len(), root.display());

    let mut reports = Vec::new();
    let mut extraction_errors = 0usize;
    let mut no_vba = 0usize;

    for path in files {
        match extract_vba_projects(&path) {
            Ok(projects) if projects.is_empty() => no_vba += 1,
            Ok(projects) => {
                let mut report = FileReport {
                    path,
                    projects: projects.len(),
                    modules: 0,
                    diagnostics: 0,
                    raw_items: 0,
                    raw_modes: 0,
                    extraction_warnings: 0,
                    protected_projects: 0,
                    unknown_project_records: 0,
                };

                for project in projects {
                    report.extraction_warnings += project.warnings.len();
                    report.unknown_project_records += project.unknown_records.len();
                    if project.protection.is_some() {
                        report.protected_projects += 1;
                    }
                    for module in project.modules {
                        report.modules += 1;
                        report.extraction_warnings += module.warnings.len();
                        let parsed = parse_module(&module.source, &ParseOptions::default());
                        report.diagnostics += parsed.diagnostics.len();
                        report.raw_items += count_raw_module_items(&parsed.items);
                        report.raw_modes += count_raw_modes(&parsed.items);
                    }
                }

                if report.is_interesting() {
                    reports.push(report);
                }
            }
            Err(_) => extraction_errors += 1,
        }
    }

    reports.sort_by_key(|report| {
        Reverse((
            report.diagnostics,
            report.raw_items,
            report.raw_modes,
            report.extraction_warnings,
            report.unknown_project_records,
        ))
    });

    println!("no VBA: {no_vba}");
    println!("extraction errors: {extraction_errors}");
    println!("interesting VBA candidates: {}", reports.len());
    println!();

    for report in reports.iter().take(40) {
        println!(
            "{} projects={} modules={} diagnostics={} raw_items={} raw_modes={} warnings={} protected={} unknown_project_records={}",
            report.path.display(),
            report.projects,
            report.modules,
            report.diagnostics,
            report.raw_items,
            report.raw_modes,
            report.extraction_warnings,
            report.protected_projects,
            report.unknown_project_records,
        );
    }
}

struct FileReport {
    path: PathBuf,
    projects: usize,
    modules: usize,
    diagnostics: usize,
    raw_items: usize,
    raw_modes: usize,
    extraction_warnings: usize,
    protected_projects: usize,
    unknown_project_records: usize,
}

impl FileReport {
    fn is_interesting(&self) -> bool {
        self.diagnostics > 0
            || self.raw_items > 0
            || self.raw_modes > 0
            || self.extraction_warnings > 0
            || self.protected_projects > 0
            || self.unknown_project_records > 0
    }
}

fn collect_files(root: &Path, files: &mut Vec<PathBuf>) {
    if !root.exists() {
        return;
    }
    for entry in fs::read_dir(root)
        .unwrap_or_else(|error| panic!("unable to read {}: {error}", root.display()))
    {
        let path = entry
            .unwrap_or_else(|error| panic!("unable to read entry in {}: {error}", root.display()))
            .path();
        if path.is_dir() {
            collect_files(&path, files);
        } else {
            files.push(path);
        }
    }
}

fn count_raw_module_items(items: &[ModuleItem]) -> usize {
    let mut count = 0;
    for item in items {
        match item {
            ModuleItem::Option {
                kind: OptionKind::Raw { .. },
                ..
            } => count += 1,
            ModuleItem::Statement(statement) => count += count_raw_statement(statement),
            ModuleItem::Procedure { procedure } => {
                for statement in &procedure.body {
                    count += count_raw_statement(statement);
                }
            }
            ModuleItem::FormDesigner { root, .. } => {
                count += count_raw_form_values(root);
            }
            _ => {}
        }
    }
    count
}

fn count_raw_statement(statement: &Statement) -> usize {
    match &statement.kind {
        StatementKind::Raw { .. } => 1,
        StatementKind::IfBlock {
            then_branch,
            else_if_branches,
            else_branch,
            ..
        } => {
            then_branch.iter().map(count_raw_statement).sum::<usize>()
                + else_if_branches
                    .iter()
                    .flat_map(|branch| &branch.body)
                    .map(count_raw_statement)
                    .sum::<usize>()
                + else_branch.iter().map(count_raw_statement).sum::<usize>()
        }
        StatementKind::IfSingleLine {
            then_branch,
            else_branch,
            ..
        } => {
            then_branch.iter().map(count_raw_statement).sum::<usize>()
                + else_branch.iter().map(count_raw_statement).sum::<usize>()
        }
        StatementKind::ForBlock { control, body } => {
            let control_raw = matches!(control, ForControl::Raw { .. }) as usize;
            control_raw + body.iter().map(count_raw_statement).sum::<usize>()
        }
        StatementKind::DoLoopBlock { start, end, body } => {
            let condition_raw = [start, end]
                .into_iter()
                .flatten()
                .filter(|condition| matches!(condition, LoopCondition::Raw { .. }))
                .count();
            condition_raw + body.iter().map(count_raw_statement).sum::<usize>()
        }
        StatementKind::WhileBlock { body, .. } | StatementKind::WithBlock { body, .. } => {
            body.iter().map(count_raw_statement).sum()
        }
        StatementKind::SelectCaseBlock { cases, .. } => cases
            .iter()
            .map(|case| {
                case.clauses
                    .iter()
                    .filter(|clause| matches!(clause, CaseClause::Raw { .. }))
                    .count()
                    + case.body.iter().map(count_raw_statement).sum::<usize>()
            })
            .sum(),
        StatementKind::ConditionalCompilationBlock {
            then_branch,
            else_if_branches,
            else_branch,
            ..
        } => {
            then_branch.iter().map(count_raw_statement).sum::<usize>()
                + else_if_branches
                    .iter()
                    .flat_map(|branch| &branch.body)
                    .map(count_raw_statement)
                    .sum::<usize>()
                + else_branch.iter().map(count_raw_statement).sum::<usize>()
        }
        StatementKind::OnError {
            mode: OnErrorMode::Raw { .. },
        } => 1,
        _ => 0,
    }
}

fn count_raw_modes(items: &[ModuleItem]) -> usize {
    let mut count = 0;
    for item in items {
        match item {
            ModuleItem::Statement(statement) => count += count_raw_mode_statement(statement),
            ModuleItem::Procedure { procedure } => {
                for statement in &procedure.body {
                    count += count_raw_mode_statement(statement);
                }
            }
            _ => {}
        }
    }
    count
}

fn count_raw_mode_statement(statement: &Statement) -> usize {
    match &statement.kind {
        StatementKind::FileOpen {
            mode, access, lock, ..
        } => {
            matches!(mode, FileOpenMode::Raw { .. }) as usize
                + matches!(access, Some(FileAccessMode::Raw { .. })) as usize
                + matches!(lock, Some(FileLockMode::Raw { .. })) as usize
        }
        StatementKind::IfBlock {
            then_branch,
            else_if_branches,
            else_branch,
            ..
        } => {
            then_branch
                .iter()
                .map(count_raw_mode_statement)
                .sum::<usize>()
                + else_if_branches
                    .iter()
                    .flat_map(|branch| &branch.body)
                    .map(count_raw_mode_statement)
                    .sum::<usize>()
                + else_branch
                    .iter()
                    .map(count_raw_mode_statement)
                    .sum::<usize>()
        }
        StatementKind::IfSingleLine {
            then_branch,
            else_branch,
            ..
        } => {
            then_branch
                .iter()
                .map(count_raw_mode_statement)
                .sum::<usize>()
                + else_branch
                    .iter()
                    .map(count_raw_mode_statement)
                    .sum::<usize>()
        }
        StatementKind::ForBlock { body, .. }
        | StatementKind::WhileBlock { body, .. }
        | StatementKind::WithBlock { body, .. }
        | StatementKind::DoLoopBlock { body, .. } => {
            body.iter().map(count_raw_mode_statement).sum()
        }
        StatementKind::SelectCaseBlock { cases, .. } => cases
            .iter()
            .flat_map(|case| &case.body)
            .map(count_raw_mode_statement)
            .sum(),
        StatementKind::ConditionalCompilationBlock {
            then_branch,
            else_if_branches,
            else_branch,
            ..
        } => {
            then_branch
                .iter()
                .map(count_raw_mode_statement)
                .sum::<usize>()
                + else_if_branches
                    .iter()
                    .flat_map(|branch| &branch.body)
                    .map(count_raw_mode_statement)
                    .sum::<usize>()
                + else_branch
                    .iter()
                    .map(count_raw_mode_statement)
                    .sum::<usize>()
        }
        _ => 0,
    }
}

fn count_raw_form_values(control: &FormControl) -> usize {
    control
        .properties
        .iter()
        .map(count_raw_form_property_values)
        .sum::<usize>()
        + control
            .children
            .iter()
            .map(count_raw_form_values)
            .sum::<usize>()
}

fn count_raw_form_property_values(property: &FormProperty) -> usize {
    property
        .children
        .iter()
        .map(count_raw_form_property_values)
        .sum()
}
