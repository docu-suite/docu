use serde::{Deserialize, Serialize};

use crate::diagnostic::Diagnostic;
use crate::expr::Expression;

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Module {
    pub items: Vec<ModuleItem>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ModuleItem {
    Attribute {
        line: usize,
        name: String,
        value: String,
    },
    FormDesigner {
        line: usize,
        version: Option<String>,
        root: FormControl,
    },
    Option {
        line: usize,
        kind: OptionKind,
    },
    Procedure {
        procedure: Procedure,
    },
    Statement(Statement),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormControl {
    pub line: usize,
    pub class_name: String,
    pub name: String,
    pub properties: Vec<FormProperty>,
    pub children: Vec<FormControl>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FormProperty {
    pub line: usize,
    pub name: String,
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<FormProperty>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Procedure {
    pub line: usize,
    pub end_line: Option<usize>,
    pub name: String,
    pub kind: ProcedureKind,
    pub visibility: Visibility,
    pub is_static: bool,
    pub parameters: Vec<Parameter>,
    pub return_type: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<ProcedureAttribute>,
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProcedureAttribute {
    pub line: usize,
    pub name: String,
    pub value: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcedureKind {
    Sub,
    Function,
    PropertyGet,
    PropertyLet,
    PropertySet,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    Private,
    Friend,
    Default,
}

impl Default for Visibility {
    fn default() -> Self {
        Self::Default
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    pub name: String,
    pub dimensions: Option<String>,
    pub mode: Option<ParameterMode>,
    pub optional: bool,
    pub param_array: bool,
    pub typ: Option<String>,
    pub default: Option<Expression>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParameterMode {
    ByVal,
    ByRef,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Statement {
    pub line: usize,
    pub kind: StatementKind,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StatementKind {
    Comment {
        text: String,
    },
    Label {
        name: String,
    },
    Declaration {
        visibility: Visibility,
        keyword: DeclarationKind,
        declarators: Vec<Declarator>,
    },
    Event {
        visibility: Visibility,
        name: String,
        parameters: Vec<Parameter>,
    },
    Implements {
        interface: String,
    },
    DefType {
        keyword: String,
        ranges: Vec<String>,
    },
    Declare {
        visibility: Visibility,
        ptr_safe: bool,
        kind: DeclareKind,
        name: String,
        lib: String,
        alias: Option<String>,
        parameters: Vec<Parameter>,
        return_type: Option<String>,
    },
    TypeBlock {
        visibility: Visibility,
        name: String,
        fields: Vec<Declarator>,
    },
    EnumBlock {
        visibility: Visibility,
        name: String,
        members: Vec<Declarator>,
    },
    ConditionalCompilationBlock {
        condition: Expression,
        then_branch: Vec<Statement>,
        else_if_branches: Vec<ElseIfBranch>,
        else_branch: Vec<Statement>,
    },
    ConditionalConst {
        name: String,
        value: Expression,
    },
    Assignment {
        target: Expression,
        value: Expression,
        set: bool,
        explicit_let: bool,
    },
    StringAssignment {
        direction: StringAssignmentDirection,
        target: Expression,
        value: Expression,
    },
    MidAssignment {
        variant: String,
        target: Expression,
        start: Expression,
        length: Option<Expression>,
        value: Expression,
    },
    ReDim {
        preserve: bool,
        declarators: Vec<Declarator>,
    },
    Call {
        callee: Expression,
        args: Vec<Expression>,
        explicit_call: bool,
    },
    RaiseEvent {
        name: String,
        args: Vec<Expression>,
    },
    Erase {
        targets: Vec<Expression>,
    },
    FileOpen {
        path: Expression,
        mode: FileOpenMode,
        access: Option<FileAccessMode>,
        lock: Option<FileLockMode>,
        file_number: Expression,
        record_length: Option<Expression>,
    },
    FileStatement {
        kind: FileStatementKind,
        file_number: Option<Expression>,
        args: Vec<Expression>,
    },
    FileLock {
        operation: FileLockOperation,
        file_number: Option<Expression>,
        record_range: Option<FileRecordRange>,
    },
    FileSystem {
        operation: FileSystemOperation,
    },
    Settings {
        operation: SettingsOperation,
    },
    ObjectLifecycle {
        operation: ObjectLifecycleOperation,
        target: Expression,
    },
    IfBlock {
        condition: Expression,
        then_branch: Vec<Statement>,
        else_if_branches: Vec<ElseIfBranch>,
        else_branch: Vec<Statement>,
    },
    IfSingleLine {
        condition: Expression,
        then_branch: Vec<Statement>,
        else_branch: Vec<Statement>,
    },
    ForBlock {
        control: ForControl,
        body: Vec<Statement>,
    },
    DoLoopBlock {
        start: Option<LoopCondition>,
        end: Option<LoopCondition>,
        body: Vec<Statement>,
    },
    WhileBlock {
        condition: Expression,
        body: Vec<Statement>,
    },
    SelectCaseBlock {
        expression: Expression,
        cases: Vec<CaseBlock>,
    },
    WithBlock {
        expression: Expression,
        body: Vec<Statement>,
    },
    OnError {
        mode: OnErrorMode,
    },
    OnBranch {
        selector: Expression,
        branch_kind: BranchKind,
        targets: Vec<String>,
    },
    Resume {
        target: Option<String>,
        next: bool,
    },
    GoTo {
        target: String,
    },
    GoSub {
        target: String,
    },
    Exit {
        target: String,
    },
    Simple {
        kind: SimpleStatementKind,
    },
    Raw {
        text: String,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclarationKind {
    Dim,
    Static,
    Const,
    Declare,
    Type,
    Enum,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeclareKind {
    Sub,
    Function,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StringAssignmentDirection {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectLifecycleOperation {
    Load,
    Unload,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BranchKind {
    GoTo,
    GoSub,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ForControl {
    Counter {
        variable: String,
        start: Expression,
        end: Expression,
        step: Option<Expression>,
    },
    Each {
        variable: String,
        collection: Expression,
    },
    Raw {
        header: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LoopCondition {
    While { condition: Expression },
    Until { condition: Expression },
    Raw { text: String },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OnErrorMode {
    ResumeNext,
    GoTo { target: String },
    GoToZero,
    GoToMinusOne,
    Raw { text: String },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Declarator {
    pub name: String,
    pub dimensions: Option<String>,
    pub with_events: bool,
    pub new: bool,
    pub typ: Option<String>,
    pub value: Option<Expression>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ElseIfBranch {
    pub line: usize,
    pub condition: Expression,
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct CaseBlock {
    pub line: usize,
    pub clauses: Vec<CaseClause>,
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OptionKind {
    Explicit,
    Base { value: String },
    Compare { mode: String },
    PrivateModule,
    Raw { text: String },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CaseClause {
    Else,
    Expression { value: Expression },
    Range { start: Expression, end: Expression },
    Comparison { operator: String, value: Expression },
    Raw { text: String },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileStatementKind {
    Close,
    Input,
    LineInput,
    Print,
    Write,
    Get,
    Put,
    Seek,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileLockOperation {
    Lock,
    Unlock,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FileRecordRange {
    Single { value: Expression },
    Range { start: Expression, end: Expression },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FileSystemOperation {
    NameAs {
        old_path: Expression,
        new_path: Expression,
    },
    Kill {
        path: Expression,
    },
    MkDir {
        path: Expression,
    },
    RmDir {
        path: Expression,
    },
    ChDir {
        path: Expression,
    },
    ChDrive {
        drive: Expression,
    },
    FileCopy {
        source: Expression,
        destination: Expression,
    },
    Reset,
    SetAttr {
        path: Expression,
        attributes: Expression,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SettingsOperation {
    SaveSetting {
        app_name: Expression,
        section: Expression,
        key: Expression,
        setting: Expression,
    },
    DeleteSetting {
        app_name: Expression,
        section: Option<Expression>,
        key: Option<Expression>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FileOpenMode {
    Append,
    Binary,
    Input,
    Output,
    Random,
    Raw { text: String },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FileAccessMode {
    Read,
    Write,
    ReadWrite,
    Raw { text: String },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FileLockMode {
    Shared,
    LockRead,
    LockWrite,
    LockReadWrite,
    Raw { text: String },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimpleStatementKind {
    Stop,
    End,
    Return,
}
