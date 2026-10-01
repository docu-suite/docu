use docu_core::excel::{CellRef, Value};

use crate::parser::Expr;

use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn command_success_handler(
        &mut self,
        current: &CellRef,
        name: &str,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let texts = self.bound_side_effect_argument_texts(current, args, binding, interactive);
        EvalResult::new(
            EvalStatus::PartialEvaluation,
            Value::Number(0.0),
            format!("{name}({})", texts.join(",")),
        )
    }

    pub(super) fn dde_initiate_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = self.call_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(1.0),
            format!("INITIATE({}) -> 1", texts.join(",")),
        )
    }

    pub(super) fn dde_request_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = self.call_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(String::new()),
            format!("REQUEST({}) -> \"\"", texts.join(",")),
        )
    }

    pub(super) fn dde_success_handler(
        &mut self,
        current: &CellRef,
        name: &str,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = self.call_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Bool(true),
            format!("{name}({})", texts.join(",")),
        )
    }

    pub(super) fn external_data_unavailable_handler(
        &mut self,
        current: &CellRef,
        name: &str,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = self.call_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#N/A".to_string()),
            format!("{name}({}) -> #N/A", texts.join(",")),
        )
    }

    pub(super) fn runtime_false_handler(
        &mut self,
        current: &CellRef,
        name: &str,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = self.call_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Bool(false),
            format!("{name}({}) -> false", texts.join(",")),
        )
    }

    pub(super) fn getpivotdata_unavailable_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = self.call_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#REF!".to_string()),
            format!("GETPIVOTDATA({}) -> #REF!", texts.join(",")),
        )
    }

    pub(super) fn pivot_metadata_unavailable_handler(
        &mut self,
        current: &CellRef,
        name: &str,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = self.call_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#N/A".to_string()),
            format!("{name}({}) -> #N/A", texts.join(",")),
        )
    }

    pub(super) fn chart_formula_unavailable_handler(
        &mut self,
        current: &CellRef,
        name: &str,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = self.call_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#N/A".to_string()),
            format!("{name}({}) -> #N/A", texts.join(",")),
        )
    }

    pub(super) fn vba_metadata_unavailable_handler(
        &mut self,
        current: &CellRef,
        name: &str,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = self.call_argument_texts(current, args, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#N/A".to_string()),
            format!("{name}({}) -> #N/A", texts.join(",")),
        )
    }

    pub(super) fn host_introspection_handler(
        &mut self,
        current: &CellRef,
        name: &str,
        args: &[Expr],
        interactive: bool,
    ) -> EvalResult {
        let texts = self.call_argument_texts(current, args, interactive);
        match name {
            "GET.TOOL" | "GET.TOOLBAR" => {
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::Number(9.0),
                    format!("{name}({}) -> 9", texts.join(",")),
                );
            }
            "GET.CHART.ITEM" => {
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::Number(0.0),
                    format!("{name}({}) -> 0", texts.join(",")),
                );
            }
            "OPTIONS.LISTS.GET" => {
                return EvalResult::new(
                    EvalStatus::FullEvaluation,
                    Value::Text("Sun".to_string()),
                    format!("{name}({}) -> \"Sun\"", texts.join(",")),
                );
            }
            _ => {}
        }
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Error("#N/A".to_string()),
            format!("{name}({}) -> #N/A", texts.join(",")),
        )
    }

    fn call_argument_texts(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        interactive: bool,
    ) -> Vec<String> {
        self.side_effect_argument_texts(current, args, interactive)
    }
}
