use docu_core::vba::VbaProject;
use vba_pcode::PcodeRuntimeOperation;

use crate::pcode_artifacts::prepare_module_pcode_artifacts_with_source_scope;
use crate::pcode_source::source_procedure_names;
use crate::runtime::DocumentRuntime;
use crate::vba_project::vba_project_source_text;

pub(crate) struct PcodeProjectOperations {
    pub(crate) saw_pcode_module: bool,
    pub(crate) operations: Vec<PcodeRuntimeOperation>,
    pub(crate) warnings: Vec<String>,
}

pub(crate) fn collect_pcode_project_operations(
    project: &VbaProject,
    runtime: &DocumentRuntime,
    strict: bool,
) -> Result<PcodeProjectOperations, Box<dyn std::error::Error>> {
    let mut saw_pcode_module = false;
    let mut operations = Vec::new();
    let mut warnings = Vec::new();
    let project_source = vba_project_source_text(project);
    let project_source_procedure_storage = project
        .modules
        .iter()
        .flat_map(|module| source_procedure_names(&module.source))
        .collect::<Vec<_>>();

    for module in &project.modules {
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
            source_procedure_names(&module.source),
            Some(&project_source_procedure_storage),
        )?;
        if strict {
            prepared
                .validate_decoding()
                .map_err(|error| format!("strict VBA P-code decoding failed: {error}"))?;
        }
        warnings.extend(
            pcode
                .warnings
                .iter()
                .cloned()
                .chain(prepared.decode_warnings())
                .map(|warning| format!("VBA P-code module {} warning: {warning}", module.name)),
        );
        operations.extend(prepared.runtime_operations());
    }

    Ok(PcodeProjectOperations {
        saw_pcode_module,
        operations,
        warnings,
    })
}
