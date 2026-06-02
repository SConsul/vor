//! Python bindings for vor: enable + per-frame metrics + a runtime
//! scope (so a `@vor.profile` decorator instruments Python the way
//! `#[vor::profile]` instruments Rust), plus a `Reader` over a `.vor`
//! capture. Replaying in a panel stays in the Rust `vor` tooling.

use std::fs::File;
use std::io::BufReader;

use pyo3::exceptions::PyIOError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;

/// Context manager over a runtime-named scope: `with Scope(name): ...`.
/// The `@vor.profile` decorator (Python side) wraps each call in one.
#[pyclass]
struct Scope {
    name: String,
    guard: Option<vor::ScopeGuard>,
}

#[pymethods]
impl Scope {
    #[new]
    fn new(name: String) -> Self {
        Self { name, guard: None }
    }

    fn __enter__(mut slf: PyRefMut<'_, Self>) -> PyRefMut<'_, Self> {
        let guard = vor::scope(&slf.name);
        slf.guard = Some(guard);
        slf
    }

    // Returning false lets any in-flight exception propagate; dropping
    // the guard closes the puffin scope.
    fn __exit__(
        &mut self,
        _exc_type: &Bound<'_, PyAny>,
        _exc_value: &Bound<'_, PyAny>,
        _traceback: &Bound<'_, PyAny>,
    ) -> bool {
        self.guard = None;
        false
    }
}

/// Turn collection on; arms the recorder when `VOR_RECORD` is set.
#[pyfunction]
fn enable() {
    vor::enable();
}

/// Mark a frame boundary (one captured record per call).
#[pyfunction]
fn frame_mark() {
    vor::frame_mark();
}

/// Record the latest value of a named scalar for the current frame.
#[pyfunction]
fn record_metric(name: &str, value: f64) {
    vor::record_metric(name, value);
}

/// Register a metric's unit once, for the plotted row's label.
#[pyfunction]
fn record_metric_unit(name: &str, unit: &str) {
    vor::record_metric_unit(name, unit);
}

/// Flush captured frames to the `VOR_RECORD` stream before exit.
#[pyfunction]
fn flush() {
    vor::flush_recording();
}

/// One captured frame: `system` values aligned to [`Reader::columns`],
/// `user` named scalars, and an optional raw puffin flame frame.
#[pyclass]
struct Frame {
    #[pyo3(get)]
    system: Vec<f64>,
    #[pyo3(get)]
    user: std::collections::BTreeMap<String, f64>,
    flame_bytes: Option<Vec<u8>>,
}

#[pymethods]
impl Frame {
    /// The frame's flame data as raw puffin bytes, or `None`. Decoding
    /// the scope tree needs puffin (Rust); from Python it is opaque.
    #[getter]
    fn flame<'py>(&self, py: Python<'py>) -> Option<Bound<'py, PyBytes>> {
        self.flame_bytes.as_ref().map(|b| PyBytes::new(py, b))
    }
}

/// Streaming reader over a `.vor` capture: iterate it for [`Frame`]s.
/// Stops at EOF or a partial trailing record, so it reads a finished or
/// still-growing file.
#[pyclass]
struct Reader {
    inner: vor::Reader<BufReader<File>>,
}

#[pymethods]
impl Reader {
    #[new]
    fn new(path: &str) -> PyResult<Self> {
        let inner = vor::Reader::open(path).map_err(|e| PyIOError::new_err(format!("{path}: {e}")))?;
        Ok(Self { inner })
    }

    /// System-metric columns as `(name, unit)`, aligned to
    /// [`Frame::system`].
    #[getter]
    fn columns(&self) -> Vec<(String, String)> {
        self.inner
            .columns()
            .iter()
            .map(|c| (c.name.clone(), c.unit.clone()))
            .collect()
    }

    /// User-metric columns declared so far, as `(name, unit)`.
    #[getter]
    fn user_columns(&self) -> Vec<(String, String)> {
        self.inner
            .user_columns()
            .iter()
            .map(|c| (c.name.clone(), c.unit.clone()))
            .collect()
    }

    #[getter]
    fn flame_enabled(&self) -> bool {
        self.inner.flame_enabled()
    }

    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(&mut self) -> PyResult<Option<Frame>> {
        match self.inner.next_frame().map_err(|e| PyIOError::new_err(e.to_string()))? {
            Some(vor::Frame {
                system,
                user,
                flame,
            }) => Ok(Some(Frame {
                system,
                user: user.into_iter().collect(),
                flame_bytes: flame,
            })),
            None => Ok(None),
        }
    }
}

#[pymodule]
fn _vor(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(enable, m)?)?;
    m.add_function(wrap_pyfunction!(frame_mark, m)?)?;
    m.add_function(wrap_pyfunction!(record_metric, m)?)?;
    m.add_function(wrap_pyfunction!(record_metric_unit, m)?)?;
    m.add_function(wrap_pyfunction!(flush, m)?)?;
    m.add_class::<Scope>()?;
    m.add_class::<Reader>()?;
    m.add_class::<Frame>()?;
    Ok(())
}
