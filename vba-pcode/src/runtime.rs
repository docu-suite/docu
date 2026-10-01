use std::collections::{BTreeMap, BTreeSet};

use crate::input::PcodeProcedureName;
use crate::model::PcodeControlFlowSummary;
use crate::runtime_model::{PcodeRuntimeOperation, PcodeRuntimeOperationKind};

pub(crate) fn push_pcode_runtime_operation(
    operations: &mut Vec<PcodeRuntimeOperation>,
    module_name: &str,
    line_index: usize,
    procedure: Option<PcodeProcedureName<'_>>,
    kind: PcodeRuntimeOperationKind,
) {
    if let PcodeRuntimeOperationKind::EnvEmulation { expression, value } = &kind
        && operations.iter().any(|operation| {
            operation.module == module_name
                && operation.line == line_index
                && operation.procedure.as_deref() == procedure.map(|procedure| procedure.name)
                && matches!(
                    &operation.kind,
                    PcodeRuntimeOperationKind::EnvEmulation {
                        expression: existing_expression,
                        value: existing_value,
                    } if existing_expression == expression && existing_value == value
                )
        })
    {
        return;
    }
    operations.push(PcodeRuntimeOperation {
        module: module_name.to_string(),
        line: line_index,
        procedure: procedure.map(|procedure| procedure.name.to_string()),
        kind,
    });
}

pub(crate) fn scheduled_execution_lines(
    summary: &PcodeControlFlowSummary,
) -> Option<BTreeSet<usize>> {
    if summary.execution_plan.procedures.is_empty() {
        return None;
    }
    let block_by_id = summary
        .blocks
        .iter()
        .map(|block| (block.id, block))
        .collect::<BTreeMap<_, _>>();
    let mut lines = BTreeSet::new();
    for procedure in &summary.execution_plan.procedures {
        for block_id in &procedure.scheduled_blocks {
            let Some(block) = block_by_id.get(block_id) else {
                continue;
            };
            for line in block.start_line..=block.end_line {
                lines.insert(line);
            }
        }
    }
    Some(lines)
}
