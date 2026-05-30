//! GPU-system metrics rendered as system rows in the panel.
//!
//! [`start_gpu_collector`] spawns a background thread that polls the
//! platform GPU backend and stores the latest reading in atomics;
//! [`PanelState::tick`](crate::viz::PanelState::tick) snapshots them
//! into each frame's [`SystemSample`](crate::viz::SystemSample).
//!
//! Backends are feature-gated:
//! - `mac`: IOKit `IOAccelerator` (util / SM) + the private IOReport
//!   framework (power), no `sudo`. PCIe is unified-memory on Apple
//!   Silicon, so that row stays zero.
//! - `web` / no platform feature: no API available; the rows stay
//!   zero.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

static GPU_UTIL_BITS: AtomicU32 = AtomicU32::new(0);
static GPU_SM_BITS: AtomicU32 = AtomicU32::new(0);
static PCIE_BPS: AtomicU64 = AtomicU64::new(0);
static GPU_POWER_BITS: AtomicU32 = AtomicU32::new(0);

/// Spawn the background GPU poller.
///
/// Idempotent: the thread is started at most once per process. On
/// platforms without a backend this is a no-op and every GPU row
/// stays zero.
///
// No backend is wired yet, so every platform is a no-op until one
// lands. The signature is stable so callers can adopt it now.
pub fn start_gpu_collector() {}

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
