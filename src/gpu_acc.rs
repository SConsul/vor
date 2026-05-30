use std::sync::Mutex;

static GPU_ACC: Mutex<Vec<(&'static str, u64)>> = Mutex::new(Vec::new());

/// Add one GPU-phase timing to the current frame's totals.
///
/// `name` is a `&'static str` (typically the literal you pass at
/// the call site) used as a stable phase key in the panel.
/// `elapsed_ns` is the resolved GPU duration for that phase —
/// typically the delta between two wgpu timestamp-query values.
///
/// Cheap (one mutex acquire + a push); safe to call from any
/// thread. Drained once per frame by
/// [`PanelState::tick`](crate::viz::PanelState::tick).
pub fn record(name: &'static str, elapsed_ns: u64) {
    GPU_ACC.lock().unwrap().push((name, elapsed_ns));
}

/// Drain the GPU accumulator and return everything recorded since
/// the last drain.
pub fn drain() -> Vec<(&'static str, u64)> {
    std::mem::take(&mut *GPU_ACC.lock().unwrap())
}
