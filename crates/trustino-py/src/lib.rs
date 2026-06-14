//! PyO3 bindings for Trustino, compiled into the `trustino._trustino` module.
//!
//! This layer is intentionally thin: it parses arguments, delegates to
//! `trustino-core`, and converts results and errors. All business logic belongs
//! in `trustino-core`. Rust errors are mapped to the Python exception classes in
//! `python/trustino/exceptions.py`, and a `panic!` must never cross the FFI
//! boundary (it would abort the interpreter) — convert to a `PyErr` instead.

use pyo3::exceptions::PyNotImplementedError;
use pyo3::prelude::*;

/// Read a Trino query into a Polars `DataFrame` using a `trino+https://...` URI.
///
/// Mirrors the signature and URI scheme of `polars.read_database_uri`, so
/// switching from ConnectorX is a one-line import change.
#[pyfunction]
#[pyo3(signature = (query, uri, *, batch_size = 8192, bearer_token = None, verify = None))]
fn read_database_uri(
    query: &str,
    uri: &str,
    batch_size: usize,
    bearer_token: Option<&str>,
    verify: Option<bool>,
) -> PyResult<()> {
    // Arguments are accepted now so the public signature is stable; the
    // implementation (returning a Polars DataFrame) lands in Phase 1.
    let _ = (query, uri, batch_size, bearer_token, verify);
    Err(PyNotImplementedError::new_err(
        "trustino.read_database_uri is not implemented yet (scaffold release). \
         See the roadmap in the project README.",
    ))
}

/// Create a Trino client/connection object from a `trino+https://...` URI.
#[pyfunction]
#[pyo3(signature = (uri, *, bearer_token = None, verify = None))]
fn connect(uri: &str, bearer_token: Option<&str>, verify: Option<bool>) -> PyResult<()> {
    let _ = (uri, bearer_token, verify);
    Err(PyNotImplementedError::new_err(
        "trustino.connect is not implemented yet (scaffold release). \
         See the roadmap in the project README.",
    ))
}

/// The native extension module. Its public surface is re-exported by the
/// pure-Python package in `python/trustino/__init__.py`.
#[pymodule]
fn _trustino(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("__version__", env!("CARGO_PKG_VERSION"))?;
    module.add_function(wrap_pyfunction!(read_database_uri, module)?)?;
    module.add_function(wrap_pyfunction!(connect, module)?)?;
    Ok(())
}
