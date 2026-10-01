use vba_macro::{ModuleItem, ParseOptions, ProcedureKind};
use vba_pcode::{PcodeModule, PcodeNameMap, PcodeProcedureContext, PcodeProcedureParameter};

#[derive(Clone, Debug)]
pub(crate) struct PcodeSourceProcedureName {
    pub(crate) name: String,
    pub(crate) kind: &'static str,
    pub(crate) parameters: Vec<PcodeSourceProcedureParameter>,
}

#[derive(Clone, Debug)]
pub(crate) struct PcodeSourceProcedureParameter {
    pub(crate) name: String,
    pub(crate) typ: Option<String>,
}

pub(crate) fn source_procedure_names(source: &str) -> Vec<PcodeSourceProcedureName> {
    if source.trim().is_empty() {
        return Vec::new();
    }
    let parsed = vba_macro::parse_module(source, &ParseOptions::default());
    // P-code labels are only advisory for trace locations. Protected or older
    // VBA modules can produce parser diagnostics after the procedure headers
    // were already recovered, so keep the parsed procedure list and let the
    // caller decide whether the source text is trustworthy for labels.
    parsed
        .items
        .into_iter()
        .filter_map(|item| {
            let ModuleItem::Procedure { procedure } = item else {
                return None;
            };
            Some(PcodeSourceProcedureName {
                parameters: procedure
                    .parameters
                    .into_iter()
                    .map(|parameter| PcodeSourceProcedureParameter {
                        name: parameter.name,
                        typ: parameter.typ,
                    })
                    .collect(),
                name: procedure.name,
                kind: source_procedure_kind(procedure.kind),
            })
        })
        .collect()
}

pub(crate) fn matched_procedure_contexts<'a>(
    decoded: &PcodeModule,
    source_procedures: &'a [PcodeSourceProcedureName],
    source_labels_trusted: bool,
) -> Vec<PcodeProcedureContext<'a>> {
    if !source_labels_trusted {
        return Vec::new();
    }
    let pcode_procedure_count = decoded
        .lift_lines()
        .into_iter()
        .flat_map(|line| line.statements)
        .filter(|statement| {
            matches!(
                statement,
                vba_pcode::PcodeLiftedStatement::ProcedureStart { .. }
            )
        })
        .count();
    if pcode_procedure_count != source_procedures.len() {
        return Vec::new();
    }
    pcode_procedure_contexts_from_source_names(source_procedures)
}

pub(crate) fn pcode_procedure_contexts_from_source_names<'a>(
    source_procedures: &'a [PcodeSourceProcedureName],
) -> Vec<PcodeProcedureContext<'a>> {
    source_procedures
        .iter()
        .map(|procedure| PcodeProcedureContext {
            name: procedure.name.as_str(),
            kind: procedure.kind,
            parameters: procedure
                .parameters
                .iter()
                .map(|parameter| PcodeProcedureParameter {
                    name: parameter.name.as_str(),
                    typ: parameter.typ.as_deref(),
                })
                .collect(),
        })
        .collect()
}

pub(crate) fn compiled_procedure_context_names(
    decoded: &PcodeModule,
    names: &PcodeNameMap,
) -> Vec<PcodeSourceProcedureName> {
    decoded
        .compiled_procedure_contexts(names)
        .into_iter()
        .map(|procedure| PcodeSourceProcedureName {
            name: procedure.name,
            kind: procedure.kind,
            parameters: procedure
                .parameters
                .into_iter()
                .map(|parameter| PcodeSourceProcedureParameter {
                    name: parameter.name,
                    typ: parameter.typ,
                })
                .collect(),
        })
        .collect()
}

fn source_procedure_kind(kind: ProcedureKind) -> &'static str {
    match kind {
        ProcedureKind::Sub => "sub",
        ProcedureKind::Function => "function",
        ProcedureKind::PropertyGet => "property_get",
        ProcedureKind::PropertyLet => "property_let",
        ProcedureKind::PropertySet => "property_set",
    }
}
