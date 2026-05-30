//! Setters for GPU-system metrics rendered as system rows in the
//! panel.
//!
//! Vor stores the most-recently-reported value per metric in
//! atomics; [`PanelState::tick`](crate::viz::PanelState::tick)
//! snapshots them into each frame's [`SystemSample`](crate::viz::SystemSample).
//!
//! Vor does **not** ship a collector. Wire a platform backend
//! and call the setters at whatever cadence makes sense (a worker
//! thread polling the source is typical):
//! - Linux / Windows with NVIDIA: [`nvml-wrapper`] or similar.
//! - Apple Silicon: `sudo powermetrics` parse, or private IOReport
//!   framework bindings. No clean public-API path.
//! - Browser (wasm): no API available; the rows stay zero.
//!
//! [`nvml-wrapper`]: https://crates.io/crates/nvml-wrapper

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

static GPU_UTIL_BITS: AtomicU32 = AtomicU32::new(0);
static GPU_SM_BITS: AtomicU32 = AtomicU32::new(0);
static PCIE_BPS: AtomicU64 = AtomicU64::new(0);
static GPU_POWER_BITS: AtomicU32 = AtomicU32::new(0);

/// GPU overall utilization, 0–100. Stays at the last reported
/// value until the next call.
pub fn record_gpu_util(percent: f32) {
    GPU_UTIL_BITS.store(percent.to_bits(), Ordering::Relaxed);
}

/// SM / shader-core utilization, 0–100.
pub fn record_gpu_sm(percent: f32) {
    GPU_SM_BITS.store(percent.to_bits(), Ordering::Relaxed);
}

/// PCIe throughput in bytes per second (RX + TX, caller's choice
/// of direction).
pub fn record_pcie_bps(bytes_per_sec: u64) {
    PCIE_BPS.store(bytes_per_sec, Ordering::Relaxed);
}

/// Instantaneous GPU power draw in watts.
pub fn record_gpu_power_w(watts: f32) {
    GPU_POWER_BITS.store(watts.to_bits(), Ordering::Relaxed);
}

pub(crate) fn read_gpu_util() -> f32 {
    f32::from_bits(GPU_UTIL_BITS.load(Ordering::Relaxed))
}
pub(crate) fn read_gpu_sm() -> f32 {
    f32::from_bits(GPU_SM_BITS.load(Ordering::Relaxed))
}
pub(crate) fn read_pcie_bps() -> u64 {
    PCIE_BPS.load(Ordering::Relaxed)
}
pub(crate) fn read_gpu_power_w() -> f32 {
    f32::from_bits(GPU_POWER_BITS.load(Ordering::Relaxed))
}
