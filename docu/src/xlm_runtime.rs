use docu_core::{ContainerKind, DocumentSummary, OfficeFamily};
use xlm_macro::EnvironmentConfig;
use xlm_macro::{AnalysisResult, AnalyzeOptions, LoadOptions, supports_document_format};

#[derive(Clone, Debug, Default)]
pub(crate) struct XlmRuntimeOptions {
    pub(crate) password: Option<String>,
    pub(crate) start_point: String,
    pub(crate) trace_environment: bool,
    pub(crate) environment: Vec<String>,
    pub(crate) timeout: u64,
    pub(crate) max_emulation_steps: Option<usize>,
    pub(crate) strict_semantics: bool,
}

pub(crate) fn supports_xlm_runtime(summary: &DocumentSummary) -> bool {
    summary.office_family == OfficeFamily::Excel
        && supports_document_format(summary.format)
        && summary.xlm_macros != Some(false)
}

pub(crate) fn analyze_xlm_sources(
    name: &str,
    raw: &[u8],
    embedded_package: Option<&[u8]>,
    container: ContainerKind,
    options: &XlmRuntimeOptions,
) -> Result<AnalysisResult, Box<dyn std::error::Error>> {
    let load_options = LoadOptions {
        password: options.password.clone(),
    };
    let environment = xlm_environment_config(options)?;
    let primary = analyze_xlm_source(name, raw, &load_options, options, environment.clone());

    match primary {
        Ok(analysis)
            if analysis.has_records()
                || embedded_package.is_none()
                || container != ContainerKind::Cfb =>
        {
            Ok(analysis)
        }
        Ok(primary) => {
            let package = embedded_package.expect("embedded package checked above");
            match analyze_xlm_source("Package", package, &load_options, options, environment) {
                Ok(package_analysis) if package_analysis.has_records() => Ok(package_analysis),
                _ => Ok(primary),
            }
        }
        Err(error) => {
            if let Some(package) = embedded_package {
                match analyze_xlm_source("Package", package, &load_options, options, environment) {
                    Ok(package_analysis) => Ok(package_analysis),
                    Err(_) => Err(error),
                }
            } else {
                Err(error)
            }
        }
    }
}

fn xlm_environment_config(
    options: &XlmRuntimeOptions,
) -> Result<EnvironmentConfig, Box<dyn std::error::Error>> {
    let mut environment = EnvironmentConfig::default();
    for assignment in &options.environment {
        environment.apply_assignment(assignment)?;
    }
    if options.trace_environment {
        environment.trace = true;
    }
    Ok(environment)
}

fn analyze_xlm_source(
    name: &str,
    raw: &[u8],
    load_options: &LoadOptions,
    options: &XlmRuntimeOptions,
    environment: EnvironmentConfig,
) -> Result<AnalysisResult, Box<dyn std::error::Error>> {
    Ok(xlm_macro::analyze_bytes(
        name,
        raw,
        load_options,
        AnalyzeOptions {
            start_point: options.start_point.clone(),
            environment,
            timeout: options.timeout,
            max_emulation_steps: options.max_emulation_steps,
            strict_semantics: options.strict_semantics,
            ..AnalyzeOptions::default()
        },
    )?)
}

#[cfg(test)]
mod tests {
    use docu_core::{
        DocumentFormat, DocumentMetadata, DocumentSignals, DocumentSummary, OfficeFamily,
    };

    use super::supports_xlm_runtime;

    fn summary(format: DocumentFormat, xlm_macros: Option<bool>) -> DocumentSummary {
        DocumentSummary {
            file_name: "sample".to_string(),
            size: 0,
            metadata: DocumentMetadata::default(),
            container: docu_core::ContainerKind::Unknown,
            format,
            office_family: format.family(),
            encrypted: false,
            vba_project: false,
            xlm_macros,
            dde_indicators: false,
            dde: Vec::new(),
            exploits: Vec::new(),
            embedded_objects: 0,
            external_relationships: 0,
            recursive_signals: DocumentSignals::default(),
            part_count: None,
            stream_count: None,
            storage_count: None,
            warnings: Vec::new(),
            unsupported_features: Vec::new(),
            hints: Vec::new(),
        }
    }

    #[test]
    fn xlm_runtime_supports_only_possible_excel_macro_surfaces() {
        assert!(supports_xlm_runtime(&summary(DocumentFormat::Xls, None)));
        assert!(supports_xlm_runtime(&summary(
            DocumentFormat::Xls,
            Some(true)
        )));
        assert!(!supports_xlm_runtime(&summary(
            DocumentFormat::Xls,
            Some(false)
        )));
        assert!(!supports_xlm_runtime(&summary(DocumentFormat::Doc, None)));
        assert_eq!(
            summary(DocumentFormat::Doc, None).office_family,
            OfficeFamily::Word
        );
    }
}
