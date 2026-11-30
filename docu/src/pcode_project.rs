use std::collections::BTreeSet;

use docu_core::vba::{VbaModule, VbaModuleKind, VbaProject};
use vba_macro::ast::{DeclarationKind, ParameterMode, StatementKind};
use vba_macro::{ModuleItem, ProcedureKind, Visibility};
use vba_pcode::{
    PcodeProjectScope, PcodeRuntimeOperation, PcodeScopeParameter, PcodeScopeProcedure,
    bind_pcode_project_calls,
};

use crate::pcode_artifacts::{
    PreparedPcodeModule, prepare_module_pcode_artifacts_with_source_scope,
};
use crate::pcode_source::parsed_procedure_names;
use crate::runtime::DocumentRuntime;
use crate::vba_project::vba_project_source_text;
use crate::{DocuError, DocuResult};

pub(crate) struct PcodeProjectOperations {
    pub(crate) scope: PcodeProjectScope,
    pub(crate) saw_pcode_module: bool,
    pub(crate) operations: Vec<PcodeRuntimeOperation>,
    pub(crate) warnings: Vec<String>,
}

pub(crate) fn configure_host_entrypoints(
    scope: &mut PcodeProjectScope,
    family: docu_core::OfficeFamily,
) {
    match family {
        docu_core::OfficeFamily::Word => {
            scope.set_auto_entrypoints(&["AutoOpen", "AutoExec", "Document_Open"])
        }
        docu_core::OfficeFamily::Excel => {
            scope.set_auto_entrypoints(&["Auto_Open", "Workbook_Open"])
        }
        _ => {}
    }
}

pub(crate) fn collect_pcode_project_operations(
    project: &VbaProject,
    runtime: &DocumentRuntime,
    strict: bool,
) -> DocuResult<PcodeProjectOperations> {
    let mut saw_pcode_module = false;
    let mut operations = Vec::new();
    let mut warnings = Vec::new();
    let project_source = vba_project_source_text(project);
    let mut exports = Vec::new();
    let parsed: Vec<_> = project
        .modules
        .iter()
        .map(|m| vba_macro::parse_module(&m.source, &Default::default()))
        .collect();
    let headers: Vec<_> = parsed.iter().map(parsed_procedure_names).collect();
    let mut scope = PcodeProjectScope::default();
    configure_host_entrypoints(&mut scope, runtime.summary().office_family);
    let mut prepared_modules = Vec::new();
    let project_functions: Vec<_> = headers
        .iter()
        .flatten()
        .filter(|header| header.kind == "function")
        .map(|header| header.name.as_str())
        .collect();

    for ((module, headers), parsed) in project.modules.iter().zip(&headers).zip(&parsed) {
        let Some(pcode) = &module.pcode else {
            continue;
        };
        saw_pcode_module = true;
        let prepared = prepare_module_pcode_artifacts_with_source_scope(
            project,
            module,
            pcode,
            Some(runtime),
            &project_source,
            headers,
        )?;
        if strict {
            prepared.validate_decoding().map_err(|error| {
                DocuError::strict_failure("strict VBA P-code decoding failed", error)
            })?;
        }
        warnings.extend(
            pcode
                .warnings
                .iter()
                .cloned()
                .chain(prepared.decode_warnings())
                .map(|warning| format!("VBA P-code module {} warning: {warning}", module.name)),
        );
        if prepared.source_labels_trusted() {
            add_module_scope(&mut scope, module, parsed, &prepared);
        }
        if module.kind == VbaModuleKind::Procedural {
            exports.extend(
                prepared
                    .exported_procedures(headers)
                    .cloned()
                    .map(|proc| (module.name.as_str(), proc)),
            );
        }
        prepared_modules.push(prepared);
    }
    for prepared in prepared_modules {
        operations.extend(prepared.runtime_operations_in_scope(&project_functions, &scope));
    }
    bind_pcode_project_calls(&mut operations, &exports);

    Ok(PcodeProjectOperations {
        scope,
        saw_pcode_module,
        operations,
        warnings,
    })
}

// Source declarations supply visibility and passing modes only for matched P-code procedures.
// https://learn.microsoft.com/en-us/office/vba/language/concepts/getting-started/understanding-scope-and-visibility
fn add_module_scope(
    scope: &mut PcodeProjectScope,
    module: &VbaModule,
    parsed: &vba_macro::Module,
    prepared: &PreparedPcodeModule,
) {
    let standard = module.kind == VbaModuleKind::Procedural;
    for item in &parsed.items {
        match item {
            ModuleItem::Statement(s) => {
                if let StatementKind::Declaration {
                    visibility,
                    keyword: DeclarationKind::Dim | DeclarationKind::Static,
                    declarators,
                } = &s.kind
                {
                    for d in declarators {
                        scope.declare_variable(
                            &module.name,
                            &d.name,
                            standard && *visibility == Visibility::Public,
                        );
                    }
                }
            }
            ModuleItem::Procedure { procedure: p } if prepared.matches_procedure(&p.name) => {
                let mut locals = BTreeSet::from([p.name.to_ascii_lowercase()]);
                let parameters = p
                    .parameters
                    .iter()
                    .map(|arg| {
                        locals.insert(arg.name.to_ascii_lowercase());
                        PcodeScopeParameter {
                            name: arg.name.clone(),
                            by_ref: arg.mode != Some(ParameterMode::ByVal) && !arg.param_array,
                            typ: arg.typ.clone(),
                        }
                    })
                    .collect();
                collect_local_declarations(&p.body, &mut locals);
                scope.declare_procedure(PcodeScopeProcedure {
                    module: module.name.clone(),
                    name: p.name.clone(),
                    function: p.kind == ProcedureKind::Function,
                    exported: standard
                        && matches!(p.visibility, Visibility::Default | Visibility::Public),
                    locals,
                    parameters,
                });
            }
            _ => {}
        }
    }
}

fn collect_local_declarations(body: &[vba_macro::Statement], names: &mut BTreeSet<String>) {
    for s in body {
        match &s.kind {
            StatementKind::Declaration { declarators, .. } => {
                names.extend(declarators.iter().map(|d| d.name.to_ascii_lowercase()))
            }
            StatementKind::WithBlock { body, .. }
            | StatementKind::ForBlock { body, .. }
            | StatementKind::WhileBlock { body, .. }
            | StatementKind::DoLoopBlock { body, .. } => collect_local_declarations(body, names),
            StatementKind::IfBlock {
                then_branch,
                else_if_branches,
                else_branch,
                ..
            }
            | StatementKind::ConditionalCompilationBlock {
                then_branch,
                else_if_branches,
                else_branch,
                ..
            } => {
                collect_local_declarations(then_branch, names);
                for b in else_if_branches {
                    collect_local_declarations(&b.body, names);
                }
                collect_local_declarations(else_branch, names);
            }
            StatementKind::IfSingleLine {
                then_branch,
                else_branch,
                ..
            } => {
                collect_local_declarations(then_branch, names);
                collect_local_declarations(else_branch, names);
            }
            StatementKind::SelectCaseBlock { cases, .. } => {
                for case in cases {
                    collect_local_declarations(&case.body, names);
                }
            }
            _ => {}
        }
    }
}
