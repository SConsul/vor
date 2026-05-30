//! Cross-platform performance instrumentation.
//!
//! Tag a function with `#[vor::profile]` or open a scoped block
//! with [`profile_scope!`]. Each tag emits both a `puffin` scope
//! (frame-buffer source for an in-app flame chart) and a `tracing`
//! span (sink source: Chrome-trace file on `mac`, DevTools timeline
//! on `web`).
//!
//! Frame boundaries: call [`frame_mark`] once per rendered frame so
//! puffin can group scopes by frame.

#[cfg(feature = "web")]
mod browser;
mod calibrate;
#[cfg(feature = "mac")]
mod chrome;
mod frame;
mod gpu_sensors;
mod io_acc;
mod macros;
mod mem;
mod sink;
#[cfg(feature = "viz")]
pub mod viz;

pub use vor_macros::profile;

#[doc(hidden)]
pub use puffin as __priv_puffin;
#[doc(hidden)]
pub use tracing as __priv_tracing;

#[cfg(feature = "web")]
pub use crate::browser::BrowserSink;
pub use crate::calibrate::{calibrate, empty_span_ns};
#[cfg(feature = "mac")]
pub use crate::chrome::ChromeTraceSink;
pub use crate::frame::FrameStats;
pub use crate::gpu_sensors::{record_gpu_power_w, record_gpu_sm, record_gpu_util, record_pcie_bps};
pub use crate::io_acc::{IoTick, drain as drain_io, record as record_io};
pub use crate::mem::current_memory_bytes;
pub use crate::sink::{Guard, Sink};

/// Turn on puffin scope collection process-wide.
///
/// Until enabled, every [`profile`] / [`profile_scope!`] expansion's
/// puffin half is a no-op; the tracing half is unaffected.
pub fn enable() {
    puffin::set_scopes_on(true);
}

/// Mark a frame boundary in puffin's ring buffer.
///
/// Required for the flame UI to slice scopes into frame-sized
/// columns. Pair with [`drain_io`] to harvest the same frame's I/O
/// totals.
pub fn frame_mark() {
    puffin::GlobalProfiler::lock().new_frame();
}
