use docu_core::excel::{CellRef, format_cell_ref};
use vba_macro::EmulationFlow;
use vba_pcode::{PcodeEmulationFlow, PcodeEmulationFlowKind};

pub(crate) fn render_vba_emulation_flow(prefix: &str, flow: &EmulationFlow) -> String {
    render_emulation_flow(prefix, flow.label(), &flow.entrypoints)
}

pub(crate) fn render_pcode_emulation_flow(prefix: &str, flow: &PcodeEmulationFlow) -> String {
    render_emulation_flow(prefix, flow.label(), &flow.entrypoints)
}

fn render_emulation_flow(prefix: &str, label: &str, entrypoints: &[String]) -> String {
    match entrypoints {
        [] => format!("{prefix} flow: {label}"),
        [entrypoint] => format!("{prefix} flow: {label}; entrypoint: {entrypoint}"),
        _ => format!(
            "{prefix} flow: {label}; entrypoints: {}",
            entrypoints.join(", ")
        ),
    }
}

pub(crate) fn render_pcode_flow_warning(project_index: usize, flow: &PcodeEmulationFlow) -> String {
    match flow.kind {
        PcodeEmulationFlowKind::CallGraph => {
            let entrypoint_text = render_entrypoint_list(&flow.entrypoints);
            format!(
                "VBA P-code project {} entry point unknown; running callgraph-inferred {entrypoint_text}",
                project_index + 1,
            )
        }
        PcodeEmulationFlowKind::Preview => format!(
            "VBA P-code project {} entry point unknown; emitting full project preview",
            project_index + 1
        ),
        PcodeEmulationFlowKind::Exact | PcodeEmulationFlowKind::NoEntryPoint => {
            format!(
                "VBA P-code project {} entry point unknown",
                project_index + 1
            )
        }
    }
}

fn render_entrypoint_list(entrypoints: &[String]) -> String {
    match entrypoints {
        [] => "entrypoints: ".to_string(),
        [entrypoint] => format!("entrypoint: {entrypoint}"),
        _ => format!("entrypoints: {}", entrypoints.join(", ")),
    }
}

pub(crate) fn render_xlm_emulation_flow(entry_point: Option<&CellRef>) -> String {
    match entry_point {
        Some(entry_point) => format!(
            "XLM flow: exact; entrypoint: {}",
            format_cell_ref(entry_point)
        ),
        None => "XLM flow: no-entrypoint".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use vba_pcode::{PcodeEmulationFlow, PcodeEmulationFlowKind};

    use super::{render_pcode_flow_warning, render_xlm_emulation_flow};

    #[test]
    fn renders_pcode_callgraph_warning_with_entrypoints() {
        let flow = PcodeEmulationFlow {
            kind: PcodeEmulationFlowKind::CallGraph,
            entrypoints: vec!["AutoOpen".to_string()],
        };

        assert_eq!(
            render_pcode_flow_warning(1, &flow),
            "VBA P-code project 2 entry point unknown; running callgraph-inferred entrypoint: AutoOpen"
        );
    }

    #[test]
    fn renders_xlm_no_entrypoint_flow() {
        assert_eq!(render_xlm_emulation_flow(None), "XLM flow: no-entrypoint");
    }
}
