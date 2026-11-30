//! Python bindings for document analysis and isolated macro emulation.

use std::fmt::Display;

use docu::DocuError;
use docu_core::DocuCoreError;
use pyo3::exceptions::{PyException, PyValueError};
use pyo3::prelude::*;
use serde::Serialize;

mod containers;
mod crypto;
mod macros;
mod pcode;

pyo3::create_exception!(_native, AnalysisError, PyException);
pyo3::create_exception!(_native, UnsupportedFormatError, AnalysisError);
pyo3::create_exception!(_native, InvalidPasswordError, AnalysisError);

fn error(e: impl Display) -> PyErr {
    AnalysisError::new_err(e.to_string())
}

fn core_error(e: DocuCoreError) -> PyErr {
    match e {
        DocuCoreError::Io(e) => e.into(),
        DocuCoreError::Unsupported(s) => UnsupportedFormatError::new_err(s),
        other => error(other),
    }
}

fn suite_error(e: DocuError) -> PyErr {
    match e {
        DocuError::Document(source) => core_error(source),
        DocuError::Io(source) => source.into(),
        other => error(other),
    }
}

fn model<'py, T: Serialize>(py: Python<'py>, value: &T) -> PyResult<Bound<'py, PyAny>> {
    pythonize::pythonize(py, value).map_err(error)
}

#[pyfunction]
fn summary<'py>(
    py: Python<'py>,
    name: &str,
    data: &[u8],
    strict: bool,
) -> PyResult<Bound<'py, PyAny>> {
    let result = py
        .detach(|| {
            docu_core::analyze_document_bytes_with_options(
                name,
                data,
                &docu_core::AnalysisOptions { strict },
            )
        })
        .map_err(core_error)?;
    model(py, &result)
}

#[pyfunction]
fn file_info<'py>(
    py: Python<'py>,
    name: &str,
    data: &[u8],
    options: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let options =
        pythonize::depythonize(options).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let report =
        py.detach(|| docu::analyze_file_info_bytes(name, data, &options).map_err(suite_error))?;
    model(py, &report)
}

#[derive(Serialize)]
struct Event<'a> {
    status: &'static str,
    location: String,
    context: &'a docu::TraceContext,
    detail: Option<&'a docu::TraceDetail>,
    text: &'a str,
    indent: u32,
    raw_status: Option<&'a str>,
}

#[pyfunction]
fn emulate<'py>(
    py: Python<'py>,
    name: &str,
    data: &[u8],
    options: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyAny>> {
    let options =
        pythonize::depythonize(options).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let output = py.detach(|| {
        docu::render_document_emulation_bytes_output(name, name, data, &options)
            .map_err(suite_error)
    })?;
    let trace = output.trace_model();
    let records: Vec<_> = trace
        .records()
        .iter()
        .map(|r| Event {
            status: r.status().label(),
            location: r.context().render_label(),
            context: r.context(),
            detail: r.detail(),
            text: r.text(),
            indent: r.indent(),
            raw_status: r.raw_status(),
        })
        .collect();
    model(
        py,
        &(
            trace.source_name(),
            trace.source_sha256(),
            records,
            output.trace(),
        ),
    )
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("AnalysisError", py.get_type::<AnalysisError>())?;
    m.add(
        "UnsupportedFormatError",
        py.get_type::<UnsupportedFormatError>(),
    )?;
    m.add(
        "InvalidPasswordError",
        py.get_type::<InvalidPasswordError>(),
    )?;
    m.add_function(wrap_pyfunction!(summary, m)?)?;
    m.add_function(wrap_pyfunction!(file_info, m)?)?;
    m.add_function(wrap_pyfunction!(emulate, m)?)?;
    macros::register(m)?;
    m.add_function(wrap_pyfunction!(pcode::decode, m)?)?;
    containers::register(m)?;
    crypto::register(m)
}
