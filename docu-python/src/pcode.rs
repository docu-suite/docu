use pyo3::prelude::*;
use serde::Deserialize;
use vba_pcode::{PcodeLineInput, PcodeModule, PcodeModuleInput};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CacheLayout {
    module_name: String,
    stream_name: String,
    module_kind: String,
    version: u16,
    vba_version: u8,
    is_64bit: bool,
    big_endian: bool,
    codepage: Option<u16>,
    pcode_start: usize,
    lines: Vec<PcodeLineInput>,
}

#[pyfunction]
pub(super) fn decode<'py>(
    py: Python<'py>,
    compiled: &[u8],
    layout: &Bound<'py, PyAny>,
    strict: bool,
) -> PyResult<Bound<'py, PyAny>> {
    let c: CacheLayout = pythonize::depythonize(layout)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let module = py.detach(|| {
        let m = PcodeModule::decode(PcodeModuleInput {
            module_name: &c.module_name,
            stream_name: &c.stream_name,
            module_kind: &c.module_kind,
            version: Some(c.version),
            vba_version: Some(c.vba_version),
            is_64bit: c.is_64bit,
            big_endian: c.big_endian,
            codepage: c.codepage,
            pcode_start: Some(c.pcode_start),
            line_count: Some(c.lines.len()),
            lines: &c.lines,
            compiled,
        })
        .map_err(super::error)?;
        if strict {
            m.validate_decoding().map_err(super::error)?;
        }
        Ok::<_, PyErr>(m)
    })?;
    super::model(py, &module)
}
