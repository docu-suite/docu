use serde::Serialize;

pub(crate) fn redim_preserves_values(op_type: u16) -> bool {
    // special case: compile-only Office fixtures encode Preserve in bit 0x10
    // for both Redim and RedimAs, independently of bounds and element type.
    // sha256: 083e1a78949fa90329595067f7bab88a0c028152e91ff8b95dcf40699b8a6bdb
    // sha256: b1118a8b5f1c40e9455a209b445c37761b2759833ec8ee57bb691ace90bc9ebb
    op_type & 0x10 != 0
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeModule {
    pub module_name: String,
    pub module_kind: String,
    pub stream_name: String,
    pub version: Option<u16>,
    pub vba_version: Option<u8>,
    pub big_endian: bool,
    pub is_64bit: bool,
    pub line_count: Option<usize>,
    pub pcode_start: Option<usize>,
    pub compiled_size: usize,
    pub body_size: usize,
    pub lines: Vec<PcodeLine>,
    pub diagnostics: Vec<PcodeDiagnostic>,
    #[serde(skip)]
    pub(crate) declaration_context: PcodeDeclarationContext,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct PcodeDeclarationContext {
    pub(crate) declaration_table: Vec<u8>,
    pub(crate) indirect_table: Vec<u8>,
    pub(crate) object_table: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PcodeNativeBinding {
    pub(crate) module: String,
    pub(crate) procedure: String,
    pub(crate) arg_count: usize,
}

impl PcodeNativeBinding {
    pub(crate) fn call_name(&self) -> String {
        format!("{}!{}", self.module, self.procedure)
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeLine {
    pub index: usize,
    pub offset: Option<usize>,
    pub flags: u32,
    pub length: usize,
    pub instructions: Vec<PcodeInstruction>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeInstruction {
    pub offset: usize,
    pub kind: PcodeInstructionKind,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PcodeInstructionKind {
    FuncDefn {
        operand: u32,
    },
    EndSub,
    EndFunc,
    Simple {
        opcode: u16,
        op_type: u16,
        name: &'static str,
    },
    SimpleArg {
        opcode: u16,
        op_type: u16,
        name: &'static str,
        value: u16,
    },
    Named {
        opcode: u16,
        op_type: u16,
        name: &'static str,
        id: u16,
    },
    NamedArgCount {
        opcode: u16,
        op_type: u16,
        name: &'static str,
        id: u16,
        argc: u16,
    },
    DwordArg {
        opcode: u16,
        op_type: u16,
        name: &'static str,
        value: u32,
    },
    FixedOperands {
        opcode: u16,
        op_type: u16,
        name: &'static str,
        operands: Vec<u16>,
    },
    BinaryOp {
        op: PcodeBinaryOp,
    },
    UnaryOp {
        op: PcodeUnaryOp,
    },
    LdLhs {
        id: u16,
    },
    Ld {
        id: u16,
    },
    St {
        id: u16,
    },
    ArgsLd {
        id: u16,
        argc: u16,
    },
    ExtendedVarDefn {
        op_type: u16,
        value: u32,
        extra: u16,
    },
    ArgsSt {
        id: u16,
        argc: u16,
    },
    ArgsSet {
        id: u16,
        argc: u16,
    },
    ArgsMemLd {
        id: u16,
        argc: u16,
    },
    ArgsMemLdWith {
        id: u16,
        argc: u16,
    },
    ArgsMemSt {
        id: u16,
        argc: u16,
    },
    ArgsMemSet {
        id: u16,
        argc: u16,
    },
    ArgsMemStWith {
        id: u16,
        argc: u16,
    },
    ArgsMemSetWith {
        id: u16,
        argc: u16,
    },
    ArgsCall {
        flags: u8,
        id: u16,
        argc: u16,
    },
    ArgsMemCall {
        flags: u8,
        id: u16,
        argc: u16,
    },
    ArgsMemCallWith {
        flags: u8,
        id: u16,
        argc: u16,
    },
    ArgsArray {
        id: u16,
        argc: Option<u16>,
    },
    RaiseEvent {
        id: u16,
        argc: u16,
    },
    MemLd {
        id: u16,
    },
    MemLdWith {
        id: u16,
    },
    MemSt {
        id: u16,
    },
    MemSet {
        id: u16,
    },
    MemStWith {
        id: u16,
    },
    MemSetWith {
        id: u16,
    },
    Set {
        id: u16,
    },
    SetOrSt {
        id: u16,
    },
    LitDI2 {
        value: i16,
    },
    LitDI4 {
        value: i32,
    },
    LitHI2 {
        value: u16,
    },
    LitHI4 {
        value: u32,
    },
    NumericLiteral {
        opcode: u16,
        op_type: u16,
        name: &'static str,
        bytes: Vec<u8>,
        parsed: Option<PcodeNumericLiteral>,
    },
    LitVarSpecial {
        value: PcodeSpecialLiteral,
    },
    LineCont {
        bytes: Vec<u8>,
    },
    LitStr {
        text: String,
    },
    LitStrLong {
        text: String,
    },
    QuoteRem {
        indent: u16,
        text: String,
    },
    VarArgText {
        name: &'static str,
        text: String,
    },
    LineSentinel {
        bytes: Vec<u8>,
    },
    UnknownData {
        bytes: Vec<u8>,
    },
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeDiagnostic {
    pub offset: Option<usize>,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PcodeNumericLiteral {
    Integer { value: i64 },
    Number { text: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PcodeLiftedExpr {
    Id {
        id: u16,
    },
    Member {
        id: u16,
    },
    WithMember {
        id: u16,
    },
    MemberAccess {
        id: u16,
        target: Box<PcodeLiftedExpr>,
    },
    DictionaryAccess {
        id: u16,
        target: Box<PcodeLiftedExpr>,
    },
    String {
        text: String,
    },
    Integer {
        value: i64,
    },
    Number {
        text: String,
    },
    Boolean {
        value: bool,
    },
    Null,
    Empty,
    Nothing,
    DefaultArg,
    New {
        id: u16,
    },
    FileChannel {
        value: Box<PcodeLiftedExpr>,
    },
    ByVal {
        value: Box<PcodeLiftedExpr>,
    },
    TypeOf {
        value: u32,
        target: Box<PcodeLiftedExpr>,
    },
    Binary {
        op: PcodeBinaryOp,
        left: Box<PcodeLiftedExpr>,
        right: Box<PcodeLiftedExpr>,
    },
    Unary {
        op: PcodeUnaryOp,
        expr: Box<PcodeLiftedExpr>,
    },
    Call {
        id: u16,
        args: Vec<PcodeLiftedExpr>,
    },
    Array {
        args: Vec<PcodeLiftedExpr>,
    },
    MemberCall {
        id: u16,
        args: Vec<PcodeLiftedExpr>,
    },
    TargetedMemberCall {
        id: u16,
        target: Box<PcodeLiftedExpr>,
        args: Vec<PcodeLiftedExpr>,
    },
    DictionaryCall {
        id: u16,
        target: Box<PcodeLiftedExpr>,
        args: Vec<PcodeLiftedExpr>,
    },
    BuiltinCall {
        name: &'static str,
        args: Vec<PcodeLiftedExpr>,
    },
    NamedArg {
        id: u16,
        value: Box<PcodeLiftedExpr>,
    },
    OmittedArg,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PcodeBinaryOp {
    Imp,
    Eqv,
    Xor,
    Or,
    And,
    Eq,
    Ne,
    Le,
    Ge,
    Lt,
    Gt,
    Add,
    Sub,
    Mod,
    IDiv,
    Mul,
    Div,
    Concat,
    Like,
    Pwr,
    Is,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PcodeUnaryOp {
    Not,
    Neg,
    FnAbs,
    FnFix,
    FnInt,
    FnSgn,
    FnLen,
    FnLenB,
    Paren,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PcodeSpecialLiteral {
    False,
    True,
    Null,
    Empty,
    Unknown(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PcodeAssignmentKind {
    St,
    Set,
    SetOrSt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PcodeLiftedStatement {
    ProcedureStart {
        operand: u32,
    },
    ProcedureEnd,
    Assign {
        assignment: PcodeAssignmentKind,
        target: u16,
        value: PcodeLiftedExpr,
    },
    Call {
        flags: u8,
        id: u16,
        args: Vec<PcodeLiftedExpr>,
    },
    MemberCall {
        flags: u8,
        id: u16,
        args: Vec<PcodeLiftedExpr>,
    },
    TargetedMemberCall {
        flags: u8,
        id: u16,
        target: PcodeLiftedExpr,
        args: Vec<PcodeLiftedExpr>,
    },
    WithMemberCall {
        flags: u8,
        id: u16,
        args: Vec<PcodeLiftedExpr>,
    },
    RaiseEvent {
        id: u16,
        args: Vec<PcodeLiftedExpr>,
    },
    MemberAssign {
        id: u16,
        value: PcodeLiftedExpr,
    },
    MemberSet {
        id: u16,
        value: PcodeLiftedExpr,
    },
    TargetedMemberAssign {
        id: u16,
        target: PcodeLiftedExpr,
        value: PcodeLiftedExpr,
    },
    TargetedMemberSet {
        id: u16,
        target: PcodeLiftedExpr,
        value: PcodeLiftedExpr,
    },
    IndexedMemberAssign {
        id: u16,
        args: Vec<PcodeLiftedExpr>,
        value: PcodeLiftedExpr,
    },
    TargetedIndexedMemberAssign {
        id: u16,
        target: PcodeLiftedExpr,
        args: Vec<PcodeLiftedExpr>,
        value: PcodeLiftedExpr,
    },
    DictionaryAssign {
        id: u16,
        target: PcodeLiftedExpr,
        args: Vec<PcodeLiftedExpr>,
        value: PcodeLiftedExpr,
    },
    IndexedMemberSet {
        id: u16,
        args: Vec<PcodeLiftedExpr>,
        value: PcodeLiftedExpr,
    },
    IndexedSet {
        id: u16,
        args: Vec<PcodeLiftedExpr>,
        value: PcodeLiftedExpr,
    },
    TargetedIndexedMemberSet {
        id: u16,
        target: PcodeLiftedExpr,
        args: Vec<PcodeLiftedExpr>,
        value: PcodeLiftedExpr,
    },
    Conditional {
        name: &'static str,
        condition: PcodeLiftedExpr,
    },
    StackOperands {
        name: &'static str,
        operands: Vec<PcodeLiftedExpr>,
    },
    Opcode {
        name: &'static str,
    },
    Marker {
        name: &'static str,
        id: Option<u16>,
        op_type: Option<u16>,
        value: Option<u32>,
        operands: Vec<u16>,
    },
    VariableDefinition {
        value: u32,
        dimensions: Vec<PcodeLiftedExpr>,
        initializer: Vec<PcodeLiftedExpr>,
    },
    ValueOperands {
        name: &'static str,
        value: u32,
        operands: Vec<PcodeLiftedExpr>,
    },
    FixedAndStackOperands {
        name: &'static str,
        op_type: u16,
        fixed_operands: Vec<u16>,
        stack_operands: Vec<PcodeLiftedExpr>,
    },
    Comment {
        text: String,
    },
    Unknown {
        offset: usize,
    },
    StackRemainder {
        values: Vec<PcodeLiftedExpr>,
    },
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeLiftedLine {
    pub index: usize,
    pub statements: Vec<PcodeLiftedStatement>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeIdReferenceSummary {
    pub module_name: String,
    pub module_kind: String,
    pub stream_name: String,
    pub ids: Vec<PcodeIdReferenceItem>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeIdReferenceItem {
    pub id: u16,
    pub id_hex: String,
    pub roles: Vec<PcodeIdRole>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeIdRole {
    pub role: String,
    pub count: usize,
    pub first_line: usize,
    pub last_line: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeStringStateSummary {
    pub module_name: String,
    pub module_kind: String,
    pub stream_name: String,
    pub variables: Vec<PcodeStringVariable>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeStringVariable {
    pub id: u16,
    pub id_hex: String,
    pub updates: usize,
    pub first_line: usize,
    pub last_line: usize,
    pub byte_length: usize,
    pub char_length: usize,
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeControlFlowSummary {
    pub module_name: String,
    pub module_kind: String,
    pub stream_name: String,
    pub procedures: Vec<PcodeProcedureRange>,
    pub controls: Vec<PcodeControlLine>,
    pub blocks: Vec<PcodeBasicBlock>,
    pub execution_plan: PcodeExecutionPlan,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeProcedureRange {
    pub start_line: usize,
    pub end_line: Option<usize>,
    pub end_reason: &'static str,
    pub operand: u32,
    pub entry_block: Option<usize>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeControlLine {
    pub line: usize,
    pub controls: Vec<PcodeControlRecord>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeControlRecord {
    pub kind: PcodeControlKind,
    pub text: String,
    pub target_id: Option<u16>,
    pub target_line: Option<usize>,
    pub target_lines: Vec<usize>,
    pub fallthrough_line: Option<usize>,
    pub skip_line: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PcodeControlKind {
    ProcedureStart,
    ProcedureEnd,
    Label,
    Branch,
    Conditional,
    Loop,
    Structural,
    Case,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeBasicBlock {
    pub id: usize,
    pub procedure_index: Option<usize>,
    pub start_line: usize,
    pub end_line: usize,
    pub statement_count: usize,
    pub edges: Vec<PcodeBlockEdge>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeBlockEdge {
    pub kind: PcodeBlockEdgeKind,
    pub target_line: Option<usize>,
    pub target_block: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PcodeBlockEdgeKind {
    Fallthrough,
    Branch,
    ConditionalTrue,
    ConditionalFalse,
    Exit,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeExecutionPlan {
    pub procedures: Vec<PcodeProcedureExecutionPlan>,
    pub preamble_blocks: Vec<usize>,
    pub module_body_blocks: Vec<usize>,
    pub interstitial_blocks: Vec<usize>,
    pub orphan_blocks: Vec<usize>,
    pub terminal_tail_blocks: Vec<usize>,
    pub unreachable_blocks: Vec<usize>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeProcedureExecutionPlan {
    pub procedure_index: usize,
    pub entry_block: Option<usize>,
    pub scheduled_blocks: Vec<usize>,
    pub scheduled_edges: Vec<PcodeScheduledBlockEdge>,
    pub scheduled_steps: Vec<PcodeScheduledBlockStep>,
    pub shape: PcodeScheduledProcedureShape,
    pub metrics: PcodeScheduledProcedureMetrics,
    pub diagnostics: Vec<PcodeScheduleDiagnostic>,
    pub reachable_blocks: Vec<usize>,
    pub exit_blocks: Vec<usize>,
    pub unresolved_edges: Vec<PcodeUnresolvedBlockEdge>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeScheduleDiagnostic {
    pub block: Option<usize>,
    pub kind: PcodeScheduleDiagnosticKind,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PcodeScheduleDiagnosticKind {
    MissingTransition,
    InvalidTransitionTarget,
    DuplicateTransitionRole,
    InvalidShape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PcodeScheduledProcedureShape {
    Empty,
    StraightLine,
    Branching,
    Looped,
    Unresolved,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PcodeScheduledProcedureMetrics {
    pub linear_steps: usize,
    pub branch_steps: usize,
    pub conditional_steps: usize,
    pub real_conditional_steps: usize,
    pub multiway_steps: usize,
    pub exit_steps: usize,
    pub unresolved_steps: usize,
    pub empty_steps: usize,
    pub backedge_steps: usize,
    pub backedge_targets: usize,
    pub degenerate_conditionals: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeScheduledBlockEdge {
    pub source_block: usize,
    pub target_block: usize,
    pub kind: PcodeBlockEdgeKind,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeScheduledBlockStep {
    pub block: usize,
    pub kind: PcodeScheduledBlockStepKind,
    pub decision: PcodeScheduledBlockDecision,
    pub transitions: Vec<PcodeScheduledTransition>,
    pub successors: Vec<PcodeScheduledSuccessor>,
    pub exits: usize,
    pub unresolved_edges: Vec<PcodeUnresolvedBlockEdge>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PcodeScheduledBlockStepKind {
    Empty,
    Linear,
    Branch,
    Conditional,
    Multiway,
    Exit,
    Unresolved,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct PcodeScheduledBlockDecision {
    pub fallthrough: Option<usize>,
    pub branches: Vec<usize>,
    pub conditional_true: Option<usize>,
    pub conditional_false: Option<usize>,
    pub if_true: Option<usize>,
    pub if_false: Option<usize>,
    pub backedges: Vec<usize>,
    pub degenerate_conditional: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeScheduledSuccessor {
    pub target_block: usize,
    pub kind: PcodeBlockEdgeKind,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeScheduledTransition {
    pub role: PcodeScheduledTransitionRole,
    pub target_block: Option<usize>,
    pub target_line: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PcodeScheduledTransitionRole {
    Next,
    Jump,
    IfTrue,
    IfFalse,
    Branch,
    Exit,
    Unresolved,
}

#[derive(Clone, Debug, Serialize)]
pub struct PcodeUnresolvedBlockEdge {
    pub source_block: usize,
    pub kind: PcodeBlockEdgeKind,
    pub target_line: Option<usize>,
}
