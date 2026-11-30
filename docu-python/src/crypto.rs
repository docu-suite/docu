use docu_core::crypto::{OfficePasswordVerifier, decrypt_office_document};
use pyo3::prelude::*;
use pyo3::types::PyBytes;

use super::{InvalidPasswordError, UnsupportedFormatError, core_error};

/// Password verification and hash export without launching external programs.
#[pyclass(frozen, module = "docu_suite")]
struct Encryption(OfficePasswordVerifier);

#[pymethods]
impl Encryption {
    #[getter]
    fn scheme(&self) -> PyResult<&str> {
        self.0.password_scheme().map_err(core_error)
    }
    /// Test one candidate against the protected document.
    fn verify(&self, py: Python<'_>, password: &str) -> PyResult<bool> {
        py.detach(|| self.0.verify_loads(password))
            .map_err(core_error)
    }
    /// Return the hashcat mode and hash when supported; otherwise None.
    fn hashcat_hash(&self, py: Python<'_>) -> PyResult<Option<(u32, String)>> {
        py.detach(|| self.0.hashcat_hash()).map_err(core_error)
    }
    /// Return decrypted BIFF bytes, not a complete compound file.
    fn decrypt_workbook_stream<'py>(
        &self,
        py: Python<'py>,
        password: &str,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let OfficePasswordVerifier::Xls(v) = &self.0 else {
            return Err(UnsupportedFormatError::new_err(
                "expected an encrypted Excel binary workbook",
            ));
        };
        if !self.verify(py, password)? {
            return Err(InvalidPasswordError::new_err("password did not verify"));
        }
        Ok(PyBytes::new(
            py,
            &py.detach(|| v.decrypt(password)).map_err(core_error)?,
        ))
    }
}

#[pyfunction]
fn encryption(py: Python<'_>, data: &[u8]) -> PyResult<Encryption> {
    py.detach(|| OfficePasswordVerifier::from_bytes(data))
        .map(Encryption)
        .map_err(core_error)
}

#[pyfunction]
fn decrypt<'py>(py: Python<'py>, data: &[u8], password: &str) -> PyResult<Bound<'py, PyBytes>> {
    let bytes = py.detach(|| {
        let verifier = OfficePasswordVerifier::from_bytes(data).map_err(core_error)?;
        if !verifier.verify_loads(password).map_err(core_error)? {
            return Err(InvalidPasswordError::new_err("password did not verify"));
        }
        decrypt_office_document(data, password)
            .map(|v| v.0)
            .map_err(core_error)
    })?;
    Ok(PyBytes::new(py, &bytes))
}

pub(super) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Encryption>()?;
    m.add_function(wrap_pyfunction!(encryption, m)?)?;
    m.add_function(wrap_pyfunction!(decrypt, m)?)
}
