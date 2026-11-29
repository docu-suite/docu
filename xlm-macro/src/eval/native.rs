use docu_core::excel::{CellRef, Value};
use docu_win_rt::{
    WindowsOutcome, WindowsRenderedArgument, WindowsStatus, WindowsValue, WindowsWarningKind,
};

use crate::parser::{Expr, ExprKind};

use super::byte_string::{
    display_call_arg, excel_bytes_from_result, format_bytes_literal, format_call_text,
};
use super::coercion;
use super::display_utils::{format_number, wrap_str_literal};
use super::native_signature::NativePrototype;
use super::result_utils::partial_text_result;
use super::types::{DiagnosticFlag, EvalResult, EvalStatus, RegisteredFunction};
use super::{Interpreter, binder};

impl Interpreter {
    pub(super) fn virtual_alloc_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let base = self.eval_native_arg(current, args, binding, 0, interactive);
        let size = self.eval_native_arg(current, args, binding, 1, interactive);
        if base.status != EvalStatus::FullEvaluation || size.status != EvalStatus::FullEvaluation {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                original_text,
            );
        }

        let outcome = self
            .windows_runtime
            .virtual_alloc(&native_value(&base), &native_value(&size));
        self.drain_native_warnings();
        let text = if outcome.status == WindowsStatus::FullEvaluation {
            format_number(outcome.return_value)
        } else {
            original_text.to_string()
        };
        native_outcome_result(outcome, text)
    }

    pub(super) fn write_process_memory_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 5 {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                original_text,
            );
        }
        let process = self.eval_native_arg(current, args, binding, 0, interactive);
        let dst = self.eval_native_arg(current, args, binding, 1, interactive);
        let data = self.eval_native_arg(current, args, binding, 2, interactive);
        let size_arg = self.eval_native_arg(current, args, binding, 3, interactive);
        let out = self.eval_native_arg(current, args, binding, 4, interactive);
        let evaluated = [process, dst, data, size_arg, out];
        let outcome = self
            .windows_runtime
            .write_process_memory(&native_values(&evaluated));
        self.drain_native_warnings();
        native_outcome_result(
            outcome,
            format_native_call_text(original_text, &evaluated, Some(2), None),
        )
    }

    pub(super) fn rtl_copy_memory_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 3 {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                original_text,
            );
        }
        let dst = self.eval_native_arg(current, args, binding, 0, interactive);
        let data = self.eval_native_arg(current, args, binding, 1, interactive);
        let size_arg = self.eval_native_arg(current, args, binding, 2, interactive);
        let evaluated = [dst, data, size_arg];
        let outcome = self
            .windows_runtime
            .rtl_copy_memory(&native_values(&evaluated));
        self.drain_native_warnings();
        native_outcome_result(
            outcome,
            format_native_call_text(original_text, &evaluated, Some(1), None),
        )
    }

    pub(super) fn crypt_string_to_binary_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        if args.len() < 7 {
            return partial_text_result(original_text);
        }
        let source = self.eval_native_arg(current, args, binding, 0, interactive);
        let source_len = self.eval_native_arg(current, args, binding, 1, interactive);
        let flags = self.eval_native_arg(current, args, binding, 2, interactive);
        let dst = self.eval_native_arg(current, args, binding, 3, interactive);
        let size_arg = self.eval_native_arg(current, args, binding, 4, interactive);
        let skip = self.eval_native_arg(current, args, binding, 5, interactive);
        let out_flags = self.eval_native_arg(current, args, binding, 6, interactive);
        let evaluated = [source, source_len, flags, dst, size_arg, skip, out_flags];
        if evaluated
            .iter()
            .any(|value| value.status != EvalStatus::FullEvaluation)
        {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                format_call_text(original_text, &evaluated, None),
            );
        }

        let outcome = self
            .windows_runtime
            .crypt_string_to_binary(&native_values(&evaluated));
        self.drain_native_warnings();
        let text = format_native_call_text(
            original_text,
            &evaluated,
            None,
            outcome.replacement_argument.as_ref(),
        );
        native_outcome_result(outcome, text)
    }

    pub(super) fn call_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: Option<&binder::FunctionBinding>,
        interactive: bool,
        name: &str,
        registered_prototype: Option<&NativePrototype>,
    ) -> EvalResult {
        let mut status = EvalStatus::FullEvaluation;
        let evaluated = args
            .iter()
            .enumerate()
            .map(|(index, _)| {
                let result = self.eval_side_effect_arg(current, args, binding, index, interactive);
                if result.status != EvalStatus::FullEvaluation {
                    status = result.status;
                }
                result
            })
            .collect::<Vec<_>>();
        let prototype = registered_prototype.cloned().or_else(|| {
            (name == "CALL" && evaluated.len() >= 3)
                .then(|| NativePrototype::parse(&evaluated[2].text_unwrapped()))
                .flatten()
        });
        let _prototype_shape = prototype.as_ref().map(|prototype| {
            (
                prototype.return_type().map(|code| code.code()),
                prototype.argument_count(),
                prototype.argument_types().len(),
                prototype.raw().len(),
            )
        });
        if status == EvalStatus::FullEvaluation {
            if name == "CALL"
                && let Some(result) = self.native_call_result("CALL", &evaluated)
            {
                return result;
            }
            if name != "CALL"
                && let Some(result) =
                    self.registered_native_call_result(name, prototype.as_ref(), &evaluated)
            {
                return result;
            }
        }
        EvalResult::new(
            status,
            Value::Number(0.0),
            format_call_text(name, &evaluated, None),
        )
    }

    fn registered_native_call_result(
        &mut self,
        name: &str,
        prototype: Option<&NativePrototype>,
        args: &[EvalResult],
    ) -> Option<EvalResult> {
        let prototype = prototype?;
        let (module, procedure) = name.split_once('.')?;
        let mut call_args = Vec::with_capacity(args.len() + 3);
        call_args.push(EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(module.to_string()),
            wrap_str_literal(module, false),
        ));
        call_args.push(EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(procedure.to_string()),
            wrap_str_literal(procedure, false),
        ));
        call_args.push(EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(prototype.raw().to_string()),
            wrap_str_literal(prototype.raw(), false),
        ));
        call_args.extend_from_slice(args);
        self.native_call_result("CALL", &call_args)
    }

    fn eval_native_arg(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> EvalResult {
        self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        )
    }

    fn native_call_result(&mut self, name: &str, args: &[EvalResult]) -> Option<EvalResult> {
        if args.len() < 3 {
            return None;
        }
        let module = args[0].text_unwrapped();
        let procedure = args[1].text_unwrapped();
        if module.trim().is_empty() || procedure.trim().is_empty() {
            return Some(EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                format_native_call_text(name, args, None, None),
            ));
        }
        let outcome = self
            .windows_runtime
            .call(&module, &procedure, &native_values(&args[3..]))?;
        self.drain_native_warnings();
        let data_argument_index = outcome.data_argument_index.map(|index| index + 3);
        Some(native_outcome_result(
            outcome,
            format_native_call_text(name, args, data_argument_index, None),
        ))
    }

    pub(super) fn register_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        id_mode: bool,
        original_text: &str,
    ) -> EvalResult {
        let required = if id_mode { 3 } else { 4 };
        if args.len() < (if id_mode { 2 } else { required }) {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Number(0.0),
                original_text,
            );
        }
        let values = args
            .iter()
            .enumerate()
            .take(required)
            .map(|(index, _)| {
                self.eval_side_effect_arg(current, args, Some(binding), index, interactive)
                    .text_unwrapped()
            })
            .collect::<Vec<_>>();
        // REGISTER.ID(module, procedure) looks up an existing registration.
        // https://support.microsoft.com/en-au/excel/functions/register-id-function
        let key = (
            values[0].to_ascii_lowercase(),
            values[1].to_ascii_lowercase(),
        );
        let lookup_only = id_mode
            && args
                .get(2)
                .is_none_or(|arg| matches!(arg.kind, ExprKind::Empty));
        let function_name = if lookup_only {
            let Some(id) = self.registered_ids.get(&key) else {
                // No matching registration in the simulated host; it does not load
                // an XLL to invoke xlAutoRegister and discover its prototype.
                return super::result_utils::excel_value_error();
            };
            id.clone()
        } else {
            self.registered_ids
                .entry(key)
                .or_insert_with(|| format!("{}.{}", values[0], values[1]))
                .clone()
        };
        if !id_mode {
            let prototype = NativePrototype::parse(&values[2]);
            let alias = values[3].clone();
            self.registered_functions.insert(
                alias,
                RegisteredFunction {
                    name: function_name.clone(),
                    prototype,
                },
            );
            EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Number(0.0),
                original_text,
            )
        } else {
            EvalResult::new(
                EvalStatus::FullEvaluation,
                Value::Text(function_name.clone()),
                function_name,
            )
        }
    }

    fn drain_native_warnings(&mut self) {
        for warning in self.windows_runtime.drain_warnings() {
            match warning.kind {
                WindowsWarningKind::MemoryCaptureLimit => {
                    self.limit(&[DiagnosticFlag::MemoryCaptureLimit], warning.message);
                }
            }
        }
    }
}

fn native_outcome_result(outcome: WindowsOutcome, text: String) -> EvalResult {
    EvalResult::new(
        native_status(outcome.status),
        Value::Number(outcome.return_value),
        text,
    )
}

fn native_status(status: WindowsStatus) -> EvalStatus {
    match status {
        WindowsStatus::FullEvaluation => EvalStatus::FullEvaluation,
        WindowsStatus::PartialEvaluation => EvalStatus::PartialEvaluation,
        WindowsStatus::Error => EvalStatus::Error,
    }
}

fn native_values(args: &[EvalResult]) -> Vec<WindowsValue> {
    args.iter().map(native_value).collect()
}

fn native_value(result: &EvalResult) -> WindowsValue {
    WindowsValue::new(
        result.text.clone(),
        result.text_unwrapped(),
        coercion::coerce_number(&result.value),
        excel_bytes_from_result(result),
    )
}

fn format_native_call_text(
    name: &str,
    args: &[EvalResult],
    data_argument_index: Option<usize>,
    replacement_argument: Option<&(usize, WindowsRenderedArgument)>,
) -> String {
    let name = name.split_once('(').map(|(name, _)| name).unwrap_or(name);
    let mut rendered = args.iter().map(display_call_arg).collect::<Vec<_>>();
    if let Some(index) = data_argument_index
        && let Some(value) = rendered.get_mut(index)
    {
        *value = format_bytes_literal(&excel_bytes_from_result(&args[index]));
    }
    if let Some((index, replacement)) = replacement_argument
        && let Some(value) = rendered.get_mut(*index)
    {
        *value = match replacement {
            WindowsRenderedArgument::Bytes(bytes) => format_bytes_literal(bytes),
        };
    }
    format!("{name}({})", rendered.join(","))
}
