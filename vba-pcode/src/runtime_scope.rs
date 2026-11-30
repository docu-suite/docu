use std::collections::{BTreeMap, BTreeSet};

use crate::object_model::pcode_declared_host_object_type;
use crate::preview::render_pcode_preview_expr;
use crate::preview_values::expression_children;
use crate::value_state::pcode_array_bytes;

#[derive(Debug, Default)]
pub struct PcodeProjectScope {
    pub(crate) auto_entrypoints: Option<Vec<String>>,
    procedures: BTreeMap<(String, String), PcodeScopeProcedure>,
    variables: BTreeMap<String, Vec<(String, bool)>>,
}

#[derive(Debug, Default)]
pub struct PcodeScopeProcedure {
    pub module: String,
    pub name: String,
    pub function: bool,
    pub exported: bool,
    pub parameters: Vec<PcodeScopeParameter>,
    pub locals: BTreeSet<String>,
}

#[derive(Debug)]
pub struct PcodeScopeParameter {
    pub name: String,
    pub by_ref: bool,
    pub typ: Option<String>,
}

impl PcodeProjectScope {
    /// Restrict automatic roots when the container identifies its Office host.
    /// Explicit requests and calls inside the project still use normal lookup.
    pub fn set_auto_entrypoints(&mut self, names: &[&str]) {
        self.auto_entrypoints = Some(names.iter().map(|s| (*s).to_owned()).collect());
    }

    pub fn declare_procedure(&mut self, procedure: PcodeScopeProcedure) {
        self.procedures.insert(
            (
                procedure.module.to_ascii_lowercase(),
                procedure.name.to_ascii_lowercase(),
            ),
            procedure,
        );
    }

    pub fn declare_variable(&mut self, module: &str, name: &str, exported: bool) {
        self.variables
            .entry(name.to_ascii_lowercase())
            .or_default()
            .push((module.to_ascii_lowercase(), exported));
    }

    pub(crate) fn procedure(&self, module: &str, name: &str) -> Option<&PcodeScopeProcedure> {
        self.procedures
            .get(&(module.to_ascii_lowercase(), name.to_ascii_lowercase()))
    }

    fn variable_owner(&self, module: &str, procedure: &str, name: &str) -> Option<&str> {
        if self.procedure(module, procedure)?.locals.contains(name) {
            return None;
        }
        let candidates = self.variables.get(name)?;
        if let Some((owner, _)) = candidates
            .iter()
            .find(|(owner, _)| owner.eq_ignore_ascii_case(module))
        {
            return Some(owner);
        }
        let mut visible = candidates.iter().filter(|(_, public)| *public);
        let (owner, _) = visible.next()?;
        visible.next().is_none().then_some(owner)
    }

    pub(crate) fn globals(&self, module: &str, procedure: &str) -> Vec<(String, String)> {
        self.variables
            .keys()
            .filter_map(|name| {
                self.variable_owner(module, procedure, name)
                    .map(|owner| (name.clone(), format!("{owner}::{name}")))
            })
            .collect()
    }

    pub(crate) fn alias_peers<'a>(
        &'a self,
        module: &str,
        procedure: &str,
        name: &str,
    ) -> Vec<(&'a str, Option<&'a str>)> {
        let Some(p) = self.procedure(module, procedure) else {
            return Vec::new();
        };
        let ref_arg = p
            .parameters
            .iter()
            .any(|arg| arg.by_ref && arg.name.eq_ignore_ascii_case(name));
        if !ref_arg
            && self
                .variable_owner(module, procedure, &name.to_ascii_lowercase())
                .is_none()
        {
            return Vec::new();
        }
        let mut peers: Vec<_> = p
            .parameters
            .iter()
            .filter(|arg| arg.by_ref && !arg.name.eq_ignore_ascii_case(name))
            .map(|arg| (arg.name.as_str(), arg.typ.as_deref()))
            .collect();
        if ref_arg {
            peers.extend(
                self.variables
                    .keys()
                    .filter(|global| self.variable_owner(module, procedure, global).is_some())
                    .map(|g| (g.as_str(), None)),
            );
        }
        peers
    }

    pub(crate) fn resolve(
        &self,
        module: &str,
        procedure: &str,
        name: &str,
    ) -> Option<(&str, &str, &PcodeScopeProcedure)> {
        let name = name.to_ascii_lowercase();
        let caller = self.procedure(module, procedure)?;
        if caller.locals.contains(&name) || self.variable_owner(module, procedure, &name).is_some()
        {
            return None;
        }
        if let Some((_, p)) = self
            .procedures
            .get_key_value(&(module.to_ascii_lowercase(), name.clone()))
        {
            return Some((&p.module, &p.name, p));
        }
        let mut candidates = self
            .procedures
            .iter()
            .filter(|((_, n), p)| *n == name && p.exported);
        let (_, p) = candidates.next()?;
        candidates
            .next()
            .is_none()
            .then_some((&p.module, &p.name, p))
    }
}

use crate::model::{PcodeLiftedExpr as Expr, PcodeLiftedStatement as Stmt};
use crate::rendering::render_identifier;
use crate::runtime_model::{PcodeRuntimeOperation, PcodeRuntimeOperationKind as Op};
use crate::runtime_state::PcodeRuntimeState;
use crate::{PcodeNameMap, PcodeProcedureName, PcodeStringFunctionSummary};

pub(crate) struct ReplayExpression<'a> {
    pub(crate) scope: &'a PcodeProjectScope,
    pub(crate) module: &'a str,
    pub(crate) procedure: Option<PcodeProcedureName<'a>>,
    pub(crate) names: &'a PcodeNameMap,
    pub(crate) summaries: &'a BTreeMap<String, PcodeStringFunctionSummary>,
}

impl ReplayExpression<'_> {
    pub(crate) fn render(&self, expr: &Expr, state: &PcodeRuntimeState) -> String {
        render_pcode_preview_expr(
            expr,
            &state.string_states,
            &state.scalar_states,
            &state.array_states,
            self.summaries,
            self.names,
        )
    }

    pub(crate) fn prepare_write(&self, id: u16, state: &mut PcodeRuntimeState) {
        let Some(p) = self.procedure else { return };
        // The preview has no caller frame. Another ByRef name can designate this
        // slot; replay will still have the actual value for either name.
        for (name, typ) in
            self.scope
                .alias_peers(self.module, p.name, &render_identifier(id, self.names))
        {
            for peer in self.names.identifier_ids(name) {
                if peer != id {
                    clear_replay_value(state, peer, typ);
                }
            }
        }
    }

    pub(crate) fn observable(&self, id: u16) -> bool {
        let Some(proc) = self.procedure else {
            return false;
        };
        let name = render_identifier(id, self.names);
        self.scope
            .procedure(self.module, proc.name)
            .is_some_and(|p| {
                (p.function && name.eq_ignore_ascii_case(proc.name))
                    || p.parameters
                        .iter()
                        .any(|arg| arg.by_ref && arg.name.eq_ignore_ascii_case(&name))
            })
            || self
                .scope
                .variable_owner(self.module, proc.name, &name.to_ascii_lowercase())
                .is_some()
    }

    fn arguments(
        &self,
        args: &[Expr],
        p: &PcodeScopeProcedure,
        state: &PcodeRuntimeState,
    ) -> Vec<String> {
        args.iter()
            .enumerate()
            .map(|(i, arg)| {
                if let Expr::Id { id } = arg
                    && p.parameters.get(i).is_some_and(|param| param.by_ref)
                {
                    render_identifier(*id, self.names)
                } else {
                    self.render(arg, state)
                }
            })
            .collect()
    }

    fn reference_ids(&self, args: &[Expr], p: &PcodeScopeProcedure) -> Vec<(u16, String)> {
        args.iter()
            .zip(&p.parameters)
            .filter_map(|(arg, param)| match arg {
                Expr::Id { id } if param.by_ref && !self.is_function_read(arg) => {
                    Some((*id, param.name.clone()))
                }
                _ => None,
            })
            .collect()
    }

    fn forget_call_writes(
        &self,
        state: &mut PcodeRuntimeState,
        references: &[(u16, String)],
        callee: &PcodeScopeProcedure,
    ) {
        for (id, param) in references {
            let typ = callee
                .parameters
                .iter()
                .find(|p| p.name == *param)
                .and_then(|p| p.typ.as_deref());
            self.prepare_write(*id, state);
            clear_replay_value(state, *id, typ);
        }
        if let Some(caller) = self.procedure {
            for (global, _) in self.scope.globals(self.module, caller.name) {
                for id in self.names.identifier_ids(&global) {
                    self.prepare_write(id, state);
                    clear_replay_value(state, id, None);
                }
            }
        }
    }

    pub(crate) fn is_function_read(&self, expr: &Expr) -> bool {
        let (Expr::Call { id, .. } | Expr::Id { id }) = expr else {
            return false;
        };
        self.procedure
            .and_then(|p| {
                self.scope
                    .resolve(self.module, p.name, &render_identifier(*id, self.names))
            })
            .is_some_and(|(_, _, p)| p.function)
    }

    // Only defer scalar expressions the replay evaluator understands. A host call
    // inside a larger expression still belongs to the normal host-call lowering.
    pub(crate) fn scalar_replay_read(
        &self,
        expr: &Expr,
        state: &PcodeRuntimeState,
    ) -> Option<bool> {
        use crate::model::{PcodeBinaryOp as B, PcodeUnaryOp as U};
        if self.is_function_read(expr) {
            return Some(true);
        }
        match expr {
            Expr::Id { id } => Some(
                state.replay_values.contains(id)
                    && !state.scalar_states.contains_key(id)
                    && !state.string_states.contains_key(id),
            ),
            Expr::Integer { .. }
            | Expr::Number { .. }
            | Expr::Boolean { .. }
            | Expr::String { .. } => Some(false),
            Expr::Unary { op: U::Paren, expr } => self.scalar_replay_read(expr, state),
            Expr::Binary {
                op: B::Add | B::Sub | B::Concat,
                left,
                right,
            } => Some(
                self.scalar_replay_read(left, state)? | self.scalar_replay_read(right, state)?,
            ),
            _ => None,
        }
    }

    fn collect(&self, expr: &Expr, state: &mut PcodeRuntimeState, out: &mut Vec<Op>) {
        for child in expression_children(expr) {
            self.collect(child, state, out);
        }
        let (id, args) = match expr {
            Expr::Id { id } => (*id, &[][..]),
            Expr::Call { id, args } => (*id, args.as_slice()),
            _ => return,
        };
        let Some(proc) = self.procedure else { return };
        let Some((m, n, p)) =
            self.scope
                .resolve(self.module, proc.name, &render_identifier(id, self.names))
        else {
            return;
        };
        if !p.function {
            return;
        }
        let references = self.reference_ids(args, p);
        let arguments = self.arguments(args, p, state);
        for (id, _) in &references {
            if let Some(op) = self.publish(*id, state) {
                out.push(op);
            }
        }
        self.forget_call_writes(state, &references, p);
        let text = self.render(expr, state);
        out.push(Op::FunctionValue {
            text,
            target_module: m.into(),
            target_procedure: n.into(),
            arguments,
            references: references
                .iter()
                .map(|(id, param)| (render_identifier(*id, self.names), param.clone()))
                .collect(),
            target_parameters: p.parameters.iter().map(|arg| arg.name.clone()).collect(),
        });
    }

    pub(crate) fn value_calls(&self, stmt: &Stmt, state: &mut PcodeRuntimeState) -> Vec<Op> {
        let mut out = Vec::new();
        if self.procedure.is_none() || self.scope.procedures.is_empty() {
            return out;
        }
        match stmt {
            Stmt::Conditional { condition, .. } => self.collect(condition, state, &mut out),
            Stmt::Assign { value, .. }
            | Stmt::MemberAssign { value, .. }
            | Stmt::MemberSet { value, .. } => self.collect(value, state, &mut out),
            Stmt::Call { args, .. }
            | Stmt::MemberCall { args, .. }
            | Stmt::WithMemberCall { args, .. } => {
                for a in args {
                    self.collect(a, state, &mut out);
                }
            }
            Stmt::TargetedMemberCall { target, args, .. } => {
                self.collect(target, state, &mut out);
                for a in args {
                    self.collect(a, state, &mut out);
                }
            }
            _ => {}
        }
        out
    }

    pub(crate) fn bind_call(
        &self,
        id: u16,
        args: &[Expr],
        ops: &mut [PcodeRuntimeOperation],
        state: &mut PcodeRuntimeState,
    ) {
        let Some(caller) = self.procedure else { return };
        let Some((m, n, p)) =
            self.scope
                .resolve(self.module, caller.name, &render_identifier(id, self.names))
        else {
            return;
        };
        let Some(op) = ops.last_mut() else { return };
        let Op::CallEvaluation { text } = &op.kind else {
            return;
        };
        let references = self.reference_ids(args, p);
        let arguments = self.arguments(args, p, state);
        op.kind = Op::LocalProcedureCall {
            text: text.clone(),
            target_module: m.into(),
            target_procedure: n.into(),
            arguments,
            references: references
                .iter()
                .map(|(id, param)| (render_identifier(*id, self.names), param.clone()))
                .collect(),
            target_parameters: p.parameters.iter().map(|arg| arg.name.clone()).collect(),
        };
        self.forget_call_writes(state, &references, p);
    }

    pub(crate) fn publish(&self, id: u16, state: &mut PcodeRuntimeState) -> Option<Op> {
        let name = render_identifier(id, self.names);
        if let Some(value) = state.scalar_states.get(&id) {
            if state.emitted_scalar_values.get(&id) != Some(value) {
                state.emitted_scalar_values.insert(id, value.clone());
                return Some(Op::SetScalar {
                    name,
                    value: value.clone(),
                });
            }
        } else if let Some(s) = state.string_states.get(&id) {
            if state.emitted_string_values.get(&id) != Some(&s.value) {
                state.emitted_string_values.insert(id, s.value.clone());
                return Some(Op::SetString {
                    name,
                    value: s.value.clone(),
                });
            }
        } else if let Some(bytes) = state.array_states.get(&id).and_then(pcode_array_bytes)
            && state.emitted_byte_values.get(&id) != Some(&bytes)
        {
            state.emitted_byte_values.insert(id, bytes.clone());
            return Some(Op::SetBytes { name, bytes });
        }
        None
    }
}

fn clear_replay_value(state: &mut PcodeRuntimeState, id: u16, typ: Option<&str>) {
    state.replay_values.insert(id);
    let previous = state.object_states.remove(&id);
    state.clear_value(id);
    // Rebinding a typed reference does not change an established COM interface.
    if let Some(typ) = typ.and_then(pcode_declared_host_object_type)
        && previous.as_deref() == Some(typ)
    {
        state.object_states.insert(id, typ.into());
    }
}
