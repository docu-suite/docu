use docu_core::excel::{CellRef, Value, parse_cell_addr};

use crate::parser::{Expr, ExprKind};

use super::name_utils::cell_like_defined_name;
use super::reference_utils::{expand_range, format_relative_cell_ref};
use super::{
    EvalResult, EvalStatus, Interpreter, binder, formula_source_display_text,
    formula_source_install_parts, formula_source_install_text,
    formula_source_parts_have_expressions, partial_formula_source_installs_as_formula,
    should_install_partial_formula_source, value_source_display_text,
};

impl Interpreter {
    pub(super) fn evaluate_formula(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        name: &str,
        destination_arg: usize,
        set_value_only: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.is_empty() || (args.len() < 2 && destination_arg != 1) {
            return EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Bool(false),
                format!("{name}()"),
            );
        }
        let (source_index, dest_index) = binding.formula_source_and_destination(
            if destination_arg == 1 { 0 } else { 1 },
            if destination_arg == 1 { 1 } else { 0 },
        );
        self.preserve_nested_macro_call_stack += 1;
        let source = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::FormulaText,
            source_index,
            interactive,
        );
        self.preserve_nested_macro_call_stack =
            self.preserve_nested_macro_call_stack.saturating_sub(1);
        let (dest_refs, dest_text) = if let Some(dest_arg) = args.get(dest_index) {
            let dest_refs = self.destination_refs(current, dest_arg, interactive);
            let dest_text = self.destination_text(current, dest_arg, &dest_refs);
            (dest_refs, dest_text)
        } else {
            // XLM FORMULA-style commands may omit the destination and use the
            // current selection; CETAB metadata records 0..2 accepted args.
            let dest = self.active_cell.clone().unwrap_or_else(|| current.clone());
            let dest_text = format_relative_cell_ref(current, &dest);
            (vec![dest], dest_text)
        };
        if dest_refs.is_empty() {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(original_text.to_string()),
                original_text,
            );
        }
        let install_text = formula_source_install_text(&source);
        let install_parts = formula_source_install_parts(&source);
        let should_install_partial_source =
            should_install_partial_formula_source(&source, set_value_only);
        if should_install_partial_source {
            // special case: staged formula builders may contain concrete byte
            // fragments mixed with invalid CHAR expressions; install the
            // recoverable prefix so later cells can continue to expose payload
            // behavior while keeping the trace marked as anomalous.
            // sha256: 1f0d10296993fe831bdacf1558c15254c38dee095dc5e8055d0ca14532c75f23
            // sha256: 4dcee9176ca1241b6a25182f778db235a23a65b86161d0319318c4923c3dc6e6
            // sha256: 8a6e4c10c30b773147d0d7c8307d88f1cf242cb01a9747bfec0319befdc1fcaf
            // sha256: bf12a0d2890df7f5f06d3262398ac457c985aac084a198cd360212da9275fbad
            self.anomaly(
                &[],
                "installing concrete FORMULA source despite partial source status",
            );
        }
        let should_install_source =
            source.status == EvalStatus::FullEvaluation || should_install_partial_source;
        if should_install_source {
            let set_value_fragment_only = set_value_only
                || (source.status != EvalStatus::FullEvaluation
                    && !partial_formula_source_installs_as_formula(&source));
            let formula_source_parts = if set_value_fragment_only {
                install_parts
                    .as_ref()
                    .filter(|parts| formula_source_parts_have_expressions(parts))
                    .cloned()
            } else {
                None
            };
            for dest in &dest_refs {
                self.workbook.set_cell_value_with_formula_source_parts(
                    dest,
                    install_text.clone(),
                    set_value_fragment_only,
                    formula_source_parts.clone(),
                );
                if let Some(sheet) = &dest.sheet {
                    self.cell_with_unsuccessful_set
                        .remove(&(sheet.clone(), dest.local_addr()));
                }
            }
        } else {
            for dest in &dest_refs {
                if let Some(sheet) = &dest.sheet {
                    self.cell_with_unsuccessful_set
                        .insert((sheet.clone(), dest.local_addr()));
                }
            }
        }
        let source_text = if set_value_only {
            value_source_display_text(&source)
        } else {
            formula_source_display_text(&source)
        };
        let text = if destination_arg == 1 {
            format!("{name}({source_text},{dest_text})")
        } else {
            format!("{name}({dest_text},{source_text})")
        };
        EvalResult::new(source.status, Value::Number(0.0), text)
    }

    fn destination_refs(
        &mut self,
        current: &CellRef,
        expr: &Expr,
        interactive: bool,
    ) -> Vec<CellRef> {
        match &expr.kind {
            ExprKind::Cell(parsed) => cell_like_defined_name(parsed)
                .and_then(|name| self.reference_from_defined_name(current, &name))
                .or_else(|| parsed.resolve(current))
                .into_iter()
                .collect(),
            ExprKind::Range { start, end, .. } => {
                let Some(start) = start.resolve(current) else {
                    return Vec::new();
                };
                let Some(mut end) = end.resolve(current) else {
                    return Vec::new();
                };
                if end.sheet.is_none() {
                    end.sheet = start.sheet.clone();
                }
                expand_range(&start, &end)
            }
            _ => {
                if let Some(cell_ref) = self.reference_from_expr(current, expr) {
                    return vec![cell_ref];
                }
                let evaluated = self.evaluate_reparsed_formula_expr(current, expr, interactive);
                parse_cell_addr(&evaluated.text_unwrapped())
                    .into_iter()
                    .collect()
            }
        }
    }

    fn destination_text(&self, current: &CellRef, expr: &Expr, dest_refs: &[CellRef]) -> String {
        if dest_refs.len() == 1
            && (matches!(&expr.kind, ExprKind::Name(_) | ExprKind::DefinedName { .. })
                || matches!(&expr.kind, ExprKind::Cell(parsed) if cell_like_defined_name(parsed).is_some()))
        {
            return format_relative_cell_ref(current, &dest_refs[0]);
        }
        expr.text.clone()
    }
}
