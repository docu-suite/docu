use vba_macro::{HostActionValue, Lexer};

mod results;
use docu_win_rt::{WindowsCall, WindowsStatus};
use results::CallResults;
use vba_macro::{HostActionBridge, TraceRecord, TraceStatus, render_host_bytes_literal};
use vba_pcode::{
    PcodeReplayStep, PcodeRuntimeOperation, PcodeRuntimeOperationKind, PcodeRuntimeScalar,
};

use crate::inline_xlm::{InlineXlmEvaluator, parse_execute_excel4_macro_formula};

pub(crate) fn pcode_operations_to_vba_trace_records(
    operations: &[PcodeRuntimeOperation],
) -> Vec<TraceRecord> {
    let mut records = Vec::new();
    for procedure in operations.chunk_by(|a, b| a.module == b.module && a.procedure == b.procedure)
    {
        let mut adapter = PcodeTraceAdapter::default();
        for operation in procedure {
            adapter.push_operation(operation, &mut records);
        }
        adapter.flush_pending_unresolved(&mut records);
    }
    records
}

pub(crate) fn replay_path(path: &[PcodeReplayStep]) -> Vec<TraceRecord> {
    let mut records = Vec::new();
    PcodeTraceAdapter::default().replay_steps(path, &mut records);
    records
}

#[cfg(test)]
pub(crate) fn pcode_operation_to_vba_trace_record(
    operation: &PcodeRuntimeOperation,
) -> TraceRecord {
    let mut host_actions = HostActionBridge::default();
    pcode_operation_to_vba_trace_record_with_runtime(operation, &mut host_actions)
}

fn pcode_operation_to_vba_trace_record_with_runtime(
    operation: &PcodeRuntimeOperation,
    host_actions: &mut HostActionBridge,
) -> TraceRecord {
    let (status, text, winrt_calls) = match &operation.kind {
        PcodeRuntimeOperationKind::SetString { name, value } => (
            TraceStatus::StringValue,
            format!("{name} -> \"{}\"", trace_escape(value)),
            Vec::new(),
        ),
        PcodeRuntimeOperationKind::SetStringExpression { name, expression } => (
            TraceStatus::UnresolvedValue,
            format!("{name} <- {expression}; using symbolic expression"),
            Vec::new(),
        ),
        PcodeRuntimeOperationKind::SetBytes { name, bytes } => (
            TraceStatus::FullEvaluation,
            format!("{name} -> {}", render_host_bytes_literal(bytes)),
            Vec::new(),
        ),
        PcodeRuntimeOperationKind::SetScalar { name, value } => (
            TraceStatus::FullEvaluation,
            format!("{name} -> {}", value.render()),
            Vec::new(),
        ),
        PcodeRuntimeOperationKind::SetObject { name, prog_id } => (
            TraceStatus::FullEvaluation,
            format!("{name} -> CreateObject(\"{}\")", trace_escape(prog_id)),
            Vec::new(),
        ),
        PcodeRuntimeOperationKind::SetObjectFromCall {
            name,
            object_type,
            source,
        } => (
            TraceStatus::FullEvaluation,
            format!("{name}[{}] -> {source}", trace_escape(object_type)),
            Vec::new(),
        ),
        PcodeRuntimeOperationKind::Branch { condition, .. } => (
            TraceStatus::PartialEvaluation,
            condition.clone(),
            Vec::new(),
        ),
        PcodeRuntimeOperationKind::BindObjectReference { name } => {
            (TraceStatus::PartialEvaluation, name.clone(), Vec::new())
        }
        PcodeRuntimeOperationKind::InvalidateValue { name } => (
            TraceStatus::UnresolvedValue,
            format!("{name} no longer has a known value"),
            Vec::new(),
        ),
        PcodeRuntimeOperationKind::UnresolvedValue { name, expression } => {
            host_actions.forget_value(name);
            (
                TraceStatus::UnresolvedValue,
                format!("{name} <- {expression}; using symbolic name"),
                Vec::new(),
            )
        }
        PcodeRuntimeOperationKind::FunctionValue { text, .. }
        | PcodeRuntimeOperationKind::CallEvaluation { text }
        | PcodeRuntimeOperationKind::UnresolvedProcedureCall { text } => {
            (TraceStatus::PartialEvaluation, text.clone(), Vec::new())
        }
        PcodeRuntimeOperationKind::LocalProcedureCall {
            text,
            target_module: _,
            target_procedure: _,
            arguments: _,
            ..
        } => (TraceStatus::CallEvaluation, text.clone(), Vec::new()),
        PcodeRuntimeOperationKind::HostAction { text } => (
            TraceStatus::HostAction,
            text.clone(),
            host_actions.call_host_action(text).winrt_calls,
        ),
        PcodeRuntimeOperationKind::EnvEmulation { expression, value } => (
            TraceStatus::EnvEmulation,
            format!("{expression} -> \"{}\"", trace_escape(value)),
            Vec::new(),
        ),
    };
    TraceRecord {
        module: operation.module.clone(),
        line: operation.line,
        procedure: operation.procedure.clone(),
        status,
        text,
        winrt_calls,
    }
}

#[derive(Default)]
struct PcodeTraceAdapter {
    host_actions: HostActionBridge,
    inline_xlm: InlineXlmEvaluator,
    pending_unresolved: Option<PcodeRuntimeOperation>,
}

impl PcodeTraceAdapter {
    fn replay_steps(&mut self, steps: &[PcodeReplayStep], records: &mut Vec<TraceRecord>) {
        self.replay_region(steps, records, &mut CallResults::default());
        self.flush_pending_unresolved(records);
    }

    fn replay_region(
        &mut self,
        mut steps: &[PcodeReplayStep],
        records: &mut Vec<TraceRecord>,
        results: &mut CallResults,
    ) {
        use PcodeRuntimeOperationKind as Op;
        let line_of = |step: &PcodeReplayStep| match step {
            PcodeReplayStep::Operation(op) => op.line,
            PcodeReplayStep::Call { line, .. } => *line,
            PcodeReplayStep::Globals(_) => 0,
        };
        while let Some((step, remaining)) = steps.split_first() {
            steps = remaining;
            results.at(line_of(step));
            match step {
                PcodeReplayStep::Globals(globals) => self.host_actions.bind_globals(globals),
                PcodeReplayStep::Operation(op) => {
                    if let Op::Branch {
                        condition,
                        alternate,
                        end,
                    } = &op.kind
                    {
                        self.flush_pending_unresolved(records);
                        let expression = results.substitute(condition);
                        let cond = (expression.len() <= 512)
                            .then(|| self.host_actions.numeric_expr(&expression))
                            .flatten()
                            .filter(|n| n.is_finite());
                        let boundary = |steps: &[PcodeReplayStep], line: usize| {
                            steps
                                .iter()
                                .position(|s| line_of(s) >= line)
                                .unwrap_or(steps.len())
                        };
                        let (yes, rest) = steps.split_at(boundary(steps, *alternate));
                        let (no, rest) = rest.split_at(boundary(rest, *end));
                        steps = rest;
                        match cond {
                            Some(n) => self.replay_steps(if n != 0.0 { yes } else { no }, records),
                            None => {
                                let before = self.host_actions.checkpoint();
                                self.replay_steps(yes, records);
                                let then_state = self.host_actions.checkpoint();
                                self.host_actions.restore(before);
                                self.replay_steps(no, records);
                                self.host_actions.join(then_state);
                            }
                        }
                    } else if results.values_pending() {
                        let mut op = op.clone();
                        let mut buffers = Vec::new();
                        match &mut op.kind {
                            Op::HostAction { text } => {
                                *text = results.substitute_with_buffers(text, |label, bytes| {
                                    self.host_actions.set_bytes(label, bytes);
                                    buffers.push(label.to_owned());
                                })
                            }
                            Op::SetStringExpression { name, expression } => {
                                if let Some(value) = results.take_value(expression) {
                                    match value {
                                        Some(HostActionValue::Bytes(bytes)) => {
                                            op.kind = Op::SetBytes {
                                                name: name.clone(),
                                                bytes,
                                            }
                                        }
                                        other => {
                                            if let Some(text) =
                                                other.and_then(|v| v.render_operand())
                                            {
                                                *expression = text;
                                            }
                                        }
                                    }
                                } else {
                                    *expression = results.substitute(expression);
                                }
                            }
                            // The paired host operation consumes the same operands.
                            Op::UnresolvedValue { expression, .. } => {
                                *expression = results.clone().substitute(expression)
                            }
                            _ => {}
                        }
                        self.push_operation(&op, records);
                        for label in buffers {
                            self.host_actions.forget_value(&label);
                        }
                    } else {
                        self.push_operation(op, records);
                    }
                }
                PcodeReplayStep::Call {
                    steps,
                    inputs,
                    references,
                    result,
                    ..
                } => {
                    self.flush_pending_unresolved(records);
                    let mut bound = Vec::new();
                    let inputs: Vec<_> = inputs
                        .iter()
                        .filter_map(|(arg, param)| {
                            if let Some(value) = results.take_value(arg) {
                                if let Some(v) = value {
                                    bound.push((param, v));
                                }
                                None
                            } else {
                                Some((results.substitute(arg), param.clone()))
                            }
                        })
                        .collect();
                    let parent = self.host_actions.enter_call(&inputs, references);
                    for (name, value) in bound {
                        self.host_actions.set_operand(name, value);
                    }
                    self.replay_steps(steps, records);
                    let value = self
                        .host_actions
                        .leave_call(parent, result.as_ref().map(|(name, _)| name.as_str()));
                    if let Some((_, expr)) = result {
                        results.push(expr.clone(), value);
                    }
                }
            }
        }
        self.flush_pending_unresolved(records);
    }

    fn push_operation(
        &mut self,
        operation: &PcodeRuntimeOperation,
        records: &mut Vec<TraceRecord>,
    ) {
        use PcodeRuntimeOperationKind as Op;
        if let Op::BindObjectReference { name } = &operation.kind {
            if let Some((typ, source)) = self.host_actions.object(name).cloned() {
                let mut binding = operation.clone();
                binding.kind = match source {
                    Some(source) => Op::SetObjectFromCall {
                        name: name.clone(),
                        object_type: typ,
                        source,
                    },
                    None => Op::SetObject {
                        name: name.clone(),
                        prog_id: typ,
                    },
                };
                self.push_operation(&binding, records);
            }
            return;
        }
        if matches!(operation.kind, Op::Branch { .. }) {
            return;
        }
        if let Some(pending) = &self.pending_unresolved
            && let PcodeRuntimeOperationKind::UnresolvedValue { name, .. } = &pending.kind
        {
            let overwritten = match &operation.kind {
                PcodeRuntimeOperationKind::SetString { name, .. }
                | PcodeRuntimeOperationKind::SetStringExpression { name, .. }
                | PcodeRuntimeOperationKind::SetScalar { name, .. }
                | PcodeRuntimeOperationKind::SetBytes { name, .. } => Some(name),
                _ => None,
            };
            // Argument setup can precede a paired host call. Only a read or overwrite
            // of the pending name needs its invalidation before that setup.
            let reads_pending = match &operation.kind {
                PcodeRuntimeOperationKind::SetStringExpression { expression, .. } => {
                    Lexer::new(expression).any(|token| {
                        matches!(token.kind,
                        vba_macro::TokenKind::Identifier(id) if id.eq_ignore_ascii_case(name))
                    })
                }
                PcodeRuntimeOperationKind::CallEvaluation { .. } => true,
                _ => false,
            };
            if pending.module != operation.module
                || pending.procedure != operation.procedure
                || reads_pending
                || overwritten.is_some_and(|next| next.eq_ignore_ascii_case(name))
            {
                self.flush_pending_unresolved(records);
            }
        }
        if let PcodeRuntimeOperationKind::InvalidateValue { name } = &operation.kind {
            self.flush_pending_unresolved(records);
            self.host_actions.forget_value(name);
            return;
        }
        if matches!(
            operation.kind,
            PcodeRuntimeOperationKind::UnresolvedValue { .. }
        ) {
            self.flush_pending_unresolved(records);
            self.pending_unresolved = Some(operation.clone());
            return;
        }

        if let PcodeRuntimeOperationKind::HostAction { text } = &operation.kind {
            if let Some(pending) = self.pending_unresolved.take() {
                if let PcodeRuntimeOperationKind::UnresolvedValue { name, expression } =
                    &pending.kind
                    && expression == text
                {
                    let (record, return_value, string_return, string_updates, scalar_updates) =
                        self.host_action_record_with_return(operation, text);
                    self.host_actions.forget_value(name);
                    records.push(record);
                    self.push_string_updates(operation, string_updates, records);
                    self.push_scalar_updates(operation, scalar_updates, records);
                    if let Some(return_value) = return_value {
                        self.host_actions.set_scalar(name.clone(), return_value);
                        records.push(trace_record(
                            operation,
                            TraceStatus::FullEvaluation,
                            format!("{name} -> {}", render_adapter_number(return_value)),
                            Vec::new(),
                        ));
                    } else if let Some(value) = string_return {
                        self.host_actions.set_string(name.clone(), value.clone());
                        records.push(trace_record(
                            operation,
                            TraceStatus::StringValue,
                            format!("{name} -> \"{}\"", trace_escape(&value)),
                            Vec::new(),
                        ));
                    } else {
                        records.push(pcode_operation_to_vba_trace_record_with_runtime(
                            &pending,
                            &mut self.host_actions,
                        ));
                    }
                    return;
                }
                records.push(pcode_operation_to_vba_trace_record_with_runtime(
                    &pending,
                    &mut self.host_actions,
                ));
            }

            let (record, _, _, string_updates, scalar_updates) =
                self.host_action_record_with_return(operation, text);
            records.push(record);
            self.push_string_updates(operation, string_updates, records);
            self.push_scalar_updates(operation, scalar_updates, records);
            return;
        }

        if let PcodeRuntimeOperationKind::SetString { name, value } = &operation.kind {
            if self.host_actions.string(name) == Some(value.as_str()) {
                return;
            }
            self.host_actions.set_string(name.clone(), value.clone());
            records.push(pcode_operation_to_vba_trace_record_with_runtime(
                operation,
                &mut self.host_actions,
            ));
            return;
        }
        if let PcodeRuntimeOperationKind::SetStringExpression { name, expression } = &operation.kind
        {
            if let Some(bytes) = self.host_actions.bytes_operand(expression) {
                let text = format!("{name} -> {}", render_host_bytes_literal(bytes));
                self.host_actions.set_bytes(name.clone(), bytes.to_vec());
                records.push(trace_record(
                    operation,
                    TraceStatus::FullEvaluation,
                    text,
                    Vec::new(),
                ));
            } else if let Some(value) = self.host_actions.evaluate_string_expr(expression) {
                if self.host_actions.string(name) == Some(value.as_str()) {
                    return;
                }
                self.host_actions.set_string(name.clone(), value.clone());
                records.push(trace_record(
                    operation,
                    TraceStatus::StringValue,
                    format!("{name} -> \"{}\"", trace_escape(&value)),
                    Vec::new(),
                ));
            } else if let Some(value) = self.host_actions.numeric_expr(expression) {
                self.host_actions.set_scalar(name.clone(), value);
                records.push(trace_record(
                    operation,
                    TraceStatus::FullEvaluation,
                    format!("{name} -> {}", render_adapter_number(value)),
                    Vec::new(),
                ));
            } else {
                self.host_actions.forget_value(name);
                records.push(pcode_operation_to_vba_trace_record_with_runtime(
                    operation,
                    &mut self.host_actions,
                ));
            }
            return;
        }
        if let PcodeRuntimeOperationKind::SetBytes { name, bytes } = &operation.kind {
            self.host_actions.set_bytes(name.clone(), bytes.clone());
            records.push(pcode_operation_to_vba_trace_record_with_runtime(
                operation,
                &mut self.host_actions,
            ));
            return;
        }
        if let PcodeRuntimeOperationKind::SetScalar { name, value } = &operation.kind
            && let Some(value) = pcode_scalar_to_f64(value)
        {
            self.host_actions.set_scalar(name.clone(), value);
            records.push(pcode_operation_to_vba_trace_record_with_runtime(
                operation,
                &mut self.host_actions,
            ));
            return;
        }
        if let PcodeRuntimeOperationKind::CallEvaluation { text } = &operation.kind
            && self.host_actions.can_resolve_call_evaluation(text)
        {
            self.flush_pending_unresolved(records);
            return;
        }
        self.flush_pending_unresolved(records);
        match &operation.kind {
            Op::SetObject { name, prog_id } => {
                self.host_actions.set_object(name, prog_id.clone(), None)
            }
            Op::SetObjectFromCall {
                name,
                object_type,
                source,
            } => self
                .host_actions
                .set_object(name, object_type.clone(), Some(source.clone())),
            _ => {}
        }
        records.push(pcode_operation_to_vba_trace_record_with_runtime(
            operation,
            &mut self.host_actions,
        ));
    }

    fn flush_pending_unresolved(&mut self, records: &mut Vec<TraceRecord>) {
        if let Some(pending) = self.pending_unresolved.take() {
            records.push(pcode_operation_to_vba_trace_record_with_runtime(
                &pending,
                &mut self.host_actions,
            ));
        }
    }

    fn host_action_record_with_return(
        &mut self,
        operation: &PcodeRuntimeOperation,
        text: &str,
    ) -> (
        TraceRecord,
        Option<f64>,
        Option<String>,
        Vec<(String, String)>,
        Vec<(String, f64)>,
    ) {
        let rendered_text = self.host_actions.render_host_action(text);
        let inline_xlm_return = parse_execute_excel4_macro_formula(&rendered_text)
            .and_then(|formula| self.inline_xlm.evaluate_formula_return(&formula));
        let host_outcome = self.host_actions.call_host_action(text);
        let return_value = host_outcome
            .winrt_calls
            .last()
            .filter(|call| call.status == WindowsStatus::FullEvaluation)
            .map(|call| call.return_value)
            .or_else(|| inline_xlm_return.as_ref().and_then(|value| value.number));
        let string_return = return_value
            .is_none()
            .then(|| inline_xlm_return.and_then(|value| value.string))
            .flatten();
        (
            trace_record(
                operation,
                TraceStatus::HostAction,
                rendered_text,
                host_outcome.winrt_calls,
            ),
            return_value,
            string_return,
            host_outcome.string_updates,
            host_outcome.scalar_updates,
        )
    }

    fn push_string_updates(
        &mut self,
        operation: &PcodeRuntimeOperation,
        updates: Vec<(String, String)>,
        records: &mut Vec<TraceRecord>,
    ) {
        for (name, value) in updates {
            if self.host_actions.string(&name) == Some(value.as_str()) {
                continue;
            }
            self.host_actions.set_string(name.clone(), value.clone());
            records.push(trace_record(
                operation,
                TraceStatus::StringValue,
                format!("{name} -> \"{}\"", trace_escape(&value)),
                Vec::new(),
            ));
        }
    }

    fn push_scalar_updates(
        &mut self,
        operation: &PcodeRuntimeOperation,
        updates: Vec<(String, f64)>,
        records: &mut Vec<TraceRecord>,
    ) {
        for (name, value) in updates {
            self.host_actions.set_scalar(name.clone(), value);
            records.push(trace_record(
                operation,
                TraceStatus::FullEvaluation,
                format!("{name} -> {}", render_adapter_number(value)),
                Vec::new(),
            ));
        }
    }
}

fn trace_record(
    operation: &PcodeRuntimeOperation,
    status: TraceStatus,
    text: String,
    winrt_calls: Vec<WindowsCall>,
) -> TraceRecord {
    TraceRecord {
        module: operation.module.clone(),
        line: operation.line,
        procedure: operation.procedure.clone(),
        status,
        text,
        winrt_calls,
    }
}

fn trace_escape(value: &str) -> String {
    value.chars().flat_map(|ch| ch.escape_default()).collect()
}

fn pcode_scalar_to_f64(value: &PcodeRuntimeScalar) -> Option<f64> {
    match value {
        PcodeRuntimeScalar::Boolean(value) => Some(if *value { -1.0 } else { 0.0 }),
        PcodeRuntimeScalar::Empty => Some(0.0),
        PcodeRuntimeScalar::Null => None,
        PcodeRuntimeScalar::Number(value) => Some(*value),
        PcodeRuntimeScalar::String(value) => value.parse::<f64>().ok(),
    }
}

fn render_adapter_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}
