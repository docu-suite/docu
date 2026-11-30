use vba_macro::VbaEnvironmentConfig;

use crate::{DocuError, DocuResult};

pub(crate) fn vba_environment_config(
    assignments: &[String],
    trace_environment: bool,
) -> DocuResult<VbaEnvironmentConfig> {
    let mut environment = VbaEnvironmentConfig::default();
    for assignment in assignments {
        if vba_environment_assignment_key(assignment).is_some_and(is_vba_environment_key) {
            environment
                .apply_assignment(assignment)
                .map_err(DocuError::Environment)?;
        }
    }
    if trace_environment {
        environment.trace = true;
    }
    Ok(environment)
}

fn vba_environment_assignment_key(assignment: &str) -> Option<String> {
    assignment
        .split_once('=')
        .map(|(key, _)| key.trim().to_ascii_lowercase().replace('-', "_"))
}

fn is_vba_environment_key(key: String) -> bool {
    matches!(
        key.as_str(),
        "trace" | "trace_environment" | "day" | "today" | "date"
    )
}

#[cfg(test)]
mod tests {
    use super::vba_environment_config;

    #[test]
    fn vba_environment_filters_non_vba_assignments() {
        let assignments = vec![
            "day=7".to_string(),
            "GET.WORKSPACE=1".to_string(),
            "trace=false".to_string(),
        ];

        let environment = vba_environment_config(&assignments, true).unwrap();

        assert_eq!(environment.day, Some(7));
        assert!(environment.trace);
    }
}
