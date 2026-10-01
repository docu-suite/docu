use std::collections::BTreeMap;

use serde::Serialize;

use crate::ast::{
    CaseBlock, CaseClause, Declarator, ElseIfBranch, FileRecordRange, FileSystemOperation,
    ForControl, LoopCondition, Module, ModuleItem, Procedure, SettingsOperation, Statement,
    StatementKind,
};
use crate::expr::{Expression, ExpressionKind};

#[derive(Clone, Debug, Serialize)]
pub struct IdentifierInventory {
    pub identifiers: Vec<IdentifierInventoryItem>,
}

#[derive(Clone, Debug, Serialize)]
pub struct IdentifierInventoryItem {
    pub name: String,
    pub roles: Vec<IdentifierRole>,
}

#[derive(Clone, Debug, Serialize)]
pub struct IdentifierRole {
    pub role: String,
    pub count: usize,
    pub first_line: usize,
    pub last_line: usize,
}

#[derive(Clone, Debug)]
struct IdentifierRoleState {
    count: usize,
    first_line: usize,
    last_line: usize,
}

#[derive(Default)]
struct IdentifierInventoryBuilder {
    names: BTreeMap<String, BTreeMap<&'static str, IdentifierRoleState>>,
}

impl IdentifierInventoryBuilder {
    fn add(&mut self, name: &str, role: &'static str, line: usize) {
        if name.trim().is_empty() {
            return;
        }
        let state = self
            .names
            .entry(name.to_string())
            .or_default()
            .entry(role)
            .or_insert(IdentifierRoleState {
                count: 0,
                first_line: line,
                last_line: line,
            });
        state.count += 1;
        if line < state.first_line {
            state.first_line = line;
        }
        if line > state.last_line {
            state.last_line = line;
        }
    }

    fn finish(self) -> Option<IdentifierInventory> {
        if self.names.is_empty() {
            return None;
        }
        Some(IdentifierInventory {
            identifiers: self
                .names
                .into_iter()
                .map(|(name, roles)| IdentifierInventoryItem {
                    name,
                    roles: roles
                        .into_iter()
                        .map(|(role, state)| IdentifierRole {
                            role: role.to_string(),
                            count: state.count,
                            first_line: state.first_line,
                            last_line: state.last_line,
                        })
                        .collect(),
                })
                .collect(),
        })
    }
}

pub fn identifier_inventory(module: &Module) -> Option<IdentifierInventory> {
    let mut inventory = IdentifierInventoryBuilder::default();
    for item in &module.items {
        match item {
            ModuleItem::Procedure { procedure } => collect_procedure(procedure, &mut inventory),
            ModuleItem::Statement(statement) => collect_statement(statement, &mut inventory),
            ModuleItem::FormDesigner { line, root, .. } => {
                inventory.add(&root.name, "form_control", *line)
            }
            ModuleItem::Attribute { line, name, .. } => inventory.add(name, "attribute", *line),
            ModuleItem::Option { .. } => {}
        }
    }
    inventory.finish()
}

fn collect_procedure(procedure: &Procedure, inventory: &mut IdentifierInventoryBuilder) {
    inventory.add(&procedure.name, "procedure", procedure.line);
    for parameter in &procedure.parameters {
        inventory.add(&parameter.name, "parameter", procedure.line);
        if let Some(default) = &parameter.default {
            collect_expr(default, inventory, "read", procedure.line);
        }
    }
    for statement in &procedure.body {
        collect_statement(statement, inventory);
    }
}

fn collect_statement(statement: &Statement, inventory: &mut IdentifierInventoryBuilder) {
    let line = statement.line;
    match &statement.kind {
        StatementKind::Comment { .. }
        | StatementKind::DefType { .. }
        | StatementKind::Implements { .. }
        | StatementKind::OnError { .. }
        | StatementKind::Resume { .. }
        | StatementKind::GoTo { .. }
        | StatementKind::GoSub { .. }
        | StatementKind::Exit { .. }
        | StatementKind::Simple { .. }
        | StatementKind::Raw { .. } => {}
        StatementKind::Label { name } => inventory.add(name, "label", line),
        StatementKind::Declaration { declarators, .. }
        | StatementKind::ReDim { declarators, .. } => {
            for declarator in declarators {
                collect_declarator(declarator, inventory, line);
            }
        }
        StatementKind::Event {
            name, parameters, ..
        } => {
            inventory.add(name, "event", line);
            for parameter in parameters {
                inventory.add(&parameter.name, "parameter", line);
            }
        }
        StatementKind::Declare {
            name, parameters, ..
        } => {
            inventory.add(name, "declare", line);
            for parameter in parameters {
                inventory.add(&parameter.name, "parameter", line);
            }
        }
        StatementKind::TypeBlock { name, fields, .. } => {
            inventory.add(name, "type", line);
            for field in fields {
                collect_declarator(field, inventory, line);
            }
        }
        StatementKind::EnumBlock { name, members, .. } => {
            inventory.add(name, "enum", line);
            for member in members {
                collect_declarator(member, inventory, line);
            }
        }
        StatementKind::ConditionalCompilationBlock {
            condition,
            then_branch,
            else_if_branches,
            else_branch,
        } => {
            collect_expr(condition, inventory, "read", line);
            collect_statements(then_branch, inventory);
            for branch in else_if_branches {
                collect_else_if_branch(branch, inventory);
            }
            collect_statements(else_branch, inventory);
        }
        StatementKind::ConditionalConst { name, value } => {
            inventory.add(name, "const", line);
            collect_expr(value, inventory, "read", line);
        }
        StatementKind::Assignment { target, value, .. } => {
            collect_expr(target, inventory, "write", line);
            collect_expr(value, inventory, "read", line);
        }
        StatementKind::StringAssignment { target, value, .. } => {
            collect_expr(target, inventory, "write", line);
            collect_expr(value, inventory, "read", line);
        }
        StatementKind::MidAssignment {
            target,
            start,
            length,
            value,
            ..
        } => {
            collect_expr(target, inventory, "write", line);
            collect_expr(start, inventory, "read", line);
            if let Some(length) = length {
                collect_expr(length, inventory, "read", line);
            }
            collect_expr(value, inventory, "read", line);
        }
        StatementKind::Call { callee, args, .. } => {
            collect_expr(callee, inventory, "call", line);
            for arg in args {
                collect_expr(arg, inventory, "read", line);
            }
        }
        StatementKind::RaiseEvent { name, args } => {
            inventory.add(name, "event_call", line);
            for arg in args {
                collect_expr(arg, inventory, "read", line);
            }
        }
        StatementKind::Erase { targets } => {
            for target in targets {
                collect_expr(target, inventory, "write", line);
            }
        }
        StatementKind::FileOpen {
            path,
            file_number,
            record_length,
            ..
        } => {
            collect_expr(path, inventory, "read", line);
            collect_expr(file_number, inventory, "read", line);
            if let Some(record_length) = record_length {
                collect_expr(record_length, inventory, "read", line);
            }
        }
        StatementKind::FileStatement {
            file_number, args, ..
        } => {
            if let Some(file_number) = file_number {
                collect_expr(file_number, inventory, "read", line);
            }
            for arg in args {
                collect_expr(arg, inventory, "read", line);
            }
        }
        StatementKind::FileLock {
            file_number,
            record_range,
            ..
        } => {
            if let Some(file_number) = file_number {
                collect_expr(file_number, inventory, "read", line);
            }
            if let Some(record_range) = record_range {
                collect_file_record_range(record_range, inventory, line);
            }
        }
        StatementKind::FileSystem { operation } => collect_file_system(operation, inventory, line),
        StatementKind::Settings { operation } => collect_settings(operation, inventory, line),
        StatementKind::ObjectLifecycle { target, .. } => {
            collect_expr(target, inventory, "read", line)
        }
        StatementKind::IfBlock {
            condition,
            then_branch,
            else_if_branches,
            else_branch,
        } => {
            collect_expr(condition, inventory, "read", line);
            collect_statements(then_branch, inventory);
            collect_statements(else_branch, inventory);
            for branch in else_if_branches {
                collect_else_if_branch(branch, inventory);
            }
        }
        StatementKind::IfSingleLine {
            condition,
            then_branch,
            else_branch,
        } => {
            collect_expr(condition, inventory, "read", line);
            collect_statements(then_branch, inventory);
            collect_statements(else_branch, inventory);
        }
        StatementKind::ForBlock { control, body } => {
            collect_for_control(control, inventory, line);
            collect_statements(body, inventory);
        }
        StatementKind::DoLoopBlock { start, end, body } => {
            if let Some(start) = start {
                collect_loop_condition(start, inventory, line);
            }
            if let Some(end) = end {
                collect_loop_condition(end, inventory, line);
            }
            collect_statements(body, inventory);
        }
        StatementKind::WhileBlock { condition, body } => {
            collect_expr(condition, inventory, "read", line);
            collect_statements(body, inventory);
        }
        StatementKind::SelectCaseBlock { expression, cases } => {
            collect_expr(expression, inventory, "read", line);
            for case in cases {
                collect_case(case, inventory);
            }
        }
        StatementKind::WithBlock { expression, body } => {
            collect_expr(expression, inventory, "read", line);
            collect_statements(body, inventory);
        }
        StatementKind::OnBranch { selector, .. } => collect_expr(selector, inventory, "read", line),
    }
}

fn collect_declarator(
    declarator: &Declarator,
    inventory: &mut IdentifierInventoryBuilder,
    line: usize,
) {
    inventory.add(&declarator.name, "declaration", line);
    if let Some(value) = &declarator.value {
        collect_expr(value, inventory, "read", line);
    }
}

fn collect_statements(statements: &[Statement], inventory: &mut IdentifierInventoryBuilder) {
    for statement in statements {
        collect_statement(statement, inventory);
    }
}

fn collect_else_if_branch(branch: &ElseIfBranch, inventory: &mut IdentifierInventoryBuilder) {
    collect_expr(&branch.condition, inventory, "read", branch.line);
    collect_statements(&branch.body, inventory);
}

fn collect_case(case: &CaseBlock, inventory: &mut IdentifierInventoryBuilder) {
    for clause in &case.clauses {
        match clause {
            CaseClause::Expression { value } | CaseClause::Comparison { value, .. } => {
                collect_expr(value, inventory, "read", case.line)
            }
            CaseClause::Range { start, end } => {
                collect_expr(start, inventory, "read", case.line);
                collect_expr(end, inventory, "read", case.line);
            }
            CaseClause::Else | CaseClause::Raw { .. } => {}
        }
    }
    collect_statements(&case.body, inventory);
}

fn collect_for_control(
    control: &ForControl,
    inventory: &mut IdentifierInventoryBuilder,
    line: usize,
) {
    match control {
        ForControl::Counter {
            variable,
            start,
            end,
            step,
        } => {
            inventory.add(variable, "write", line);
            collect_expr(start, inventory, "read", line);
            collect_expr(end, inventory, "read", line);
            if let Some(step) = step {
                collect_expr(step, inventory, "read", line);
            }
        }
        ForControl::Each {
            variable,
            collection,
        } => {
            inventory.add(variable, "write", line);
            collect_expr(collection, inventory, "read", line);
        }
        ForControl::Raw { .. } => {}
    }
}

fn collect_loop_condition(
    condition: &LoopCondition,
    inventory: &mut IdentifierInventoryBuilder,
    line: usize,
) {
    match condition {
        LoopCondition::While { condition } | LoopCondition::Until { condition } => {
            collect_expr(condition, inventory, "read", line)
        }
        LoopCondition::Raw { .. } => {}
    }
}

fn collect_file_record_range(
    record_range: &FileRecordRange,
    inventory: &mut IdentifierInventoryBuilder,
    line: usize,
) {
    match record_range {
        FileRecordRange::Single { value } => collect_expr(value, inventory, "read", line),
        FileRecordRange::Range { start, end } => {
            collect_expr(start, inventory, "read", line);
            collect_expr(end, inventory, "read", line);
        }
    }
}

fn collect_file_system(
    operation: &FileSystemOperation,
    inventory: &mut IdentifierInventoryBuilder,
    line: usize,
) {
    match operation {
        FileSystemOperation::NameAs { old_path, new_path } => {
            collect_expr(old_path, inventory, "read", line);
            collect_expr(new_path, inventory, "read", line);
        }
        FileSystemOperation::Kill { path }
        | FileSystemOperation::MkDir { path }
        | FileSystemOperation::RmDir { path }
        | FileSystemOperation::ChDir { path }
        | FileSystemOperation::ChDrive { drive: path } => {
            collect_expr(path, inventory, "read", line)
        }
        FileSystemOperation::FileCopy {
            source,
            destination,
        } => {
            collect_expr(source, inventory, "read", line);
            collect_expr(destination, inventory, "read", line);
        }
        FileSystemOperation::SetAttr { path, attributes } => {
            collect_expr(path, inventory, "read", line);
            collect_expr(attributes, inventory, "read", line);
        }
        FileSystemOperation::Reset => {}
    }
}

fn collect_settings(
    operation: &SettingsOperation,
    inventory: &mut IdentifierInventoryBuilder,
    line: usize,
) {
    match operation {
        SettingsOperation::SaveSetting {
            app_name,
            section,
            key,
            setting,
        } => {
            collect_expr(app_name, inventory, "read", line);
            collect_expr(section, inventory, "read", line);
            collect_expr(key, inventory, "read", line);
            collect_expr(setting, inventory, "read", line);
        }
        SettingsOperation::DeleteSetting {
            app_name,
            section,
            key,
        } => {
            collect_expr(app_name, inventory, "read", line);
            if let Some(section) = section {
                collect_expr(section, inventory, "read", line);
            }
            if let Some(key) = key {
                collect_expr(key, inventory, "read", line);
            }
        }
    }
}

fn collect_expr(
    expression: &Expression,
    inventory: &mut IdentifierInventoryBuilder,
    default_role: &'static str,
    line: usize,
) {
    match &expression.kind {
        ExpressionKind::Identifier { name } => inventory.add(name, default_role, line),
        ExpressionKind::Member { target, member } => {
            collect_expr(target, inventory, default_role, line);
            inventory.add(member, "member", line);
        }
        ExpressionKind::WithMember { member } => inventory.add(member, "with_member", line),
        ExpressionKind::Call { callee, args } => {
            collect_expr(callee, inventory, "call", line);
            for arg in args {
                if let Some(name) = &arg.name {
                    inventory.add(name, "named_arg", line);
                }
                collect_expr(&arg.value, inventory, "read", line);
            }
        }
        ExpressionKind::NamedArgument { name, value } => {
            inventory.add(name, "named_arg", line);
            collect_expr(value, inventory, "read", line);
        }
        ExpressionKind::Unary { expression, .. }
        | ExpressionKind::ByVal { expression }
        | ExpressionKind::AddressOf { target: expression }
        | ExpressionKind::Parenthesized { expression } => {
            collect_expr(expression, inventory, default_role, line)
        }
        ExpressionKind::Binary { left, right, .. } => {
            collect_expr(left, inventory, default_role, line);
            collect_expr(right, inventory, default_role, line);
        }
        ExpressionKind::TypeOfIs {
            expression,
            type_name,
        } => {
            collect_expr(expression, inventory, default_role, line);
            inventory.add(type_name, "type", line);
        }
        ExpressionKind::New { class_name } => inventory.add(class_name, "new", line),
        ExpressionKind::Literal { .. }
        | ExpressionKind::Bracketed { .. }
        | ExpressionKind::Missing
        | ExpressionKind::Raw { .. } => {}
    }
}
