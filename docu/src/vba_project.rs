use docu_core::vba::{VbaModule, VbaProject};
use vba_macro::{ModuleItem, ModuleRuntimeSource};

pub fn runtime_modules_for_project(
    project: &VbaProject,
    project_index: usize,
) -> Vec<ModuleRuntimeSource> {
    project
        .modules
        .iter()
        .map(|module| {
            let path = module_trace_path(project_index, module);
            ModuleRuntimeSource::parse(path, module.source.clone(), project.codepage)
        })
        .collect()
}

pub(crate) fn vba_project_source_text(project: &VbaProject) -> String {
    let mut source = String::new();
    for module in &project.modules {
        source.push_str(&module.source);
        source.push('\n');
    }
    source
}

pub(crate) fn project_has_source_auto_entrypoint(project: &VbaProject) -> bool {
    runtime_modules_for_project(project, 0)
        .iter()
        .flat_map(|module| module.module.items.iter())
        .filter_map(|item| {
            let ModuleItem::Procedure { procedure } = item else {
                return None;
            };
            Some(procedure.name.as_str())
        })
        .any(|name| {
            matches!(
                name.to_ascii_lowercase().as_str(),
                "autoopen" | "auto_open" | "document_open" | "workbook_open"
            )
        })
}

pub(crate) fn module_trace_path(project_index: usize, module: &VbaModule) -> String {
    let name = if project_index > 0 {
        format!("project{}_{}", project_index + 1, module.name)
    } else {
        module.name.clone()
    };
    format!("{name}.{}", module.kind.extension())
}
