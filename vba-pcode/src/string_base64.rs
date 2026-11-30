use crate::host_api::normalize_pcode_runtime_call_name;
use crate::input::PcodeProcedureName;
use crate::model::{PcodeLiftedExpr, PcodeLiftedLine, PcodeLiftedStatement};
use crate::name_map::PcodeNameMap;

pub(crate) fn pcode_base64_decode_function_parameter_id(
    lifted_lines: &[PcodeLiftedLine],
    function_name: &str,
    procedure_names: &[PcodeProcedureName<'_>],
    names: &PcodeNameMap,
) -> Option<u16> {
    let function_id = names.identifier_id(function_name)?;
    let mut procedure_index = 0usize;
    let mut in_target = false;
    let mut parameter_id = None::<u16>;
    let mut saw_base64_datatype = false;
    let mut saw_read_text_return = false;

    for line in lifted_lines {
        for statement in &line.statements {
            match statement {
                PcodeLiftedStatement::ProcedureStart { .. } => {
                    let procedure = procedure_names.get(procedure_index).copied();
                    procedure_index += 1;
                    in_target = procedure.is_some_and(|procedure| {
                        procedure.kind.eq_ignore_ascii_case("function")
                            && procedure.name.eq_ignore_ascii_case(function_name)
                    });
                    parameter_id = None;
                    saw_base64_datatype = false;
                    saw_read_text_return = false;
                }
                PcodeLiftedStatement::ProcedureEnd if in_target => {
                    return (saw_base64_datatype && saw_read_text_return).then_some(parameter_id?);
                }
                PcodeLiftedStatement::MemberAssign { id, value } if in_target => {
                    let Some(member) = names.member(*id) else {
                        continue;
                    };
                    match (normalize_pcode_runtime_call_name(member).as_str(), value) {
                        ("datatype", PcodeLiftedExpr::String { text })
                            if text.eq_ignore_ascii_case("bin.base64") =>
                        {
                            saw_base64_datatype = true;
                        }
                        ("text", PcodeLiftedExpr::Id { id }) => {
                            parameter_id = Some(*id);
                        }
                        _ => {}
                    }
                }
                PcodeLiftedStatement::Assign { target, value, .. }
                    if in_target && *target == function_id =>
                {
                    if matches!(
                        value,
                        PcodeLiftedExpr::Member { id }
                            if names
                                .member(*id)
                                .or_else(|| names.identifier(*id))
                                .is_some_and(|name| normalize_pcode_runtime_call_name(name) == "readtext")
                    ) {
                        saw_read_text_return = true;
                    }
                }
                _ => {}
            }
        }
    }
    None
}
