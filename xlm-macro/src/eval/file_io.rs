use docu_core::excel::{CellRef, Value, parse_number_like};

use crate::parser::Expr;

use super::display_utils::{format_number, wrap_str_literal};
use super::types::FileRecord;
use super::{EvalResult, EvalStatus, Interpreter, binder};

impl Interpreter {
    pub(super) fn fopen_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let file = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            0,
            interactive,
        );
        let access = if args.len() > 1 {
            self.eval_bound_arg_at_mode(
                current,
                args,
                binding,
                binder::ArgumentMode::EagerValue,
                1,
                interactive,
            )
            .value
            .display_text()
        } else {
            "1".to_string()
        };
        let file_name = if file.status == EvalStatus::FullEvaluation {
            file.text_unwrapped()
        } else {
            "default_name".to_string()
        };
        let content_known = access.trim() == "3";
        self.files
            .entry(file_name.clone())
            .or_insert_with(|| FileRecord::new(access.clone(), content_known));
        EvalResult::new(
            file.status,
            Value::Text(file_name.clone()),
            format!("FOPEN({},{})", file.text, access),
        )
    }

    pub(super) fn fsize_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let (_, file_name, _) = self.eval_file_argument(current, args, binding, 0, interactive);
        let size = self
            .files
            .get(&file_name)
            .map(FileRecord::content_len)
            .unwrap_or_default() as f64;
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(size),
            format_number(size),
        )
    }

    pub(super) fn fpos_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let (file_status, file_name, _) =
            self.eval_file_argument(current, args, binding, 0, interactive);
        let position =
            self.eval_bound_number_arg_or_default(current, args, binding, 1, 0.0, interactive);
        let position_text = position
            .map(format_number)
            .unwrap_or_else(|| args.get(1).map(|arg| arg.text.clone()).unwrap_or_default());
        if let Some(position) = position
            && let Some(entry) = self.files.get_mut(&file_name)
        {
            entry.set_position_from_excel_index(position);
        }
        EvalResult::new(
            if position.is_some() {
                file_status
            } else {
                EvalStatus::PartialEvaluation
            },
            Value::Number(0.0),
            format!(
                "FPOS({},{})",
                wrap_str_literal(&file_name, false),
                position_text
            ),
        )
    }

    pub(super) fn fclose_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let (file_status, file_name, _) =
            self.eval_file_argument(current, args, binding, 0, interactive);
        EvalResult::new(
            file_status,
            Value::Number(0.0),
            format!("FCLOSE({})", wrap_str_literal(&file_name, false)),
        )
    }

    pub(super) fn fwrite_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        ending: &str,
    ) -> EvalResult {
        let (_, mut file_name, _) = self.eval_file_argument(current, args, binding, 0, interactive);
        let content = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            1,
            interactive,
        );
        if file_name.trim().is_empty() || parse_number_like(&file_name).is_some() {
            file_name = self
                .files
                .keys()
                .next()
                .cloned()
                .unwrap_or_else(|| "default_filename".to_string());
        }
        let content_text = content.text_unwrapped();
        let entry = self
            .files
            .entry(file_name.clone())
            .or_insert_with(|| FileRecord::new("1".to_string(), true));
        entry.append(&content_text, ending);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Number(0.0),
            format!(
                "FWRITE({},{})",
                wrap_str_literal(&file_name, false),
                wrap_str_literal(&content_text, false)
            ),
        )
    }

    pub(super) fn fread_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        _original_text: &str,
    ) -> EvalResult {
        let (file_status, file_name, _) =
            self.eval_file_argument(current, args, binding, 0, interactive);
        let count =
            self.eval_bound_number_arg_or_default(current, args, binding, 1, 0.0, interactive);
        let count_text = count
            .map(format_number)
            .unwrap_or_else(|| args.get(1).map(|arg| arg.text.clone()).unwrap_or_default());
        let status = if count.is_some() {
            file_status
        } else {
            EvalStatus::PartialEvaluation
        };
        let text = format!(
            "FREAD({},{})",
            wrap_str_literal(&file_name, false),
            count_text
        );
        if status != EvalStatus::FullEvaluation {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(text.clone()),
                text,
            );
        }

        let Some(count) = count.map(|value| value.max(0.0) as usize) else {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(text.clone()),
                text,
            );
        };
        let Some(entry) = self.files.get_mut(&file_name) else {
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Text(String::new()), text);
        };
        let Some(result) = entry.read_chars(count) else {
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Text(String::new()), text);
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(result.clone()),
            wrap_str_literal(&result, false),
        )
    }

    pub(super) fn freadln_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let (file_status, file_name, _) =
            self.eval_file_argument(current, args, binding, 0, interactive);
        let text = format!("FREADLN({})", wrap_str_literal(&file_name, false));
        if file_status != EvalStatus::FullEvaluation {
            return EvalResult::new(
                EvalStatus::PartialEvaluation,
                Value::Text(text.clone()),
                text,
            );
        }

        let Some(entry) = self.files.get_mut(&file_name) else {
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Text(String::new()), text);
        };
        let Some(result) = entry.read_line() else {
            return EvalResult::new(EvalStatus::FullEvaluation, Value::Text(String::new()), text);
        };
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Text(result.clone()),
            wrap_str_literal(&result, false),
        )
    }

    pub(super) fn file_delete_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let (file_status, file_name, _) =
            self.eval_file_argument(current, args, binding, 0, interactive);
        self.files.remove(&file_name);
        EvalResult::new(
            file_status,
            Value::Number(0.0),
            format!("FILE.DELETE({})", wrap_str_literal(&file_name, false)),
        )
    }

    fn eval_file_argument(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        index: usize,
        interactive: bool,
    ) -> (EvalStatus, String, String) {
        let result = self.eval_bound_arg_at_mode(
            current,
            args,
            binding,
            binder::ArgumentMode::EagerValue,
            index,
            interactive,
        );
        let file_name = self.file_name_from_result(&result);
        (result.status, file_name, result.text)
    }

    fn file_name_from_result(&self, result: &EvalResult) -> String {
        let value_text = result.value.display_text();
        if !value_text.trim().is_empty() && parse_number_like(&value_text).is_none() {
            return value_text;
        }
        let text = result.text_unwrapped();
        if !text.trim().is_empty() && parse_number_like(&text).is_none() {
            return text;
        }
        self.files
            .keys()
            .next()
            .cloned()
            .unwrap_or_else(|| "default_filename".to_string())
    }

    pub(super) fn files_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
    ) -> EvalResult {
        let (_, text, _) = self.eval_file_argument(current, args, binding, 0, interactive);
        EvalResult::new(
            EvalStatus::FullEvaluation,
            Value::Matrix(vec![vec![Value::Text(text.clone())]]),
            format!("FILES({})", wrap_str_literal(&text, false)),
        )
    }
}
