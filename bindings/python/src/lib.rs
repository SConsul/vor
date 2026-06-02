//! Python capture bindings for vor: enable + per-frame metrics + a
//! runtime scope, so a `@vor.profile` decorator can instrument Python
//! the way `#[vor::profile]` instruments Rust. Reading/replaying a
//! capture stays in the Rust `vor` tooling.

use pyo3::prelude::*;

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

#[pymodule]
fn _vor(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(enable, m)?)?;
    m.add_function(wrap_pyfunction!(frame_mark, m)?)?;
    m.add_function(wrap_pyfunction!(record_metric, m)?)?;
    m.add_function(wrap_pyfunction!(record_metric_unit, m)?)?;
    m.add_function(wrap_pyfunction!(flush, m)?)?;
    m.add_class::<Scope>()?;
    Ok(())
}
