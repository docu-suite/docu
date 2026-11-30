use docu_core::vba::{VbaExtractionOptions, extract_vba_projects_bytes_with_options};
use docu_win_rt::WindowsCall;

use crate::runtime::DocumentRuntime;

pub(crate) fn next_xlm_record_is_same_vba_bridge(
    records: &[xlm_macro::InterpretationRecord],
    index: usize,
    runtime: &DocumentRuntime,
) -> bool {
    let Some(record) = records.get(index) else {
        return false;
    };
    let Some(next) = records.get(index + 1) else {
        return false;
    };
    if record.cell() != next.cell() {
        return false;
    }
    let Some((module, procedure)) = xlm_run_vba_target(next.formula()) else {
        return false;
    };
    record.formula().contains(&format!("{module}.{procedure}"))
        && vba_entrypoint_exists(runtime, &module, &procedure)
}

pub(crate) fn xlm_run_vba_target(formula: &str) -> Option<(String, String)> {
    let trimmed = formula.trim();
    let inner = trimmed.strip_prefix("RUN(")?.strip_suffix(')')?.trim();
    if inner.starts_with('"') || inner.contains('!') {
        return None;
    }
    let (module, procedure) = inner.rsplit_once('.')?;
    let module = module.trim();
    let procedure = procedure.trim();
    if module.is_empty() || procedure.is_empty() {
        return None;
    }
    Some((module.to_string(), procedure.to_string()))
}

fn vba_entrypoint_exists(runtime: &DocumentRuntime, module_name: &str, procedure: &str) -> bool {
    extract_vba_projects_bytes_with_options(
        runtime.file_name(),
        runtime.raw(),
        &VbaExtractionOptions {
            project_codepage_hint: runtime.summary().metadata.codepage,
        },
    )
    .ok()
    .is_some_and(|projects| {
        projects.iter().any(|project| {
            project.modules.iter().any(|module| {
                module.name.eq_ignore_ascii_case(module_name)
                    && module
                        .source
                        .to_ascii_lowercase()
                        .contains(&procedure.to_ascii_lowercase())
            })
        })
    })
}

pub(crate) fn xlm_record_matches_windows_call(formula: &str, call: &WindowsCall) -> bool {
    let trimmed = formula.trim_start();
    if trimmed.len() >= 5 && trimmed[..5].eq_ignore_ascii_case("CALL(") {
        return true;
    }
    if call.module.is_empty() || call.procedure.is_empty() {
        return false;
    }
    let formula = formula.to_ascii_lowercase();
    formula.contains(&call.module.to_ascii_lowercase())
        && formula.contains(&call.procedure.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use docu_win_rt::{WindowsCall, WindowsStatus};

    use super::{xlm_record_matches_windows_call, xlm_run_vba_target};

    #[test]
    fn parses_unquoted_xlm_run_vba_targets() {
        assert_eq!(
            xlm_run_vba_target("RUN(Module1.AutoOpen)"),
            Some(("Module1".to_string(), "AutoOpen".to_string()))
        );
        assert_eq!(xlm_run_vba_target(r#"RUN("Module1.AutoOpen")"#), None);
        assert_eq!(xlm_run_vba_target("RUN(Book1!Macro1)"), None);
    }

    #[test]
    fn matches_xlm_call_records_to_windows_calls() {
        let call = WindowsCall {
            module: "kernel32".to_string(),
            procedure: "VirtualAlloc".to_string(),
            args: Vec::new(),
            return_value: 4096.0,
            rendered_return_value: "0x1000".to_string(),
            status: WindowsStatus::FullEvaluation,
        };

        assert!(xlm_record_matches_windows_call(
            "CALL(\"kernel32\",\"VirtualAlloc\")",
            &call
        ));
        assert!(xlm_record_matches_windows_call("CALL(x)", &call));
        assert!(!xlm_record_matches_windows_call("EXEC(\"calc\")", &call));
    }
}
