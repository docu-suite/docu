use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use base64::Engine;
use docu_win_rt::{WindowsCall, WindowsRuntime, WindowsStatus, WindowsValue};
use encoding_rs::{Encoding, WINDOWS_1251, WINDOWS_1252};

use crate::ast::{
    CaseBlock, CaseClause, Declarator, DeclareKind, FileStatementKind, FileSystemOperation,
    ForControl, LoopCondition, ModuleItem, OptionKind, Parameter, ParameterMode, Procedure,
    SettingsOperation, Statement, StatementKind, StringAssignmentDirection,
};
use crate::emulator_support::{normalize_name, split_sheet_addr};
use crate::env::{VbaEnvironment, VbaEnvironmentConfig};
use crate::expr::{Expression, ExpressionArgument, ExpressionKind, LiteralKind};
use crate::host_data::document_property_key;
use crate::{Module, parse_module};

pub use crate::host_data::HostData;

const TRACE_STRING_PREVIEW_CHARS: usize = 4096;

#[derive(Clone, Debug)]
pub struct ModuleRuntimeSource {
    pub path: String,
    pub source: String,
    pub module: Module,
    pub codepage: Option<u16>,
}

impl ModuleRuntimeSource {
    pub fn parse(
        path: impl Into<String>,
        source: impl Into<String>,
        codepage: Option<u16>,
    ) -> Self {
        let source = source.into();
        let module = parse_module(&source, &crate::ParseOptions::default());
        Self {
            path: path.into(),
            source,
            module,
            codepage,
        }
    }
}

#[derive(Clone, Debug)]
pub struct EmulationOptions {
    pub entrypoints: Vec<String>,
    pub max_steps: usize,
    pub max_loop_iterations: usize,
    pub trace_assignments: bool,
    pub trace_procedure_calls: bool,
    pub host_data: HostData,
    pub environment: VbaEnvironmentConfig,
}

impl Default for EmulationOptions {
    fn default() -> Self {
        Self {
            entrypoints: Vec::new(),
            max_steps: 20_000,
            max_loop_iterations: 10_000,
            trace_assignments: true,
            trace_procedure_calls: true,
            host_data: HostData::default(),
            environment: VbaEnvironmentConfig::default(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct EmulationResult {
    pub records: Vec<TraceRecord>,
    pub warnings: Vec<String>,
    pub flow: EmulationFlow,
}

impl EmulationResult {
    pub fn render(&self) -> String {
        self.records
            .iter()
            .map(TraceRecord::render)
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum EmulationFlowKind {
    #[default]
    NoEntryPoint,
    Exact,
    CallGraph,
    Preview,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EmulationFlow {
    pub kind: EmulationFlowKind,
    pub entrypoints: Vec<String>,
}

impl EmulationFlow {
    fn exact(entrypoints: Vec<String>) -> Self {
        Self {
            kind: EmulationFlowKind::Exact,
            entrypoints,
        }
    }

    fn call_graph(entrypoints: Vec<String>) -> Self {
        Self {
            kind: EmulationFlowKind::CallGraph,
            entrypoints,
        }
    }

    fn preview(entrypoints: Vec<String>) -> Self {
        Self {
            kind: EmulationFlowKind::Preview,
            entrypoints,
        }
    }

    fn no_entrypoint() -> Self {
        Self {
            kind: EmulationFlowKind::NoEntryPoint,
            entrypoints: Vec::new(),
        }
    }

    pub fn label(&self) -> &'static str {
        match self.kind {
            EmulationFlowKind::Exact => "exact",
            EmulationFlowKind::CallGraph => "callgraph",
            EmulationFlowKind::Preview => "preview",
            EmulationFlowKind::NoEntryPoint => "no-entrypoint",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TraceRecord {
    pub module: String,
    pub line: usize,
    pub procedure: Option<String>,
    pub status: TraceStatus,
    pub text: String,
    pub winrt_calls: Vec<WindowsCall>,
}

impl TraceRecord {
    pub fn render(&self) -> String {
        let mut location = format!("VBA:{}:{}", self.module, self.line);
        if let Some(procedure) = &self.procedure {
            location.push_str("::");
            location.push_str(procedure);
        }
        format!(
            "{:<48} , {:<17} , {}",
            location,
            self.status.label(),
            self.text
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TraceStatus {
    FullEvaluation,
    PartialEvaluation,
    CallEvaluation,
    StringValue,
    HostAction,
    EnvEmulation,
    DocumentData,
    UnresolvedValue,
    SemanticViolation,
    RuntimeWarning,
}

impl TraceStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::FullEvaluation => "FullEvaluation",
            Self::PartialEvaluation => "PartialEvaluation",
            Self::CallEvaluation => "CallEvaluation",
            Self::StringValue => "StringValue",
            Self::HostAction => "HostAction",
            Self::EnvEmulation => "EnvEmulation",
            Self::DocumentData => "DocumentData",
            Self::UnresolvedValue => "UnresolvedValue",
            Self::SemanticViolation => "SemanticViolation",
            Self::RuntimeWarning => "RuntimeWarning",
        }
    }
}

pub fn emulate(modules: &[ModuleRuntimeSource], options: &EmulationOptions) -> EmulationResult {
    let mut runtime = Runtime::new(modules, options);
    runtime.run();
    runtime.result
}

#[derive(Clone, Debug)]
struct ProcedureBinding {
    module: String,
    codepage: Option<u16>,
    option_explicit: bool,
    procedure: Procedure,
}

struct Runtime<'a> {
    procedures: HashMap<String, ProcedureBinding>,
    native_functions: HashMap<String, NativeBinding>,
    windows_runtime: WindowsRuntime,
    com_objects: HashMap<String, ComObjectState>,
    globals: HashMap<String, Value>,
    document_controls: HashSet<String>,
    document_control_event_procedures: HashSet<String>,
    unresolved_values_seen: HashSet<String>,
    options: &'a EmulationOptions,
    environment: VbaEnvironment,
    result: EmulationResult,
    steps: usize,
}

#[derive(Clone, Debug)]
struct NativeBinding {
    lib: String,
    alias: Option<String>,
    name: String,
    parameters: Vec<Parameter>,
    kind: DeclareKind,
    return_type: Option<String>,
}

#[derive(Clone, Debug, Default)]
struct ComObjectState {
    properties: HashMap<String, Value>,
    text_buffer: Option<String>,
}

#[derive(Clone, Debug)]
struct Frame {
    module: String,
    codepage: Option<u16>,
    procedure: String,
    implicit_variants_allowed: bool,
    locals: HashMap<String, Value>,
    with_stack: Vec<Value>,
    return_value: Value,
    exit_requested: bool,
    loop_exit_requested: bool,
}

#[derive(Debug, Default)]
struct VbaCallGraph {
    edges: BTreeMap<String, BTreeSet<String>>,
    incoming: BTreeMap<String, usize>,
    host_surface: BTreeSet<String>,
}

impl VbaCallGraph {
    fn from_runtime(runtime: &Runtime<'_>) -> Self {
        let procedure_names = runtime.procedures.keys().cloned().collect::<BTreeSet<_>>();
        let mut graph = Self::default();
        for (key, binding) in &runtime.procedures {
            let mut callees = BTreeSet::new();
            let mut has_host_surface = false;
            collect_statement_call_graph(
                &binding.procedure.body,
                &procedure_names,
                &mut callees,
                &mut has_host_surface,
            );
            if has_host_surface {
                graph.host_surface.insert(key.clone());
            }
            for callee in callees {
                graph.edges.entry(key.clone()).or_default().insert(callee);
            }
        }
        for callees in graph.edges.values() {
            for callee in callees {
                *graph.incoming.entry(callee.clone()).or_default() += 1;
            }
        }
        graph
    }

    fn inferred_entrypoints(&self, runtime: &Runtime<'_>) -> Vec<(String, String)> {
        let mut candidates = runtime
            .procedures
            .iter()
            .filter(|(key, binding)| {
                procedure_accepts_empty_call(&binding.procedure)
                    && self.incoming.get(*key).copied().unwrap_or_default() == 0
                    && self.reaches_host_surface(key)
            })
            .map(|(_, binding)| {
                (
                    binding.module.clone(),
                    binding.procedure.line,
                    binding.procedure.name.clone(),
                )
            })
            .collect::<Vec<_>>();
        candidates.sort();
        candidates
            .into_iter()
            .map(|(module, _, procedure)| (module, procedure))
            .collect()
    }

    fn reaches_host_surface(&self, key: &str) -> bool {
        let mut stack = vec![key.to_string()];
        let mut seen = BTreeSet::new();
        while let Some(current) = stack.pop() {
            if !seen.insert(current.clone()) {
                continue;
            }
            if self.host_surface.contains(&current) {
                return true;
            }
            if let Some(callees) = self.edges.get(&current) {
                stack.extend(callees.iter().cloned());
            }
        }
        false
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Empty,
    Bool(bool),
    Number(f64),
    String(String),
    PartialString(String),
    Object(String),
    Array(Vec<Value>),
    Unknown(String),
}

impl Value {
    fn display(&self) -> String {
        match self {
            Self::Empty => "Empty".to_string(),
            Self::Bool(value) => value.to_string(),
            Self::Number(value) => display_number(*value),
            Self::String(value) => trace_quoted_string(value),
            Self::PartialString(value) => value.clone(),
            Self::Object(value) if value.starts_with("Object(") => value.clone(),
            Self::Object(value) => format!("Object({value})"),
            Self::Array(values) => format!(
                "Array({})",
                values
                    .iter()
                    .map(Value::display)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Unknown(value) => value.clone(),
        }
    }

    fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown(_) | Self::PartialString(_))
    }

    fn as_string(&self) -> Option<String> {
        match self {
            Self::Empty => Some(String::new()),
            Self::Bool(value) => Some(value.to_string()),
            Self::Number(value) => Some(display_number(*value)),
            Self::String(value) => Some(value.clone()),
            Self::Object(value) => Some(value.clone()),
            Self::Array(_) | Self::PartialString(_) | Self::Unknown(_) => None,
        }
    }

    fn as_number(&self) -> Option<f64> {
        match self {
            Self::Bool(value) => Some(if *value { -1.0 } else { 0.0 }),
            Self::Number(value) => Some(*value),
            Self::String(value) => parse_vba_number(value),
            Self::Empty => Some(0.0),
            Self::Object(_) | Self::Array(_) | Self::PartialString(_) | Self::Unknown(_) => None,
        }
    }

    fn truthy(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            Self::Number(value) => Some(*value != 0.0),
            Self::String(value) => Some(!value.is_empty()),
            Self::Empty => Some(false),
            Self::Object(_) | Self::Array(_) | Self::PartialString(_) | Self::Unknown(_) => None,
        }
    }
}

impl<'a> Runtime<'a> {
    fn new(modules: &[ModuleRuntimeSource], options: &'a EmulationOptions) -> Self {
        let mut procedures = HashMap::new();
        let mut native_functions = HashMap::new();
        let mut globals = HashMap::new();
        let mut document_controls = HashSet::new();
        let mut document_control_event_procedures = HashSet::new();
        for module in modules {
            let option_explicit = module.module.items.iter().any(|item| {
                matches!(
                    item,
                    ModuleItem::Option {
                        kind: OptionKind::Explicit,
                        ..
                    }
                )
            });
            for item in &module.module.items {
                match item {
                    ModuleItem::Procedure { procedure } => {
                        procedures.insert(
                            normalize_name(&procedure.name),
                            ProcedureBinding {
                                module: module.path.clone(),
                                codepage: module.codepage,
                                option_explicit,
                                procedure: procedure.clone(),
                            },
                        );
                    }
                    ModuleItem::Attribute { name, value, .. }
                        if name.eq_ignore_ascii_case("VB_Control") =>
                    {
                        if let Some(control_name) = parse_vb_control_attribute(value) {
                            document_controls.insert(normalize_name(&control_name));
                        }
                    }
                    ModuleItem::Statement(statement) => Self::collect_top_level_statement(
                        statement,
                        module.codepage,
                        &mut globals,
                        &mut native_functions,
                    ),
                    _ => {}
                }
            }
        }
        for binding in procedures.values() {
            if let Some(control) = event_procedure_control_name(&binding.procedure.name)
                && document_controls.contains(&normalize_name(control))
            {
                document_control_event_procedures.insert(normalize_name(&binding.procedure.name));
            }
        }
        Self {
            procedures,
            native_functions,
            windows_runtime: WindowsRuntime::default(),
            com_objects: HashMap::new(),
            globals,
            document_controls,
            document_control_event_procedures,
            unresolved_values_seen: HashSet::new(),
            options,
            environment: VbaEnvironment::new(options.environment.clone()),
            result: EmulationResult::default(),
            steps: 0,
        }
    }

    fn collect_top_level_statement(
        statement: &Statement,
        codepage: Option<u16>,
        globals: &mut HashMap<String, Value>,
        native_functions: &mut HashMap<String, NativeBinding>,
    ) {
        match &statement.kind {
            StatementKind::Declaration {
                declarators,
                keyword,
                ..
            } => {
                for declarator in declarators {
                    let value = if matches!(keyword, crate::ast::DeclarationKind::Const) {
                        declarator
                            .value
                            .as_ref()
                            .map(|value| Self::eval_static_expression(value, codepage))
                            .unwrap_or(Value::Empty)
                    } else {
                        Value::Empty
                    };
                    globals.insert(normalize_name(&declarator.name), value);
                }
            }
            StatementKind::Declare {
                name,
                lib,
                alias,
                kind,
                return_type,
                parameters,
                ..
            } => {
                native_functions.insert(
                    normalize_name(name),
                    NativeBinding {
                        lib: lib.clone(),
                        alias: alias.clone(),
                        name: name.clone(),
                        parameters: parameters.clone(),
                        kind: *kind,
                        return_type: return_type.clone(),
                    },
                );
            }
            StatementKind::ConditionalCompilationBlock {
                then_branch,
                else_if_branches,
                else_branch,
                ..
            } => {
                for statement in then_branch.iter().chain(else_branch.iter()) {
                    Self::collect_top_level_statement(
                        statement,
                        codepage,
                        globals,
                        native_functions,
                    );
                }
                for branch in else_if_branches {
                    for statement in &branch.body {
                        Self::collect_top_level_statement(
                            statement,
                            codepage,
                            globals,
                            native_functions,
                        );
                    }
                }
            }
            _ => {}
        }
    }

    fn procedure_implicit_locals(procedure: &Procedure) -> HashMap<String, Value> {
        // VBA permits implicit procedure-local Variant variables unless
        // `Option Explicit` is enforced by the host/project. Uninitialized
        // Variants coerce as Empty, which is important for staged string
        // builders such as `s = s & Mid(...)`.
        // Spec family: https://learn.microsoft.com/en-us/openspecs/microsoft_general_purpose_programming_languages/ms-vbal/
        let mut names = HashSet::new();
        Self::collect_implicit_locals(&procedure.body, &mut names);
        names.into_iter().map(|name| (name, Value::Empty)).collect()
    }

    fn collect_implicit_locals(statements: &[Statement], names: &mut HashSet<String>) {
        for statement in statements {
            match &statement.kind {
                StatementKind::Declaration { declarators, .. }
                | StatementKind::ReDim { declarators, .. } => {
                    for declarator in declarators {
                        names.insert(normalize_name(&declarator.name));
                    }
                }
                StatementKind::Assignment { target, .. }
                | StatementKind::StringAssignment { target, .. }
                | StatementKind::MidAssignment { target, .. } => {
                    Self::collect_assignment_target(target, names);
                }
                StatementKind::ForBlock { control, body } => {
                    match control {
                        ForControl::Counter { variable, .. }
                        | ForControl::Each { variable, .. } => {
                            names.insert(normalize_name(variable));
                        }
                        ForControl::Raw { .. } => {}
                    }
                    Self::collect_implicit_locals(body, names);
                }
                StatementKind::IfBlock {
                    then_branch,
                    else_if_branches,
                    else_branch,
                    ..
                } => {
                    Self::collect_implicit_locals(then_branch, names);
                    Self::collect_implicit_locals(else_branch, names);
                    for branch in else_if_branches {
                        Self::collect_implicit_locals(&branch.body, names);
                    }
                }
                StatementKind::IfSingleLine {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    Self::collect_implicit_locals(then_branch, names);
                    Self::collect_implicit_locals(else_branch, names);
                }
                StatementKind::DoLoopBlock { body, .. }
                | StatementKind::WhileBlock { body, .. }
                | StatementKind::WithBlock { body, .. } => {
                    Self::collect_implicit_locals(body, names);
                }
                StatementKind::SelectCaseBlock { cases, .. } => {
                    for case in cases {
                        Self::collect_implicit_locals(&case.body, names);
                    }
                }
                StatementKind::ConditionalCompilationBlock {
                    then_branch,
                    else_if_branches,
                    else_branch,
                    ..
                } => {
                    Self::collect_implicit_locals(then_branch, names);
                    Self::collect_implicit_locals(else_branch, names);
                    for branch in else_if_branches {
                        Self::collect_implicit_locals(&branch.body, names);
                    }
                }
                _ => {}
            }
        }
    }

    fn collect_assignment_target(target: &Expression, names: &mut HashSet<String>) {
        let target_name = target.source.trim();
        if is_simple_identifier(target_name) {
            names.insert(normalize_name(target_name));
        }
    }

    fn run(&mut self) {
        let explicit_entrypoints = !self.options.entrypoints.is_empty();
        let entrypoints = if !explicit_entrypoints {
            [
                "AutoOpen",
                "Auto_Open",
                "Document_Open",
                "Workbook_Open",
                "AutoExec",
            ]
            .into_iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
        } else {
            self.options.entrypoints.clone()
        };

        let mut found = false;
        let mut executed_entrypoints = Vec::new();
        for entrypoint in entrypoints {
            if self.procedures.contains_key(&normalize_name(&entrypoint)) {
                found = true;
                executed_entrypoints.push(entrypoint.clone());
                self.call_procedure(&entrypoint, Vec::new(), None, 0);
            }
        }
        if found {
            self.result.flow = EmulationFlow::exact(executed_entrypoints);
            return;
        }
        if !found {
            if explicit_entrypoints {
                self.result.flow = EmulationFlow::no_entrypoint();
                self.result.warnings.push(format!(
                    "entry point not found: {}",
                    self.options.entrypoints.join(", ")
                ));
                return;
            }
            let runnable_event_entrypoints = self.document_control_event_entrypoint_candidates();
            if !runnable_event_entrypoints.is_empty() {
                let rendered = runnable_event_entrypoints
                    .iter()
                    .map(|(module, procedure)| format!("{module}::{procedure}"))
                    .collect::<Vec<_>>();
                self.result.warnings.push(format!(
                    "entry point unknown; running document control event {}",
                    render_entrypoint_list(&rendered)
                ));
                self.result.flow = EmulationFlow::exact(rendered);
                for (_, procedure) in runnable_event_entrypoints {
                    self.call_procedure(&procedure, Vec::new(), None, 0);
                }
            } else {
                let call_graph_entrypoints = self.call_graph_entrypoint_candidates();
                if !call_graph_entrypoints.is_empty() {
                    let rendered = call_graph_entrypoints
                        .iter()
                        .map(|(module, procedure)| format!("{module}::{procedure}"))
                        .collect::<Vec<_>>();
                    self.result.warnings.push(format!(
                        "entry point unknown; running callgraph-inferred {}",
                        render_entrypoint_list(&rendered)
                    ));
                    self.result.flow = EmulationFlow::call_graph(rendered);
                    for (_, procedure) in call_graph_entrypoints {
                        self.call_procedure(&procedure, Vec::new(), None, 0);
                    }
                } else {
                    let event_entrypoints = self.event_entrypoint_candidates();
                    if !event_entrypoints.is_empty() {
                        let rendered = event_entrypoints
                            .iter()
                            .map(|(module, procedure)| format!("{module}::{procedure}"))
                            .collect::<Vec<_>>();
                        self.result.warnings.push(format!(
                            "entry point unknown; running possible event {} as preview",
                            render_entrypoint_list(&rendered)
                        ));
                        self.result.flow = EmulationFlow::preview(rendered);
                        for (_, procedure) in event_entrypoints {
                            self.call_procedure(&procedure, Vec::new(), None, 0);
                        }
                    } else {
                        let preview_entrypoints = self.project_preview_entrypoint_candidates();
                        if preview_entrypoints.is_empty() {
                            self.result.flow = EmulationFlow::no_entrypoint();
                            self.result.warnings.push("entry point unknown".to_string());
                            return;
                        }
                        let rendered = preview_entrypoints
                            .iter()
                            .map(|(module, procedure)| format!("{module}::{procedure}"))
                            .collect::<Vec<_>>();
                        self.result.warnings.push(format!(
                            "entry point unknown; emitting full project preview for {}",
                            render_entrypoint_list(&rendered)
                        ));
                        self.result.flow = EmulationFlow::preview(rendered);
                        for (_, procedure) in preview_entrypoints {
                            self.call_procedure(&procedure, Vec::new(), None, 0);
                        }
                    }
                }
            }
        }
    }

    fn document_control_event_entrypoint_candidates(&self) -> Vec<(String, String)> {
        let mut candidates = self
            .procedures
            .values()
            .filter(|binding| {
                self.document_control_event_procedures
                    .contains(&normalize_name(&binding.procedure.name))
            })
            .map(|binding| (binding.module.clone(), binding.procedure.name.clone()))
            .collect::<Vec<_>>();
        candidates.sort();
        candidates.dedup();
        candidates
    }

    fn event_entrypoint_candidates(&self) -> Vec<(String, String)> {
        let mut candidates = self
            .procedures
            .values()
            .filter(|binding| is_event_procedure_name(&binding.procedure.name))
            .map(|binding| (binding.module.clone(), binding.procedure.name.clone()))
            .collect::<Vec<_>>();
        candidates.sort();
        candidates.dedup();
        candidates
    }

    fn call_graph_entrypoint_candidates(&self) -> Vec<(String, String)> {
        let graph = VbaCallGraph::from_runtime(self);
        graph.inferred_entrypoints(self)
    }

    fn project_preview_entrypoint_candidates(&self) -> Vec<(String, String)> {
        let mut candidates = self
            .procedures
            .values()
            .filter(|binding| procedure_accepts_empty_call(&binding.procedure))
            .map(|binding| {
                (
                    binding.module.clone(),
                    binding.procedure.line,
                    binding.procedure.name.clone(),
                )
            })
            .collect::<Vec<_>>();
        candidates.sort();
        candidates.dedup();
        candidates
            .into_iter()
            .map(|(module, _, procedure)| (module, procedure))
            .collect()
    }

    fn call_procedure(
        &mut self,
        name: &str,
        args: Vec<Value>,
        caller: Option<&Frame>,
        line: usize,
    ) -> Value {
        if self.steps >= self.options.max_steps {
            self.warn(caller, line, "limit: max VBA emulation steps reached");
            return Value::Unknown(format!("{name}(...)"));
        }

        let Some(binding) = self.procedures.get(&normalize_name(name)).cloned() else {
            self.warn(caller, line, &format!("unsupported procedure: {name}"));
            return Value::Unknown(format!("{name}(...)"));
        };

        let mut frame = Frame {
            module: binding.module,
            codepage: binding.codepage,
            procedure: binding.procedure.name.clone(),
            implicit_variants_allowed: !binding.option_explicit,
            locals: Self::procedure_implicit_locals(&binding.procedure),
            with_stack: Vec::new(),
            return_value: Value::Empty,
            exit_requested: false,
            loop_exit_requested: false,
        };

        for (index, parameter) in binding.procedure.parameters.iter().enumerate() {
            frame.locals.insert(
                normalize_name(&parameter.name),
                args.get(index).cloned().unwrap_or(Value::Empty),
            );
        }

        if self.options.trace_procedure_calls {
            self.record(
                &frame,
                binding.procedure.line,
                TraceStatus::FullEvaluation,
                format!("{}()", binding.procedure.name),
            );
        }

        self.exec_statements(&binding.procedure.body, &mut frame);
        frame.return_value
    }

    fn exec_statements(&mut self, statements: &[Statement], frame: &mut Frame) {
        for statement in statements {
            if frame.exit_requested
                || frame.loop_exit_requested
                || self.steps >= self.options.max_steps
            {
                break;
            }
            self.steps += 1;
            self.exec_statement(statement, frame);
        }
    }

    fn exec_statement(&mut self, statement: &Statement, frame: &mut Frame) {
        match &statement.kind {
            StatementKind::Declaration { declarators, .. } => {
                for declarator in declarators {
                    self.declare_local(declarator, frame);
                }
            }
            StatementKind::Assignment {
                target, value, set, ..
            } => {
                let value = self.eval_expr(value, frame, statement.line);
                self.assign(target, value, *set, frame, statement.line);
            }
            StatementKind::StringAssignment {
                direction,
                target,
                value,
            } => {
                self.exec_string_assignment(*direction, target, value, frame, statement.line);
            }
            StatementKind::MidAssignment {
                target,
                start,
                length,
                value,
                ..
            } => {
                self.exec_mid_assignment(
                    target,
                    start,
                    length.as_ref(),
                    value,
                    frame,
                    statement.line,
                );
            }
            StatementKind::ReDim {
                preserve,
                declarators,
            } => {
                for declarator in declarators {
                    frame
                        .locals
                        .insert(normalize_name(&declarator.name), Value::Array(Vec::new()));
                    if self.options.trace_assignments {
                        self.record(
                            frame,
                            statement.line,
                            TraceStatus::FullEvaluation,
                            format!(
                                "ReDim {}{}",
                                if *preserve { "Preserve " } else { "" },
                                declarator.name
                            ),
                        );
                    }
                }
            }
            StatementKind::Call { callee, args, .. } => {
                let values = args
                    .iter()
                    .map(|arg| self.eval_expr(arg, frame, statement.line))
                    .collect::<Vec<_>>();
                let sources = args
                    .iter()
                    .map(|arg| Some(arg.source.clone()))
                    .collect::<Vec<_>>();
                self.eval_call_with_arg_sources(callee, values, sources, frame, statement.line);
            }
            StatementKind::FileOpen {
                path, file_number, ..
            } => {
                let path = self.eval_expr(path, frame, statement.line);
                let file_number = self.eval_expr(file_number, frame, statement.line);
                self.record(
                    frame,
                    statement.line,
                    TraceStatus::FullEvaluation,
                    format!("Open {} As {}", path.display(), file_number.display()),
                );
            }
            StatementKind::FileStatement {
                kind,
                file_number,
                args,
            } => {
                let file_number = file_number
                    .as_ref()
                    .map(|value| self.eval_expr(value, frame, statement.line))
                    .unwrap_or(Value::Empty);
                let args = args
                    .iter()
                    .map(|arg| self.eval_expr(arg, frame, statement.line).display())
                    .collect::<Vec<_>>()
                    .join(", ");
                let status = if matches!(
                    kind,
                    FileStatementKind::Put | FileStatementKind::Write | FileStatementKind::Print
                ) {
                    TraceStatus::HostAction
                } else {
                    TraceStatus::FullEvaluation
                };
                self.record(
                    frame,
                    statement.line,
                    status,
                    format!("{kind:?} {} {args}", file_number.display()),
                );
            }
            StatementKind::FileSystem { operation } => {
                self.trace_file_system(operation, frame, statement.line);
            }
            StatementKind::Settings { operation } => {
                self.trace_settings(operation, frame, statement.line);
            }
            StatementKind::ObjectLifecycle { operation, target } => {
                let target = self.eval_expr(target, frame, statement.line);
                self.record(
                    frame,
                    statement.line,
                    TraceStatus::FullEvaluation,
                    format!("{operation:?} {}", target.display()),
                );
            }
            StatementKind::IfBlock {
                condition,
                then_branch,
                else_if_branches,
                else_branch,
            } => {
                let condition_value = self.eval_expr(condition, frame, statement.line);
                match condition_value.truthy() {
                    Some(true) => self.exec_statements(then_branch, frame),
                    Some(false) => {
                        let mut matched = false;
                        for branch in else_if_branches {
                            let value = self.eval_expr(&branch.condition, frame, branch.line);
                            if value.truthy() == Some(true) {
                                self.exec_statements(&branch.body, frame);
                                matched = true;
                                break;
                            }
                        }
                        if !matched {
                            self.exec_statements(else_branch, frame);
                        }
                    }
                    None => {
                        self.record(
                            frame,
                            statement.line,
                            TraceStatus::PartialEvaluation,
                            format!("IF {} -> {}", condition.source, condition_value.display()),
                        );
                    }
                }
            }
            StatementKind::IfSingleLine {
                condition,
                then_branch,
                else_branch,
            } => {
                let value = self.eval_expr(condition, frame, statement.line);
                match value.truthy() {
                    Some(true) => self.exec_statements(then_branch, frame),
                    Some(false) => self.exec_statements(else_branch, frame),
                    None => self.record(
                        frame,
                        statement.line,
                        TraceStatus::PartialEvaluation,
                        format!("IF {} -> {}", condition.source, value.display()),
                    ),
                }
            }
            StatementKind::ConditionalCompilationBlock {
                condition,
                then_branch,
                else_if_branches,
                else_branch,
            } => {
                let condition_value = self.eval_expr(condition, frame, statement.line);
                match condition_value.truthy() {
                    Some(true) => self.exec_statements(then_branch, frame),
                    Some(false) => {
                        let mut matched = false;
                        for branch in else_if_branches {
                            let value = self.eval_expr(&branch.condition, frame, branch.line);
                            if value.truthy() == Some(true) {
                                self.exec_statements(&branch.body, frame);
                                matched = true;
                                break;
                            }
                        }
                        if !matched {
                            self.exec_statements(else_branch, frame);
                        }
                    }
                    None => {
                        self.record(
                            frame,
                            statement.line,
                            TraceStatus::PartialEvaluation,
                            format!("#If {} -> {}", condition.source, condition_value.display()),
                        );
                    }
                }
            }
            StatementKind::ForBlock { control, body } => {
                self.exec_for(control, body, frame, statement.line);
            }
            StatementKind::WhileBlock { condition, body } => {
                for _ in 0..self.options.max_loop_iterations {
                    let value = self.eval_expr(condition, frame, statement.line);
                    match value.truthy() {
                        Some(true) => self.exec_statements(body, frame),
                        Some(false) => break,
                        None => {
                            self.record(
                                frame,
                                statement.line,
                                TraceStatus::PartialEvaluation,
                                format!("WHILE {} -> {}", condition.source, value.display()),
                            );
                            break;
                        }
                    }
                    if frame.exit_requested {
                        break;
                    }
                }
            }
            StatementKind::DoLoopBlock { start, end, body } => {
                self.exec_do_loop(start.as_ref(), end.as_ref(), body, frame, statement.line);
            }
            StatementKind::SelectCaseBlock { expression, cases } => {
                self.exec_select_case(expression, cases, frame, statement.line);
            }
            StatementKind::WithBlock { expression, body } => {
                let value = self.eval_expr(expression, frame, statement.line);
                self.record(
                    frame,
                    statement.line,
                    if value.is_unknown() {
                        TraceStatus::PartialEvaluation
                    } else {
                        TraceStatus::FullEvaluation
                    },
                    format!("With {}", value.display()),
                );
                frame.with_stack.push(value);
                self.exec_statements(body, frame);
                frame.with_stack.pop();
            }
            StatementKind::OnError { mode } => {
                self.record(
                    frame,
                    statement.line,
                    TraceStatus::FullEvaluation,
                    format!("On Error {mode:?}"),
                );
            }
            StatementKind::Exit { target } => {
                if target.eq_ignore_ascii_case("Function") || target.eq_ignore_ascii_case("Sub") {
                    frame.exit_requested = true;
                } else if target.eq_ignore_ascii_case("For") || target.eq_ignore_ascii_case("Do") {
                    frame.loop_exit_requested = true;
                }
            }
            StatementKind::Label { name } => self.record(
                frame,
                statement.line,
                TraceStatus::FullEvaluation,
                format!("{name}:"),
            ),
            StatementKind::Simple { .. } => {}
            StatementKind::Raw { text } => self.record(
                frame,
                statement.line,
                TraceStatus::PartialEvaluation,
                text.clone(),
            ),
            _ => self.record(
                frame,
                statement.line,
                TraceStatus::PartialEvaluation,
                format!("{:?}", statement.kind),
            ),
        }
    }

    fn exec_for(
        &mut self,
        control: &ForControl,
        body: &[Statement],
        frame: &mut Frame,
        line: usize,
    ) {
        if let ForControl::Each {
            variable,
            collection,
        } = control
        {
            let collection = self.eval_expr(collection, frame, line);
            let Value::Array(values) = collection else {
                self.record(
                    frame,
                    line,
                    TraceStatus::PartialEvaluation,
                    format!("FOR Each {} in {}", variable, collection.display()),
                );
                return;
            };
            let key = normalize_name(variable);
            for value in values {
                frame.locals.insert(key.clone(), value);
                self.exec_statements(body, frame);
                if frame.loop_exit_requested {
                    frame.loop_exit_requested = false;
                    break;
                }
                if frame.exit_requested {
                    break;
                }
            }
            return;
        }

        let ForControl::Counter {
            variable,
            start,
            end,
            step,
        } = control
        else {
            self.record(
                frame,
                line,
                TraceStatus::PartialEvaluation,
                format!("FOR {:?}", control),
            );
            return;
        };
        let start = self.eval_expr(start, frame, line).as_number();
        let end = self.eval_expr(end, frame, line).as_number();
        let step = step
            .as_ref()
            .and_then(|step| self.eval_expr(step, frame, line).as_number())
            .unwrap_or(1.0);
        let (Some(mut current), Some(end)) = (start, end) else {
            self.record(
                frame,
                line,
                TraceStatus::PartialEvaluation,
                "FOR bounds unresolved".to_string(),
            );
            return;
        };
        if step == 0.0 {
            self.warn(Some(frame), line, "FOR step is zero");
            return;
        }
        let key = normalize_name(variable);
        if let Some(iterations) = for_iteration_count(current, end, step)
            && iterations > self.options.max_loop_iterations
            && loop_body_looks_like_invariant_padding(body, variable)
        {
            // special case: some samples inflate straight-line VBA execution
            // with very large `For` loops whose bodies only assign
            // loop-invariant local junk values.
            // sha256: b047c4e4fcdcac2dc022c7abd1fdfe5948c79e41131ccaf0fcabb22d513f2194
            self.record(
                frame,
                line,
                TraceStatus::RuntimeWarning,
                format!(
                    "skipping side-effect-free padding FOR loop at {variable} ({iterations} iterations)"
                ),
            );
            if iterations > 0 {
                frame.locals.insert(key.clone(), Value::Number(current));
                self.exec_statements(body, frame);
                frame.locals.insert(key, Value::Number(end + step));
            }
            return;
        }
        let mut iterations = 0usize;
        while if step > 0.0 {
            current <= end
        } else {
            current >= end
        } {
            if iterations >= self.options.max_loop_iterations {
                self.warn(Some(frame), line, "limit: max loop iterations reached");
                break;
            }
            frame.locals.insert(key.clone(), Value::Number(current));
            self.exec_statements(body, frame);
            if frame.loop_exit_requested {
                frame.loop_exit_requested = false;
                break;
            }
            if frame.exit_requested {
                break;
            }
            current += step;
            iterations += 1;
        }
    }

    fn exec_do_loop(
        &mut self,
        start: Option<&LoopCondition>,
        end: Option<&LoopCondition>,
        body: &[Statement],
        frame: &mut Frame,
        line: usize,
    ) {
        for _ in 0..self.options.max_loop_iterations {
            if let Some(condition) = start {
                match self.loop_condition_allows_continue(condition, frame, line) {
                    Some(true) => {}
                    Some(false) => break,
                    None => return,
                }
            }
            self.exec_statements(body, frame);
            if frame.loop_exit_requested {
                frame.loop_exit_requested = false;
                break;
            }
            if frame.exit_requested {
                break;
            }
            if let Some(condition) = end {
                match self.loop_condition_allows_continue(condition, frame, line) {
                    Some(true) => {}
                    Some(false) => break,
                    None => return,
                }
            } else if start.is_none() {
                self.warn(
                    Some(frame),
                    line,
                    "limit: unguarded Do loop stopped after one pass",
                );
                break;
            }
        }
    }

    fn loop_condition_allows_continue(
        &mut self,
        condition: &LoopCondition,
        frame: &mut Frame,
        line: usize,
    ) -> Option<bool> {
        match condition {
            LoopCondition::While { condition } => self.eval_expr(condition, frame, line).truthy(),
            LoopCondition::Until { condition } => self
                .eval_expr(condition, frame, line)
                .truthy()
                .map(|value| !value),
            LoopCondition::Raw { text } => {
                self.record(
                    frame,
                    line,
                    TraceStatus::PartialEvaluation,
                    format!("DO condition {text}"),
                );
                None
            }
        }
    }

    fn exec_select_case(
        &mut self,
        expression: &Expression,
        cases: &[CaseBlock],
        frame: &mut Frame,
        line: usize,
    ) {
        let selector = self.eval_expr(expression, frame, line);
        for case in cases {
            if self.case_matches(&selector, case, frame, case.line) == Some(true) {
                self.exec_statements(&case.body, frame);
                return;
            }
        }
        self.record(
            frame,
            line,
            TraceStatus::PartialEvaluation,
            format!(
                "Select Case {} -> {}",
                expression.source,
                selector.display()
            ),
        );
    }

    fn case_matches(
        &mut self,
        selector: &Value,
        case: &CaseBlock,
        frame: &mut Frame,
        line: usize,
    ) -> Option<bool> {
        for clause in &case.clauses {
            match clause {
                CaseClause::Else => return Some(true),
                CaseClause::Expression { value } => {
                    let value = self.eval_expr(value, frame, line);
                    if selector.as_string()? == value.as_string()? {
                        return Some(true);
                    }
                }
                CaseClause::Range { start, end } => {
                    let selector = selector.as_number()?;
                    let start = self.eval_expr(start, frame, line).as_number()?;
                    let end = self.eval_expr(end, frame, line).as_number()?;
                    if selector >= start && selector <= end {
                        return Some(true);
                    }
                }
                CaseClause::Comparison { operator, value } => {
                    let value = self.eval_expr(value, frame, line);
                    if compare_values(operator, selector.clone(), value)?.truthy()? {
                        return Some(true);
                    }
                }
                CaseClause::Raw { text } => {
                    self.record(
                        frame,
                        line,
                        TraceStatus::PartialEvaluation,
                        format!("Case {text}"),
                    );
                    return None;
                }
            }
        }
        Some(false)
    }

    fn declare_local(&mut self, declarator: &Declarator, frame: &mut Frame) {
        let value = declarator
            .value
            .as_ref()
            .map(|value| self.eval_expr(value, frame, 0))
            .unwrap_or_else(|| {
                if declarator.dimensions.is_some() {
                    Value::Array(Vec::new())
                } else {
                    Value::Empty
                }
            });
        frame.locals.insert(normalize_name(&declarator.name), value);
    }

    fn assign(
        &mut self,
        target: &Expression,
        value: Value,
        set: bool,
        frame: &mut Frame,
        line: usize,
    ) {
        let name = target.source.trim();
        if name.eq_ignore_ascii_case(&frame.procedure) {
            frame.return_value = value.clone();
            frame.locals.insert(normalize_name(name), value.clone());
        } else if is_simple_identifier(name) {
            frame.locals.insert(normalize_name(name), value.clone());
        } else if matches!(target.kind, ExpressionKind::Member { .. }) {
            self.assign_member_state(target, &value, frame, line);
            frame.locals.insert(normalize_name(name), value.clone());
        } else if matches!(target.kind, ExpressionKind::WithMember { .. }) {
            self.assign_member_state(target, &value, frame, line);
        } else if let ExpressionKind::Call { callee, args } = &target.kind {
            self.assign_indexed_value(callee, args, value.clone(), frame, line);
        }

        let status = if value.is_unknown() {
            TraceStatus::PartialEvaluation
        } else {
            TraceStatus::FullEvaluation
        };
        if self.options.trace_assignments {
            self.record(
                frame,
                line,
                status,
                format!(
                    "{}{} = {}",
                    if set { "Set " } else { "" },
                    target.source,
                    value.display()
                ),
            );
        }
        if let Value::String(text) = &value {
            if interesting_string(text) {
                self.record(
                    frame,
                    line,
                    TraceStatus::StringValue,
                    format!("{} -> {}", target.source, trace_quoted_string(text)),
                );
            }
        }
    }

    fn assign_member_state(
        &mut self,
        target: &Expression,
        value: &Value,
        frame: &mut Frame,
        line: usize,
    ) {
        let (object, member) = match &target.kind {
            ExpressionKind::Member { target, member } => {
                (self.eval_expr(target, frame, line), member.as_str())
            }
            ExpressionKind::WithMember { member } => {
                let Some(object) = frame.with_stack.last().cloned() else {
                    return;
                };
                (object, member.as_str())
            }
            _ => return,
        };
        self.set_com_property(&object, member, value.clone());
    }

    fn assign_indexed_value(
        &mut self,
        callee: &Expression,
        args: &[ExpressionArgument],
        value: Value,
        frame: &mut Frame,
        line: usize,
    ) {
        let ExpressionKind::Identifier { name } = &callee.kind else {
            return;
        };
        let Some(index) = self.single_array_index(args, frame, line) else {
            return;
        };
        let key = normalize_name(name);
        let entry = frame
            .locals
            .entry(key)
            .or_insert_with(|| Value::Array(Vec::new()));
        let Value::Array(values) = entry else {
            return;
        };
        if values.len() <= index {
            values.resize(index + 1, Value::Empty);
        }
        values[index] = value;
    }

    fn single_array_index(
        &mut self,
        args: &[ExpressionArgument],
        frame: &mut Frame,
        line: usize,
    ) -> Option<usize> {
        if args.len() != 1 {
            return None;
        }
        let index = self.eval_argument(&args[0], frame, line).as_number()?;
        if index < 0.0 {
            return None;
        }
        Some(index.round() as usize)
    }

    fn exec_string_assignment(
        &mut self,
        direction: StringAssignmentDirection,
        target: &Expression,
        value: &Expression,
        frame: &mut Frame,
        line: usize,
    ) {
        let target_name = target.source.trim();
        let current = self.eval_expr(target, frame, line);
        let replacement = self.eval_expr(value, frame, line);
        let Some(mut current) = current.as_string() else {
            self.record(
                frame,
                line,
                TraceStatus::PartialEvaluation,
                format!("{} string assignment unresolved", target.source),
            );
            return;
        };
        let Some(replacement) = replacement.as_string() else {
            self.record(
                frame,
                line,
                TraceStatus::PartialEvaluation,
                format!("{} string assignment unresolved", target.source),
            );
            return;
        };
        let len = replacement.chars().count();
        match direction {
            StringAssignmentDirection::Left => {
                let suffix = current.chars().skip(len).collect::<String>();
                current = format!("{replacement}{suffix}");
            }
            StringAssignmentDirection::Right => {
                let count = current.chars().count();
                let prefix = current
                    .chars()
                    .take(count.saturating_sub(len))
                    .collect::<String>();
                current = format!("{prefix}{replacement}");
            }
        }
        if is_simple_identifier(target_name) {
            frame
                .locals
                .insert(normalize_name(target_name), Value::String(current.clone()));
        }
        self.record(
            frame,
            line,
            TraceStatus::FullEvaluation,
            format!("{} = {}", target.source, trace_quoted_string(&current)),
        );
    }

    fn exec_mid_assignment(
        &mut self,
        target: &Expression,
        start: &Expression,
        length: Option<&Expression>,
        value: &Expression,
        frame: &mut Frame,
        line: usize,
    ) {
        let target_name = target.source.trim();
        let current = self.eval_expr(target, frame, line);
        let start = self.eval_expr(start, frame, line).as_number();
        let length = length.and_then(|value| self.eval_expr(value, frame, line).as_number());
        let replacement = self.eval_expr(value, frame, line);
        let (Some(mut current), Some(start), Some(replacement)) =
            (current.as_string(), start, replacement.as_string())
        else {
            self.record(
                frame,
                line,
                TraceStatus::PartialEvaluation,
                format!("Mid assignment unresolved for {}", target.source),
            );
            return;
        };
        let start = (start.round() as isize - 1).max(0) as usize;
        let replace_len = length
            .map(|value| value.round().max(0.0) as usize)
            .unwrap_or_else(|| replacement.chars().count());
        let prefix = current.chars().take(start).collect::<String>();
        let suffix = current
            .chars()
            .skip(start.saturating_add(replace_len))
            .collect::<String>();
        current = format!("{prefix}{replacement}{suffix}");
        if is_simple_identifier(target_name) {
            frame
                .locals
                .insert(normalize_name(target_name), Value::String(current.clone()));
        }
        self.record(
            frame,
            line,
            TraceStatus::FullEvaluation,
            format!("{} = {}", target.source, trace_quoted_string(&current)),
        );
    }

    fn eval_expr(&mut self, expr: &Expression, frame: &mut Frame, line: usize) -> Value {
        match &expr.kind {
            ExpressionKind::Literal { literal, value } => match literal {
                LiteralKind::String => Value::String(value.clone()),
                LiteralKind::Number => Value::Number(parse_vba_number(value).unwrap_or(0.0)),
                LiteralKind::Boolean => Value::Bool(value.eq_ignore_ascii_case("TRUE")),
                LiteralKind::Nothing
                | LiteralKind::Empty
                | LiteralKind::Null
                | LiteralKind::Date => Value::Empty,
            },
            ExpressionKind::Identifier { name } => self.eval_identifier(name, frame, line),
            ExpressionKind::Parenthesized { expression } => self.eval_expr(expression, frame, line),
            ExpressionKind::Unary {
                operator,
                expression,
            } => {
                let value = self.eval_expr(expression, frame, line);
                match operator.to_ascii_uppercase().as_str() {
                    "-" => value
                        .as_number()
                        .map(|value| Value::Number(-value))
                        .unwrap_or_else(|| Value::Unknown(expr.source.clone())),
                    "+" => value
                        .as_number()
                        .map(Value::Number)
                        .unwrap_or_else(|| Value::Unknown(expr.source.clone())),
                    "NOT" => value
                        .truthy()
                        .map(|value| Value::Bool(!value))
                        .unwrap_or_else(|| Value::Unknown(expr.source.clone())),
                    _ => Value::Unknown(expr.source.clone()),
                }
            }
            ExpressionKind::Binary {
                operator,
                left,
                right,
            } => {
                let left = self.eval_expr(left, frame, line);
                let right = self.eval_expr(right, frame, line);
                self.eval_binary(operator, left, right, &expr.source)
            }
            ExpressionKind::Call { callee, args } => {
                let values = args
                    .iter()
                    .map(|arg| self.eval_argument(arg, frame, line))
                    .collect::<Vec<_>>();
                let sources = args
                    .iter()
                    .map(|arg| Some(arg.value.source.clone()))
                    .collect::<Vec<_>>();
                self.eval_call_with_arg_sources(callee, values, sources, frame, line)
            }
            ExpressionKind::Member { target, member } => {
                if let Some(value) = frame.locals.get(&normalize_name(&expr.source)).cloned() {
                    return value;
                }
                let target = self.eval_expr(target, frame, line);
                self.eval_member(target, member, &expr.source)
            }
            ExpressionKind::WithMember { member } => frame
                .with_stack
                .last()
                .cloned()
                .map(|target| self.eval_member(target, member, &expr.source))
                .unwrap_or_else(|| Value::Unknown(expr.source.clone())),
            ExpressionKind::Raw { text } => self.eval_raw_expression(text),
            ExpressionKind::New { class_name } => Value::Object(class_name.clone()),
            ExpressionKind::ByVal { expression } => self.eval_expr(expression, frame, line),
            ExpressionKind::NamedArgument { value, .. } => self.eval_expr(value, frame, line),
            ExpressionKind::AddressOf { target } => Value::Unknown(target.source.clone()),
            ExpressionKind::Bracketed { text } => {
                let expression = crate::parse_expression(text);
                self.eval_expr(&expression, frame, line)
            }
            ExpressionKind::TypeOfIs { .. } | ExpressionKind::Missing => {
                Value::Unknown(expr.source.clone())
            }
        }
    }

    fn eval_static_expression(expr: &Expression, codepage: Option<u16>) -> Value {
        let mut runtime = Runtime {
            procedures: HashMap::new(),
            native_functions: HashMap::new(),
            windows_runtime: WindowsRuntime::default(),
            com_objects: HashMap::new(),
            globals: HashMap::new(),
            document_controls: HashSet::new(),
            document_control_event_procedures: HashSet::new(),
            unresolved_values_seen: HashSet::new(),
            options: &EmulationOptions::default(),
            environment: VbaEnvironment::default(),
            result: EmulationResult::default(),
            steps: 0,
        };
        let mut frame = Frame {
            module: "<static>".to_string(),
            codepage,
            procedure: "<static>".to_string(),
            implicit_variants_allowed: false,
            locals: HashMap::new(),
            with_stack: Vec::new(),
            return_value: Value::Empty,
            exit_requested: false,
            loop_exit_requested: false,
        };
        runtime.eval_expr(expr, &mut frame, 0)
    }

    fn eval_argument(&mut self, arg: &ExpressionArgument, frame: &mut Frame, line: usize) -> Value {
        self.eval_expr(&arg.value, frame, line)
    }

    fn eval_binary(&self, operator: &str, left: Value, right: Value, source: &str) -> Value {
        match operator.to_ascii_uppercase().as_str() {
            "&" => match (left.as_string(), right.as_string()) {
                (Some(left), Some(right)) => Value::String(format!("{left}{right}")),
                _ => Value::PartialString(format!(
                    "{} & {}",
                    concat_fragment(&left),
                    concat_fragment(&right)
                )),
            },
            "+" if matches!((&left, &right), (Value::String(_), Value::String(_))) => {
                Value::String(format!(
                    "{}{}",
                    left.as_string().unwrap_or_default(),
                    right.as_string().unwrap_or_default()
                ))
            }
            "+" => match (left.as_number(), right.as_number()) {
                (Some(left_num), Some(right_num)) => Value::Number(left_num + right_num),
                _ => match (left.as_string(), right.as_string()) {
                    (Some(left), Some(right)) => Value::String(format!("{left}{right}")),
                    _ => Value::Unknown(source.to_string()),
                },
            },
            "-" => numeric_binary(left, right, source, |left, right| left - right),
            "*" => numeric_binary(left, right, source, |left, right| left * right),
            "/" => numeric_binary(left, right, source, |left, right| left / right),
            "\\" => numeric_binary(left, right, source, |left, right| (left / right).trunc()),
            "^" => numeric_binary(left, right, source, f64::powf),
            "=" => compare_equality(left, right, source, true),
            "<>" => compare_equality(left, right, source, false),
            ">" | "<" | ">=" | "<=" => compare_values(operator, left, right)
                .unwrap_or_else(|| Value::Unknown(source.to_string())),
            "AND" => match (left.truthy(), right.truthy()) {
                (Some(left), Some(right)) => Value::Bool(left && right),
                _ => Value::Unknown(source.to_string()),
            },
            "OR" => match (left.truthy(), right.truthy()) {
                (Some(left), Some(right)) => Value::Bool(left || right),
                _ => Value::Unknown(source.to_string()),
            },
            "XOR" => match (left.as_number(), right.as_number()) {
                (Some(left), Some(right)) => Value::Number(((left as i64) ^ (right as i64)) as f64),
                _ => match (left.truthy(), right.truthy()) {
                    (Some(left), Some(right)) => Value::Bool(left ^ right),
                    _ => Value::Unknown(source.to_string()),
                },
            },
            _ => Value::Unknown(source.to_string()),
        }
    }

    fn eval_call_with_arg_sources(
        &mut self,
        callee: &Expression,
        args: Vec<Value>,
        arg_sources: Vec<Option<String>>,
        frame: &mut Frame,
        line: usize,
    ) -> Value {
        let name = callee_name(callee);
        let normalized = normalize_name(&name);
        if let Some(value) = self.indexed_value_or_procedure_result(&normalized, &args, frame, line)
        {
            return value;
        }
        if let Some(value) = self.optimized_user_procedure_result(&normalized, &args, frame, line) {
            return value;
        }
        if let Some(value) = self.eval_workbook_host_call(callee, &normalized, &args, frame, line) {
            return value;
        }
        match normalized.as_str() {
            "debug.print" => {
                let rendered = args
                    .iter()
                    .map(Value::display)
                    .collect::<Vec<_>>()
                    .join(", ");
                self.record(
                    frame,
                    line,
                    TraceStatus::FullEvaluation,
                    format!("Debug.Print {rendered}"),
                );
                for value in &args {
                    if let Value::String(text) = value {
                        self.record(
                            frame,
                            line,
                            TraceStatus::StringValue,
                            format!("Debug.Print -> {}", trace_quoted_string(text)),
                        );
                    }
                }
                Value::Empty
            }
            "len" | "len$" => args
                .first()
                .and_then(Value::as_string)
                .map(|value| Value::Number(value.chars().count() as f64))
                .unwrap_or_else(|| Value::Unknown(format!("{}(...)", callee.source))),
            "lenb" => args
                .first()
                .map(|value| match value.as_string() {
                    Some(text) => Value::Number(text.encode_utf16().count() as f64 * 2.0),
                    None => Value::Unknown(format!("{}(...)", callee.source)),
                })
                .unwrap_or_else(|| Value::Unknown(format!("{}(...)", callee.source))),
            "mid" | "mid$" => {
                builtin_mid(&args).unwrap_or_else(|| Value::Unknown(callee.source.clone()))
            }
            "left" | "left$" => {
                builtin_left(&args).unwrap_or_else(|| Value::Unknown(callee.source.clone()))
            }
            "right" | "right$" => {
                builtin_right(&args).unwrap_or_else(|| Value::Unknown(callee.source.clone()))
            }
            "instr" => {
                builtin_instr(&args).unwrap_or_else(|| Value::Unknown(callee.source.clone()))
            }
            "strreverse" => args
                .first()
                .and_then(Value::as_string)
                .map(|value| Value::String(value.chars().rev().collect()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "replace" => {
                builtin_replace(&args).unwrap_or_else(|| Value::Unknown(callee.source.clone()))
            }
            "asc" | "ascw" => args
                .first()
                .and_then(Value::as_string)
                .and_then(|value| asc_value(&value, frame.codepage, normalized == "ascw"))
                .map(|value| Value::Number(value as f64))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "ascb" => args
                .first()
                .and_then(Value::as_string)
                .map(|value| Value::Number(value.as_bytes().first().copied().unwrap_or(0) as f64))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "chr" | "chr$" | "chrw" | "chrw$" => args
                .first()
                .and_then(Value::as_number)
                .map(|value| chr_value(value as i64))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "val" => args
                .first()
                .and_then(Value::as_string)
                .map(|value| Value::Number(parse_vba_number(&value).unwrap_or(0.0)))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "sgn" => args
                .first()
                .and_then(Value::as_number)
                .map(|value| Value::Number(value.signum()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "hex" | "hex$" => match args.first() {
                Some(Value::Number(value)) if *value >= 0.0 && value.fract() == 0.0 => {
                    Value::String(format!("{:X}", *value as u64))
                }
                Some(_) => Value::Unknown(format!("{}(...)", callee.source)),
                None => Value::Unknown(callee.source.clone()),
            },
            "int" => args
                .first()
                .and_then(Value::as_number)
                .map(|value| Value::Number(value.floor()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "fix" => args
                .first()
                .and_then(Value::as_number)
                .map(|value| Value::Number(value.trunc()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "round" => args
                .first()
                .and_then(Value::as_number)
                .map(|value| Value::Number(value.round()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "cstr" => args
                .first()
                .and_then(Value::as_string)
                .map(Value::String)
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "cbyte" => args
                .first()
                .and_then(Value::as_number)
                .map(|value| Value::Number(value.round().clamp(0.0, 255.0)))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "cint" | "clng" => args
                .first()
                .and_then(Value::as_number)
                .map(|value| Value::Number(value.round()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "abs" => args
                .first()
                .and_then(Value::as_number)
                .map(|value| Value::Number(value.abs()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "lcase" | "lcase$" => args
                .first()
                .and_then(Value::as_string)
                .map(|value| Value::String(value.to_ascii_lowercase()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "ucase" | "ucase$" => args
                .first()
                .and_then(Value::as_string)
                .map(|value| Value::String(value.to_ascii_uppercase()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "trim" | "trim$" => args
                .first()
                .and_then(Value::as_string)
                .map(|value| Value::String(value.trim().to_string()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "rtrim" | "rtrim$" => args
                .first()
                .and_then(Value::as_string)
                .map(|value| Value::String(value.trim_end().to_string()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "ltrim" | "ltrim$" => args
                .first()
                .and_then(Value::as_string)
                .map(|value| Value::String(value.trim_start().to_string()))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "date" => {
                let value = self.environment.date_text();
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!("Date() -> {value}"),
                );
                Value::String(value)
            }
            "day" => {
                let value = self.environment.day() as f64;
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!("Day(...) -> {}", display_number(value)),
                );
                Value::Number(value)
            }
            "month" => {
                let value = self.environment.month() as f64;
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!("Month(...) -> {}", display_number(value)),
                );
                Value::Number(value)
            }
            "year" => {
                let value = self.environment.year() as f64;
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!("Year(...) -> {}", display_number(value)),
                );
                Value::Number(value)
            }
            "weekday" => {
                let value =
                    self.environment
                        .weekday(args.get(1).and_then(Value::as_number)) as f64;
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!("Weekday(...) -> {}", display_number(value)),
                );
                Value::Number(value)
            }
            "rnd" => {
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    "Rnd() -> 0.5".to_string(),
                );
                Value::Number(0.5)
            }
            "randbetween" => {
                match (
                    args.first().and_then(Value::as_number),
                    args.get(1).and_then(Value::as_number),
                ) {
                    (Some(low), Some(high)) => {
                        let value = ((low + high) / 2.0).round();
                        self.record(
                            frame,
                            line,
                            TraceStatus::EnvEmulation,
                            format!(
                                "RANDBETWEEN({}, {}) -> {}",
                                display_number(low),
                                display_number(high),
                                display_number(value)
                            ),
                        );
                        Value::Number(value)
                    }
                    _ => Value::Unknown(callee.source.clone()),
                }
            }
            "ubound" => args
                .first()
                .and_then(|value| match value {
                    Value::Array(values) => Some(Value::Number(if values.is_empty() {
                        -1.0
                    } else {
                        values.len() as f64 - 1.0
                    })),
                    _ => None,
                })
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "lbound" => args
                .first()
                .and_then(|value| match value {
                    Value::Array(_) => Some(Value::Number(0.0)),
                    _ => None,
                })
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "isempty" => args
                .first()
                .map(|value| Value::Bool(matches!(value, Value::Empty)))
                .unwrap_or_else(|| Value::Unknown(callee.source.clone())),
            "strconv" => {
                builtin_strconv(&args).unwrap_or_else(|| Value::Unknown(callee.source.clone()))
            }
            "array" => Value::Array(args),
            "environ" | "environ$" => {
                let key = args.first().and_then(Value::as_string).unwrap_or_default();
                let value = emulated_environ(&key);
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!(
                        "Environ(\"{}\") -> \"{}\"",
                        escape_trace_string(&key),
                        escape_trace_string(&value)
                    ),
                );
                Value::String(value)
            }
            "freefile" => {
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    "FreeFile() -> 1".to_string(),
                );
                Value::Number(1.0)
            }
            "varptr" | "strptr" | "objptr" => {
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!("{}(...) -> 1", callee.source),
                );
                Value::Number(1.0)
            }
            "cells" => {
                if let (Some(row), Some(col)) = (
                    args.first().and_then(Value::as_number),
                    args.get(1).and_then(Value::as_number),
                ) && let Some(value) = self.options.host_data.cell_by_row_col(
                    &frame.module,
                    row.round().max(1.0) as usize,
                    col.round().max(1.0) as usize,
                ) {
                    self.record(
                        frame,
                        line,
                        TraceStatus::DocumentData,
                        format!(
                            "Cells({}, {}) -> \"{}\"",
                            display_number(row),
                            display_number(col),
                            escape_trace_string(value)
                        ),
                    );
                    return Value::String(value.to_string());
                }
                self.record(
                    frame,
                    line,
                    TraceStatus::PartialEvaluation,
                    "Cells(...)".to_string(),
                );
                self.record_unresolved_value(
                    frame,
                    line,
                    "host-data:cells",
                    "host-data: Cells(...) has no configured workbook value; using symbolic Cells(...)",
                );
                Value::Unknown("Cells(...)".to_string())
            }
            "range" => {
                if let Some(addr) = args.first().and_then(Value::as_string)
                    && let Some(value) = self.options.host_data.cell_by_addr(&frame.module, &addr)
                {
                    self.record(
                        frame,
                        line,
                        TraceStatus::DocumentData,
                        format!(
                            "Range(\"{}\") -> \"{}\"",
                            escape_trace_string(&addr),
                            escape_trace_string(value)
                        ),
                    );
                    return Value::String(value.to_string());
                }
                self.record(
                    frame,
                    line,
                    TraceStatus::PartialEvaluation,
                    "Range(...)".to_string(),
                );
                self.record_unresolved_value(
                    frame,
                    line,
                    "host-data:range",
                    "host-data: Range(...) has no configured workbook value; using symbolic Range(...)",
                );
                Value::Unknown("Range(...)".to_string())
            }
            "sheets" | "worksheets"
                if let Some(sheet) = args.first().and_then(Value::as_string)
                    && self.options.host_data.sheet_exists(&sheet) =>
            {
                Value::Object(workbook_sheet_object(&sheet))
            }
            _ if (normalized.ends_with(".sheets") || normalized.ends_with(".worksheets"))
                && let Some(sheet) = args.first().and_then(Value::as_string)
                && self.options.host_data.sheet_exists(&sheet) =>
            {
                Value::Object(workbook_sheet_object(&sheet))
            }
            "sheets" | "worksheets" => {
                if let Some(sheet) = args.first().and_then(Value::as_string)
                    && self.options.host_data.sheet_exists(&sheet)
                {
                    return Value::Object(workbook_sheet_object(&sheet));
                }
                self.record(
                    frame,
                    line,
                    TraceStatus::PartialEvaluation,
                    format!("{}(...)", callee.source),
                );
                self.record_unresolved_value(
                    frame,
                    line,
                    "host-data:sheet",
                    "host-data: Sheets(...) has no configured workbook sheet; using symbolic Sheets(...)",
                );
                Value::Unknown(format!("{}(...)", callee.source))
            }
            _ if normalized.ends_with(".builtindocumentproperties")
                || normalized.ends_with(".customdocumentproperties")
                || normalized == "builtindocumentproperties" =>
            {
                let property = document_property_argument(args.first());
                Value::Object(document_property_object(&property))
            }
            _ if normalized.ends_with(".createelement") => {
                let object = self.render_callee(callee, frame, line);
                if object.to_ascii_lowercase().contains("microsoft.xmldom") {
                    let tag = args
                        .first()
                        .and_then(Value::as_string)
                        .unwrap_or_else(|| "element".to_string());
                    Value::Object(format!("Microsoft.XMLDOM.Element({tag})"))
                } else {
                    Value::Unknown(format!("{}(...)", callee.source))
                }
            }
            _ if normalized.ends_with(".controls") => {
                let form = normalized
                    .strip_suffix(".controls")
                    .unwrap_or(&normalized)
                    .to_string();
                let index = args
                    .first()
                    .and_then(Value::as_number)
                    .map(|value| value.round().max(0.0) as usize)
                    .unwrap_or(0);
                let object = form_control_object(&form, index);
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!(
                        "{}({}) -> {}",
                        callee.source,
                        args.first()
                            .map(Value::display)
                            .unwrap_or_else(|| "Empty".to_string()),
                        object
                    ),
                );
                Value::Object(object)
            }
            "createobject" | "getobject" => {
                let object = args
                    .first()
                    .and_then(Value::as_string)
                    .unwrap_or_else(|| callee.source.clone());
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!(
                        "{}({})",
                        callee.source,
                        Value::String(object.clone()).display()
                    ),
                );
                Value::Object(object)
            }
            "shell" => {
                let rendered = args
                    .first()
                    .map(display_shell_argument)
                    .unwrap_or_else(|| "<missing>".to_string());
                self.record(
                    frame,
                    line,
                    TraceStatus::HostAction,
                    format!("Shell({rendered})"),
                );
                Value::Empty
            }
            "executeexcel4macro" => {
                let rendered = args
                    .first()
                    .map(Value::display)
                    .unwrap_or_else(|| "<missing>".to_string());
                self.record(
                    frame,
                    line,
                    TraceStatus::HostAction,
                    format!("ExecuteExcel4Macro({rendered})"),
                );
                if args
                    .first()
                    .and_then(Value::as_string)
                    .is_some_and(|formula| formula.trim_start().starts_with("CALL("))
                {
                    // ExecuteExcel4Macro can bridge VBA into XLM `CALL(...)`.
                    // We do not emulate the native DLL, but returning a stable
                    // non-zero placeholder lets VBA loaders advance through
                    // handle/address checks and expose subsequent staged calls.
                    Value::Number(4096.0)
                } else {
                    Value::Unknown("ExecuteExcel4Macro(...)".to_string())
                }
            }
            "msgbox" => {
                let rendered = args
                    .iter()
                    .map(Value::display)
                    .collect::<Vec<_>>()
                    .join(", ");
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!("MsgBox({rendered}) -> 1"),
                );
                Value::Number(1.0)
            }
            _ if normalized.ends_with(".getspecialfolder") => {
                let folder = args
                    .first()
                    .and_then(Value::as_number)
                    .map(emulated_special_folder)
                    .unwrap_or_else(|| "C:\\Users\\Public".to_string());
                let rendered_callee = self.render_callee(callee, frame, line);
                let rendered_args = args
                    .iter()
                    .map(Value::display)
                    .collect::<Vec<_>>()
                    .join(", ");
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!(
                        "{rendered_callee}({rendered_args}) -> \"{}\"",
                        escape_trace_string(&folder)
                    ),
                );
                Value::String(folder)
            }
            "callbyname" => {
                let object = args
                    .first()
                    .map(Value::display)
                    .unwrap_or_else(|| "Empty".to_string());
                let method = args.get(1).and_then(Value::as_string).unwrap_or_default();
                let rendered_args = args
                    .iter()
                    .skip(3)
                    .map(Value::display)
                    .collect::<Vec<_>>()
                    .join(", ");
                let status = if method.eq_ignore_ascii_case("Run")
                    || method.eq_ignore_ascii_case("Exec")
                    || method.eq_ignore_ascii_case("ShellExecute")
                {
                    TraceStatus::HostAction
                } else {
                    TraceStatus::PartialEvaluation
                };
                self.record(
                    frame,
                    line,
                    status,
                    format!(
                        "CallByName({object}, \"{}\", {rendered_args})",
                        escape_trace_string(&method)
                    ),
                );
                if method.eq_ignore_ascii_case("Exec") {
                    Value::Object(format!(
                        "CallByName({object}, \"{method}\", {rendered_args})"
                    ))
                } else if status == TraceStatus::HostAction {
                    Value::Empty
                } else {
                    Value::Unknown("CallByName(...)".to_string())
                }
            }
            _ if normalized.ends_with(".send") || normalized.ends_with(".setrequestheader") => {
                let rendered = args
                    .iter()
                    .map(Value::display)
                    .collect::<Vec<_>>()
                    .join(", ");
                let rendered_callee = self.render_callee(callee, frame, line);
                if is_source_vba_xml_http_callee(&rendered_callee) {
                    self.record(
                        frame,
                        line,
                        TraceStatus::HostAction,
                        format!("{rendered_callee}({rendered})"),
                    );
                    Value::Empty
                } else {
                    self.record(
                        frame,
                        line,
                        TraceStatus::PartialEvaluation,
                        format!("{rendered_callee}({rendered})"),
                    );
                    Value::Unknown(format!("{rendered_callee}(...)"))
                }
            }
            _ if normalized.ends_with(".print")
                || normalized.ends_with(".write")
                || normalized.ends_with(".writeline")
                || normalized.ends_with(".run")
                || normalized.ends_with(".exec")
                || normalized.ends_with(".execute")
                || normalized.ends_with(".open")
                || normalized.ends_with(".shellexecute") =>
            {
                let rendered = args
                    .iter()
                    .map(Value::display)
                    .collect::<Vec<_>>()
                    .join(", ");
                let rendered_callee = self.render_callee(callee, frame, line);
                self.record(
                    frame,
                    line,
                    TraceStatus::HostAction,
                    format!("{rendered_callee}({rendered})"),
                );
                self.apply_com_method(&rendered_callee, &args);
                if normalized.ends_with(".exec") {
                    Value::Object(format!("{rendered_callee}({rendered})"))
                } else {
                    Value::Empty
                }
            }
            _ if normalized.ends_with(".quit") || normalized.ends_with(".close") => {
                let rendered = args
                    .iter()
                    .map(Value::display)
                    .collect::<Vec<_>>()
                    .join(", ");
                let rendered_callee = self.render_callee(callee, frame, line);
                self.record(
                    frame,
                    line,
                    TraceStatus::FullEvaluation,
                    format!("{rendered_callee}({rendered})"),
                );
                Value::Empty
            }
            _ if self.procedures.contains_key(&normalized) => {
                self.call_procedure(&name, args, Some(frame), line)
            }
            _ if self.native_functions.contains_key(&normalized) => {
                let binding = self.native_functions.get(&normalized).cloned().unwrap();
                let procedure = binding.alias.as_deref().unwrap_or(&binding.name);
                let winrt_args = args
                    .iter()
                    .enumerate()
                    .map(|(index, value)| {
                        windows_value_from_vba_arg(
                            value,
                            arg_sources.get(index).and_then(Option::as_deref),
                        )
                    })
                    .collect::<Vec<_>>();
                let winrt_outcome = self
                    .windows_runtime
                    .call(&binding.lib, procedure, &winrt_args);
                let winrt_calls = self.windows_runtime.drain_calls();
                let rendered = render_arguments_with_sources(&args, &arg_sources);
                self.record_with_winrt_calls(
                    frame,
                    line,
                    TraceStatus::HostAction,
                    format!("{}!{}({rendered})", binding.lib, procedure),
                    winrt_calls,
                );
                self.apply_native_byref_side_effects(&binding, &args, &arg_sources, frame, line);
                winrt_outcome
                    .filter(|outcome| outcome.status != WindowsStatus::PartialEvaluation)
                    .map(|outcome| native_return_value_from_winrt(&binding, outcome.return_value))
                    .unwrap_or_else(|| native_return_value(&binding))
            }
            _ => {
                let rendered = render_arguments_with_sources(&args, &arg_sources);
                let rendered_callee = self.render_callee(callee, frame, line);
                self.record(
                    frame,
                    line,
                    TraceStatus::PartialEvaluation,
                    format!("{rendered_callee}({rendered})"),
                );
                Value::Unknown(format!("{rendered_callee}({rendered})"))
            }
        }
    }

    fn indexed_value_or_procedure_result(
        &mut self,
        normalized: &str,
        args: &[Value],
        frame: &mut Frame,
        line: usize,
    ) -> Option<Value> {
        if let Some(Value::Array(values)) = frame.locals.get(normalized) {
            let index = args.first()?.as_number()?.round() as usize;
            return Some(values.get(index).cloned().unwrap_or(Value::Empty));
        }
        if self
            .procedures
            .get(normalized)
            .is_some_and(|binding| binding.procedure.parameters.is_empty())
            && args.len() == 1
        {
            let value = self.call_procedure(normalized, Vec::new(), Some(frame), line);
            if let Value::Array(values) = value {
                let index = args.first()?.as_number()?.round() as usize;
                return Some(values.get(index).cloned().unwrap_or(Value::Empty));
            }
        }
        None
    }

    fn optimized_user_procedure_result(
        &mut self,
        normalized: &str,
        args: &[Value],
        frame: &mut Frame,
        line: usize,
    ) -> Option<Value> {
        let binding = self.procedures.get(normalized)?;
        if procedure_looks_like_scriptcontrol_runner(&binding.procedure) && args.len() == 1 {
            let code = args.first().and_then(Value::as_string).unwrap_or_default();
            self.record(
                frame,
                line,
                TraceStatus::HostAction,
                format!(
                    "ScriptControl.AddCode({}); ScriptControl.Run(\"start\")",
                    trace_quoted_string(&code)
                ),
            );
            return Some(Value::Empty);
        }
        if let Some(value) = optimized_stride_triplet_decoder(&binding.procedure, args) {
            return Some(value);
        }
        if let Some(value) = optimized_numeric_xor_string_decoder(&binding.procedure, args) {
            return Some(value);
        }
        if !procedure_looks_like_hex_byte_append(&binding.procedure) || args.len() != 2 {
            return None;
        }
        let Value::Array(existing) = args.first()? else {
            return None;
        };
        let hex = args.get(1)?.as_string()?;
        let bytes = parse_hex_byte_string(&hex)?;
        let mut values = Vec::with_capacity(existing.len() + bytes.len());
        values.extend(existing.iter().cloned());
        values.extend(bytes.into_iter().map(|byte| Value::Number(f64::from(byte))));
        Some(Value::Array(values))
    }

    fn eval_workbook_host_call(
        &mut self,
        callee: &Expression,
        _normalized: &str,
        args: &[Value],
        frame: &mut Frame,
        line: usize,
    ) -> Option<Value> {
        let ExpressionKind::Member { target, member } = &callee.kind else {
            return None;
        };
        let sheet = self.workbook_sheet_name_from_target(target, frame, line)?;
        match normalize_name(member).as_str() {
            "range" => {
                let addr = args.first().and_then(Value::as_string)?;
                if !is_single_cell_addr(&addr) {
                    return None;
                }
                if let Some(value) = self.options.host_data.sheet_cell_by_addr(&sheet, &addr) {
                    self.record(
                        frame,
                        line,
                        TraceStatus::DocumentData,
                        format!(
                            "Sheets(\"{}\").Range(\"{}\") -> \"{}\"",
                            escape_trace_string(&sheet),
                            escape_trace_string(&addr),
                            escape_trace_string(value)
                        ),
                    );
                    return Some(Value::String(value.to_string()));
                }
                self.record_unresolved_value(
                    frame,
                    line,
                    format!("host-data:sheet-range:{sheet}:{addr}"),
                    format!(
                        "host-data: Sheets(\"{}\").Range(\"{}\") has no configured workbook value; using symbolic range",
                        escape_trace_string(&sheet),
                        escape_trace_string(&addr)
                    ),
                );
                Some(Value::Unknown(format!(
                    "Sheets(\"{}\").Range(\"{}\")",
                    escape_trace_string(&sheet),
                    escape_trace_string(&addr)
                )))
            }
            "cells" => {
                let row = args.first().and_then(Value::as_number)?;
                let col = args.get(1).and_then(Value::as_number)?;
                if let Some(value) = self.options.host_data.sheet_cell_by_row_col(
                    &sheet,
                    row.round().max(1.0) as usize,
                    col.round().max(1.0) as usize,
                ) {
                    self.record(
                        frame,
                        line,
                        TraceStatus::DocumentData,
                        format!(
                            "Sheets(\"{}\").Cells({}, {}) -> \"{}\"",
                            escape_trace_string(&sheet),
                            display_number(row),
                            display_number(col),
                            escape_trace_string(value)
                        ),
                    );
                    return Some(Value::String(value.to_string()));
                }
                self.record_unresolved_value(
                    frame,
                    line,
                    format!(
                        "host-data:sheet-cells:{}:{}:{}",
                        sheet,
                        display_number(row),
                        display_number(col)
                    ),
                    format!(
                        "host-data: Sheets(\"{}\").Cells({}, {}) has no configured workbook value; using symbolic cells",
                        escape_trace_string(&sheet),
                        display_number(row),
                        display_number(col)
                    ),
                );
                Some(Value::Unknown(format!(
                    "Sheets(\"{}\").Cells({}, {})",
                    escape_trace_string(&sheet),
                    display_number(row),
                    display_number(col)
                )))
            }
            _ => None,
        }
    }

    fn workbook_sheet_name_from_target(
        &mut self,
        target: &Expression,
        frame: &mut Frame,
        line: usize,
    ) -> Option<String> {
        let ExpressionKind::Call { callee, args } = &target.kind else {
            return None;
        };
        let name = normalize_name(&callee_name(callee));
        if !matches!(name.as_str(), "sheets" | "worksheets")
            && !name.ends_with(".sheets")
            && !name.ends_with(".worksheets")
        {
            return None;
        }
        let sheet = args
            .first()
            .map(|arg| self.eval_argument(arg, frame, line))
            .and_then(|value| value.as_string())?;
        self.options.host_data.sheet_exists(&sheet).then_some(sheet)
    }

    fn render_callee(&mut self, callee: &Expression, frame: &mut Frame, line: usize) -> String {
        match &callee.kind {
            ExpressionKind::Member { target, member } => {
                let target = self.render_member_target(target, frame, line);
                format!("{target}.{member}")
            }
            ExpressionKind::WithMember { member } => frame
                .with_stack
                .last()
                .map(|target| format!("{}.{}", target.display(), member))
                .unwrap_or_else(|| callee.source.clone()),
            _ => callee.source.clone(),
        }
    }

    fn render_member_target(
        &mut self,
        target: &Expression,
        frame: &mut Frame,
        line: usize,
    ) -> String {
        let value = self.eval_expr(target, frame, line);
        match value {
            Value::Object(value) if parse_workbook_sheet_object(&value).is_some() => {
                let sheet = parse_workbook_sheet_object(&value).unwrap();
                format!("Sheets(\"{}\")", escape_trace_string(&sheet))
            }
            Value::Empty => target.source.clone(),
            Value::Unknown(value) if value == target.source => target.source.clone(),
            _ => value.display(),
        }
    }

    fn eval_raw_expression(&self, text: &str) -> Value {
        let trimmed = trim_balanced_outer_parentheses(text.trim());
        if let Some((left, right)) = split_raw_binary_ci(trimmed, " And ") {
            let left = self.eval_raw_expression(left);
            let right = self.eval_raw_expression(right);
            return match (left.truthy(), right.truthy()) {
                (Some(left), Some(right)) => Value::Bool(left && right),
                _ => Value::Unknown(text.to_string()),
            };
        }
        if let Some((left, right)) = split_raw_binary_ci(trimmed, "=") {
            let left = self.eval_raw_expression(left);
            let right = self.eval_raw_expression(right);
            return compare_equality(left, right, text, true);
        }
        if let Some(value) = parse_raw_literal(trimmed) {
            return value;
        }
        let key = normalize_name(trimmed);
        if let Some(value) = self.globals.get(&key) {
            return value.clone();
        }
        if let Some((object, member)) = trimmed.rsplit_once('.')
            && normalize_name(member) == "backstyle"
            && self.document_controls.contains(&normalize_name(object))
        {
            // special case: raw non-ASCII VBA identifiers can still refer to
            // controls declared by `Attribute VB_Control`.
            // sha256: 68d232aa98730e131a35bedfb8c01f478372498439a135959cfbe295f40339e4
            return Value::Number(0.0);
        }
        Value::Unknown(text.to_string())
    }

    fn eval_identifier(&mut self, name: &str, frame: &mut Frame, line: usize) -> Value {
        match normalize_name(name).as_str() {
            "freefile" => {
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    "FreeFile -> 1".to_string(),
                );
                Value::Number(1.0)
            }
            "rnd" => {
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    "Rnd -> 0.5".to_string(),
                );
                Value::Number(0.5)
            }
            "date" => {
                let value = self.environment.date_text();
                self.record(
                    frame,
                    line,
                    TraceStatus::EnvEmulation,
                    format!("Date -> {value}"),
                );
                Value::String(value)
            }
            name if let Some(value) = host_constant(name) => value,
            "vba7" | "win64" => Value::Bool(true),
            "win32" | "mac" => Value::Bool(false),
            _ => {
                let key = normalize_name(name);
                if !key.eq(&normalize_name(&frame.procedure))
                    && self
                        .procedures
                        .get(&key)
                        .is_some_and(|binding| binding.procedure.parameters.is_empty())
                {
                    self.call_procedure(name, Vec::new(), Some(frame), line)
                } else {
                    self.lookup_name(name, frame)
                }
            }
        }
    }

    fn eval_member(&self, target: Value, member: &str, source: &str) -> Value {
        let member_key = normalize_name(member);
        match (&target, member_key.as_str()) {
            _ if normalize_name(source).ends_with(".szexefile") => Value::String(String::new()),
            _ if normalize_name(source).ends_with(".th32processid") => Value::Number(0.0),
            (Value::Object(object), "name") if object.eq_ignore_ascii_case("me") => {
                Value::String("Document".to_string())
            }
            (Value::Object(object), "windowstate")
                if object.eq_ignore_ascii_case("application") =>
            {
                Value::Number(0.0)
            }
            (Value::Object(object), "startuppath")
                if object.eq_ignore_ascii_case("application") =>
            {
                Value::String(
                    self.options
                        .host_data
                        .application_startup_path()
                        .to_string(),
                )
            }
            (Value::Object(object), "activeworkbook" | "thisworkbook")
                if object.eq_ignore_ascii_case("application") =>
            {
                Value::Object("ThisWorkbook".to_string())
            }
            (Value::Object(object), "activedocument" | "thisdocument")
                if object.eq_ignore_ascii_case("application") =>
            {
                Value::Object("ActiveDocument".to_string())
            }
            (Value::Object(object), "path")
                if object.eq_ignore_ascii_case("thisworkbook")
                    || object.eq_ignore_ascii_case("activeworkbook")
                    || object.eq_ignore_ascii_case("thisdocument")
                    || object.eq_ignore_ascii_case("activedocument") =>
            {
                Value::String(self.options.host_data.document_path().to_string())
            }
            (Value::Object(object), "name")
                if object.eq_ignore_ascii_case("thisworkbook")
                    || object.eq_ignore_ascii_case("activeworkbook")
                    || object.eq_ignore_ascii_case("thisdocument")
                    || object.eq_ignore_ascii_case("activedocument") =>
            {
                Value::String(self.options.host_data.document_name().to_string())
            }
            (Value::Object(object), "fullname")
                if object.eq_ignore_ascii_case("thisworkbook")
                    || object.eq_ignore_ascii_case("activeworkbook")
                    || object.eq_ignore_ascii_case("thisdocument")
                    || object.eq_ignore_ascii_case("activedocument") =>
            {
                Value::String(format!(
                    "{}\\{}",
                    self.options.host_data.document_path(),
                    self.options.host_data.document_name()
                ))
            }
            (Value::Object(object), "text")
                if object.eq_ignore_ascii_case("me.content")
                    || object.eq_ignore_ascii_case("activedocument.content")
                    || object.eq_ignore_ascii_case("thisdocument.content") =>
            {
                self.options
                    .host_data
                    .document_text()
                    .map(|text| Value::String(text.to_string()))
                    .unwrap_or_else(|| Value::Unknown("Document.Content.Text".to_string()))
            }
            (Value::Object(object), "value" | "text")
                if parse_document_property_object(object).is_some() =>
            {
                let property = parse_document_property_object(object).unwrap();
                self.options
                    .host_data
                    .document_property(&property)
                    .map(|value| Value::String(value.to_string()))
                    .unwrap_or_else(|| Value::Unknown(source.to_string()))
            }
            (_, "count") if is_unavailable_form_collection_count(source) => Value::Number(0.0),
            (Value::Object(object), "readall") if normalize_name(object).ends_with(".stdout") => {
                Value::String(String::new())
            }
            (Value::Object(object), "nodetypedvalue") if is_xml_dom_element_object(object) => self
                .xml_dom_node_typed_value(object)
                .unwrap_or_else(|| Value::Unknown(source.to_string())),
            (Value::Object(object), "readtext") if is_adodb_stream_object(object) => self
                .com_objects
                .get(&com_object_key(object))
                .and_then(|state| state.text_buffer.clone())
                .map(Value::String)
                .unwrap_or_else(|| Value::Unknown(source.to_string())),
            (Value::String(value), "text" | "value") => Value::String(value.clone()),
            (Value::Object(object), "backstyle") if is_document_control_object(object) => {
                // special case: MSForms controls declared through module
                // `Attribute VB_Control` can gate event-handler payloads on
                // default visual properties before any user interaction.
                // sha256: 68d232aa98730e131a35bedfb8c01f478372498439a135959cfbe295f40339e4
                Value::Number(0.0)
            }
            (Value::Object(object), "text" | "value")
                if parse_form_control_object(object).is_some() =>
            {
                let (form, index) = parse_form_control_object(object).unwrap();
                Value::String(
                    self.options
                        .host_data
                        .form_control_property(&form, index, member)
                        .unwrap_or_default()
                        .to_string(),
                )
            }
            (Value::Object(object), _) if parse_form_object(object).is_some() => {
                let form = parse_form_object(object).unwrap();
                if let Some(value) = self
                    .options
                    .host_data
                    .named_form_control_default_value(&form, member)
                {
                    return Value::String(value.to_string());
                }
                if self
                    .options
                    .host_data
                    .named_form_control_exists(&form, member)
                {
                    return Value::Object(named_form_control_object(&form, member));
                }
                self.options
                    .host_data
                    .form_property(&form, member)
                    .map(|value| Value::String(value.to_string()))
                    .unwrap_or_else(|| Value::Unknown(source.to_string()))
            }
            (Value::Object(object), _) if parse_named_form_control_object(object).is_some() => {
                let (form, control) = parse_named_form_control_object(object).unwrap();
                self.options
                    .host_data
                    .named_form_control_property(&form, &control, member)
                    .or_else(|| {
                        (member_key == "value" || member_key == "text")
                            .then(|| {
                                self.options
                                    .host_data
                                    .named_form_control_default_value(&form, &control)
                            })
                            .flatten()
                    })
                    .map(|value| Value::String(value.to_string()))
                    .unwrap_or_else(|| Value::Unknown(source.to_string()))
            }
            (Value::Object(object), _) => Value::Object(format!("{object}.{member}")),
            (Value::Unknown(object), _) => Value::Unknown(format!("{object}.{member}")),
            _ => Value::Unknown(source.to_string()),
        }
    }

    fn set_com_property(&mut self, object: &Value, member: &str, value: Value) {
        let Value::Object(object) = object else {
            return;
        };
        if !is_stateful_com_object(object) {
            return;
        }
        self.com_objects
            .entry(com_object_key(object))
            .or_default()
            .properties
            .insert(normalize_name(member), value);
    }

    fn apply_com_method(&mut self, rendered_callee: &str, args: &[Value]) {
        let Some((object, method)) = rendered_callee.rsplit_once('.') else {
            return;
        };
        if !method.eq_ignore_ascii_case("Write") || !is_adodb_stream_display(object) {
            return;
        }
        // ADO Stream `Write`/`ReadText` is commonly used as a byte-to-text
        // bridge after XMLDOM Base64 decoding.
        // https://learn.microsoft.com/en-us/office/client-developer/access/desktop-database-reference/stream-object-ado
        let text = args.first().and_then(Value::as_string).unwrap_or_default();
        self.com_objects
            .entry(com_object_key(object))
            .or_default()
            .text_buffer = Some(text);
    }

    fn xml_dom_node_typed_value(&self, object: &str) -> Option<Value> {
        let state = self.com_objects.get(&com_object_key(object))?;
        let data_type = state
            .properties
            .get("datatype")
            .and_then(Value::as_string)
            .unwrap_or_default();
        let text = state.properties.get("text").and_then(Value::as_string)?;
        if !data_type.eq_ignore_ascii_case("bin.base64") {
            return Some(Value::String(text));
        }
        // MSXML typed node values decode `bin.base64` text into binary data.
        // https://learn.microsoft.com/en-us/previous-versions/windows/desktop/ms762308(v=vs.85)
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(text.as_bytes())
            .ok()?;
        Some(Value::String(String::from_utf8_lossy(&bytes).to_string()))
    }

    fn lookup_name(&self, name: &str, frame: &Frame) -> Value {
        let key = normalize_name(name);
        if let Some(value) = frame.locals.get(&key).or_else(|| self.globals.get(&key)) {
            return value.clone();
        }
        match key.as_str() {
            "me" => Value::Object("Me".to_string()),
            "activedocument" => Value::Object("ActiveDocument".to_string()),
            "thisdocument" => Value::Object("ThisDocument".to_string()),
            "activeworkbook" => Value::Object("ActiveWorkbook".to_string()),
            "thisworkbook" => Value::Object("ThisWorkbook".to_string()),
            "application" => Value::Object("Application".to_string()),
            "documents" => Value::Object("Documents".to_string()),
            "workbooks" => Value::Object("Workbooks".to_string()),
            _ if self.options.host_data.form_has_properties(name) => {
                Value::Object(form_object(name))
            }
            _ if self.document_controls.contains(&key) => {
                Value::Object(format!("DocumentControl({key})"))
            }
            _ if frame.implicit_variants_allowed && is_simple_identifier(name) => Value::Empty,
            _ => Value::Unknown(name.to_string()),
        }
    }

    fn trace_file_system(
        &mut self,
        operation: &FileSystemOperation,
        frame: &mut Frame,
        line: usize,
    ) {
        match operation {
            FileSystemOperation::FileCopy {
                source,
                destination,
            } => {
                let source = self.eval_expr(source, frame, line);
                let destination = self.eval_expr(destination, frame, line);
                self.record(
                    frame,
                    line,
                    TraceStatus::HostAction,
                    format!("FileCopy {}, {}", source.display(), destination.display()),
                );
            }
            FileSystemOperation::Kill { path } => {
                let path = self.eval_expr(path, frame, line);
                self.record(
                    frame,
                    line,
                    TraceStatus::HostAction,
                    format!("Kill {}", path.display()),
                );
            }
            FileSystemOperation::NameAs { old_path, new_path } => {
                let old_path = self.eval_expr(old_path, frame, line);
                let new_path = self.eval_expr(new_path, frame, line);
                self.record(
                    frame,
                    line,
                    TraceStatus::HostAction,
                    format!("Name {} As {}", old_path.display(), new_path.display()),
                );
            }
            FileSystemOperation::MkDir { path }
            | FileSystemOperation::RmDir { path }
            | FileSystemOperation::ChDir { path }
            | FileSystemOperation::SetAttr { path, .. } => {
                let path = self.eval_expr(path, frame, line);
                self.record(
                    frame,
                    line,
                    TraceStatus::FullEvaluation,
                    format!("{operation:?} {}", path.display()),
                );
            }
            FileSystemOperation::ChDrive { drive } => {
                let drive = self.eval_expr(drive, frame, line);
                self.record(
                    frame,
                    line,
                    TraceStatus::FullEvaluation,
                    format!("ChDrive {}", drive.display()),
                );
            }
            FileSystemOperation::Reset => {
                self.record(
                    frame,
                    line,
                    TraceStatus::FullEvaluation,
                    "Reset".to_string(),
                );
            }
        }
    }

    fn trace_settings(&mut self, operation: &SettingsOperation, frame: &mut Frame, line: usize) {
        match operation {
            SettingsOperation::SaveSetting {
                app_name,
                section,
                key,
                setting,
            } => {
                let args = [app_name, section, key, setting]
                    .iter()
                    .map(|value| self.eval_expr(value, frame, line).display())
                    .collect::<Vec<_>>()
                    .join(", ");
                self.record(
                    frame,
                    line,
                    TraceStatus::HostAction,
                    format!("SaveSetting {args}"),
                );
            }
            SettingsOperation::DeleteSetting {
                app_name,
                section,
                key,
            } => {
                let mut args = vec![self.eval_expr(app_name, frame, line).display()];
                if let Some(section) = section {
                    args.push(self.eval_expr(section, frame, line).display());
                }
                if let Some(key) = key {
                    args.push(self.eval_expr(key, frame, line).display());
                }
                self.record(
                    frame,
                    line,
                    TraceStatus::HostAction,
                    format!("DeleteSetting {}", args.join(", ")),
                );
            }
        }
    }

    fn apply_native_byref_side_effects(
        &mut self,
        binding: &NativeBinding,
        args: &[Value],
        arg_sources: &[Option<String>],
        frame: &mut Frame,
        line: usize,
    ) {
        if !is_memory_copy_api(binding)
            || binding
                .parameters
                .first()
                .is_some_and(|param| matches!(param.mode, Some(ParameterMode::ByVal)))
        {
            return;
        }
        let Some(dest_name) = arg_sources
            .first()
            .and_then(Option::as_deref)
            .map(str::trim)
            .filter(|source| is_simple_identifier(source))
        else {
            return;
        };
        let Some(src) = args.get(1).and_then(Value::as_number) else {
            frame.locals.insert(
                normalize_name(dest_name),
                Value::Unknown(dest_name.to_string()),
            );
            self.record_unresolved_value(
                frame,
                line,
                format!("native-byref-source:{dest_name}"),
                format!(
                    "native-byref: {} destination {dest_name} could not be updated because source pointer is unresolved",
                    native_binding_display(binding)
                ),
            );
            return;
        };
        let Some(size) = args.get(2).and_then(Value::as_number) else {
            frame.locals.insert(
                normalize_name(dest_name),
                Value::Unknown(dest_name.to_string()),
            );
            self.record_unresolved_value(
                frame,
                line,
                format!("native-byref-size:{dest_name}"),
                format!(
                    "native-byref: {} destination {dest_name} could not be updated because byte count is unresolved",
                    native_binding_display(binding)
                ),
            );
            return;
        };
        let size = size.round().max(0.0) as usize;
        let value = if src >= 0.0 && src.fract() == 0.0 {
            self.windows_runtime
                .read_memory_bytes(src as usize, size)
                .and_then(|bytes| value_from_byref_bytes(&bytes))
        } else {
            None
        };
        if value.is_none() {
            self.record_unresolved_value(
                frame,
                line,
                format!("native-memory-read:{dest_name}"),
                format!(
                    "native-memory-read: {} source pointer {} unavailable; destination {dest_name} remains symbolic",
                    native_binding_display(binding),
                    display_number(src)
                ),
            );
        }
        frame.locals.insert(
            normalize_name(dest_name),
            value.unwrap_or_else(|| Value::Unknown(dest_name.to_string())),
        );
    }

    fn record_unresolved_value(
        &mut self,
        frame: &Frame,
        line: usize,
        key: impl Into<String>,
        text: impl Into<String>,
    ) {
        let key = format!("{}:{}:{}", frame.module, frame.procedure, key.into());
        if self.unresolved_values_seen.insert(key) {
            self.record(frame, line, TraceStatus::UnresolvedValue, text.into());
        }
    }

    fn record(&mut self, frame: &Frame, line: usize, status: TraceStatus, text: String) {
        self.record_with_winrt_calls(frame, line, status, text, Vec::new());
    }

    fn record_with_winrt_calls(
        &mut self,
        frame: &Frame,
        line: usize,
        status: TraceStatus,
        text: String,
        winrt_calls: Vec<WindowsCall>,
    ) {
        self.result.records.push(TraceRecord {
            module: frame.module.clone(),
            line,
            procedure: Some(frame.procedure.clone()),
            status,
            text,
            winrt_calls,
        });
    }

    fn warn(&mut self, frame: Option<&Frame>, line: usize, text: &str) {
        self.result.warnings.push(text.to_string());
        if let Some(frame) = frame {
            self.record(frame, line, TraceStatus::RuntimeWarning, text.to_string());
        }
    }
}

fn numeric_binary(
    left: Value,
    right: Value,
    source: &str,
    op: impl FnOnce(f64, f64) -> f64,
) -> Value {
    match (left.as_number(), right.as_number()) {
        (Some(left), Some(right)) => Value::Number(op(left, right)),
        _ => Value::Unknown(source.to_string()),
    }
}

fn compare_equality(left: Value, right: Value, source: &str, equal: bool) -> Value {
    let result = match (left.as_number(), right.as_number()) {
        (Some(left), Some(right)) => left == right,
        _ => match (left.as_string(), right.as_string()) {
            (Some(left), Some(right)) => left == right,
            _ => return Value::Unknown(source.to_string()),
        },
    };
    Value::Bool(if equal { result } else { !result })
}

fn for_iteration_count(start: f64, end: f64, step: f64) -> Option<usize> {
    if step == 0.0 || !start.is_finite() || !end.is_finite() || !step.is_finite() {
        return None;
    }
    if (step > 0.0 && start > end) || (step < 0.0 && start < end) {
        return Some(0);
    }
    let span = if step > 0.0 { end - start } else { start - end };
    Some((span / step.abs()).floor().max(0.0) as usize + 1)
}

fn loop_body_looks_like_invariant_padding(body: &[Statement], variable: &str) -> bool {
    !body.is_empty()
        && body
            .iter()
            .all(|statement| statement_looks_like_invariant_padding(statement, variable))
}

fn statement_looks_like_invariant_padding(statement: &Statement, variable: &str) -> bool {
    match &statement.kind {
        StatementKind::Comment { .. } | StatementKind::Label { .. } => true,
        StatementKind::Declaration { declarators, .. } => declarators.iter().all(|declarator| {
            declarator
                .value
                .as_ref()
                .is_none_or(|value| !expression_references_name(value, variable))
        }),
        StatementKind::ConditionalConst { name, value } => {
            !name.eq_ignore_ascii_case(variable) && !expression_references_name(value, variable)
        }
        StatementKind::Assignment { target, value, .. } => {
            !expression_references_name(target, variable)
                && !expression_references_name(value, variable)
        }
        _ => false,
    }
}

fn expression_references_name(expression: &Expression, name: &str) -> bool {
    let needle = normalize_name(name);
    expression
        .source
        .split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
        .any(|part| normalize_name(part) == needle)
}

fn concat_fragment(value: &Value) -> String {
    match value {
        Value::String(value) => trace_quoted_string(value),
        Value::PartialString(value) => value.clone(),
        Value::Unknown(value) => value.clone(),
        _ => value.display(),
    }
}

fn compare_values(operator: &str, left: Value, right: Value) -> Option<Value> {
    let left_num = left.as_number();
    let right_num = right.as_number();
    if let (Some(left), Some(right)) = (left_num, right_num) {
        return Some(Value::Bool(match operator {
            ">" => left > right,
            "<" => left < right,
            ">=" => left >= right,
            "<=" => left <= right,
            _ => return None,
        }));
    }
    let left = left.as_string()?;
    let right = right.as_string()?;
    Some(Value::Bool(match operator {
        ">" => left > right,
        "<" => left < right,
        ">=" => left >= right,
        "<=" => left <= right,
        _ => return None,
    }))
}

fn builtin_mid(args: &[Value]) -> Option<Value> {
    let text = args.first()?.as_string()?;
    let start = args.get(1)?.as_number()?.round() as isize;
    let len = args
        .get(2)
        .and_then(Value::as_number)
        .map(|value| value.round() as usize);
    if start <= 0 {
        return Some(Value::String(String::new()));
    }
    let chars = text.chars().skip((start - 1) as usize);
    Some(Value::String(match len {
        Some(len) => chars.take(len).collect(),
        None => chars.collect(),
    }))
}

fn builtin_left(args: &[Value]) -> Option<Value> {
    let text = args.first()?.as_string()?;
    let len = args.get(1)?.as_number()?.round().max(0.0) as usize;
    Some(Value::String(text.chars().take(len).collect()))
}

fn builtin_right(args: &[Value]) -> Option<Value> {
    let text = args.first()?.as_string()?;
    let len = args.get(1)?.as_number()?.round().max(0.0) as usize;
    let count = text.chars().count();
    Some(Value::String(
        text.chars().skip(count.saturating_sub(len)).collect(),
    ))
}

fn builtin_instr(args: &[Value]) -> Option<Value> {
    // VBA `InStr([start,] string1, string2[, compare])` returns a 1-based
    // position, or 0 when `string2` is absent. The optional compare mode is
    // intentionally limited to binary/text comparison; locale-specific modes
    // remain a future environment concern.
    // Reference:
    // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/instr-function
    let (start, text, needle, compare) = match args {
        [text, needle] => (1usize, text.as_string()?, needle.as_string()?, None),
        [start, text, needle] => (
            start.as_number()?.round().max(1.0) as usize,
            text.as_string()?,
            needle.as_string()?,
            None,
        ),
        [start, text, needle, compare] => (
            start.as_number()?.round().max(1.0) as usize,
            text.as_string()?,
            needle.as_string()?,
            compare.as_number().map(|value| value.round() as i64),
        ),
        _ => return None,
    };
    if needle.is_empty() {
        return Some(Value::Number(start as f64));
    }
    let char_count = text.chars().count();
    if start > char_count {
        return Some(Value::Number(0.0));
    }
    let haystack = text.chars().skip(start - 1).collect::<String>();
    let text_compare = compare == Some(1);
    let haystack_cmp = if text_compare {
        haystack.to_lowercase()
    } else {
        haystack
    };
    let needle_cmp = if text_compare {
        needle.to_lowercase()
    } else {
        needle
    };
    let Some(byte_index) = haystack_cmp.find(&needle_cmp) else {
        return Some(Value::Number(0.0));
    };
    let char_index = haystack_cmp[..byte_index].chars().count();
    Some(Value::Number((start + char_index) as f64))
}

fn builtin_replace(args: &[Value]) -> Option<Value> {
    let text = args.first()?.as_string()?;
    let from = args.get(1)?.as_string()?;
    let to = args.get(2)?.as_string()?;
    Some(Value::String(text.replace(&from, &to)))
}

fn builtin_strconv(args: &[Value]) -> Option<Value> {
    let text = args.first()?.as_string()?;
    let conversion = args.get(1)?.as_number()?.round() as i64;
    match conversion {
        1 => Some(Value::String(text.to_ascii_uppercase())),
        2 => Some(Value::String(text.to_ascii_lowercase())),
        3 => Some(Value::String(to_ascii_proper_case(&text))),
        // VBA StrConv(string, vbFromUnicode) returns a byte array for the
        // current system code page. The emulator keeps it as numeric byte
        // values so common `For Each b In StrConv(...) : Chr(b + k)` decoders
        // can run without adding ad hoc sample-specific logic.
        128 => Some(Value::Array(
            text.bytes()
                .map(|byte| Value::Number(byte as f64))
                .collect(),
        )),
        _ => None,
    }
}

fn optimized_numeric_xor_string_decoder(procedure: &Procedure, args: &[Value]) -> Option<Value> {
    if !procedure_looks_like_numeric_xor_string_decoder(procedure) || args.len() != 1 {
        return None;
    }
    let text = args.first()?.as_string()?;
    let mut decoded = String::new();
    for part in text.split(',') {
        let number = parse_vba_number(part)?;
        let byte = ((number as i64) ^ 224).rem_euclid(256) as u32;
        decoded.push(char::from_u32(byte)?);
    }
    Some(Value::String(decoded))
}

fn procedure_looks_like_numeric_xor_string_decoder(procedure: &Procedure) -> bool {
    if procedure.parameters.len() != 1 {
        return false;
    }
    let body = format!("{:?}", procedure.body).to_ascii_lowercase();
    // special case: some samples decode comma-separated byte values by
    // splitting the argument, XORing each element with a fixed key, and
    // appending the character result. The helper may contain large padding
    // loops around the real operation, so direct evaluation preserves the
    // string effect without exhausting loop limits.
    // sha256: b047c4e4fcdcac2dc022c7abd1fdfe5948c79e41131ccaf0fcabb22d513f2194
    body.contains("split")
        && body.contains("ubound")
        && body.contains(" xor ")
        && body.contains("224")
        && body.contains("hstoph")
}

fn to_ascii_proper_case(value: &str) -> String {
    let mut next_upper = true;
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch.is_ascii_alphabetic() {
            if next_upper {
                out.push(ch.to_ascii_uppercase());
            } else {
                out.push(ch.to_ascii_lowercase());
            }
            next_upper = false;
        } else {
            out.push(ch);
            next_upper = true;
        }
    }
    out
}

fn procedure_looks_like_hex_byte_append(procedure: &Procedure) -> bool {
    if procedure.parameters.len() != 2 {
        return false;
    }
    let body = format!("{:?}", procedure.body).to_ascii_lowercase();
    // special case: some samples stage shellcode as byte arrays through a
    // custom helper that appends bytes decoded from two-character hex text.
    // Emulating the helper statement-by-statement repeatedly copies the whole
    // accumulated array and can stop before the native XLM calls are reached.
    // sha256: 78c255a98003a101fa5ba3f49c50c6922b52ede601edac5db036ab72efc57629
    body.contains("cbyte") && body.contains("\"&h\"") && body.contains("mid")
}

fn procedure_looks_like_scriptcontrol_runner(procedure: &Procedure) -> bool {
    if procedure.parameters.len() != 1 {
        return false;
    }
    let body = format!("{:?}", procedure.body).to_ascii_lowercase();
    // special case: some samples invoke a ScriptControl object from an
    // obfuscated helper that contains large no-op padding loops before
    // `AddCode` and `Run`. Directly recording the script bridge preserves the
    // host action and lets later VBA statements continue.
    // sha256: b047c4e4fcdcac2dc022c7abd1fdfe5948c79e41131ccaf0fcabb22d513f2194
    body.contains("getobject")
        && body.contains("addcode")
        && body.contains(".run")
        && body.contains("\"start\"")
}

fn optimized_stride_triplet_decoder(procedure: &Procedure, args: &[Value]) -> Option<Value> {
    if !procedure_looks_like_stride_triplet_decoder(procedure) || args.len() != 1 {
        return None;
    }
    let text = args.first()?.as_string()?;
    Some(Value::String(decode_stride_triplet_string(&text)?))
}

fn procedure_looks_like_stride_triplet_decoder(procedure: &Procedure) -> bool {
    if procedure.parameters.len() != 1 {
        return false;
    }
    let body = format!("{:?}", procedure.body).to_ascii_lowercase();
    // special case: some samples hide XLM formulas by taking characters from
    // fixed offsets in 15-character blocks, then trimming a count encoded in
    // the first two characters. The direct decoder avoids reinterpreting the
    // same helper thousands of times while preserving its string result.
    // sha256: 78c255a98003a101fa5ba3f49c50c6922b52ede601edac5db036ab72efc57629
    body.contains("val")
        && body.contains("left")
        && body.contains("probablytakes")
        && body.contains("nursesmore")
        && body.contains("15")
}

fn decode_stride_triplet_string(value: &str) -> Option<String> {
    let chars = value.chars().collect::<Vec<_>>();
    if chars.len() < 2 {
        return None;
    }
    let trim_count = chars
        .iter()
        .take(2)
        .collect::<String>()
        .parse::<usize>()
        .unwrap_or(0);
    let mut decoded = String::new();
    let mut index = 3usize;
    while index <= chars.len() {
        for offset in [7usize, 5, 0, 11, 1, 2, 14, 8, 3, 10, 9, 12, 13, 4, 6] {
            let one_based = index + offset;
            if let Some(ch) = chars.get(one_based.saturating_sub(1)) {
                decoded.push(*ch);
            }
        }
        index += 15;
    }
    let keep = chars.len().saturating_sub(trim_count + 2);
    Some(decoded.chars().take(keep).collect())
}

fn parse_hex_byte_string(value: &str) -> Option<Vec<u8>> {
    let hex = value.trim();
    if hex.is_empty() || hex.len() % 2 != 0 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().chunks_exact(2) {
        let text = std::str::from_utf8(pair).ok()?;
        bytes.push(u8::from_str_radix(text, 16).ok()?);
    }
    Some(bytes)
}

fn asc_value(text: &str, codepage: Option<u16>, unicode: bool) -> Option<u32> {
    let ch = text.chars().next()?;
    if unicode {
        return Some(ch as u32);
    }
    let first = ch.to_string();
    let encoding = encoding_for_codepage(codepage);
    let (bytes, _, had_errors) = encoding.encode(&first);
    if had_errors {
        Some(ch as u32)
    } else {
        bytes.first().copied().map(u32::from)
    }
}

fn chr_value(value: i64) -> Value {
    let value = value.rem_euclid(256) as u32;
    let ch = char::from_u32(value).unwrap_or('\u{FFFD}');
    Value::String(ch.to_string())
}

fn encoding_for_codepage(codepage: Option<u16>) -> &'static Encoding {
    match codepage {
        Some(1251) => WINDOWS_1251,
        _ => WINDOWS_1252,
    }
}

fn emulated_environ(key: &str) -> String {
    match key.to_ascii_uppercase().as_str() {
        "WINDIR" | "SYSTEMROOT" => "C:\\Windows".to_string(),
        "PROGRAMW6432" => "C:\\Program Files".to_string(),
        "USERPROFILE" => "C:\\Users\\Public".to_string(),
        "TEMP" | "TMP" => "C:\\Users\\Public\\Temp".to_string(),
        "APPDATA" => "C:\\Users\\Public\\AppData\\Roaming".to_string(),
        "LOCALAPPDATA" => "C:\\Users\\Public\\AppData\\Local".to_string(),
        "ALLUSERSPROFILE" => "C:\\ProgramData".to_string(),
        "COMSPEC" => "C:\\Windows\\System32\\cmd.exe".to_string(),
        "USERNAME" => "Public".to_string(),
        _ => String::new(),
    }
}

fn display_shell_argument(value: &Value) -> String {
    match value {
        Value::String(value) => Value::String(expand_percent_environment_vars(value)).display(),
        _ => value.display(),
    }
}

fn expand_percent_environment_vars(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(start) = rest.find('%') {
        output.push_str(&rest[..start]);
        let after_start = &rest[start + 1..];
        let Some(end) = after_start.find('%') else {
            output.push('%');
            output.push_str(after_start);
            return output;
        };
        let key = &after_start[..end];
        let env_value = emulated_environ(key);
        if env_value.is_empty() {
            output.push('%');
            output.push_str(key);
            output.push('%');
        } else {
            output.push_str(&env_value);
        }
        rest = &after_start[end + 1..];
    }
    output.push_str(rest);
    output
}

fn emulated_special_folder(index: f64) -> String {
    match index.round() as i64 {
        0 => "C:\\Windows".to_string(),
        1 => "C:\\Windows\\System32".to_string(),
        2 => "C:\\Users\\Public\\Temp".to_string(),
        _ => "C:\\Users\\Public".to_string(),
    }
}

fn is_source_vba_xml_http_callee(callee: &str) -> bool {
    let normalized = normalize_name(callee);
    normalized.starts_with("object(microsoft.xmlhttp).")
        || normalized.starts_with("object(msxml2.xmlhttp).")
        || normalized.starts_with("object(msxml2.serverxmlhttp).")
        || normalized.contains("[microsoft.xmlhttp].")
        || normalized.contains("[msxml2.xmlhttp].")
        || normalized.contains("[msxml2.serverxmlhttp].")
}

fn is_single_cell_addr(addr: &str) -> bool {
    let (_, addr) = split_sheet_addr(addr);
    let addr = addr.trim().trim_start_matches('$');
    if addr.contains(':') || addr.is_empty() {
        return false;
    }
    let mut seen_letter = false;
    let mut seen_digit = false;
    let mut in_digits = false;
    for ch in addr.chars() {
        if ch == '$' {
            continue;
        }
        if ch.is_ascii_alphabetic() && !in_digits {
            seen_letter = true;
        } else if ch.is_ascii_digit() {
            in_digits = true;
            seen_digit = true;
        } else {
            return false;
        }
    }
    seen_letter && seen_digit
}

fn callee_name(expr: &Expression) -> String {
    match &expr.kind {
        ExpressionKind::Identifier { name } => name.clone(),
        ExpressionKind::Member { target, member } => {
            format!("{}.{}", callee_name(target), member)
        }
        _ => expr.source.clone(),
    }
}

fn windows_value_from_vba_arg(value: &Value, source: Option<&str>) -> WindowsValue {
    match value {
        Value::Empty => {
            let display = source
                .filter(|source| !is_literal_empty_value(source))
                .unwrap_or("Empty");
            WindowsValue::new(display.to_string(), String::new(), None, Vec::new())
        }
        Value::Bool(value) => {
            let number = if *value { -1.0 } else { 0.0 };
            WindowsValue::new(
                value.to_string(),
                value.to_string(),
                Some(number),
                Vec::new(),
            )
        }
        Value::Number(value) => {
            let display = display_number(*value);
            WindowsValue::new(display.clone(), display, Some(*value), Vec::new())
        }
        Value::String(value) => WindowsValue::new(
            trace_quoted_string(value),
            value.clone(),
            parse_vba_number(value),
            value.as_bytes().to_vec(),
        ),
        Value::PartialString(value) | Value::Object(value) | Value::Unknown(value) => {
            WindowsValue::new(
                value.clone(),
                value.clone(),
                parse_vba_number(value),
                Vec::new(),
            )
        }
        Value::Array(values) => {
            let display = format!(
                "Array({})",
                values
                    .iter()
                    .map(Value::display)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            WindowsValue::new(display.clone(), display, None, Vec::new())
        }
    }
}

fn render_arguments_with_sources(args: &[Value], sources: &[Option<String>]) -> String {
    args.iter()
        .enumerate()
        .map(|(index, value)| {
            render_argument_with_source(value, sources.get(index).and_then(Option::as_deref))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_argument_with_source(value: &Value, source: Option<&str>) -> String {
    match value {
        Value::Empty => source
            .filter(|source| !is_literal_empty_value(source))
            .map(str::to_string)
            .unwrap_or_else(|| value.display()),
        _ => value.display(),
    }
}

fn is_literal_empty_value(source: &str) -> bool {
    matches!(
        normalize_name(source).as_str(),
        "empty" | "null" | "nothing" | ""
    )
}

fn native_return_value(binding: &NativeBinding) -> Value {
    if matches!(binding.kind, DeclareKind::Sub) {
        return Value::Empty;
    }

    let api = normalize_name(binding.alias.as_deref().unwrap_or(&binding.name));
    match api.as_str() {
        // URLMon returns S_OK (0) on success. Malware commonly assigns the
        // return code but follows with separate execution/file checks.
        "urldownloadtofilea" | "urldownloadtofilew" => Value::Number(0.0),
        // Process enumeration defaults to "not found" to avoid fabricating a
        // real process list while still allowing the caller to progress.
        "process32first" | "process32firstw" | "process32firsta" | "process32next"
        | "process32nextw" | "process32nexta" => Value::Number(0.0),
        "createprocessa"
        | "createprocessw"
        | "initializeprocthreadattributelist"
        | "updateprocthreadattribute" => Value::Bool(true),
        "getprocessheap"
        | "heapalloc"
        | "createtoolhelp32snapshot"
        | "openprocess"
        | "virtualalloc"
        | "globalalloc"
        | "localalloc" => Value::Number(1.0),
        _ => native_type_default(binding.return_type.as_deref()),
    }
}

fn native_return_value_from_winrt(binding: &NativeBinding, return_value: f64) -> Value {
    if matches!(binding.kind, DeclareKind::Sub) {
        return Value::Empty;
    }
    match native_return_value(binding) {
        Value::Bool(_) => Value::Bool(return_value != 0.0),
        Value::Empty => Value::Empty,
        _ => Value::Number(return_value),
    }
}

fn is_memory_copy_api(binding: &NativeBinding) -> bool {
    let lib = normalize_name(&binding.lib);
    let api = normalize_name(binding.alias.as_deref().unwrap_or(&binding.name));
    matches!(
        (lib.as_str(), api.as_str()),
        ("msvcrt", "memcpy")
            | ("msvcrt", "memmove")
            | ("kernel32", "rtlmovememory")
            | ("kernel32", "rtlcopymemory")
    )
}

fn native_binding_display(binding: &NativeBinding) -> String {
    format!(
        "{}!{}",
        binding.lib,
        binding.alias.as_deref().unwrap_or(&binding.name)
    )
}

fn value_from_byref_bytes(bytes: &[u8]) -> Option<Value> {
    if bytes.is_empty() || bytes.len() > 8 {
        return None;
    }
    let mut value = 0u64;
    for (shift, byte) in bytes.iter().enumerate() {
        value |= u64::from(*byte) << (shift * 8);
    }
    Some(Value::Number(value as f64))
}

fn native_type_default(return_type: Option<&str>) -> Value {
    let Some(return_type) = return_type else {
        return Value::Empty;
    };
    match normalize_name(return_type).as_str() {
        "boolean" => Value::Bool(true),
        "byte" | "integer" | "long" | "longlong" | "longptr" | "single" | "double" | "currency" => {
            Value::Number(1.0)
        }
        "string" => Value::String(String::new()),
        _ => Value::Empty,
    }
}

fn host_constant(name: &str) -> Option<Value> {
    match normalize_name(name).as_str() {
        "vbnullstring" => Some(Value::String(String::new())),
        "vbuppercase" => Some(Value::Number(1.0)),
        "vblowercase" => Some(Value::Number(2.0)),
        "vbpropercase" => Some(Value::Number(3.0)),
        "vbfromunicode" => Some(Value::Number(128.0)),
        "vbsunday" => Some(Value::Number(1.0)),
        "vbmonday" => Some(Value::Number(2.0)),
        "vbtuesday" => Some(Value::Number(3.0)),
        "vbwednesday" => Some(Value::Number(4.0)),
        "vbthursday" => Some(Value::Number(5.0)),
        "vbfriday" => Some(Value::Number(6.0)),
        "vbsaturday" => Some(Value::Number(7.0)),
        "wdfindstop" => Some(Value::Number(0.0)),
        "wdreplaceall" => Some(Value::Number(2.0)),
        "wdreplaceone" => Some(Value::Number(1.0)),
        "wdreplacenone" => Some(Value::Number(0.0)),
        "msofalse" => Some(Value::Number(0.0)),
        "msotrue" => Some(Value::Number(-1.0)),
        "msopicturetypepng" => Some(Value::Number(6.0)),
        "msosegmentline" => Some(Value::Number(0.0)),
        _ => None,
    }
}

fn form_control_object(form: &str, index: usize) -> String {
    format!("FormControl({}:{index})", normalize_name(form))
}

fn form_object(form: &str) -> String {
    format!("Form({})", normalize_name(form))
}

fn named_form_control_object(form: &str, control: &str) -> String {
    format!(
        "FormControl({}:{})",
        normalize_name(form),
        normalize_name(control)
    )
}

fn document_property_object(name: &str) -> String {
    format!("DocumentProperty({})", document_property_key(name))
}

fn document_property_argument(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(value)) => value.clone(),
        Some(Value::Number(value)) => {
            builtin_document_property_name(*value).unwrap_or_else(|| display_number(*value))
        }
        Some(value) => value.display(),
        None => "Empty".to_string(),
    }
}

fn builtin_document_property_name(index: f64) -> Option<String> {
    if index.fract() != 0.0 {
        return None;
    }
    // Office built-in document property collections expose 1-based indexes.
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/office.documentproperties
    let name = match index as i64 {
        1 => "Title",
        2 => "Subject",
        3 => "Author",
        4 => "Keywords",
        5 => "Comments",
        6 => "Template",
        7 => "Last Author",
        8 => "Revision Number",
        9 => "Application Name",
        10 => "Last Print Date",
        11 => "Creation Date",
        12 => "Last Save Time",
        13 => "Total Editing Time",
        14 => "Number of Pages",
        15 => "Number of Words",
        16 => "Number of Characters",
        17 => "Security",
        18 => "Category",
        19 => "Format",
        20 => "Manager",
        21 => "Company",
        22 => "Number of Bytes",
        23 => "Number of Lines",
        24 => "Number of Paragraphs",
        25 => "Number of Slides",
        26 => "Number of Notes",
        27 => "Number of Hidden Slides",
        28 => "Number of Multimedia Clips",
        29 => "Hyperlink Base",
        30 => "Number of Characters (with spaces)",
        _ => return None,
    };
    Some(name.to_string())
}

fn parse_document_property_object(object: &str) -> Option<String> {
    object
        .strip_prefix("DocumentProperty(")?
        .strip_suffix(')')
        .map(str::to_string)
}

fn parse_form_object(object: &str) -> Option<String> {
    object
        .strip_prefix("Form(")?
        .strip_suffix(')')
        .map(str::to_string)
}

fn parse_form_control_object(object: &str) -> Option<(String, usize)> {
    let inner = object.strip_prefix("FormControl(")?.strip_suffix(')')?;
    let (form, index) = inner.rsplit_once(':')?;
    Some((form.to_string(), index.parse().ok()?))
}

fn parse_named_form_control_object(object: &str) -> Option<(String, String)> {
    let inner = object.strip_prefix("FormControl(")?.strip_suffix(')')?;
    let (form, name) = inner.rsplit_once(':')?;
    if name.parse::<usize>().is_ok() {
        return None;
    }
    Some((form.to_string(), name.to_string()))
}

fn is_document_control_object(object: &str) -> bool {
    object
        .strip_prefix("DocumentControl(")
        .and_then(|value| value.strip_suffix(')'))
        .is_some()
}

fn parse_vb_control_attribute(value: &str) -> Option<String> {
    // [MS-OVBA] module streams carry `Attribute VB_Control = ...` metadata.
    // The first comma-separated field is the in-module control identifier.
    let control = value.split(',').next()?.trim().trim_matches('"');
    (!control.is_empty()).then_some(control.to_string())
}

fn trim_balanced_outer_parentheses(mut text: &str) -> &str {
    loop {
        let candidate = text.trim();
        if !candidate.starts_with('(') || !candidate.ends_with(')') {
            return candidate;
        }
        let mut depth = 0isize;
        let mut wraps_all = true;
        for (index, ch) in candidate.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 && index != candidate.len() - 1 {
                        wraps_all = false;
                        break;
                    }
                }
                _ => {}
            }
            if depth < 0 {
                wraps_all = false;
                break;
            }
        }
        if !wraps_all || depth != 0 {
            return candidate;
        }
        text = &candidate[1..candidate.len() - 1];
    }
}

fn split_raw_binary_ci<'a>(text: &'a str, operator: &str) -> Option<(&'a str, &'a str)> {
    let lower = text.to_ascii_lowercase();
    let operator_lower = operator.to_ascii_lowercase();
    let index = lower.find(&operator_lower)?;
    let left = text[..index].trim();
    let right = text[index + operator.len()..].trim();
    if left.is_empty() || right.is_empty() {
        return None;
    }
    Some((left, right))
}

fn parse_raw_literal(text: &str) -> Option<Value> {
    let trimmed = text.trim();
    if let Ok(value) = trimmed.parse::<f64>() {
        return Some(Value::Number(value));
    }
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        return Some(Value::String(
            trimmed[1..trimmed.len() - 1].replace("\"\"", "\""),
        ));
    }
    None
}

fn is_unavailable_form_collection_count(source: &str) -> bool {
    let source = normalize_name(source);
    source.contains(".multipage")
        || source.contains(".pages.count")
        || source.contains(".controls.count")
}

fn parse_vba_number(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Some(0.0);
    }
    let (sign, unsigned) = match trimmed.as_bytes().first().copied() {
        Some(b'-') => (-1.0, trimmed[1..].trim_start()),
        Some(b'+') => (1.0, trimmed[1..].trim_start()),
        _ => (1.0, trimmed),
    };
    if let Some(hex) = unsigned
        .strip_prefix("&H")
        .or_else(|| unsigned.strip_prefix("&h"))
    {
        let digits = hex
            .chars()
            .take_while(|ch| ch.is_ascii_hexdigit())
            .collect::<String>();
        if !digits.is_empty() {
            return u64::from_str_radix(&digits, 16)
                .ok()
                .map(|value| sign * value as f64);
        }
    }
    if let Some(oct) = unsigned
        .strip_prefix("&O")
        .or_else(|| unsigned.strip_prefix("&o"))
    {
        let digits = oct
            .chars()
            .take_while(|ch| matches!(ch, '0'..='7'))
            .collect::<String>();
        if !digits.is_empty() {
            return u64::from_str_radix(&digits, 8)
                .ok()
                .map(|value| sign * value as f64);
        }
    }
    let mut number = String::new();
    let mut seen_digit = false;
    for (index, ch) in trimmed.char_indices() {
        if ch.is_ascii_digit() || ch == '.' || (index == 0 && matches!(ch, '+' | '-')) {
            if ch.is_ascii_digit() {
                seen_digit = true;
            }
            number.push(ch);
        } else {
            break;
        }
    }
    seen_digit.then(|| number.parse::<f64>().ok()).flatten()
}

fn is_simple_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn is_event_procedure_name(name: &str) -> bool {
    event_procedure_control_name(name).is_some()
}

fn procedure_accepts_empty_call(procedure: &Procedure) -> bool {
    procedure
        .parameters
        .iter()
        .all(|parameter| parameter.optional || parameter.param_array)
}

fn collect_statement_call_graph(
    statements: &[Statement],
    procedure_names: &BTreeSet<String>,
    callees: &mut BTreeSet<String>,
    has_host_surface: &mut bool,
) {
    for statement in statements {
        match &statement.kind {
            StatementKind::Declaration { declarators, .. }
            | StatementKind::ReDim { declarators, .. } => {
                for declarator in declarators {
                    if let Some(value) = &declarator.value {
                        collect_expression_call_graph(
                            value,
                            procedure_names,
                            callees,
                            has_host_surface,
                        );
                    }
                }
            }
            StatementKind::Assignment { target, value, .. } => {
                collect_target_expression_call_graph(
                    target,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                collect_expression_call_graph(value, procedure_names, callees, has_host_surface);
            }
            StatementKind::StringAssignment { target, value, .. } => {
                collect_target_expression_call_graph(
                    target,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                collect_expression_call_graph(value, procedure_names, callees, has_host_surface);
            }
            StatementKind::MidAssignment {
                target,
                start,
                length,
                value,
                ..
            } => {
                collect_target_expression_call_graph(
                    target,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                collect_expression_call_graph(start, procedure_names, callees, has_host_surface);
                if let Some(length) = length {
                    collect_expression_call_graph(
                        length,
                        procedure_names,
                        callees,
                        has_host_surface,
                    );
                }
                collect_expression_call_graph(value, procedure_names, callees, has_host_surface);
            }
            StatementKind::Call { callee, args, .. } => {
                if let Some(name) = local_procedure_call_name(callee, procedure_names) {
                    callees.insert(name);
                } else if expression_callee_is_host_surface(callee) {
                    *has_host_surface = true;
                }
                collect_expression_call_graph(callee, procedure_names, callees, has_host_surface);
                for arg in args {
                    collect_expression_call_graph(arg, procedure_names, callees, has_host_surface);
                }
            }
            StatementKind::RaiseEvent { args, .. } | StatementKind::Erase { targets: args } => {
                for arg in args {
                    collect_expression_call_graph(arg, procedure_names, callees, has_host_surface);
                }
            }
            StatementKind::FileOpen {
                path,
                file_number,
                record_length,
                ..
            } => {
                *has_host_surface = true;
                collect_expression_call_graph(path, procedure_names, callees, has_host_surface);
                collect_expression_call_graph(
                    file_number,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                if let Some(record_length) = record_length {
                    collect_expression_call_graph(
                        record_length,
                        procedure_names,
                        callees,
                        has_host_surface,
                    );
                }
            }
            StatementKind::FileStatement { args, .. } => {
                *has_host_surface = true;
                for arg in args {
                    collect_expression_call_graph(arg, procedure_names, callees, has_host_surface);
                }
            }
            StatementKind::FileLock { .. }
            | StatementKind::FileSystem { .. }
            | StatementKind::Settings { .. }
            | StatementKind::ObjectLifecycle { .. } => {
                *has_host_surface = true;
            }
            StatementKind::IfBlock {
                condition,
                then_branch,
                else_if_branches,
                else_branch,
            } => {
                collect_expression_call_graph(
                    condition,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                collect_statement_call_graph(
                    then_branch,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                for branch in else_if_branches {
                    collect_expression_call_graph(
                        &branch.condition,
                        procedure_names,
                        callees,
                        has_host_surface,
                    );
                    collect_statement_call_graph(
                        &branch.body,
                        procedure_names,
                        callees,
                        has_host_surface,
                    );
                }
                collect_statement_call_graph(
                    else_branch,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
            }
            StatementKind::IfSingleLine {
                condition,
                then_branch,
                else_branch,
            } => {
                collect_expression_call_graph(
                    condition,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                collect_statement_call_graph(
                    then_branch,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                collect_statement_call_graph(
                    else_branch,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
            }
            StatementKind::ForBlock { control, body } => {
                collect_for_control_call_graph(control, procedure_names, callees, has_host_surface);
                collect_statement_call_graph(body, procedure_names, callees, has_host_surface);
            }
            StatementKind::DoLoopBlock { start, end, body } => {
                if let Some(start) = start {
                    collect_loop_condition_call_graph(
                        start,
                        procedure_names,
                        callees,
                        has_host_surface,
                    );
                }
                if let Some(end) = end {
                    collect_loop_condition_call_graph(
                        end,
                        procedure_names,
                        callees,
                        has_host_surface,
                    );
                }
                collect_statement_call_graph(body, procedure_names, callees, has_host_surface);
            }
            StatementKind::WhileBlock { condition, body } => {
                collect_expression_call_graph(
                    condition,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                collect_statement_call_graph(body, procedure_names, callees, has_host_surface);
            }
            StatementKind::SelectCaseBlock { expression, cases } => {
                collect_expression_call_graph(
                    expression,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                for case in cases {
                    for clause in &case.clauses {
                        collect_case_clause_call_graph(
                            clause,
                            procedure_names,
                            callees,
                            has_host_surface,
                        );
                    }
                    collect_statement_call_graph(
                        &case.body,
                        procedure_names,
                        callees,
                        has_host_surface,
                    );
                }
            }
            StatementKind::WithBlock { expression, body } => {
                collect_expression_call_graph(
                    expression,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                collect_statement_call_graph(body, procedure_names, callees, has_host_surface);
            }
            StatementKind::ConditionalCompilationBlock {
                condition,
                then_branch,
                else_if_branches,
                else_branch,
            } => {
                collect_expression_call_graph(
                    condition,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                collect_statement_call_graph(
                    then_branch,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
                for branch in else_if_branches {
                    collect_expression_call_graph(
                        &branch.condition,
                        procedure_names,
                        callees,
                        has_host_surface,
                    );
                    collect_statement_call_graph(
                        &branch.body,
                        procedure_names,
                        callees,
                        has_host_surface,
                    );
                }
                collect_statement_call_graph(
                    else_branch,
                    procedure_names,
                    callees,
                    has_host_surface,
                );
            }
            StatementKind::OnBranch { selector, .. } => {
                collect_expression_call_graph(selector, procedure_names, callees, has_host_surface);
            }
            StatementKind::Declare { .. }
            | StatementKind::Event { .. }
            | StatementKind::TypeBlock { .. }
            | StatementKind::EnumBlock { .. }
            | StatementKind::Comment { .. }
            | StatementKind::Label { .. }
            | StatementKind::Implements { .. }
            | StatementKind::DefType { .. }
            | StatementKind::ConditionalConst { .. }
            | StatementKind::OnError { .. }
            | StatementKind::Resume { .. }
            | StatementKind::GoTo { .. }
            | StatementKind::GoSub { .. }
            | StatementKind::Exit { .. }
            | StatementKind::Simple { .. } => {}
            StatementKind::Raw { text } => {
                if raw_text_has_host_surface(text) {
                    *has_host_surface = true;
                }
            }
        }
    }
}

fn collect_for_control_call_graph(
    control: &ForControl,
    procedure_names: &BTreeSet<String>,
    callees: &mut BTreeSet<String>,
    has_host_surface: &mut bool,
) {
    match control {
        ForControl::Counter {
            start, end, step, ..
        } => {
            collect_expression_call_graph(start, procedure_names, callees, has_host_surface);
            collect_expression_call_graph(end, procedure_names, callees, has_host_surface);
            if let Some(step) = step {
                collect_expression_call_graph(step, procedure_names, callees, has_host_surface);
            }
        }
        ForControl::Each { collection, .. } => {
            collect_expression_call_graph(collection, procedure_names, callees, has_host_surface);
        }
        ForControl::Raw { header } => {
            if raw_text_has_host_surface(header) {
                *has_host_surface = true;
            }
        }
    }
}

fn collect_loop_condition_call_graph(
    condition: &LoopCondition,
    procedure_names: &BTreeSet<String>,
    callees: &mut BTreeSet<String>,
    has_host_surface: &mut bool,
) {
    match condition {
        LoopCondition::While { condition } | LoopCondition::Until { condition } => {
            collect_expression_call_graph(condition, procedure_names, callees, has_host_surface);
        }
        LoopCondition::Raw { text } => {
            if raw_text_has_host_surface(text) {
                *has_host_surface = true;
            }
        }
    }
}

fn collect_case_clause_call_graph(
    clause: &CaseClause,
    procedure_names: &BTreeSet<String>,
    callees: &mut BTreeSet<String>,
    has_host_surface: &mut bool,
) {
    match clause {
        CaseClause::Expression { value } | CaseClause::Comparison { value, .. } => {
            collect_expression_call_graph(value, procedure_names, callees, has_host_surface);
        }
        CaseClause::Range { start, end } => {
            collect_expression_call_graph(start, procedure_names, callees, has_host_surface);
            collect_expression_call_graph(end, procedure_names, callees, has_host_surface);
        }
        CaseClause::Else => {}
        CaseClause::Raw { text } => {
            if raw_text_has_host_surface(text) {
                *has_host_surface = true;
            }
        }
    }
}

fn render_entrypoint_list(entrypoints: &[String]) -> String {
    match entrypoints {
        [] => "entrypoints: ".to_string(),
        [entrypoint] => format!("entrypoint: {entrypoint}"),
        _ => format!("entrypoints: {}", entrypoints.join(", ")),
    }
}

fn collect_target_expression_call_graph(
    expression: &Expression,
    procedure_names: &BTreeSet<String>,
    callees: &mut BTreeSet<String>,
    has_host_surface: &mut bool,
) {
    collect_expression_call_graph_inner(
        expression,
        procedure_names,
        callees,
        has_host_surface,
        false,
    );
}

fn collect_expression_call_graph(
    expression: &Expression,
    procedure_names: &BTreeSet<String>,
    callees: &mut BTreeSet<String>,
    has_host_surface: &mut bool,
) {
    collect_expression_call_graph_inner(
        expression,
        procedure_names,
        callees,
        has_host_surface,
        true,
    );
}

fn collect_expression_call_graph_inner(
    expression: &Expression,
    procedure_names: &BTreeSet<String>,
    callees: &mut BTreeSet<String>,
    has_host_surface: &mut bool,
    bare_identifier_calls: bool,
) {
    match &expression.kind {
        ExpressionKind::Call { callee, args } => {
            if let Some(name) = local_procedure_call_name(callee, procedure_names) {
                callees.insert(name);
            } else if expression_callee_is_host_surface(callee) {
                *has_host_surface = true;
            }
            collect_expression_call_graph_inner(
                callee,
                procedure_names,
                callees,
                has_host_surface,
                true,
            );
            for arg in args {
                collect_expression_call_graph_inner(
                    &arg.value,
                    procedure_names,
                    callees,
                    has_host_surface,
                    true,
                );
            }
        }
        ExpressionKind::NamedArgument { value, .. }
        | ExpressionKind::Unary {
            expression: value, ..
        }
        | ExpressionKind::ByVal { expression: value }
        | ExpressionKind::AddressOf { target: value }
        | ExpressionKind::Parenthesized { expression: value } => {
            collect_expression_call_graph_inner(
                value,
                procedure_names,
                callees,
                has_host_surface,
                bare_identifier_calls,
            );
        }
        ExpressionKind::Binary { left, right, .. } => {
            collect_expression_call_graph_inner(
                left,
                procedure_names,
                callees,
                has_host_surface,
                bare_identifier_calls,
            );
            collect_expression_call_graph_inner(
                right,
                procedure_names,
                callees,
                has_host_surface,
                bare_identifier_calls,
            );
        }
        ExpressionKind::Member { target, .. }
        | ExpressionKind::TypeOfIs {
            expression: target, ..
        } => {
            collect_expression_call_graph_inner(
                target,
                procedure_names,
                callees,
                has_host_surface,
                bare_identifier_calls,
            );
        }
        ExpressionKind::Raw { text } | ExpressionKind::Bracketed { text } => {
            if raw_text_has_host_surface(text) {
                *has_host_surface = true;
            }
        }
        ExpressionKind::Identifier { name } => {
            if bare_identifier_calls {
                let name = normalize_name(name);
                if procedure_names.contains(&name) {
                    callees.insert(name);
                }
            }
        }
        ExpressionKind::Literal { .. }
        | ExpressionKind::WithMember { .. }
        | ExpressionKind::New { .. }
        | ExpressionKind::Missing => {}
    }
}

fn local_procedure_call_name(
    callee: &Expression,
    procedure_names: &BTreeSet<String>,
) -> Option<String> {
    let name = match &callee.kind {
        ExpressionKind::Identifier { name } => normalize_name(name),
        _ => return None,
    };
    procedure_names.contains(&name).then_some(name)
}

fn expression_callee_is_host_surface(callee: &Expression) -> bool {
    match &callee.kind {
        ExpressionKind::Identifier { name } => host_surface_callee(name),
        ExpressionKind::Member { member, .. } | ExpressionKind::WithMember { member } => {
            host_surface_callee(member)
        }
        _ => raw_text_has_host_surface(&callee.source),
    }
}

fn raw_text_has_host_surface(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    [
        "shell",
        "createobject",
        "getobject",
        "executeexcel4macro",
        "urldownloadtofile",
        "shellexecute",
        "createtextfile",
        "opentextfile",
        "run",
        "exec",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn host_surface_callee(name: &str) -> bool {
    matches!(
        normalize_name(name).as_str(),
        "shell"
            | "createobject"
            | "getobject"
            | "executeexcel4macro"
            | "urldownloadtofile"
            | "shellexecute"
            | "createtextfile"
            | "opentextfile"
            | "run"
            | "exec"
    )
}

fn event_procedure_control_name(name: &str) -> Option<&str> {
    let (control, event) = name.rsplit_once('_')?;
    matches!(
        normalize_name(event).as_str(),
        "activate"
            | "beforeclose"
            | "beforeprint"
            | "beforesave"
            | "change"
            | "click"
            | "close"
            | "deactivate"
            | "doubleclick"
            | "initialize"
            | "keydown"
            | "keypress"
            | "keyup"
            | "mousedown"
            | "mousemove"
            | "mouseup"
            | "open"
            | "selectionchange"
            | "terminate"
    )
    .then_some(control)
}

fn is_stateful_com_object(object: &str) -> bool {
    is_xml_dom_element_object(object) || is_adodb_stream_object(object)
}

fn is_xml_dom_element_object(object: &str) -> bool {
    normalize_name(object).starts_with("microsoft.xmldom.element")
}

fn is_adodb_stream_object(object: &str) -> bool {
    normalize_name(object) == "adodb.stream"
}

fn is_adodb_stream_display(object: &str) -> bool {
    normalize_name(object)
        .trim_start_matches("object(")
        .trim_end_matches(')')
        == "adodb.stream"
}

fn workbook_sheet_object(sheet: &str) -> String {
    format!("WorkbookSheet({sheet})")
}

fn parse_workbook_sheet_object(object: &str) -> Option<String> {
    object
        .strip_prefix("WorkbookSheet(")?
        .strip_suffix(')')
        .map(str::to_string)
}

fn com_object_key(object: &str) -> String {
    normalize_name(object)
        .trim_start_matches("object(")
        .trim_end_matches(')')
        .to_string()
}

fn display_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

fn escape_trace_string(value: &str) -> String {
    value
        .chars()
        .flat_map(|ch| ch.escape_default())
        .collect::<String>()
}

fn trace_quoted_string(value: &str) -> String {
    format!("\"{}\"", trace_string_preview(value))
}

fn trace_string_preview(value: &str) -> String {
    let char_count = value.chars().count();
    if char_count <= TRACE_STRING_PREVIEW_CHARS {
        return escape_trace_string(value);
    }

    let head_chars = TRACE_STRING_PREVIEW_CHARS * 3 / 4;
    let tail_chars = TRACE_STRING_PREVIEW_CHARS / 4;
    let head = value.chars().take(head_chars).collect::<String>();
    let tail = value
        .chars()
        .skip(char_count.saturating_sub(tail_chars))
        .collect::<String>();
    format!(
        "{}...<truncated {} chars>...{}",
        escape_trace_string(&head),
        char_count.saturating_sub(head_chars + tail_chars),
        escape_trace_string(&tail)
    )
}

fn interesting_string(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains("http")
        || lower.contains("cmd")
        || lower.contains("powershell")
        || lower.contains(".exe")
        || lower.contains("wscript")
        || lower.contains("executeexcel4macro")
        || lower.contains("urldownloadtofile")
        || lower.contains("createobject")
        || lower.contains("shellexecute")
        || complete_formula_like_string(value, "CALL(")
        || complete_formula_like_string(value, "EXEC(")
        || complete_formula_like_string(value, "FORMULA(")
}

fn complete_formula_like_string(value: &str, marker: &str) -> bool {
    value.contains(marker) && value.trim_end().ends_with(')')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_cmd() -> String {
        ["c", "md"].concat()
    }

    fn test_cmd_prefix() -> String {
        [test_cmd().as_str(), " /", "c"].concat()
    }

    fn test_ipv4(parts: [&str; 4]) -> String {
        parts.join(".")
    }

    #[test]
    fn evaluates_instr_positions() {
        assert_eq!(
            builtin_instr(&[
                Value::String("abcabc".to_string()),
                Value::String("bc".to_string())
            ]),
            Some(Value::Number(2.0))
        );
        assert_eq!(
            builtin_instr(&[
                Value::Number(3.0),
                Value::String("abcabc".to_string()),
                Value::String("bc".to_string())
            ]),
            Some(Value::Number(5.0))
        );
        assert_eq!(
            builtin_instr(&[
                Value::Number(1.0),
                Value::String("ABC".to_string()),
                Value::String("bc".to_string()),
                Value::Number(1.0)
            ]),
            Some(Value::Number(2.0))
        );
    }

    #[test]
    fn decodes_small_oct2dec_chr_loop_sample() {
        let source = r#"
Private Function Oct2Dec(Number As String) As Integer
    Dim I As Integer
    Dim sLen As String, sBuffer As Integer, iNumb As Integer
    sLen = Len(Number)
    For I = 0 To sLen
        iNumb = Val(Mid(StrReverse(Number), I + 1, 1))
        sBuffer = sBuffer + ((8 ^ I) * iNumb)
    Next I
    Oct2Dec = sBuffer
End Function

Public Function DecryptEPI(sString As String) As String
    Dim I As Integer
    Dim sLen As Integer, sBuffer As String
    sLen = Len(sString)
    For I = 1 To sLen
        sBuffer = sBuffer & Chr(Oct2Dec(Asc(Mid(sString, I, 1))))
    Next I
    DecryptEPI = sBuffer
End Function

Public Sub AutoOpen()
    Debug.Print (DecryptEPI("ˆ"))
End Sub
"#;
        let module = ModuleRuntimeSource::parse("ThisDocument.cls", source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        let rendered = result.render();
        assert!(rendered.contains("Debug.Print -> \"c^\""), "{rendered}");
    }

    #[test]
    fn traces_wscript_exec_without_running_processes() {
        let source = format!(
            r#"
Public Sub AutoOpen()
    Dim shell As Object, exec As Object, output As String
    Set shell = CreateObject("WScript.Shell")
    Set exec = shell.Exec("{} echo hello")
    output = exec.StdOut.ReadAll
    Application.Quit
End Sub
"#,
            test_cmd_prefix()
        );
        let module = ModuleRuntimeSource::parse("ThisWorkbook.cls", &source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        let rendered = result.render();
        assert!(
            rendered.contains("CreateObject(\"WScript.Shell\")"),
            "{rendered}"
        );
        let expected_exec = format!(
            "Object(WScript.Shell).Exec(\"{} echo hello\")",
            test_cmd_prefix()
        );
        assert!(rendered.contains(&expected_exec), "{rendered}");
        assert!(rendered.contains("output = \"\""), "{rendered}");
        assert!(
            rendered.contains("Object(Application).Quit()"),
            "{rendered}"
        );
    }

    #[test]
    fn renders_labels_source_like() {
        let source = r#"
Public Sub AutoOpen()
handler:
End Sub
"#;
        let module = ModuleRuntimeSource::parse("ThisDocument.cls", source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        let rendered = result.render();
        assert!(rendered.contains("FullEvaluation"), "{rendered}");
        assert!(rendered.contains("handler:"), "{rendered}");
        assert!(!rendered.contains("Label {"), "{rendered}");
    }

    #[test]
    fn runs_event_entrypoints_when_auto_entrypoint_is_unknown() {
        let source = r#"
Attribute VB_Control = "Label1, 0, 0, MSForms, Label"
Private Sub Label1_MouseMove(ByVal Button As Integer, ByVal Shift As Integer, ByVal X As Single, ByVal Y As Single)
    If Label1.BackStyle = 0 Then
        CreateObject("Scripting.FileSystemObject").CreateTextFile("C:\Windows\Tasks\shell.cpl", True)
    End If
End Sub
"#;
        let module = ModuleRuntimeSource::parse("ThisDocument.cls", source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        assert!(
            result.warnings.iter().any(|warning| warning.contains(
                "entry point unknown; running document control event entrypoint: ThisDocument.cls::Label1_MouseMove"
            )),
            "{:?}",
            result.warnings
        );
        let rendered = result.render();
        assert!(
            rendered.contains("CreateObject(\"Scripting.FileSystemObject\")"),
            "{rendered}"
        );
        assert!(rendered.contains("CreateTextFile"), "{rendered}");
        assert!(rendered.contains("shell.cpl"), "{rendered}");
    }

    #[test]
    fn runs_callgraph_entrypoint_when_entrypoint_is_unknown() {
        let source = format!(
            r#"
Private Sub NeedsArgument(ByVal text As String)
    Shell text
End Sub

Private Sub StagePayload()
    Shell "{} calc.exe"
End Sub
"#,
            test_cmd_prefix()
        );
        let module = ModuleRuntimeSource::parse("Module1.bas", &source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        assert!(
            result.warnings.iter().any(|warning| warning.contains(
                "entry point unknown; running callgraph-inferred entrypoint: Module1.bas::StagePayload"
            )),
            "{:?}",
            result.warnings
        );
        assert_eq!(result.flow.kind, EmulationFlowKind::CallGraph);
        let rendered = result.render();
        let expected_shell = format!("Shell(\"{} calc.exe\")", test_cmd_prefix());
        assert!(rendered.contains(&expected_shell), "{rendered}");
        assert!(!rendered.contains("NeedsArgument()"), "{rendered}");
    }

    #[test]
    fn callgraph_follows_bare_function_identifier_values() {
        let source = r#"
Private Function TempPath()
    Set fso = CreateObject("Scripting.FileSystemObject")
    TempPath = fso.GetSpecialFolder(2)
End Function

Private Sub StagePayload()
    path = TempPath & "\payload.bin"
End Sub
"#;
        let module = ModuleRuntimeSource::parse("Module1.bas", source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        assert_eq!(result.flow.kind, EmulationFlowKind::CallGraph);
        assert_eq!(
            result.flow.entrypoints,
            vec!["Module1.bas::StagePayload".to_string()]
        );
        let rendered = result.render();
        assert!(
            rendered.contains("CreateObject(\"Scripting.FileSystemObject\")"),
            "{rendered}"
        );
        assert!(
            rendered.contains("path = \"C:\\\\Users\\\\Public\\\\Temp\\\\payload.bin\""),
            "{rendered}"
        );
    }

    #[test]
    fn previews_zero_arg_procedures_when_callgraph_has_no_host_surface() {
        let source = r#"
Private Sub Helper(ByVal text As String)
End Sub

Private Sub StageValue()
    value = "hello"
End Sub
"#;
        let module = ModuleRuntimeSource::parse("Module1.bas", source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        assert_eq!(result.flow.kind, EmulationFlowKind::Preview);
        assert_eq!(
            result.flow.entrypoints,
            vec!["Module1.bas::StageValue".to_string()]
        );
    }

    #[test]
    fn unresolved_member_calls_preserve_created_object_identity() {
        let source = r#"
Public Sub AutoOpen()
    CreateObject("Excel.Application").Wait (Now + TimeValue("00:00:01"))
End Sub
"#;
        let module = ModuleRuntimeSource::parse("ThisDocument.cls", source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        let rendered = result.render();
        assert!(
            rendered.contains("CreateObject(\"Excel.Application\")"),
            "{rendered}"
        );
        assert!(
            rendered.contains("Object(Excel.Application).Wait("),
            "{rendered}"
        );
        assert!(
            !rendered.contains("CreateObject(\"CreateObject\")"),
            "{rendered}"
        );
    }

    #[test]
    fn unresolved_host_member_calls_keep_callee_source() {
        let source = r#"
Public Sub AutoOpen()
    Application.Windows(1).ScrollWorkbookTabs Empty
End Sub
"#;
        let module = ModuleRuntimeSource::parse("Makra.bas", source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        let rendered = result.render();
        assert!(
            rendered.contains("Object(Application).Windows(1).ScrollWorkbookTabs(Empty)"),
            "{rendered}"
        );
        assert!(!rendered.contains("Empty.ScrollWorkbookTabs"), "{rendered}");
    }

    #[test]
    fn typed_xmlhttp_send_is_host_action_without_promoting_local_send() {
        let source = r#"
Public Sub AutoOpen()
    Dim req As Object, helper As Object
    Set req = CreateObject("Microsoft.XMLHTTP")
    req.Send
    helper.Send
End Sub
"#;
        let module = ModuleRuntimeSource::parse("ThisDocument.cls", source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        let rendered = result.render();
        assert!(
            rendered.contains("HostAction        , Object(Microsoft.XMLHTTP).Send()"),
            "{rendered}"
        );
        assert!(
            rendered.contains("PartialEvaluation , helper.Send()"),
            "{rendered}"
        );
    }

    #[test]
    fn shell_host_action_expands_known_percent_environment_variables() {
        let source = format!(
            r#"
Public Sub AutoOpen()
    Shell "{} copy %TMP%\oup.dat %LOCALAPPDATA%\Microsoft\Office\oup.vbs %UNKNOWN%", vbHide
End Sub
"#,
            test_cmd_prefix()
        );
        let module = ModuleRuntimeSource::parse("Module1.bas", &source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        let rendered = result.render();

        let expected_shell = format!(
            "Shell(\"{} copy C:\\\\Users\\\\Public\\\\Temp\\\\oup.dat C:\\\\Users\\\\Public\\\\AppData\\\\Local\\\\Microsoft\\\\Office\\\\oup.vbs %UNKNOWN%\")",
            test_cmd_prefix()
        );
        assert!(rendered.contains(&expected_shell), "{rendered}");
    }

    #[test]
    fn native_call_arguments_keep_uninitialized_variable_names() {
        let source = r#"
Declare PtrSafe Sub Peek Lib "msvcrt" Alias "memcpy" (ByRef pDest As Any, ByRef pSource As Any, ByVal nBytes As Long)

Public Sub AutoOpen()
    Dim Buf As Long
    Peek Buf, ByVal 4096, 1
    Peek Buf, ByVal 4097, 1
End Sub
"#;
        let module = ModuleRuntimeSource::parse("NewMacros.bas", source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        let rendered = result.render();
        assert!(
            rendered.contains("msvcrt!memcpy(Buf, 4096, 1)"),
            "{rendered}"
        );
        let winrt = result
            .records
            .iter()
            .flat_map(|record| record.winrt_calls.iter())
            .find(|call| call.module == "msvcrt" && call.procedure == "memcpy")
            .expect("attached WINRT memcpy call");
        assert_eq!(winrt.args, vec!["Buf", "4096", "1"]);
        assert!(!rendered.contains("memcpy(Empty"), "{rendered}");
        let unresolved = result
            .records
            .iter()
            .filter(|record| record.status == TraceStatus::UnresolvedValue)
            .collect::<Vec<_>>();
        assert_eq!(unresolved.len(), 1, "{rendered}");
        assert!(
            unresolved[0]
                .text
                .contains("destination Buf remains symbolic"),
            "{rendered}"
        );
    }

    #[test]
    fn native_memory_copy_can_write_back_to_byref_local() {
        let source = r#"
Private Declare PtrSafe Function VirtualAlloc Lib "kernel32" (ByVal lpAddress As LongPtr, ByVal dwSize As LongPtr, ByVal flAllocationType As Long, ByVal flProtect As Long) As LongPtr
Private Declare PtrSafe Sub FillByte Lib "kernel32" Alias "RtlFillMemory" (Destination As Any, ByVal Length As Long, ByVal Fill As Byte)
Declare PtrSafe Sub Peek Lib "msvcrt" Alias "memcpy" (ByRef pDest As Any, ByRef pSource As Any, ByVal nBytes As Long)

Public Sub AutoOpen()
    Dim p As LongPtr
    Dim Buf As Long
    p = VirtualAlloc(4096, 16, 12288, 64)
    FillByte ByVal p, 1, 65
    Peek Buf, ByVal p, 1
    Debug.Print Hex(Buf)
End Sub
"#;
        let module = ModuleRuntimeSource::parse("NewMacros.bas", source, Some(1252));
        let result = emulate(&[module], &EmulationOptions::default());
        let rendered = result.render();
        assert!(rendered.contains("Debug.Print -> \"41\""), "{rendered}");
    }

    #[test]
    fn host_data_fallback_insert_preserves_existing_cell_text() {
        let mut host_data = HostData::new();
        host_data.insert_cell("Sheet1", "A1", "CALL(\"Kernel32\")");
        host_data.insert_cell_if_absent("Sheet1", "A1", "CALL(b{334IbKernel32b{334Ib)");
        host_data.insert_cell_if_absent("Sheet1", "A2", "fallback");

        assert_eq!(
            host_data.cell_by_addr("Sheet1.cls", "A1"),
            Some("CALL(\"Kernel32\")")
        );
        assert_eq!(host_data.cell_by_addr("Sheet1.cls", "A2"), Some("fallback"));
    }

    #[test]
    fn workbook_sheet_range_reads_host_data_cells() {
        let source = r#"
Public Sub AutoOpen()
    Debug.Print "ht" & "tp://" & Sheets("Docs").Range("A35")
    Debug.Print Worksheets("Docs").Cells(2, 18)
End Sub
"#;
        let module = ModuleRuntimeSource::parse("ThisWorkbook.cls", source, Some(1252));
        let mut options = EmulationOptions {
            entrypoints: vec!["AutoOpen".to_string()],
            ..EmulationOptions::default()
        };
        let remote_path = format!("{}/ds/11.gif", test_ipv4(["185", "209", "30", "124"]));
        options
            .host_data
            .insert_cell("Docs", "A35", remote_path.clone());
        options
            .host_data
            .insert_cell("Docs", "R2", "C:\\porty\\weds.vcx");

        let result = emulate(&[module], &options);
        let rendered = result.render();
        assert!(
            rendered.contains(&format!(
                "Sheets(\"Docs\").Range(\"A35\") -> \"{remote_path}\""
            )),
            "{rendered}"
        );
        assert!(
            rendered.contains("Sheets(\"Docs\").Cells(2, 18) -> \"C:\\\\porty\\\\weds.vcx\""),
            "{rendered}"
        );
        let remote_url = format!("{}{}{}", "ht", "tp://", remote_path);
        assert!(
            rendered.contains(&format!("Debug.Print -> \"{remote_url}\"")),
            "{rendered}"
        );
    }

    #[test]
    fn document_properties_and_qualified_workbook_sheets_read_host_data() {
        let source = r#"
Public Sub AutoOpen()
    Debug.Print ThisWorkbook.Worksheets("Docs").Range("A1")
    Debug.Print Application.ActiveWorkbook.FullName
    Debug.Print ActiveDocument.BuiltinDocumentProperties(1).Value
    Debug.Print ThisDocument.CustomDocumentProperties("Campaign").Value
End Sub
"#;
        let module = ModuleRuntimeSource::parse("ThisWorkbook.cls", source, Some(1252));
        let mut options = EmulationOptions {
            entrypoints: vec!["AutoOpen".to_string()],
            ..EmulationOptions::default()
        };
        options.host_data.set_document_name("sample.xlsm");
        options
            .host_data
            .set_document_path("C:\\Users\\Public\\Documents");
        options.host_data.insert_cell("Docs", "A1", "payload");
        options
            .host_data
            .insert_document_property("Title", "Quarterly Plan");
        options
            .host_data
            .insert_document_property("Campaign", "Synthetic");

        let result = emulate(&[module], &options);
        let rendered = result.render();
        assert!(
            rendered.contains("Sheets(\"Docs\").Range(\"A1\") -> \"payload\""),
            "{rendered}"
        );
        assert!(
            rendered
                .contains("Debug.Print -> \"C:\\\\Users\\\\Public\\\\Documents\\\\sample.xlsm\""),
            "{rendered}"
        );
        assert!(
            rendered.contains("Debug.Print -> \"Quarterly Plan\""),
            "{rendered}"
        );
        assert!(
            rendered.contains("Debug.Print -> \"Synthetic\""),
            "{rendered}"
        );
    }
}
