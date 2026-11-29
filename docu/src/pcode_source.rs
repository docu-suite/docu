use vba_macro::{ModuleItem, ParseOptions, ProcedureKind};
use vba_pcode::{PcodeModule, PcodeProcedureContext, PcodeProcedureParameter};

#[derive(Clone, Debug)]
pub(crate) struct PcodeSourceProcedureName {
    pub(crate) name: String,
    pub(crate) kind: &'static str,
    pub(crate) project_visible: bool,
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
    parsed_procedure_names(&parsed)
}

pub(crate) fn parsed_procedure_names(parsed: &vba_macro::Module) -> Vec<PcodeSourceProcedureName> {
    // P-code labels are only advisory for trace locations. Protected or older
    // VBA modules can produce parser diagnostics after the procedure headers
    // were already recovered, so keep the parsed procedure list and let the
    // caller decide whether the source text is trustworthy for labels.
    parsed
        .items
        .iter()
        .filter_map(|item| {
            let ModuleItem::Procedure { procedure } = item else {
                return None;
            };
            Some(PcodeSourceProcedureName {
                parameters: procedure
                    .parameters
                    .iter()
                    .map(|parameter| PcodeSourceProcedureParameter {
                        name: parameter.name.clone(),
                        typ: parameter.typ.clone(),
                    })
                    .collect(),
                name: procedure.name.clone(),
                kind: source_procedure_kind(procedure.kind),
                project_visible: matches!(
                    procedure.visibility,
                    vba_macro::Visibility::Public | vba_macro::Visibility::Default
                ),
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

fn source_procedure_kind(kind: ProcedureKind) -> &'static str {
    match kind {
        ProcedureKind::Sub => "sub",
        ProcedureKind::Function => "function",
        ProcedureKind::PropertyGet => "property_get",
        ProcedureKind::PropertyLet => "property_let",
        ProcedureKind::PropertySet => "property_set",
    }
}
