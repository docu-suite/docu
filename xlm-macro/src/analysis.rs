use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use crate::analysis_model::{AnalysisResult, AnalyzeOptions};
use crate::error::Result;

use crate::eval::{EvalStatus, Interpreter};
use crate::model::Workbook;
use crate::parser::{Expr, ExprKind, parse_formula};
use crate::workbook::{LoadOptions, load_workbook, load_workbook_bytes};
use docu_core::excel::CellRef;

pub fn analyze_file(
    path: &Path,
    load_options: &LoadOptions,
    options: AnalyzeOptions,
) -> Result<AnalysisResult> {
    let workbook = load_workbook(path, load_options)?;
    Ok(analyze_workbook(workbook, options))
}

pub fn analyze_bytes(
    name: &str,
    bytes: &[u8],
    load_options: &LoadOptions,
    options: AnalyzeOptions,
) -> Result<AnalysisResult> {
    let workbook = load_workbook_bytes(name, bytes, load_options)?;
    Ok(analyze_workbook(workbook, options))
}

pub fn analyze_workbook(workbook: Workbook, options: AnalyzeOptions) -> AnalysisResult {
    let mut environment = options.environment;
    if environment.day.is_none() {
        environment.day = options.day;
    }
    let mut interpreter =
        Interpreter::new(workbook, options.output_level).with_environment(environment);
    if let Some(seed) = options.rng_seed {
        interpreter = interpreter.with_rng_seed(seed);
    }
    if let Some(max_emulation_steps) = options.max_emulation_steps {
        interpreter = interpreter.with_max_emulation_steps(max_emulation_steps);
    }
    interpreter = interpreter.with_strict_semantics(options.strict_semantics);
    let timeout = if options.timeout == 0 {
        Duration::ZERO
    } else {
        Duration::from_secs(options.timeout)
    };
    let records = interpreter.deobfuscate_macro(&options.start_point, timeout);
    let memory = interpreter.memory().to_vec();
    let windows_calls = interpreter.drain_windows_calls();
    let (workbook, entry_point, files, diagnostics) = interpreter.into_parts();

    AnalysisResult::new(
        workbook,
        entry_point,
        records,
        windows_calls,
        memory,
        files,
        diagnostics,
    )
}

pub fn registered_alias_names(workbook: &Workbook) -> BTreeSet<String> {
    let mut aliases = BTreeSet::new();
    let formula_fill_values = formula_fill_values(workbook);
    let mut interpreter = Interpreter::new(workbook.clone(), 0);
    for sheet in workbook.sheets() {
        for cell in sheet.cells.values() {
            let Some(formula) = cell.formula.as_deref() else {
                continue;
            };
            let Ok(expr) = parse_formula(formula) else {
                continue;
            };
            collect_registered_aliases_from_expr(
                &mut interpreter,
                &cell.reference(),
                &expr,
                &formula_fill_values,
                &mut aliases,
            );
        }
    }
    aliases
}

fn collect_registered_aliases_from_expr(
    interpreter: &mut Interpreter,
    current: &CellRef,
    expr: &Expr,
    formula_fill_values: &BTreeMap<CellRef, String>,
    aliases: &mut BTreeSet<String>,
) {
    match &expr.kind {
        ExprKind::FunctionCall { name, args } => {
            if name.text.trim().eq_ignore_ascii_case("REGISTER") && args.len() >= 4 {
                let alias = formula_fill_cell_value(current, &args[3], formula_fill_values)
                    .or_else(|| {
                        let alias = interpreter.evaluate(current, &args[3], false);
                        (alias.status == EvalStatus::FullEvaluation).then(|| alias.text_unwrapped())
                    });
                if let Some(alias) = alias {
                    if !alias.trim().is_empty() {
                        aliases.insert(alias.to_ascii_uppercase());
                    }
                }
            }
            collect_registered_aliases_from_expr(
                interpreter,
                current,
                name,
                formula_fill_values,
                aliases,
            );
            for arg in args {
                collect_registered_aliases_from_expr(
                    interpreter,
                    current,
                    arg,
                    formula_fill_values,
                    aliases,
                );
            }
        }
        ExprKind::Array(items) => {
            for item in items {
                collect_registered_aliases_from_expr(
                    interpreter,
                    current,
                    item,
                    formula_fill_values,
                    aliases,
                );
            }
        }
        ExprKind::Group(inner) | ExprKind::Unary { expr: inner, .. } => {
            collect_registered_aliases_from_expr(
                interpreter,
                current,
                inner,
                formula_fill_values,
                aliases,
            )
        }
        ExprKind::Binary { left, right, .. } => {
            collect_registered_aliases_from_expr(
                interpreter,
                current,
                left,
                formula_fill_values,
                aliases,
            );
            collect_registered_aliases_from_expr(
                interpreter,
                current,
                right,
                formula_fill_values,
                aliases,
            );
        }
        ExprKind::Empty
        | ExprKind::Number(_)
        | ExprKind::Text(_)
        | ExprKind::Bool(_)
        | ExprKind::Error(_)
        | ExprKind::Name(_)
        | ExprKind::DefinedName { .. }
        | ExprKind::Cell(_)
        | ExprKind::Range { .. } => {}
    }
}

fn formula_fill_values(workbook: &Workbook) -> BTreeMap<CellRef, String> {
    // special case: some samples stage REGISTER alias names through
    // FORMULA.FILL before calling REGISTER, so static inventory resolves these
    // one-hop writes instead of classifying local aliases as unknown built-ins.
    // sha256: 1606bb5862b141d62f6029f51bfa63731edf851977c7f9e5610edb6f0d94849e
    // sha256: 8e516c5e0ca2a7ffed56b38b8e10544653d4fa3b9c647895b1967eba16ae025e
    let mut values = BTreeMap::new();
    let mut interpreter = Interpreter::new(workbook.clone(), 0);
    for sheet in workbook.sheets() {
        for cell in sheet.cells.values() {
            let Some(formula) = cell.formula.as_deref() else {
                continue;
            };
            let Ok(expr) = parse_formula(formula) else {
                continue;
            };
            collect_formula_fill_values(&mut interpreter, &cell.reference(), &expr, &mut values);
        }
    }
    values
}

fn collect_formula_fill_values(
    interpreter: &mut Interpreter,
    current: &CellRef,
    expr: &Expr,
    values: &mut BTreeMap<CellRef, String>,
) {
    match &expr.kind {
        ExprKind::FunctionCall { name, args } => {
            if name.text.trim().eq_ignore_ascii_case("FORMULA.FILL") && args.len() >= 2 {
                let value = interpreter.evaluate(current, &args[0], false);
                if value.status == EvalStatus::FullEvaluation {
                    if let Some(target) = cell_ref_from_expr(current, &args[1]) {
                        values.insert(target, value.text_unwrapped());
                    }
                }
            }
            collect_formula_fill_values(interpreter, current, name, values);
            for arg in args {
                collect_formula_fill_values(interpreter, current, arg, values);
            }
        }
        ExprKind::Array(items) => {
            for item in items {
                collect_formula_fill_values(interpreter, current, item, values);
            }
        }
        ExprKind::Group(inner) | ExprKind::Unary { expr: inner, .. } => {
            collect_formula_fill_values(interpreter, current, inner, values)
        }
        ExprKind::Binary { left, right, .. } => {
            collect_formula_fill_values(interpreter, current, left, values);
            collect_formula_fill_values(interpreter, current, right, values);
        }
        ExprKind::Empty
        | ExprKind::Number(_)
        | ExprKind::Text(_)
        | ExprKind::Bool(_)
        | ExprKind::Error(_)
        | ExprKind::Name(_)
        | ExprKind::DefinedName { .. }
        | ExprKind::Cell(_)
        | ExprKind::Range { .. } => {}
    }
}

fn formula_fill_cell_value(
    current: &CellRef,
    expr: &Expr,
    values: &BTreeMap<CellRef, String>,
) -> Option<String> {
    let target = cell_ref_from_expr(current, expr)?;
    values.get(&target).cloned()
}

fn cell_ref_from_expr(current: &CellRef, expr: &Expr) -> Option<CellRef> {
    let ExprKind::Cell(parsed) = &expr.kind else {
        return None;
    };
    parsed.resolve(current)
}
