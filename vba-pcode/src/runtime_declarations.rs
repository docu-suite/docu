use std::collections::BTreeMap;

use crate::array_state::PcodeRuntimeArray;
use crate::input::PcodeProcedureContext;
use crate::model::{
    PcodeBinaryOp, PcodeLiftedExpr, PcodeLiftedLine, PcodeLiftedStatement, PcodeModule,
    PcodeUnaryOp,
};
use crate::name_map::PcodeNameMap;
use crate::replay_state::seed_pcode_variable_initializer_state;
use crate::runtime_state::PcodeRuntimeState;

struct VariableDeclaration<'a> {
    line: usize,
    statement: usize,
    value: u32,
    dimensions: &'a [PcodeLiftedExpr],
    initializer: &'a [PcodeLiftedExpr],
}

// None reserves a parameter name or an ambiguous duplicate declaration.
type ScopeDeclarations<'a> = BTreeMap<u16, Option<VariableDeclaration<'a>>>;

pub(crate) struct PcodeModuleDeclarations<'a> {
    module_state: PcodeRuntimeState,
    procedures: Vec<ScopeDeclarations<'a>>,
}

impl<'a> PcodeModuleDeclarations<'a> {
    pub(crate) fn collect(
        module: &PcodeModule,
        lines: &'a [PcodeLiftedLine],
        contexts: &[PcodeProcedureContext<'_>],
        names: &PcodeNameMap,
    ) -> Self {
        // Const and Dim declarations belong to a module or procedure, not a CFG
        // path. Collect them before executing any statements in that scope.
        // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/const-statement
        // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/dim-statement
        let mut module_scope = ScopeDeclarations::new();
        let mut procedures = Vec::<ScopeDeclarations<'a>>::new();
        let mut procedure = None;
        for line in lines {
            for (statement_index, statement) in line.statements.iter().enumerate() {
                match statement {
                    PcodeLiftedStatement::ProcedureStart { .. } => {
                        let index = procedures.len();
                        let mut scope = ScopeDeclarations::new();
                        if let Some(context) = contexts.get(index) {
                            for parameter in &context.parameters {
                                for id in names.identifier_ids(parameter.name) {
                                    scope.insert(id, None);
                                }
                            }
                        }
                        procedures.push(scope);
                        procedure = Some(index);
                    }
                    PcodeLiftedStatement::ProcedureEnd => procedure = None,
                    PcodeLiftedStatement::VariableDefinition {
                        value,
                        dimensions,
                        initializer,
                    } => {
                        let Some(id) = module.pcode_variable_definition_id(*value, names) else {
                            continue;
                        };
                        let scope = match procedure {
                            Some(index) => &mut procedures[index],
                            None => &mut module_scope,
                        };
                        scope
                            .entry(id)
                            .and_modify(|declaration| *declaration = None)
                            .or_insert(Some(VariableDeclaration {
                                line: line.index,
                                statement: statement_index,
                                value: *value,
                                dimensions,
                                initializer,
                            }));
                    }
                    _ => {}
                }
            }
        }
        let mut module_state = PcodeRuntimeState::default();
        seed_scope(module, &module_scope, &mut module_state, names);
        Self {
            module_state,
            procedures,
        }
    }

    pub(crate) fn seed_procedure(
        &self,
        module: &PcodeModule,
        index: usize,
        state: &mut PcodeRuntimeState,
        names: &PcodeNameMap,
    ) {
        // Copy declarations and constants, never mutable values from a previously
        // previewed procedure. Local names shadow module names for the whole scope.
        *state = self.module_state.clone();
        if let Some(scope) = self.procedures.get(index) {
            seed_scope(module, scope, state, names);
        }
    }
}

fn seed_scope(
    module: &PcodeModule,
    scope: &ScopeDeclarations<'_>,
    state: &mut PcodeRuntimeState,
    names: &PcodeNameMap,
) {
    for &id in scope.keys() {
        state.clear_value(id);
        state.fixed_array_declarations.remove(&id);
    }
    let mut declarations = scope
        .iter()
        .filter_map(|(&id, declaration)| declaration.as_ref().map(|declaration| (id, declaration)))
        .collect::<Vec<_>>();
    declarations.sort_by_key(|(_, declaration)| (declaration.line, declaration.statement));
    for &(id, declaration) in &declarations {
        let [value] = declaration.initializer else {
            continue;
        };
        if is_constant_expression(value) {
            seed_pcode_variable_initializer_state(
                id,
                declaration.initializer,
                declaration.line,
                &mut state.string_states,
                &mut state.scalar_states,
                &mut state.array_states,
                names,
            );
        }
    }
    for (id, declaration) in declarations {
        if declaration.dimensions.is_empty()
            || !declaration.dimensions.iter().all(|expr| {
                matches!(expr, PcodeLiftedExpr::DefaultArg) || is_constant_expression(expr)
            })
        {
            continue;
        }
        let Some(bounds) = module
            .pcode_array_bounds(declaration.dimensions, state, names)
            .filter(|bounds| bounds.iter().all(|(lower, upper)| lower <= upper))
        else {
            continue;
        };
        let array = PcodeRuntimeArray::Bounded {
            bounds,
            values: BTreeMap::new(),
            element_type: module.pcode_variable_definition_type(declaration.value, names),
        };
        state.fixed_array_declarations.insert(id, array.clone());
        state.array_states.insert(id, array);
    }
}

fn is_constant_expression(expr: &PcodeLiftedExpr) -> bool {
    match expr {
        PcodeLiftedExpr::Id { .. }
        | PcodeLiftedExpr::String { .. }
        | PcodeLiftedExpr::Integer { .. }
        | PcodeLiftedExpr::Number { .. }
        | PcodeLiftedExpr::Boolean { .. } => true,
        PcodeLiftedExpr::Unary {
            op: PcodeUnaryOp::Not | PcodeUnaryOp::Neg | PcodeUnaryOp::Paren,
            expr,
        } => is_constant_expression(expr),
        PcodeLiftedExpr::Binary { op, left, right } if *op != PcodeBinaryOp::Is => {
            is_constant_expression(left) && is_constant_expression(right)
        }
        _ => false,
    }
}
