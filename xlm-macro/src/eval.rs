use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{Duration, Instant};

use docu_win_rt::{MemoryRecord, WindowsCall, WindowsRuntime};

use crate::env::{EmulationEnvironment, EnvironmentConfig};
use crate::model::Workbook;
use crate::parser::{Expr, ExprKind, parse_formula};
use crate::semantics::{
    function_spec, is_lightweight_command_noop, resolve_function_name,
    resolve_function_name_details,
};
use docu_core::excel::{CellRef, RangeRef, Value, parse_cell_addr};

mod aggregate;
mod aggregate_conditional;
mod aggregate_database;
mod arguments;
mod arguments_collection;
mod arguments_reference;
mod arguments_scalar;
mod arguments_side_effect;
mod binder;
mod binder_modes;
mod byte_string;
mod coercion;
mod complex;
mod complex_arithmetic;
mod complex_value;
mod control;
mod control_loop;
mod control_loop_progress;
mod control_macro;
mod convert;
mod convert_units;
mod criteria;
mod date_time;
mod date_time_calendar;
mod date_time_serial;
mod display_utils;
mod environment;
mod expr_utils;
mod file_io;
mod finance;
mod finance_cashflow;
mod finance_cashflow_math;
mod finance_coupon;
mod finance_depreciation;
mod finance_discount;
mod finance_periodic;
mod finance_securities;
mod finance_security_math;
mod finance_types;
mod flow_utils;
mod formula_source;
mod formula_write;
mod handler_inventory;
mod lookup;
mod lookup_index;
mod lookup_shape;
mod math;
mod math_bessel;
mod math_discrete;
mod math_rounding;
mod math_transcendental;
mod matrix;
mod name_utils;
mod names;
mod native;
mod native_signature;
mod navigation;
mod operators;
mod predicate;
mod records;
mod reference;
mod reference_address;
mod reference_construct;
mod reference_info;
mod reference_selection;
mod reference_utils;
mod result_utils;
mod side_effects;
mod statistics;
mod statistics_descriptive;
mod statistics_distribution;
mod statistics_normal;
mod statistics_order;
mod statistics_probability;
mod statistics_probability_scalar;
mod statistics_regression;
mod statistics_tests;
mod text;
mod text_baht;
mod text_code;
mod text_display;
mod text_format;
mod text_slice;
mod text_transform;
mod types;
mod values;

use self::aggregate_conditional::ConditionalAggregateKind;
use self::aggregate_database::DatabaseFunctionKind;
pub(crate) use self::display_utils::{format_number, unwrap_str_literal, wrap_str_literal};
use self::finance_types::{
    BondPriceKind, BondYieldKind, CouponKind, DiscountSecurityKind, DurationKind,
    FinancialValueKind, OddCouponKind, TbillKind,
};
use self::formula_source::{
    formula_source_display_text, formula_source_install_parts, formula_source_install_text,
    formula_source_parts_have_expressions, partial_formula_source_installs_as_formula,
    should_install_partial_formula_source, value_source_display_text,
};
pub use self::handler_inventory::has_explicit_evaluator_handler;

use self::date_time::DatePart;
use self::expr_utils::function_name_literal;
use self::flow_utils::{has_loop, should_suppress_parent_after_side_effect};
use self::math::SumSquaresKind;
use self::math_bessel::BesselKind;
use self::name_utils::{
    cell_like_defined_name, runtime_defined_name_key, runtime_defined_name_uses_recovery,
};
use self::operators::{evaluate_binary_result, evaluate_unary_result};
use self::result_utils::{evaluate_array_result, partial_expression_result, partial_text_result};
use self::statistics_descriptive::{DeviationKind, MeanKind, VarianceMode};
use self::statistics_regression::PairedStat;
pub use self::types::{
    AnalysisDiagnostics, DiagnosticFlag, EvalResult, EvalStatus, FileRecord, InterpretationRecord,
};
use self::types::{
    BranchFrame, FunctionCallFrame, LoopFrame, PendingSideEffect, RegisteredFunction,
};

const MAX_EVAL_REENTRANT_DEPTH: usize = 256;
const MAX_EVAL_NODES: usize = 100_000;
const DEFAULT_MAX_EMULATION_STEPS: usize = 60_000;
const MAX_STAGNANT_WHILE_ITERATIONS: usize = 8;

pub struct Interpreter {
    workbook: Workbook,
    output_level: u8,
    windows_runtime: WindowsRuntime,
    files: BTreeMap<String, FileRecord>,
    environment: EmulationEnvironment,
    pending_environment_records: Vec<String>,
    pending_external_function_records: Vec<String>,
    external_function_seen: HashSet<String>,
    pending_unresolved_value_records: Vec<String>,
    unresolved_value_seen: HashSet<String>,
    pending_semantic_records: Vec<String>,
    semantic_violation_seen: HashSet<String>,
    strict_semantics: bool,
    semantic_strict_failed: bool,
    formula_cache: HashMap<String, Expr>,
    evaluated_values: HashMap<CellRef, Value>,
    notes: BTreeMap<CellRef, String>,
    branch_stack: Vec<BranchFrame>,
    while_stack: Vec<LoopFrame>,
    while_stagnation: HashMap<String, usize>,
    function_call_stack: Vec<FunctionCallFrame>,
    registered_functions: HashMap<String, RegisteredFunction>,
    registered_ids: HashMap<(String, String), String>,
    indent_level: usize,
    indent_current_line: bool,
    selected_range: Option<RangeRef>,
    active_cell: Option<CellRef>,
    active_sheet: Option<String>,
    cell_with_unsuccessful_set: HashSet<(String, String)>,
    iserror_loc: Option<CellRef>,
    iserror_val: bool,
    iserror_count: usize,
    eval_depth: usize,
    preserve_nested_macro_call_stack: usize,
    collect_side_effects: bool,
    pending_side_effects: Vec<PendingSideEffect>,
    start_timestamp: Instant,
    max_emulation_steps: usize,
    entry_point: Option<CellRef>,
    diagnostics: AnalysisDiagnostics,
}

impl Interpreter {
    pub fn new(workbook: Workbook, output_level: u8) -> Self {
        Self {
            workbook,
            output_level,
            windows_runtime: WindowsRuntime::default(),
            files: BTreeMap::new(),
            environment: EmulationEnvironment::default(),
            pending_environment_records: Vec::new(),
            pending_external_function_records: Vec::new(),
            external_function_seen: HashSet::new(),
            pending_unresolved_value_records: Vec::new(),
            unresolved_value_seen: HashSet::new(),
            pending_semantic_records: Vec::new(),
            semantic_violation_seen: HashSet::new(),
            strict_semantics: false,
            semantic_strict_failed: false,
            formula_cache: HashMap::new(),
            evaluated_values: HashMap::new(),
            notes: BTreeMap::new(),
            branch_stack: Vec::new(),
            while_stack: Vec::new(),
            while_stagnation: HashMap::new(),
            function_call_stack: Vec::new(),
            registered_functions: HashMap::new(),
            registered_ids: HashMap::new(),
            indent_level: 0,
            indent_current_line: false,
            selected_range: None,
            active_cell: None,
            active_sheet: None,
            cell_with_unsuccessful_set: HashSet::new(),
            iserror_loc: None,
            iserror_val: false,
            iserror_count: 0,
            eval_depth: 0,
            preserve_nested_macro_call_stack: 0,
            collect_side_effects: false,
            pending_side_effects: Vec::new(),
            start_timestamp: Instant::now(),
            max_emulation_steps: DEFAULT_MAX_EMULATION_STEPS,
            entry_point: None,
            diagnostics: AnalysisDiagnostics::default(),
        }
    }

    pub(crate) fn memory(&self) -> &[MemoryRecord] {
        self.windows_runtime.memory()
    }

    pub fn workbook(&self) -> &Workbook {
        &self.workbook
    }

    #[cfg(test)]
    pub(crate) fn entry_point(&self) -> Option<&CellRef> {
        self.entry_point.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn insert_evaluated_value(&mut self, cell_ref: CellRef, value: Value) {
        self.evaluated_values.insert(cell_ref, value);
    }

    pub fn drain_windows_calls(&mut self) -> Vec<WindowsCall> {
        self.windows_runtime.drain_calls()
    }

    pub(crate) fn into_parts(
        self,
    ) -> (
        Workbook,
        Option<CellRef>,
        BTreeMap<String, FileRecord>,
        AnalysisDiagnostics,
    ) {
        (
            self.workbook,
            self.entry_point,
            self.files,
            self.diagnostics,
        )
    }

    pub(crate) fn with_environment(mut self, environment: EnvironmentConfig) -> Self {
        self.environment = EmulationEnvironment::new(environment);
        self
    }

    pub(crate) fn with_rng_seed(mut self, seed: u64) -> Self {
        self.environment.set_rng_seed(seed);
        self
    }

    pub(crate) fn with_max_emulation_steps(mut self, max_emulation_steps: usize) -> Self {
        self.max_emulation_steps = max_emulation_steps;
        self
    }

    pub(crate) fn with_strict_semantics(mut self, strict_semantics: bool) -> Self {
        self.strict_semantics = strict_semantics;
        self
    }

    pub(crate) fn deobfuscate_macro(
        &mut self,
        start_point: &str,
        timeout: Duration,
    ) -> Vec<InterpretationRecord> {
        let mut records = Vec::new();
        self.start_timestamp = Instant::now();
        self.collect_side_effects = true;
        self.pending_side_effects.clear();
        self.pending_environment_records.clear();
        self.pending_semantic_records.clear();
        self.pending_external_function_records.clear();
        self.semantic_violation_seen.clear();
        self.external_function_seen.clear();
        self.semantic_strict_failed = false;
        self.while_stagnation.clear();
        self.entry_point = None;
        self.diagnostics = AnalysisDiagnostics::default();

        let mut labels = self.defined_name_prefix("auto_open");
        labels.extend(self.defined_name_prefix("auto_close"));
        if labels.is_empty() && !start_point.trim().is_empty() {
            labels.push(("auto_open".to_string(), start_point.trim().to_string()));
        }
        if labels.is_empty() {
            labels.extend(self.defined_name_formula_targets());
        }
        if labels.is_empty() {
            labels.extend(self.first_macrosheet_formula_targets());
        }

        let mut emulation_steps = 0usize;
        for (_, target) in labels {
            let target = self.resolve_macro_entry_target(&target).unwrap_or(target);
            let Some(entry_ref) = parse_cell_addr(&target) else {
                continue;
            };
            let Some(sheet_name) = entry_ref.sheet.clone() else {
                continue;
            };
            let Some(current_cell) =
                self.get_formula_cell(&sheet_name, &entry_ref.col, entry_ref.row)
            else {
                continue;
            };
            if self.entry_point.is_none() {
                self.entry_point = Some(entry_ref.clone());
            }

            self.branch_stack.push(BranchFrame {
                current: current_cell,
                formula: None,
                macrosheets: self.workbook.macro_sheet_snapshot(),
                evaluated_values: self.evaluated_values.clone(),
                function_call_stack: self.function_call_stack.clone(),
                indent: 0,
                desc: String::new(),
            });

            let mut continue_emulation = true;
            while let Some(frame) = self.branch_stack.pop() {
                if !continue_emulation {
                    break;
                }
                self.workbook
                    .restore_macro_sheet_snapshot(frame.macrosheets.clone());
                self.evaluated_values = frame.evaluated_values.clone();
                self.function_call_stack = frame.function_call_stack.clone();
                self.indent_level = frame.indent;
                let mut current = frame.current;
                let mut formula_override = frame.formula;
                let mut stack_record = true;
                let mut observed = Vec::new();

                loop {
                    if !continue_emulation {
                        break;
                    }
                    emulation_steps += 1;
                    if emulation_steps > self.max_emulation_steps {
                        self.limit(
                            &[DiagnosticFlag::EventLimit],
                            format!("emulation stopped after {} steps", self.max_emulation_steps),
                        );
                        continue_emulation = false;
                        break;
                    }

                    let Some(cell) = self.workbook.cell(&current).cloned() else {
                        break;
                    };
                    let formula_text = match formula_override.take() {
                        Some(expr) => {
                            let mut result = self.evaluate(&current, &expr, false);
                            self.drain_environment_records(
                                &mut records,
                                &current,
                                self.indent_level,
                            );
                            self.drain_external_function_records(
                                &mut records,
                                &current,
                                self.indent_level,
                            );
                            self.drain_unresolved_value_records(
                                &mut records,
                                &current,
                                self.indent_level,
                            );
                            self.drain_semantic_records(&mut records, &current, self.indent_level);
                            if self.semantic_strict_failed {
                                continue_emulation = false;
                            }
                            let has_deferred_side_effects = self
                                .pending_side_effects
                                .iter()
                                .any(|effect| effect.result.has_next_cell());
                            if result.next_cell().is_none()
                                && !has_deferred_side_effects
                                && self.branch_override_should_fallthrough(&current, &expr)
                                && matches!(
                                    result.status,
                                    EvalStatus::FullEvaluation
                                        | EvalStatus::PartialEvaluation
                                        | EvalStatus::NotImplemented
                                        | EvalStatus::Ignored
                                )
                            {
                                result.set_next_cell(self.get_formula_cell(
                                    current.sheet.as_deref().unwrap_or_default(),
                                    &current.col,
                                    current.row + 1,
                                ));
                            }
                            let next = result.next_cell().cloned();
                            let same_cell_side_effect = self.drain_side_effect_records(
                                &mut records,
                                &current,
                                &result,
                                self.indent_level,
                            );
                            if !should_suppress_parent_after_side_effect(
                                &result,
                                same_cell_side_effect,
                            ) {
                                self.handle_record(
                                    &mut records,
                                    &current,
                                    result,
                                    &frame.desc,
                                    stack_record,
                                );
                            }
                            if timeout != Duration::ZERO && self.start_timestamp.elapsed() > timeout
                            {
                                self.limit(
                                    &[DiagnosticFlag::Timeout],
                                    format!(
                                        "emulation timeout after {} second(s)",
                                        timeout.as_secs()
                                    ),
                                );
                                continue_emulation = false;
                            }
                            if let Some(next_cell) = next {
                                current = next_cell;
                                stack_record = false;
                                continue;
                            }
                            break;
                        }
                        None => cell.formula.clone(),
                    };

                    let Some(formula) = formula_text else {
                        break;
                    };
                    let expr = match self.formula_cache.get(&formula) {
                        Some(expr) => expr.clone(),
                        None => match parse_formula(&formula) {
                            Ok(expr) => {
                                self.formula_cache.insert(formula.clone(), expr.clone());
                                expr
                            }
                            Err(error) => {
                                self.push_filtered_record(
                                    &mut records,
                                    &current,
                                    EvalResult::new(
                                        EvalStatus::Error,
                                        Value::Error(error.to_string()),
                                        format!("PARSE.ERROR({formula})"),
                                    ),
                                    self.indent_level,
                                );
                                break;
                            }
                        },
                    };

                    let previous_indent = if stack_record {
                        self.indent_level.saturating_sub(1)
                    } else {
                        self.indent_level
                    };
                    let mut result = self.evaluate(&current, &expr, false);

                    if self.while_stack.is_empty() && result.text != "NEXT" {
                        observed.push(self.execution_path_entry(&current, &result));
                        if has_loop(&observed, 10) {
                            self.limit(
                                &[DiagnosticFlag::LoopBreak],
                                format!("stopping repeated cell path at {}", current),
                            );
                            break;
                        }
                    }

                    if !matches!(result.value, Value::Blank) {
                        self.evaluated_values
                            .insert(current.clone(), result.value.clone());
                        if let Some(cell) = self.workbook.cell_mut(&current) {
                            cell.value = Some(result.value.display_text());
                        }
                    }

                    let has_deferred_side_effects = self
                        .pending_side_effects
                        .iter()
                        .any(|effect| effect.result.has_next_cell());
                    if result.next_cell().is_none()
                        && !result.suppress_fallthrough
                        && !has_deferred_side_effects
                        && matches!(
                            result.status,
                            EvalStatus::FullEvaluation
                                | EvalStatus::PartialEvaluation
                                | EvalStatus::NotImplemented
                                | EvalStatus::Ignored
                        )
                    {
                        result.set_next_cell(self.get_formula_cell(
                            current.sheet.as_deref().unwrap_or_default(),
                            &current.col,
                            current.row + 1,
                        ));
                    }
                    if result.next_cell().is_none()
                        && !matches!(result.status, EvalStatus::End | EvalStatus::Error)
                        && !has_deferred_side_effects
                    {
                        result.set_next_cell(self.return_from_function_call());
                    }
                    let next = result.next_cell().cloned();
                    let output_indent = if self.indent_current_line {
                        self.indent_current_line = false;
                        self.indent_level
                    } else {
                        previous_indent
                    };
                    self.drain_environment_records(&mut records, &current, output_indent);
                    self.drain_external_function_records(&mut records, &current, output_indent);
                    self.drain_unresolved_value_records(&mut records, &current, output_indent);
                    self.drain_semantic_records(&mut records, &current, output_indent);
                    if self.semantic_strict_failed {
                        continue_emulation = false;
                    }

                    let same_cell_side_effect = self.drain_side_effect_records(
                        &mut records,
                        &current,
                        &result,
                        output_indent,
                    );

                    if result.status != EvalStatus::Ignored
                        && !should_suppress_parent_after_side_effect(&result, same_cell_side_effect)
                    {
                        let mut record_result = result.clone();
                        if stack_record && !frame.desc.is_empty() {
                            record_result.text = format!("{} {}", frame.desc, record_result.text)
                                .trim()
                                .to_string();
                        }
                        self.push_filtered_record(
                            &mut records,
                            &current,
                            record_result,
                            output_indent,
                        );
                    }

                    if timeout != Duration::ZERO && self.start_timestamp.elapsed() > timeout {
                        self.limit(
                            &[DiagnosticFlag::Timeout],
                            format!("emulation timeout after {} second(s)", timeout.as_secs()),
                        );
                        continue_emulation = false;
                    }

                    match next {
                        Some(next_cell) => current = next_cell,
                        None => break,
                    }
                    stack_record = false;
                }
            }
        }

        self.collect_side_effects = false;
        self.pending_side_effects.clear();
        self.pending_environment_records.clear();
        self.pending_unresolved_value_records.clear();
        self.pending_semantic_records.clear();
        self.pending_external_function_records.clear();
        self.semantic_violation_seen.clear();
        self.external_function_seen.clear();
        self.unresolved_value_seen.clear();
        self.semantic_strict_failed = false;
        records
    }

    pub fn evaluate(&mut self, current: &CellRef, expr: &Expr, interactive: bool) -> EvalResult {
        if self.eval_depth >= MAX_EVAL_REENTRANT_DEPTH {
            self.limit(
                &[DiagnosticFlag::EvalDepthLimit],
                format!(
                    "partial evaluation after reaching re-entrant depth limit {MAX_EVAL_REENTRANT_DEPTH}"
                ),
            );
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(expr.text.clone()),
                expr.text.clone(),
            );
        }

        self.eval_depth += 1;
        let result = self.evaluate_expr_iterative(current, expr, interactive);
        self.eval_depth -= 1;
        result
    }

    fn evaluate_expr_iterative(
        &mut self,
        current: &CellRef,
        expr: &Expr,
        interactive: bool,
    ) -> EvalResult {
        enum Frame<'a> {
            Visit { expr: &'a Expr, nested: bool },
            Unary { op: &'a str, original: &'a str },
            Binary { op: &'a str },
            Array { len: usize, original: &'a str },
        }

        let mut frames = vec![Frame::Visit {
            expr,
            nested: false,
        }];
        let mut results = Vec::new();
        let mut visited = 0usize;

        while let Some(frame) = frames.pop() {
            match frame {
                Frame::Visit { expr, nested } => {
                    visited += 1;
                    if visited > MAX_EVAL_NODES {
                        self.limit(
                            &[DiagnosticFlag::EvalNodeLimit],
                            format!(
                                "partial evaluation after visiting more than {MAX_EVAL_NODES} expression nodes"
                            ),
                        );
                        return partial_expression_result(expr);
                    }
                    match &expr.kind {
                        ExprKind::Empty => {
                            results.push(EvalResult::new(
                                EvalStatus::FullEvaluation,
                                Value::Blank,
                                "",
                            ));
                        }
                        ExprKind::Number(number) => {
                            results.push(EvalResult::new(
                                EvalStatus::FullEvaluation,
                                Value::Number(*number),
                                format_number(*number),
                            ));
                        }
                        ExprKind::Text(value) => {
                            results.push(EvalResult::new(
                                EvalStatus::FullEvaluation,
                                Value::Text(value.clone()),
                                wrap_str_literal(value, false),
                            ));
                        }
                        ExprKind::Bool(value) => {
                            results.push(EvalResult::new(
                                EvalStatus::FullEvaluation,
                                Value::Bool(*value),
                                value.to_string(),
                            ));
                        }
                        ExprKind::Error(value) => {
                            // Excel error literals are ordinary formula values.
                            // Parser/deobfuscation failures use PARSE.ERROR and
                            // remain EvalStatus::Error in the function handler.
                            results.push(EvalResult::new(
                                EvalStatus::FullEvaluation,
                                Value::Error(value.clone()),
                                value.clone(),
                            ));
                        }
                        ExprKind::Name(name) => {
                            let key = runtime_defined_name_key(name);
                            let result = if self.workbook.has_defined_name(&key) {
                                if runtime_defined_name_uses_recovery(name) {
                                    self.anomaly(
                                        &[],
                                        "runtime defined-name lookup used Excel Unicode/control-name normalization",
                                    );
                                }
                                self.evaluate_defined_name(current, name, interactive)
                            } else {
                                self.record_unresolved_value(
                                    format!("defined-name-cell:{}", current.local_addr()),
                                    format!(
                                        "defined-name: {name} is not defined; using symbolic name (further undefined names in this cell are suppressed)"
                                    ),
                                );
                                EvalResult::new(
                                    EvalStatus::FullEvaluation,
                                    Value::Text(name.clone()),
                                    name.clone(),
                                )
                            };
                            results.push(result);
                        }
                        ExprKind::DefinedName { name, .. } => {
                            results.push(self.evaluate_defined_name(current, name, interactive));
                        }
                        ExprKind::Cell(parsed) => {
                            if let Some(name) = cell_like_defined_name(parsed)
                                && self.workbook.has_defined_name(&name)
                            {
                                results.push(self.evaluate_defined_name(
                                    current,
                                    &name,
                                    interactive,
                                ));
                            } else {
                                results.push(self.evaluate_cell(current, parsed, interactive));
                            }
                        }
                        ExprKind::Range {
                            start,
                            end,
                            selected,
                        } => {
                            results.push(self.evaluate_range(
                                current,
                                start,
                                end,
                                selected.clone(),
                                &expr.text,
                            ));
                        }
                        ExprKind::Array(values) => {
                            frames.push(Frame::Array {
                                len: values.len(),
                                original: &expr.text,
                            });
                            for value in values.iter().rev() {
                                frames.push(Frame::Visit {
                                    expr: value,
                                    nested: true,
                                });
                            }
                        }
                        ExprKind::Group(inner) => frames.push(Frame::Visit {
                            expr: inner,
                            nested,
                        }),
                        ExprKind::Unary { op, expr: inner } => {
                            frames.push(Frame::Unary {
                                op,
                                original: &expr.text,
                            });
                            frames.push(Frame::Visit {
                                expr: inner,
                                nested: true,
                            });
                        }
                        ExprKind::Binary { op, left, right } => {
                            frames.push(Frame::Binary { op });
                            frames.push(Frame::Visit {
                                expr: right,
                                nested: true,
                            });
                            frames.push(Frame::Visit {
                                expr: left,
                                nested: true,
                            });
                        }
                        ExprKind::FunctionCall { name, args } => {
                            results.push(self.evaluate_function(
                                current,
                                name,
                                args,
                                interactive,
                                &expr.text,
                                nested,
                            ));
                        }
                    }
                }
                Frame::Unary { op, original } => {
                    let evaluated = results
                        .pop()
                        .unwrap_or_else(|| partial_text_result(original));
                    results.push(evaluate_unary_result(op, original, evaluated));
                }
                Frame::Binary { op } => {
                    let right = results.pop().unwrap_or_else(|| partial_text_result(""));
                    let left = results.pop().unwrap_or_else(|| partial_text_result(""));
                    results.push(evaluate_binary_result(op, left, right));
                }
                Frame::Array { len, original } => {
                    let start = results.len().saturating_sub(len);
                    let items = results.split_off(start);
                    results.push(evaluate_array_result(original, items));
                }
            }
        }

        results
            .pop()
            .unwrap_or_else(|| EvalResult::new(EvalStatus::FullEvaluation, Value::Blank, ""))
    }

    fn evaluate_function(
        &mut self,
        current: &CellRef,
        name_expr: &Expr,
        args: &[Expr],
        interactive: bool,
        original_text: &str,
        nested: bool,
    ) -> EvalResult {
        if let ExprKind::Cell(parsed) = &name_expr.kind
            && !is_known_builtin_function(&resolve_function_name(&name_expr.text))
        {
            if let Some(next_cell) = parsed.resolve(current) {
                return self.evaluate_macro_function_call(
                    current,
                    args,
                    nested,
                    interactive,
                    &next_cell,
                    original_text,
                );
            }
        }

        let mut name = function_name_literal(name_expr).unwrap_or_else(|| name_expr.text.clone());
        let mut registered_call = false;
        let mut registered_function = None;
        if let Some(registered) = self.registered_functions.get(&name).cloned() {
            name = registered.name.clone();
            registered_call = true;
            registered_function = Some(registered);
        }
        let upper = name.to_uppercase();
        let resolution = resolve_function_name_details(&name);
        let canonical = resolution.canonical().to_string();
        if !registered_call && !is_known_builtin_function(&canonical) {
            if let Some(target) = self.reference_from_defined_name(current, &name) {
                return self.evaluate_macro_function_call(
                    current,
                    args,
                    nested,
                    interactive,
                    &target,
                    original_text,
                );
            }
        }
        let semantic_spec = (!registered_call)
            .then(|| function_spec(&canonical))
            .flatten();
        let binding = binder::bind_function_call(
            &name,
            &canonical,
            resolution.alias_languages(),
            semantic_spec,
            args.len(),
        );
        self.record_binding_diagnostics(&binding);
        let semantic_records_before_dispatch = self.pending_semantic_records.len();

        // Keep this large dispatch table visually flat; helpers only encode shared argument shapes.
        macro_rules! handler_bound_text {
            ($handler:ident) => {
                self.$handler(current, args, &binding, interactive, original_text)
            };
        }
        macro_rules! handler_plain {
            ($handler:ident) => {
                self.$handler(current, args, interactive)
            };
        }
        macro_rules! handler_bound_kind {
            ($handler:ident, $kind:expr) => {
                self.$handler(current, args, &binding, interactive, original_text, $kind)
            };
        }
        macro_rules! handler_bound_flag_then_text {
            ($handler:ident, $flag:expr) => {
                self.$handler(current, args, &binding, interactive, $flag, original_text)
            };
        }
        macro_rules! handler_bound_text_then_flag {
            ($handler:ident, $flag:expr) => {
                self.$handler(current, args, &binding, interactive, original_text, $flag)
            };
        }
        macro_rules! conditional_aggregate {
            ($kind:ident, $multi:expr) => {
                self.conditional_aggregate_handler(
                    current,
                    args,
                    &binding,
                    interactive,
                    original_text,
                    ConditionalAggregateKind::$kind,
                    $multi,
                )
            };
        }
        macro_rules! database_function {
            ($kind:ident) => {
                self.database_handler(
                    current,
                    args,
                    &binding,
                    interactive,
                    original_text,
                    DatabaseFunctionKind::$kind,
                )
            };
        }
        macro_rules! paired_stat {
            ($kind:ident) => {
                self.paired_stats_handler(
                    current,
                    args,
                    &binding,
                    interactive,
                    original_text,
                    PairedStat::$kind,
                )
            };
        }
        macro_rules! discount_security {
            ($kind:ident) => {
                self.discount_security_handler(
                    current,
                    args,
                    &binding,
                    interactive,
                    original_text,
                    DiscountSecurityKind::$kind,
                )
            };
        }
        macro_rules! ceiling_precise {
            () => {
                self.ceiling_precise_handler(current, args, &binding, interactive, original_text)
            };
        }
        macro_rules! command_success {
            () => {
                self.command_success_handler(current, &upper, args, &binding, interactive)
            };
        }
        macro_rules! dde_success {
            () => {
                self.dde_success_handler(current, &upper, args, interactive)
            };
        }
        macro_rules! formula_writer {
            ($name:literal, $arg_index:expr, $is_assignment:expr) => {
                self.evaluate_formula(
                    current,
                    args,
                    &binding,
                    interactive,
                    $name,
                    $arg_index,
                    $is_assignment,
                    original_text,
                )
            };
        }
        macro_rules! builtin_call {
            ($name:literal) => {
                self.call_handler(current, args, Some(&binding), interactive, $name, None)
            };
        }
        macro_rules! registered_call {
            () => {
                self.call_handler(
                    current,
                    args,
                    None,
                    interactive,
                    &name,
                    registered_function
                        .as_ref()
                        .and_then(|registered| registered.prototype.as_ref()),
                )
            };
        }
        macro_rules! predicate_handler {
            ($predicate:expr) => {
                self.is_predicate_handler(
                    current,
                    args,
                    &binding,
                    interactive,
                    original_text,
                    $predicate,
                )
            };
        }
        macro_rules! text_predicate_handler {
            ($expected:expr) => {
                self.is_predicate_handler(
                    current,
                    args,
                    &binding,
                    interactive,
                    original_text,
                    |value| {
                        matches!(value, Value::Text(_) | Value::BinaryString { .. }) == $expected
                    },
                )
            };
        }
        macro_rules! external_data_stub {
            () => {
                self.external_data_unavailable_handler(current, &canonical, args, interactive)
            };
        }
        macro_rules! host_introspection_stub {
            () => {
                self.host_introspection_handler(current, &canonical, args, interactive)
            };
        }

        let mut result = match canonical.as_str() {
            "AND" => self.and_handler(current, args, &binding, interactive),
            "OR" => self.or_handler(current, args, &binding, interactive),
            "NOT" => self.not_handler(current, args, &binding, interactive),
            "CODE" => handler_bound_text!(code_handler),
            "SUM" => self.sum_handler(current, args, &binding, interactive),
            "SUMIF" => conditional_aggregate!(Sum, false),
            "AREAS" => handler_bound_text!(areas_handler),
            "RANDBETWEEN" => handler_bound_text!(randbetween_handler),
            "HYPERLINK" => handler_bound_text!(hyperlink_handler),
            "BAHTTEXT" => handler_bound_text!(bahttext_handler),
            "DATESTRING" | "NUMBERSTRING" => {
                self.function_error_handler(current, &canonical, args, interactive, "#N/A")
            }
            "PHONETIC" => {
                self.function_error_handler(current, &canonical, args, interactive, "#N/A")
            }
            "ISTHAIDIGIT" | "ROUNDBAHTDOWN" | "ROUNDBAHTUP" | "THAIDAYOFWEEK" | "THAIDIGIT"
            | "THAIMONTHOFYEAR" | "THAINUMSOUND" | "THAINUMSTRING" | "THAISTRINGLENGTH"
            | "THAIYEAR" => {
                self.function_error_handler(current, &canonical, args, interactive, "#VALUE!")
            }
            "TEXT" => handler_bound_text!(text_handler),
            "DOLLAR" | "USDOLLAR" => handler_bound_flag_then_text!(fixed_dollar_handler, true),
            "FIXED" => handler_bound_flag_then_text!(fixed_dollar_handler, false),
            "ASC" => handler_bound_text_then_flag!(dbcs_conversion_handler, false),
            "DBCS" => handler_bound_text_then_flag!(dbcs_conversion_handler, true),
            "GET.CELL" => handler_bound_text!(get_cell_handler),
            "CELL" => handler_bound_text!(cell_handler),
            "GET.OBJECT" => handler_bound_text!(get_object_handler),
            "SET.NAME" => self.set_name_handler(current, args, &binding, interactive, "SET.NAME"),
            "ARGUMENT" => handler_bound_text!(argument_handler),
            "END.IF" => self.end_if_handler(),
            "ELSE" => self.else_handler(current, original_text),
            "ELSE.IF" => handler_bound_text!(else_if_handler),
            "GET.WORKSPACE" => handler_bound_text!(get_workspace_handler),
            "INFO" => handler_bound_text!(info_handler),
            "DOCUMENTS" => handler_bound_text!(documents_handler),
            "GET.WINDOW" => handler_bound_text!(get_window_handler),
            "GET.DOCUMENT" => handler_bound_text!(get_document_handler),
            "GET.WORKBOOK" => handler_bound_text!(get_workbook_handler),
            "GET.CHART.ITEM" | "GET.MOVIE" => host_introspection_stub!(),
            "NAMES" => external_data_stub!(),
            "RESULT" | "RESUME" => {
                self.runtime_false_handler(current, &canonical, args, interactive)
            }
            "WINDOWS" => self.windows_handler(original_text),
            "ALERT" | "ECHO" | "MESSAGE" | "PAUSE" => command_success!(),
            name if is_lightweight_command_noop(name) => command_success!(),
            "ACTIVATE" | "ACTIVATE.NEXT" | "ADD.COMMAND" | "ADD.LIST.ITEM" | "APP.ACTIVATE"
            | "APP.TITLE" | "ASSIGN.TO.OBJECT" | "BEEP" | "BREAK" | "BRING.TO.FRONT"
            | "CALCULATE.DOCUMENT" | "CALCULATE.NOW" | "CANCEL.COPY" | "CLEAR" | "CLOSE.ALL"
            | "COPY" | "CREATE.OBJECT" | "CUT" | "EDIT.COLOR" | "EDIT.DELETE" | "FILE.CLOSE"
            | "FILTER" | "FILL.DOWN" | "FORMAT.NUMBER" | "FORMAT.TEXT" | "FORMULA.FIND"
            | "FORMULA.GOTO" | "FORMULA.REPLACE" | "FREEZE.PANES" | "HIDE" | "INSERT" | "NEW"
            | "OBJECT.PROTECTION" | "OPEN" | "PASTE" | "PASTE.SPECIAL" | "PRECISION"
            | "PRESS.TOOL" | "PRINT" | "PROTECT.DOCUMENT" | "REMOVE.PAGE.BREAK" | "ROW.HEIGHT"
            | "SAVE" | "SAVE.AS" | "SELECT.LAST.CELL" | "SEND.KEYS" | "SET.PAGE.BREAK"
            | "SET.PRINT.AREA" | "SORT" | "STEP" | "TEXT.BOX" | "UNHIDE" | "UNREGISTER"
            | "VOLATILE" | "WAIT" | "WINDOW.MAXIMIZE" | "WINDOW.RESTORE" | "WINDOW.SIZE"
            | "WINDOW.TITLE" | "WORKBOOK.DELETE" | "WORKGROUP" | "ZOOM" => command_success!(),
            "LAST.ERROR" => self.last_error_handler(),
            "ACTIVE.CELL" => self.active_cell_handler(current),
            "CALLER" => self.caller_handler(current),
            "SELECTION" => self.selection_handler(current),
            "SHEET" => self.sheet_handler(current, args, &binding, interactive, original_text),
            "ACTIVE.CELL.FONT"
            | "ADDIN.MANAGER"
            | "ADD.MENU"
            | "ALIGNMENT"
            | "BORDER"
            | "CANCEL.KEY"
            | "CHECK.COMMAND"
            | "COLUMN.WIDTH"
            | "CUSTOM.REPEAT"
            | "DELETE.COMMAND"
            | "DELETE.MENU"
            | "DELETE.TOOLBAR"
            | "FORMAT.FONT"
            | "FONT.PROPERTIES"
            | "GET.BAR"
            | "ON.ENTRY"
            | "ON.KEY"
            | "ON.SHEET"
            | "OPTIONS.CALCULATION"
            | "OPTIONS.GENERAL"
            | "OPTIONS.VIEW"
            | "PATTERNS"
            | "SET.PRINT.TITLES"
            | "WORKBOOK.HIDE"
            | "WORKBOOK.UNHIDE"
            | "WORKBOOK.ACTIVATE" => command_success!(),
            "WORKBOOK.SELECT" => handler_bound_text!(workbook_select_handler),
            "GET.FORMULA" => handler_bound_text!(get_formula_handler),
            "GET.DEF" | "GET.NAME" => handler_bound_text!(get_name_handler),
            "GET.NOTE" => handler_bound_text!(get_note_handler),
            "NOTE" => handler_bound_text!(note_handler),
            "DIALOG.BOX" => self.dialog_box_handler(original_text),
            "INPUT" => self.input_handler(original_text),
            "OPEN.DIALOG" => self.open_dialog_handler(original_text),
            "SAVE.DIALOG" => self.save_dialog_handler(original_text),
            "SHOW.DIALOG" => self.show_dialog_handler(original_text),
            "DELETE.NAME" => handler_bound_text!(delete_name_handler),
            "ON.TIME" => handler_bound_text!(on_time_handler),
            "PARSE.ERROR" => EvalResult::new(
                EvalStatus::Error,
                Value::Error(original_text.to_string()),
                original_text,
            ),
            "APP.MAXIMIZE" => {
                EvalResult::new(EvalStatus::FullEvaluation, Value::Bool(true), "True")
            }
            "TRUE" => EvalResult::new(EvalStatus::FullEvaluation, Value::Bool(true), "TRUE()"),
            "FALSE" => EvalResult::new(EvalStatus::FullEvaluation, Value::Bool(false), "FALSE()"),
            "CONCATENATE" | "CONCAT" | "_XLFN.CONCAT" => {
                self.concatenate_handler(current, args, &binding, interactive)
            }
            "CONVERT" => handler_bound_text!(convert_handler),
            "DAY" => handler_bound_text!(day_handler),
            "NOW" => self.now_handler(original_text),
            "TODAY" => self.today_handler(original_text),
            "YEAR" => handler_bound_kind!(date_part_handler, DatePart::Year),
            "MONTH" => handler_bound_kind!(date_part_handler, DatePart::Month),
            "DATE" => handler_bound_text!(date_handler),
            "DATEVALUE" => handler_bound_text!(datevalue_handler),
            "DATEDIF" => handler_bound_text!(datedif_handler),
            "DAYS360" => handler_bound_text!(days360_handler),
            "TIME" => handler_bound_text!(time_handler),
            "TIMEVALUE" => handler_bound_text!(timevalue_handler),
            "WEEKDAY" => handler_bound_text!(weekday_handler),
            "HOUR" => handler_bound_kind!(date_part_handler, DatePart::Hour),
            "MINUTE" => handler_bound_kind!(date_part_handler, DatePart::Minute),
            "SECOND" => handler_bound_kind!(date_part_handler, DatePart::Second),
            "VALUE" => handler_bound_text!(value_handler),
            "EDATE" => handler_bound_text!(edate_handler),
            "EOMONTH" => handler_bound_text!(eomonth_handler),
            "WEEKNUM" => handler_bound_text!(weeknum_handler),
            "WORKDAY" => handler_bound_text!(workday_handler),
            "NETWORKDAYS" => handler_bound_text!(networkdays_handler),
            "YEARFRAC" => handler_bound_text!(yearfrac_handler),
            "EVALUATE" => handler_bound_text!(evaluate_text_handler),
            "DEC2BIN" => handler_bound_kind!(dec2base_handler, 2),
            "DEC2HEX" => handler_bound_text!(dec2hex_handler),
            "DEC2OCT" => handler_bound_kind!(dec2base_handler, 8),
            "BIN2DEC" => handler_bound_text!(bin2dec_handler),
            "BIN2HEX" => handler_bound_kind!(bin2base_handler, 16),
            "BIN2OCT" => handler_bound_kind!(bin2base_handler, 8),
            "HEX2BIN" => handler_bound_kind!(hex2base_handler, 2),
            "HEX2DEC" => handler_bound_text!(hex2dec_handler),
            "HEX2OCT" => handler_bound_kind!(hex2base_handler, 8),
            "OCT2BIN" => handler_bound_kind!(oct2base_handler, 2),
            "OCT2DEC" => handler_bound_text!(oct2dec_handler),
            "OCT2HEX" => handler_bound_kind!(oct2base_handler, 16),
            "IF" => handler_bound_text!(if_handler),
            "IFERROR" | "_XLFN.IFERROR" => handler_bound_text!(iferror_handler),
            "CHOOSE" => handler_bound_text!(choose_handler),
            "LEFT" | "LEFTB" => handler_bound_flag_then_text!(left_right_handler, true),
            "RIGHT" | "RIGHTB" => handler_bound_flag_then_text!(left_right_handler, false),
            "MID" | "MIDB" => handler_bound_text!(mid_handler),
            "LOWER" => handler_bound_text!(lower_handler),
            "CLEAN" => handler_bound_text!(clean_handler),
            "REPT" => handler_bound_text!(rept_handler),
            "LARGE" => handler_bound_kind!(large_small_handler, true),
            "SMALL" => handler_bound_kind!(large_small_handler, false),
            "MIN" => handler_bound_flag_then_text!(minmax_handler, false),
            "MAX" => handler_bound_flag_then_text!(minmax_handler, true),
            "MINA" => handler_bound_flag_then_text!(minmaxa_handler, false),
            "MAXA" => handler_bound_flag_then_text!(minmaxa_handler, true),
            "AVERAGEIF" => conditional_aggregate!(Average, false),
            "AVERAGEIFS" => conditional_aggregate!(Average, true),
            "MEDIAN" => handler_bound_text!(median_handler),
            "MODE" => handler_bound_text!(mode_handler),
            "PRODUCT" => handler_bound_text!(product_handler),
            "SUMPRODUCT" => handler_bound_text!(product_handler),
            "SUMIFS" => conditional_aggregate!(Sum, true),
            "SUMX2MY2" => handler_bound_kind!(sum_squares_handler, SumSquaresKind::X2MinusY2),
            "SUMX2PY2" => handler_bound_kind!(sum_squares_handler, SumSquaresKind::X2PlusY2),
            "SUMXMY2" => handler_bound_kind!(sum_squares_handler, SumSquaresKind::XMinusY2),
            "SUMSQ" => handler_bound_text!(sumsq_handler),
            "BESSELI" => handler_bound_kind!(bessel_handler, BesselKind::I),
            "BESSELJ" => handler_bound_kind!(bessel_handler, BesselKind::J),
            "BESSELK" => handler_bound_kind!(bessel_handler, BesselKind::K),
            "BESSELY" => handler_bound_kind!(bessel_handler, BesselKind::Y),
            "AVERAGE" => handler_bound_text!(average_handler),
            "AVERAGEA" => handler_bound_text!(averagea_handler),
            "AVEDEV" => handler_bound_kind!(deviation_handler, DeviationKind::AveDev),
            "DEVSQ" => handler_bound_kind!(deviation_handler, DeviationKind::DevSq),
            "GEOMEAN" => handler_bound_kind!(mean_handler, MeanKind::Geo),
            "HARMEAN" => handler_bound_kind!(mean_handler, MeanKind::Har),
            "VAR" => handler_bound_kind!(variance_family_handler, VarianceMode::VAR),
            "VARP" => handler_bound_kind!(variance_family_handler, VarianceMode::VARP),
            "VARA" => handler_bound_kind!(variance_family_handler, VarianceMode::VARA),
            "VARPA" => handler_bound_kind!(variance_family_handler, VarianceMode::VARPA),
            "STDEV" => handler_bound_kind!(variance_family_handler, VarianceMode::STDEV),
            "STDEVP" => handler_bound_kind!(variance_family_handler, VarianceMode::STDEVP),
            "STDEVA" => handler_bound_kind!(variance_family_handler, VarianceMode::STDEVA),
            "STDEVPA" => handler_bound_kind!(variance_family_handler, VarianceMode::STDEVPA),
            "TRIMMEAN" => handler_bound_text!(trimmean_handler),
            "SKEW" => handler_bound_text!(skew_handler),
            "KURT" => handler_bound_text!(kurt_handler),
            "PERCENTRANK" => handler_bound_text!(percentrank_handler),
            "PROB" => handler_bound_text!(prob_handler),
            "SERIESSUM" => handler_bound_text!(seriessum_handler),
            "SUBTOTAL" => handler_bound_text!(subtotal_handler),
            "BETADIST" => handler_bound_text!(betadist_handler),
            "BETAINV" => handler_bound_text!(betainv_handler),
            "CHIDIST" => handler_bound_text!(chidist_handler),
            "CHIINV" => handler_bound_text!(chiinv_handler),
            "CHITEST" => handler_bound_text!(chitest_handler),
            "CRITBINOM" => handler_bound_text!(critbinom_handler),
            "FDIST" => handler_bound_text!(fdist_handler),
            "FINV" => handler_bound_text!(finv_handler),
            "FTEST" => handler_bound_text!(ftest_handler),
            "HYPGEOMDIST" => handler_bound_text!(hypgeomdist_handler),
            "TDIST" => handler_bound_text!(tdist_handler),
            "TINV" => handler_bound_text!(tinv_handler),
            "TTEST" => handler_bound_text!(ttest_handler),
            "ERF" => handler_bound_text!(erf_handler),
            "ERFC" => handler_bound_text!(erfc_handler),
            "GAMMALN" => handler_bound_text!(gammaln_handler),
            "GAMMADIST" => handler_bound_text!(gammadist_handler),
            "GAMMAINV" => handler_bound_text!(gammainv_handler),
            "NORMDIST" => handler_bound_text_then_flag!(normdist_handler, false),
            "NORMSDIST" => handler_bound_text_then_flag!(normdist_handler, true),
            "NORMINV" => handler_bound_text_then_flag!(norminv_handler, false),
            "NORMSINV" => handler_bound_text_then_flag!(norminv_handler, true),
            "LOGINV" => handler_bound_text!(loginv_handler),
            "LOGNORMDIST" => handler_bound_text!(lognormdist_handler),
            "EXPONDIST" => handler_bound_text!(expondist_handler),
            "WEIBULL" => handler_bound_text!(weibull_handler),
            "POISSON" => handler_bound_text!(poisson_handler),
            "BINOMDIST" => handler_bound_text!(binomdist_handler),
            "NEGBINOMDIST" => handler_bound_text!(negbinomdist_handler),
            "CONFIDENCE" => handler_bound_text!(confidence_handler),
            "ZTEST" => handler_bound_text!(ztest_handler),
            "MDETERM" => handler_bound_text!(mdeterm_handler),
            "MINVERSE" => handler_bound_text!(minverse_handler),
            "MMULT" => handler_bound_text!(mmult_handler),
            "TRANSPOSE" => handler_bound_text!(transpose_handler),
            "FREQUENCY" => handler_bound_text!(frequency_handler),
            "DAVERAGE" => database_function!(Average),
            "DCOUNT" => database_function!(Count),
            "DCOUNTA" => database_function!(CountA),
            "DGET" => database_function!(Get),
            "DMAX" => database_function!(Max),
            "DMIN" => database_function!(Min),
            "DPRODUCT" => database_function!(Product),
            "DSTDEV" => database_function!(StDev),
            "DSTDEVP" => database_function!(StDevP),
            "DSUM" => database_function!(Sum),
            "DVAR" => database_function!(Var),
            "DVARP" => database_function!(VarP),
            "CORREL" | "PEARSON" => paired_stat!(Correl),
            "COVAR" => paired_stat!(Covar),
            "FORECAST" => handler_bound_text!(forecast_handler),
            "INTERCEPT" => paired_stat!(Intercept),
            "RSQ" => paired_stat!(Rsq),
            "SLOPE" => paired_stat!(Slope),
            "STEYX" => paired_stat!(Steyx),
            "TREND" => handler_bound_kind!(regression_predict_handler, false),
            "GROWTH" => handler_bound_kind!(regression_predict_handler, true),
            "LINEST" => handler_bound_kind!(regression_coefficients_handler, false),
            "LOGEST" => handler_bound_kind!(regression_coefficients_handler, true),
            "STANDARDIZE" => handler_bound_text!(standardize_handler),
            "FISHER" => handler_bound_text_then_flag!(fisher_handler, false),
            "FISHERINV" => handler_bound_text_then_flag!(fisher_handler, true),
            "FV" => handler_bound_kind!(financial_value_handler, FinancialValueKind::Fv),
            "PMT" => handler_bound_kind!(financial_value_handler, FinancialValueKind::Pmt),
            "PV" => handler_bound_kind!(financial_value_handler, FinancialValueKind::Pv),
            "NPER" => handler_bound_text!(nper_handler),
            "NPV" => handler_bound_text!(npv_handler),
            "PPMT" => handler_bound_text!(ppmt_handler),
            "IPMT" => handler_bound_text!(ipmt_handler),
            "ISPMT" => handler_bound_text!(ispmt_handler),
            "FVSCHEDULE" => handler_bound_text!(fvschedule_handler),
            "IRR" => handler_bound_text!(irr_handler),
            "MIRR" => handler_bound_text!(mirr_handler),
            "RATE" => handler_bound_text!(rate_handler),
            "SLN" => handler_bound_text!(sln_handler),
            "SYD" => handler_bound_text!(syd_handler),
            "DDB" => handler_bound_text!(ddb_handler),
            "DB" => handler_bound_text!(db_handler),
            "VDB" => handler_bound_text!(vdb_handler),
            "AMORDEGRC" => handler_bound_text!(amordegrc_handler),
            "AMORLINC" => handler_bound_text!(amorlinc_handler),
            "ACCRINT" => handler_bound_text_then_flag!(accrint_handler, false),
            "ACCRINTM" => handler_bound_text_then_flag!(accrint_handler, true),
            "TBILLEQ" => handler_bound_kind!(tbill_handler, TbillKind::Eq),
            "TBILLPRICE" => handler_bound_kind!(tbill_handler, TbillKind::Price),
            "TBILLYIELD" => handler_bound_kind!(tbill_handler, TbillKind::Yield),
            "DISC" => discount_security!(Disc),
            "INTRATE" => discount_security!(Intrate),
            "PRICEDISC" => discount_security!(PriceDisc),
            "YIELDDISC" => discount_security!(YieldDisc),
            "RECEIVED" => discount_security!(Received),
            "PRICE" => handler_bound_kind!(bond_price_handler, BondPriceKind::Price),
            "PRICEMAT" => handler_bound_kind!(bond_price_handler, BondPriceKind::PriceMat),
            "YIELD" => handler_bound_kind!(bond_yield_handler, BondYieldKind::Yield),
            "YIELDMAT" => handler_bound_kind!(bond_yield_handler, BondYieldKind::YieldMat),
            "ODDFPRICE" => handler_bound_kind!(odd_coupon_handler, OddCouponKind::FirstPrice),
            "ODDFYIELD" => handler_bound_kind!(odd_coupon_handler, OddCouponKind::FirstYield),
            "ODDLPRICE" => handler_bound_kind!(odd_coupon_handler, OddCouponKind::LastPrice),
            "ODDLYIELD" => handler_bound_kind!(odd_coupon_handler, OddCouponKind::LastYield),
            "DURATION" => handler_bound_kind!(duration_handler, DurationKind::Macaulay),
            "MDURATION" => handler_bound_kind!(duration_handler, DurationKind::Modified),
            "EFFECT" => handler_bound_text_then_flag!(effect_nominal_handler, true),
            "NOMINAL" => handler_bound_text_then_flag!(effect_nominal_handler, false),
            "DOLLARDE" => handler_bound_text_then_flag!(dollar_fraction_handler, true),
            "DOLLARFR" => handler_bound_text_then_flag!(dollar_fraction_handler, false),
            "RANK" => handler_bound_text!(rank_handler),
            "PERCENTILE" => handler_bound_text!(percentile_handler),
            "QUARTILE" => handler_bound_text!(quartile_handler),
            "CUMIPMT" => handler_bound_text!(cumipmt_handler),
            "CUMPRINC" => handler_bound_text!(cumprinc_handler),
            "COUPDAYBS" => handler_bound_kind!(coupon_handler, CouponKind::DayBs),
            "COUPDAYS" => handler_bound_kind!(coupon_handler, CouponKind::Days),
            "COUPDAYSNC" => handler_bound_kind!(coupon_handler, CouponKind::DaysNc),
            "COUPNCD" => handler_bound_kind!(coupon_handler, CouponKind::Ncd),
            "COUPNUM" => handler_bound_kind!(coupon_handler, CouponKind::Num),
            "COUPPCD" => handler_bound_kind!(coupon_handler, CouponKind::Pcd),
            "XIRR" => handler_bound_text!(xirr_handler),
            "XNPV" => handler_bound_text!(xnpv_handler),
            "COMPLEX" => handler_bound_text!(complex_handler),
            "IMABS" => handler_bound_text!(imabs_handler),
            "IMAGINARY" => handler_bound_text_then_flag!(complex_part_handler, false),
            "IMARGUMENT" => handler_bound_text!(imargument_handler),
            "IMCONJUGATE" => handler_bound_text!(imconjugate_handler),
            "IMCOS" => handler_bound_text!(imcos_handler),
            "IMDIV" => handler_bound_text!(imdiv_handler),
            "IMEXP" => handler_bound_text!(imexp_handler),
            "IMLN" => handler_bound_text!(imln_handler),
            "IMLOG10" => handler_bound_text!(imlog10_handler),
            "IMLOG2" => handler_bound_text!(imlog2_handler),
            "IMPOWER" => handler_bound_text!(impower_handler),
            "IMPRODUCT" => handler_bound_text!(improduct_handler),
            "IMREAL" => handler_bound_text_then_flag!(complex_part_handler, true),
            "IMSIN" => handler_bound_text!(imsin_handler),
            "IMSQRT" => handler_bound_text!(imsqrt_handler),
            "IMSUB" => handler_bound_text!(imsub_handler),
            "IMSUM" => handler_bound_text!(imsum_handler),
            "FACT" => handler_bound_flag_then_text!(fact_handler, false),
            "FACTDOUBLE" => handler_bound_flag_then_text!(fact_handler, true),
            "COMBIN" => handler_bound_text_then_flag!(combin_permut_handler, false),
            "PERMUT" => handler_bound_text_then_flag!(combin_permut_handler, true),
            "MULTINOMIAL" => handler_bound_text!(multinomial_handler),
            "ACOS" => handler_bound_kind!(unary_math_handler, f64::acos),
            "ACOSH" => handler_bound_kind!(unary_math_handler, f64::acosh),
            "ASIN" => handler_bound_kind!(unary_math_handler, f64::asin),
            "ASINH" => handler_bound_kind!(unary_math_handler, f64::asinh),
            "ATAN" => handler_bound_kind!(unary_math_handler, f64::atan),
            "ATAN2" => handler_bound_text!(atan2_handler),
            "ATANH" => handler_bound_kind!(unary_math_handler, f64::atanh),
            "COS" => handler_bound_kind!(unary_math_handler, f64::cos),
            "COSH" => handler_bound_kind!(unary_math_handler, f64::cosh),
            "DEGREES" => handler_bound_kind!(unary_math_handler, f64::to_degrees),
            "EXP" => handler_bound_kind!(unary_math_handler, f64::exp),
            "LN" => handler_bound_kind!(unary_math_handler, f64::ln),
            "LOG10" => handler_bound_kind!(unary_math_handler, f64::log10),
            "SIN" => handler_bound_kind!(unary_math_handler, f64::sin),
            "SINH" => handler_bound_kind!(unary_math_handler, f64::sinh),
            "TAN" => handler_bound_kind!(unary_math_handler, f64::tan),
            "TANH" => handler_bound_kind!(unary_math_handler, f64::tanh),
            "LOG" => handler_bound_text!(log_handler),
            "POWER" => handler_bound_text!(power_handler),
            "MROUND" => handler_bound_text!(mround_handler),
            "GCD" => handler_bound_text_then_flag!(gcd_lcm_handler, false),
            "LCM" => handler_bound_text_then_flag!(gcd_lcm_handler, true),
            "PI" => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(std::f64::consts::PI),
                format_number(std::f64::consts::PI),
            ),
            "SIGN" => handler_bound_text!(sign_handler),
            "GESTEP" => handler_bound_text!(gestep_handler),
            "DELTA" => handler_bound_text!(delta_handler),
            "EVEN" => handler_bound_text_then_flag!(parity_round_handler, false),
            "ODD" => handler_bound_text_then_flag!(parity_round_handler, true),
            "RAND" => self.rand_handler(args, original_text),
            "RADIANS" => handler_bound_text!(radians_handler),
            "FLOOR" => handler_bound_text!(floor_handler),
            "CEILING" | "CEILING.PRECISE" | "_XLFN.CEILING.PRECISE" => ceiling_precise!(),
            "MOD" => handler_bound_text!(mod_handler),
            "SQRT" => handler_bound_text!(sqrt_handler),
            "SQRTPI" => handler_bound_text!(sqrtpi_handler),
            "GOTO" => handler_bound_text!(goto_handler),
            "HALT" | "CLOSE" | "QUIT" => {
                self.indent_level = self.indent_level.saturating_sub(1);
                EvalResult::new(
                    EvalStatus::End,
                    Value::Text(original_text.to_string()),
                    original_text,
                )
            }
            "CALL" => builtin_call!("CALL"),
            "EXEC" => builtin_call!("EXEC"),
            "ISNUMBER" => self.isnumber_handler(current, args, &binding, interactive),
            "FIND" | "FINDB" => handler_bound_text_then_flag!(find_search_handler, true),
            "SEARCH" | "SEARCHB" => handler_bound_text_then_flag!(find_search_handler, false),
            "ROUND" => handler_bound_flag_then_text!(round_handler, false),
            "ROUNDDOWN" => handler_bound_text!(rounddown_handler),
            "ROUNDUP" => handler_bound_flag_then_text!(round_handler, true),
            "DIRECTORY" => self.directory_handler(original_text),
            "CHAR" => handler_bound_text!(char_handler),
            "ROW" => handler_bound_kind!(row_column_handler, true),
            "COLUMN" => handler_bound_kind!(row_column_handler, false),
            "EXACT" => handler_bound_text!(exact_handler),
            "TRIM" => handler_bound_text!(trim_handler),
            "UPPER" => handler_bound_text!(upper_handler),
            "PROPER" => handler_bound_text!(proper_handler),
            "SUBSTITUTE" => handler_bound_text!(substitute_handler),
            "REPLACE" | "REPLACEB" => handler_bound_text!(replace_handler),
            "UNICODE" | "_XLFN.UNICODE" => handler_bound_text!(unicode_handler),
            "CUBEKPIMEMBER" | "CUBEMEMBER" | "CUBEMEMBERPROPERTY" | "CUBERANKEDMEMBER"
            | "CUBESET" | "CUBESETCOUNT" | "CUBEVALUE" | "RTD" => external_data_stub!(),
            "GETPIVOTDATA" => self.getpivotdata_unavailable_handler(current, args, interactive),
            "GET.PIVOT.TABLE" | "GET.PIVOT.FIELD" | "GET.PIVOT.ITEM" => {
                self.pivot_metadata_unavailable_handler(current, &canonical, args, interactive)
            }
            "SERIES" => {
                self.chart_formula_unavailable_handler(current, &canonical, args, interactive)
            }
            "VBA.PROCEDURE.DEFINITION" => {
                self.vba_metadata_unavailable_handler(current, &canonical, args, interactive)
            }
            "GET.LINK.INFO" | "GET.TOOL" | "GET.TOOLBAR" | "OPTIONS.LISTS.GET" | "SCENARIO.GET"
            | "VIEW.GET" => host_introspection_stub!(),
            "T" => self.t_handler(current, args, &binding, interactive),
            "INT" => handler_bound_text!(int_handler),
            "RUN" => handler_bound_text!(run_handler),
            "FORMULA" => formula_writer!("FORMULA", 1, false),
            "FORMULA.FILL" => formula_writer!("FORMULA.FILL", 1, false),
            "FORMULA.ARRAY" => formula_writer!("FORMULA.ARRAY", 1, false),
            "SET.VALUE" => formula_writer!("SET.VALUE", 2, true),
            "NA" => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Error("#N/A".to_string()),
                "#N/A",
            ),
            "ERROR" => EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(0.0),
                original_text,
            ),
            "FOR" => handler_bound_text!(for_handler),
            "SELECT" => handler_bound_text!(select_handler),
            "FOR.CELL" => handler_bound_text!(forcell_handler),
            "WHILE" => handler_bound_text!(while_handler),
            "NEXT" => self.next_handler(),
            "LEN" | "LENB" => handler_bound_text!(len_handler),
            "DEFINE.NAME" => {
                self.set_name_handler(current, args, &binding, interactive, "DEFINE.NAME")
            }
            "INDEX" => handler_bound_text!(index_handler),
            "MATCH" => handler_bound_text!(match_handler),
            "LOOKUP" => handler_bound_text!(lookup_handler),
            "HLOOKUP" => handler_bound_text!(hlookup_handler),
            "VLOOKUP" => handler_bound_text!(vlookup_handler),
            "ROWS" => handler_bound_text!(rows_handler),
            "COLUMNS" => handler_bound_text!(columns_handler),
            "COUNTA" => handler_bound_kind!(count_range_handler, false),
            "COUNTBLANK" => handler_bound_kind!(count_range_handler, true),
            "COUNTIF" => handler_bound_text!(countif_handler),
            "COUNTIFS" => conditional_aggregate!(Count, true),
            "COUNT" => handler_bound_text!(count_handler),
            "TRUNC" => handler_bound_text!(trunc_handler),
            "ROMAN" => handler_bound_text!(roman_handler),
            "QUOTIENT" => handler_bound_text!(quotient_handler),
            "ABS" => handler_bound_text!(abs_handler),
            "ABSREF" => handler_bound_text!(absref_handler),
            "RELREF" => handler_bound_text!(relref_handler),
            "DEREF" => handler_bound_text!(deref_handler),
            "REFTEXT" => handler_bound_text!(reftext_handler),
            "TEXTREF" => handler_bound_text!(textref_handler),
            "ADDRESS" => handler_bound_text!(address_handler),
            "INDIRECT" => handler_bound_text!(indirect_handler),
            "USER" => handler_bound_text!(user_handler),
            "REGISTER" => handler_bound_flag_then_text!(register_handler, false),
            "REGISTER.ID" => handler_bound_flag_then_text!(register_handler, true),
            "RETURN" => self.return_handler(current, args, &binding, interactive),
            "FOPEN" => self.fopen_handler(current, args, &binding, interactive),
            "FSIZE" => self.fsize_handler(current, args, &binding, interactive),
            "FPOS" => self.fpos_handler(current, args, &binding, interactive),
            "FCLOSE" => self.fclose_handler(current, args, &binding, interactive),
            "FWRITE" => self.fwrite_handler(current, args, &binding, interactive, ""),
            "FWRITELN" => self.fwrite_handler(current, args, &binding, interactive, "\r\n"),
            "FREAD" => handler_bound_text!(fread_handler),
            "FREADLN" => self.freadln_handler(current, args, &binding, interactive),
            "INITIATE" => handler_plain!(dde_initiate_handler),
            "REQUEST" => handler_plain!(dde_request_handler),
            "EXECUTE" | "POKE" | "TERMINATE" => dde_success!(),
            "FILE.DELETE" => self.file_delete_handler(current, args, &binding, interactive),
            "FILES" => self.files_handler(current, args, &binding, interactive),
            "ISERR" => self.iserror_handler(current, args, &binding, interactive, "ISERR"),
            "ISERROR" => self.iserror_handler(current, args, &binding, interactive, "ISERROR"),
            "ISNA" => self.isna_handler(current, args, &binding, interactive),
            "ISBLANK" => predicate_handler!(|value| matches!(value, Value::Blank)),
            "ISEVEN" => handler_bound_text_then_flag!(is_even_odd_handler, false),
            "ISLOGICAL" => predicate_handler!(|value| matches!(value, Value::Bool(_))),
            "ISNONTEXT" => text_predicate_handler!(false),
            "ISTEXT" => text_predicate_handler!(true),
            "ISREF" => handler_bound_text!(isref_handler),
            "ISODD" => handler_bound_text_then_flag!(is_even_odd_handler, true),
            "N" => handler_bound_text!(n_handler),
            "TYPE" => handler_bound_text!(type_handler),
            "ERROR.TYPE" => handler_bound_text!(error_type_handler),
            "OFFSET" => handler_bound_text!(offset_handler),
            "ARABIC" | "_XLFN.ARABIC" => handler_bound_text!(arabic_handler),
            "KERNEL32.VIRTUALALLOC" => handler_bound_text!(virtual_alloc_handler),
            "KERNEL32.WRITEPROCESSMEMORY" => handler_bound_text!(write_process_memory_handler),
            "KERNEL32.RTLCOPYMEMORY" => handler_bound_text!(rtl_copy_memory_handler),
            "CRYPT32.CRYPTSTRINGTOBINARYA" => handler_bound_text!(crypt_string_to_binary_handler),
            _ if registered_call => registered_call!(),
            _ => {
                if self.workbook.has_external_function_name(&upper) {
                    self.record_external_function(binding.fallback_diagnostic(&upper, true));
                } else {
                    self.record_semantic_violation(binding.fallback_diagnostic(&upper, false));
                }
                self.evaluate_argument_list(current, &name, args, interactive)
            }
        };

        if should_record_partial_string_fallback(
            canonical.as_str(),
            registered_call,
            semantic_spec.is_some(),
            &result,
            original_text,
        ) && self.pending_semantic_records.len() == semantic_records_before_dispatch
        {
            self.record_semantic_violation(binding.partial_string_fallback_diagnostic());
        }

        result.set_output_level(if matches!(upper.as_str(), "GOTO" | "RUN") {
            0
        } else if matches!(
            upper.as_str(),
            "ALERT"
                | "ACTIVE.CELL.FONT"
                | "ADDIN.MANAGER"
                | "ADD.MENU"
                | "ALIGNMENT"
                | "APP.ACTIVATE"
                | "APP.TITLE"
                | "BORDER"
                | "CALL"
                | "CANCEL.KEY"
                | "CHECK.COMMAND"
                | "COLUMN.WIDTH"
                | "CUSTOM.REPEAT"
                | "DELETE.COMMAND"
                | "DELETE.MENU"
                | "DELETE.TOOLBAR"
                | "ECHO"
                | "FCLOSE"
                | "FILE.DELETE"
                | "FORMAT.FONT"
                | "FOPEN"
                | "FPOS"
                | "FWRITE"
                | "FREAD"
                | "FREADLN"
                | "GET.BAR"
                | "HIDE"
                | "MESSAGE"
                | "NEW"
                | "ON.ENTRY"
                | "ON.KEY"
                | "OPEN"
                | "OPTIONS.CALCULATION"
                | "OPTIONS.GENERAL"
                | "OPTIONS.VIEW"
                | "PATTERNS"
                | "REGISTER"
                | "SEND.KEYS"
                | "SET.PRINT.TITLES"
                | "UNHIDE"
                | "WAIT"
                | "WORKBOOK.ACTIVATE"
                | "WORKBOOK.HIDE"
                | "WORKBOOK.UNHIDE"
                | "EXEC"
                | "IF"
                | "WHILE"
                | "HALT"
                | "CLOSE"
                | "NEXT"
        ) {
            2
        } else {
            1
        });
        if self.collect_side_effects
            && !interactive
            && matches!(
                upper.as_str(),
                "CALL" | "EXEC" | "FORMULA" | "FORMULA.FILL" | "FORMULA.ARRAY"
            )
        {
            self.pending_side_effects.push(PendingSideEffect {
                cell: current.clone(),
                result: result.clone(),
                function_call_stack: self.side_effect_call_stack(),
            });
        }
        if self.collect_side_effects
            && !interactive
            && nested
            && result.has_next_cell()
            && !self.pending_side_effects.iter().any(|effect| {
                effect.cell == *current
                    && effect.result.text == result.text
                    && effect.result.next_cell() == result.next_cell()
            })
        {
            // special case: control-transfer calls can be hidden inside
            // comparison chains after staging payload formulas; preserve the
            // branch even when the parent expression collapses to a scalar.
            // sha256: fbc2331545d0248d6b6681d652d906d2f821a2d19654aff2bb4a01f15fed7a73
            self.pending_side_effects.push(PendingSideEffect {
                cell: current.clone(),
                result: result.clone(),
                function_call_stack: self.side_effect_call_stack(),
            });
        }
        result
    }
}

fn is_known_builtin_function(upper: &str) -> bool {
    has_explicit_evaluator_handler(upper) || function_spec(upper).is_some()
}

fn should_record_partial_string_fallback(
    canonical: &str,
    registered_call: bool,
    has_semantic_spec: bool,
    result: &EvalResult,
    original_text: &str,
) -> bool {
    if registered_call || !has_semantic_spec {
        return false;
    }
    if matches!(canonical, "ARGUMENT" | "GOTO" | "RUN" | "USER") {
        return false;
    }
    result.status == EvalStatus::PartialEvaluation
        && result.text == original_text
        && matches!(&result.value, Value::Text(text) if text == original_text)
}

#[cfg(test)]
mod tests;
