use std::collections::VecDeque;

use web_time::Instant;

use crate::viz::metric::Metric;

/// One frame's worth of vor-owned system metrics.
///
/// Populated by [`PanelState::tick`](super::state::PanelState::tick)
/// once per displayed frame. The accompanying caller `VecDeque<R>`
/// of workload records lives outside vor; both rings stay
/// aligned as long as the caller pushes their record exactly when
/// they call `tick`.
#[derive(Clone, Copy)]
pub struct SystemSample {
    /// Wall time between this `tick` and the previous one.
    pub frame_ns: u64,
    /// Resident memory at sample time (RSS on native, JS heap on
    /// Chromium-web, `0.0` otherwise).
    pub memory_mb: f64,
    /// Wall time spent in I/O between this `tick` and the previous
    /// one, as recorded via [`record_io`](crate::record_io).
    pub io_ns: u64,
    /// Bytes transferred between this `tick` and the previous one.
    pub io_bytes: u64,
}

pub(super) const SYSTEM_METRICS: &[Metric<SystemSample>] = &[
    Metric::new("frame_ms", frame_ms_of, "ms"),
    Metric::new("memory_mb", memory_mb_of, "MB"),
    Metric::new("io_ms", io_ms_of, "ms"),
    Metric::new("io_MB", io_mb_of, "MB"),
];

const fn frame_ms_of(s: &SystemSample) -> f64 {
    s.frame_ns as f64 / 1e6
}
const fn memory_mb_of(s: &SystemSample) -> f64 {
    s.memory_mb
}
const fn io_ms_of(s: &SystemSample) -> f64 {
    s.io_ns as f64 / 1e6
}
const fn io_mb_of(s: &SystemSample) -> f64 {
    s.io_bytes as f64 / 1e6
}

/// Sample one frame's system metrics.
///
/// Captures `frame_ns` as the wall-time delta since `last_tick`,
/// reads RSS / JS heap, and drains the I/O accumulator. Caller
/// should follow this with a push to their workload ring to keep
/// the two parallel.
pub(super) fn sample(
    ring: &mut VecDeque<SystemSample>,
    capacity: usize,
    last_tick: &mut Option<Instant>,
) {
    let now = Instant::now();
    let frame_ns = match *last_tick {
        Some(prev) => now.duration_since(prev).as_nanos() as u64,
        None => 0,
    };
    *last_tick = Some(now);
    let memory_mb = crate::current_memory_bytes()
        .map(|b| b as f64 / 1e6)
        .unwrap_or(0.0);
    let io = crate::drain_io();
    if ring.len() >= capacity {
        ring.pop_front();
    }
    ring.push_back(SystemSample {
        frame_ns,
        memory_mb,
        io_ns: io.elapsed_ns,
        io_bytes: io.bytes,
    });
}
