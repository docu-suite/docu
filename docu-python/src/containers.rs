use super::{core_error, model};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

type ChildBytes<'py> = (String, Option<String>, Bound<'py, PyBytes>);

#[pyfunction]
fn embedded_objects<'py>(
    py: Python<'py>,
    name: &str,
    data: &[u8],
) -> PyResult<Vec<ChildBytes<'py>>> {
    Ok(py
        .detach(|| docu_core::embedded::embedded_objects(name, data))
        .map_err(core_error)?
        .into_iter()
        .map(|e| (e.location, e.filename, PyBytes::new(py, &e.data)))
        .collect())
}

#[pyfunction]
fn read_stream<'py>(py: Python<'py>, data: &[u8], path: &str) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py
        .detach(|| docu_core::cfb::read_named_stream(data, path))
        .map_err(core_error)?;
    Ok(PyBytes::new(py, &bytes))
}

#[pyfunction]
fn cfb_layout<'py>(py: Python<'py>, data: &[u8]) -> PyResult<Bound<'py, PyAny>> {
    model(
        py,
        &py.detach(|| docu_core::cfb::inspect_layout(data))
            .map_err(core_error)?,
    )
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(cfb_layout, m)?)?;
    m.add_function(wrap_pyfunction!(embedded_objects, m)?)?;
    m.add_function(wrap_pyfunction!(read_stream, m)?)
}
