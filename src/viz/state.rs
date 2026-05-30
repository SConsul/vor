use std::collections::{BTreeMap, VecDeque};

use puffin::GlobalFrameView;
use web_time::Instant;

use crate::viz::system::{SystemSample, sample};

/// Persistent state for [`show`](super::show).
///
/// Owns:
/// - puffin's `GlobalFrameView` (flame-chart frame buffer);
/// - vor's own [`SystemSample`] ring (frame_ms / memory_mb /
///   io_ms / io_MB), pushed each [`tick`](Self::tick);
/// - cursor pin state;
/// - flame-chart time window (zoom + pan).
///
/// Caller maintains their own `VecDeque<R>` of workload records;
/// vor's system ring runs in parallel.
pub struct PanelState {
    pub(super) view: GlobalFrameView,
    pub(super) pinned: Option<usize>,
    pub(super) system: VecDeque<SystemSample>,
    pub(super) last_tick: Option<Instant>,
    pub(super) config: PanelConfig,
    /// Per-GPU-phase nanosecond rings, keyed by the
    /// `&'static str` name passed to [`record_gpu`](crate::record_gpu).
    /// Rings stay length-aligned with [`Self::system`]: phases push
    /// 0 each tick when not reported. New phase names start with
    /// leading zeros so they align at insertion time.
    pub(super) gpu_phases: BTreeMap<&'static str, VecDeque<u64>>,
    /// Visible time slice of the pinned/latest frame in the flame
    /// chart, normalized to `[0.0, 1.0]`. `FULL` = whole frame.
    pub(super) flame_view: FlameView,
    /// `(lo, hi)` inclusive system-ring indices selected by a drag
    /// on the bars row. `Some(_)` keeps the panel paused so the
    /// indices don't shift under the user.
    pub(super) selection: Option<(usize, usize)>,
}

/// Visible time slice of the flame chart.
///
/// `start` and `end` are normalized fractions of the displayed
/// frame's duration; `(0.0, 1.0)` = whole frame, narrower windows
/// zoom in. `end > start` is invariant.
#[derive(Clone, Copy)]
pub(super) struct FlameView {
    pub start: f32,
    pub end: f32,
}

impl FlameView {
    pub(super) const FULL: Self = Self {
        start: 0.0,
        end: 1.0,
    };

    pub(super) fn width(self) -> f32 {
        self.end - self.start
    }
}

impl PanelState {
    pub fn new(config: PanelConfig) -> Self {
        Self {
            view: GlobalFrameView::default(),
            pinned: None,
            system: VecDeque::with_capacity(config.history_capacity),
            last_tick: None,
            config,
            gpu_phases: BTreeMap::new(),
            flame_view: FlameView::FULL,
            selection: None,
        }
    }

    /// Record one displayed frame: mark a puffin frame boundary
    /// (so its scope ring slices the just-completed frame), sample
    /// system metrics, drain the GPU phase accumulator, and push
    /// them all to the rings.
    ///
    /// Caller should push their `R` workload record exactly once
    /// per `tick` to keep the workload ring aligned with vor's
    /// system ring.
    pub fn tick(&mut self) {
        puffin::GlobalProfiler::lock().new_frame();
        sample(
            &mut self.system,
            self.config.history_capacity,
            &mut self.last_tick,
        );
        self.sample_gpu();
    }

    fn sample_gpu(&mut self) {
        let drained = crate::drain_gpu();
        let cap = self.config.history_capacity;
        let target_len = self.system.len();
        // Aggregate this frame's records by phase name.
        let mut by_name: std::collections::HashMap<&'static str, u64> =
            std::collections::HashMap::with_capacity(drained.len());
        for (name, ns) in drained {
            *by_name.entry(name).or_insert(0) += ns;
        }
        // Extend known phase rings (push 0 if missing this frame).
        for (name, ring) in self.gpu_phases.iter_mut() {
            let v = by_name.remove(name).unwrap_or(0);
            if ring.len() >= cap {
                ring.pop_front();
            }
            ring.push_back(v);
        }
        // Introduce any newly-seen phase names with leading zeros
        // so they align with `system` at insertion time.
        for (name, v) in by_name {
            let mut ring = VecDeque::with_capacity(cap);
            for _ in 0..target_len.saturating_sub(1) {
                ring.push_back(0);
            }
            ring.push_back(v);
            self.gpu_phases.insert(name, ring);
        }
    }

    /// Index into the history ring (front-to-back order, latest at
    /// the back) the user has frozen on, or `None` if following the
    /// latest frame. `Some(_)` means paused.
    pub const fn pinned(&self) -> Option<usize> {
        self.pinned
    }

    pub const fn is_paused(&self) -> bool {
        self.pinned.is_some()
    }

    /// Freeze on the latest system sample. No-op if the ring is
    /// empty.
    pub fn pin_latest(&mut self) {
        if !self.system.is_empty() {
            self.pinned = Some(self.system.len() - 1);
        }
    }

    pub const fn unpin(&mut self) {
        self.pinned = None;
        self.selection = None;
    }

    pub const fn selection(&self) -> Option<(usize, usize)> {
        self.selection
    }

    /// Toggle between "live" (`unpin`) and "paused on latest"
    /// (`pin_latest`). Bind to a hotkey to give callers a quick
    /// pause/resume.
    pub fn toggle_pause(&mut self) {
        if self.pinned.is_some() {
            self.unpin();
        } else {
            self.pin_latest();
        }
    }

    /// Restore the flame chart's time slice to the whole frame.
    pub const fn reset_flame_zoom(&mut self) {
        self.flame_view = FlameView::FULL;
    }
}

/// Layout + threshold parameters for the panel.
///
/// Construct via a preset (e.g. [`PanelConfig::FRAME_MS`]) or build
/// manually. No `Default` impl — bar thresholds are workload-specific
/// and silently picking ms thresholds for a non-ms workload would
/// hide bugs.
#[derive(Clone)]
pub struct PanelConfig {
    /// Capacity of both the system ring (owned by `PanelState`) and
    /// the bars' slot grid. Caller's workload ring should match.
    pub history_capacity: usize,
    /// `frame_ms` value below which the bars render green.
    pub bar_good_threshold: f64,
    /// `frame_ms` value above which the bars render red. Between
    /// good and warn renders yellow.
    pub bar_warn_threshold: f64,
}

impl PanelConfig {
    /// Standard 60-FPS / 30-FPS thresholds for an `ms`-typed bar
    /// metric over a 256-frame ring.
    pub const FRAME_MS: Self = Self {
        history_capacity: 256,
        bar_good_threshold: 16.667,
        bar_warn_threshold: 33.333,
    };
}
