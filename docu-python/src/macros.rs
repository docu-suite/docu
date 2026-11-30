use std::sync::Arc;

use docu_core::vba::{VbaExtractionOptions, VbaProject, extract_vba_projects_bytes_with_options};
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use serde_json::json;
use vba_macro::ModuleRuntimeSource;

use super::{core_error, error, model};

/// Compiled artifacts for one module, labeled only as far as the cache permits.
#[pyclass(frozen, module = "docu_suite")]
pub struct PcodeModule(docu::PreparedPcodeModule);

#[pymethods]
impl PcodeModule {
    /// Return structured lines, instructions, offsets and decoder diagnostics.
    fn instructions<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        model(py, self.0.decoded())
    }
    /// Whether names from source were usable when preparing this listing.
    #[getter]
    fn source_labels_trusted(&self) -> bool {
        self.0.source_labels_trusted()
    }

    /// Return an instruction listing, including unresolved operands.
    fn disassemble(&self, py: Python<'_>) -> String {
        py.detach(|| self.0.render_disassembly())
    }
    /// Render reconstructed statements.
    fn decompile(&self, py: Python<'_>) -> String {
        py.detach(|| self.0.render_decompiled_trace())
    }
    /// Render the lifted intermediate representation.
    fn lifted_ir(&self, py: Python<'_>) -> String {
        py.detach(|| self.0.render_lifted_ir())
    }
    /// Render the module's control-flow graph summary.
    fn control_flow(&self, py: Python<'_>) -> String {
        py.detach(|| self.0.render_control_flow_summary())
    }
    /// Return the focused compiled-module trace.
    fn emulate(&self, py: Python<'_>) -> String {
        py.detach(|| self.0.standalone_runtime_trace_text())
    }
    /// Raise AnalysisError for incomplete instruction decoding.
    fn validate(&self) -> PyResult<()> {
        self.0.validate_decoding().map_err(error)
    }
}

/// A source module and its optional compiled cache in the same project.
#[pyclass(frozen, module = "docu_suite")]
struct VbaModule {
    project: Arc<VbaProject>,
    index: usize,
}

#[pymethods]
impl VbaModule {
    #[getter]
    fn name(&self) -> &str {
        &self.project.modules[self.index].name
    }
    #[getter]
    fn stream_name(&self) -> &str {
        &self.project.modules[self.index].stream_name
    }
    #[getter]
    fn kind(&self) -> &str {
        self.project.modules[self.index].kind.label()
    }
    #[getter]
    fn source(&self) -> &str {
        &self.project.modules[self.index].source
    }
    #[getter]
    fn source_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.project.modules[self.index].source_bytes)
    }
    #[getter]
    fn warnings(&self) -> Vec<String> {
        self.project.modules[self.index].warnings.clone()
    }
    /// Inspect the compiled cache, or return None for a source-only module.
    fn pcode(&self, py: Python<'_>) -> PyResult<Option<PcodeModule>> {
        let module = &self.project.modules[self.index];
        py.detach(|| {
            module
                .pcode
                .as_ref()
                .map(|p| {
                    docu::prepare_module_pcode_artifacts(&self.project, module, p, None)
                        .map(PcodeModule)
                        .map_err(error)
                })
                .transpose()
        })
    }
}

/// Source provenance and modules from one VBA project.
#[pyclass(name = "VbaProject", frozen, module = "docu_suite")]
struct Project(Arc<VbaProject>);

#[pymethods]
impl Project {
    #[getter]
    fn source_path(&self) -> &str {
        &self.0.source_path
    }
    #[getter]
    fn source_sha256(&self) -> &str {
        &self.0.source_sha256
    }
    #[getter]
    fn codepage(&self) -> Option<u16> {
        self.0.codepage
    }
    #[getter]
    fn warnings(&self) -> Vec<String> {
        self.0.warnings.clone()
    }
    /// Return project-level form and reference evidence without decoding any module.
    fn metadata<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let p = &self.0;
        model(
            py,
            &json!({
                "properties": p.properties, "entries": p.entries, "host_extenders": p.host_extenders,
                "workspace": p.workspace, "references": p.references, "reference_details": p.reference_details,
                "protection": p.protection, "form_properties": p.form_properties, "form_controls": p.form_controls,
                "form_strings": p.form_strings, "unknown_records": p.unknown_records,
            }),
        )
    }
    #[getter]
    fn modules(&self) -> Vec<VbaModule> {
        (0..self.0.modules.len())
            .map(|index| VbaModule {
                project: self.0.clone(),
                index,
            })
            .collect()
    }
}

#[pyfunction]
fn vba_projects(py: Python<'_>, name: &str, data: &[u8]) -> PyResult<Vec<Project>> {
    py.detach(|| {
        let project_codepage_hint = docu_core::analyze_document_bytes(name, data)?
            .metadata
            .codepage;
        extract_vba_projects_bytes_with_options(
            name,
            data,
            &VbaExtractionOptions {
                project_codepage_hint,
            },
        )
    })
    .map(|v| v.into_iter().map(|p| Project(Arc::new(p))).collect())
    .map_err(core_error)
}

#[pyfunction]
fn parse_module<'py>(py: Python<'py>, source: &str) -> PyResult<Bound<'py, PyAny>> {
    let result = py.detach(|| vba_macro::parse_module(source, &Default::default()));
    model(py, &result)
}

#[pyfunction]
fn parse_formula<'py>(py: Python<'py>, formula: &str) -> PyResult<Bound<'py, PyAny>> {
    let result = py
        .detach(|| xlm_macro::parse_formula(formula))
        .map_err(error)?;
    model(py, &result)
}

#[pyfunction]
fn emulate_vba<'py>(
    py: Python<'py>,
    sources: Vec<(String, String)>,
    entrypoints: Vec<String>,
    max_steps: usize,
    max_loop_iterations: usize,
    environment: Vec<String>,
) -> PyResult<Bound<'py, PyAny>> {
    let options = vba_macro::EmulationOptions {
        entrypoints,
        max_steps,
        max_loop_iterations,
        ..Default::default()
    };
    let r = py.detach(|| {
        let mut options = options;
        for setting in environment {
            options
                .environment
                .apply_assignment(&setting)
                .map_err(error)?;
        }
        let modules: Vec<_> = sources
            .into_iter()
            .map(|(name, source)| ModuleRuntimeSource::parse(name, source, None))
            .collect();
        Ok::<_, PyErr>(vba_macro::emulate(&modules, &options))
    })?;
    model(py, &r)
}

#[pyfunction]
fn analyze_xlm<'py>(
    py: Python<'py>,
    name: &str,
    data: &[u8],
    options: &Bound<'py, PyAny>,
    password: Option<String>,
) -> PyResult<Bound<'py, PyAny>> {
    let options: xlm_macro::AnalyzeOptions = pythonize::depythonize(options)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let r = py.detach(|| {
        xlm_macro::analyze_bytes(name, data, &xlm_macro::LoadOptions { password }, options)
            .map_err(error)
    })?;
    model(py, &r)
}

#[pyfunction]
fn parse_expression<'py>(py: Python<'py>, source: &str) -> PyResult<Bound<'py, PyAny>> {
    model(py, &py.detach(|| vba_macro::parse_expression(source)))
}

#[pyfunction]
fn identifiers<'py>(py: Python<'py>, source: &str) -> PyResult<Bound<'py, PyAny>> {
    model(
        py,
        &py.detach(|| {
            vba_macro::identifier_inventory(&vba_macro::parse_module(source, &Default::default()))
        }),
    )
}

#[pyfunction]
fn scan_source<'py>(py: Python<'py>, source: &str) -> PyResult<Bound<'py, PyAny>> {
    model(py, &py.detach(|| vba_macro::triage::scan_source(source)))
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(scan_source, m)?)?;
    m.add_class::<PcodeModule>()?;
    m.add_class::<Project>()?;
    m.add_class::<VbaModule>()?;
    m.add_function(wrap_pyfunction!(vba_projects, m)?)?;
    m.add_function(wrap_pyfunction!(parse_module, m)?)?;
    m.add_function(wrap_pyfunction!(parse_expression, m)?)?;
    m.add_function(wrap_pyfunction!(identifiers, m)?)?;
    m.add_function(wrap_pyfunction!(parse_formula, m)?)?;
    m.add_function(wrap_pyfunction!(emulate_vba, m)?)?;
    m.add_function(wrap_pyfunction!(analyze_xlm, m)?)
}
