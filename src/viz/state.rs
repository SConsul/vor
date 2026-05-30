use puffin::GlobalFrameView;

/// Persistent state for [`show`](super::show).
///
/// `view` registers itself as a global puffin sink on construction
/// and accumulates `FrameData` until dropped. `pinned` indexes
/// (latest-`pinned`) frames back; when `Some`, the panel freezes on
/// that frame so callers can inspect it.
pub struct PanelState {
    pub(super) view: GlobalFrameView,
    pub(super) pinned: Option<usize>,
}

impl PanelState {
    pub fn new() -> Self {
        Self {
            view: GlobalFrameView::default(),
            pinned: None,
        }
    }

    /// Index into `history` (most recent first) the user has frozen
    /// on, or `None` if following the latest frame.
    pub const fn pinned(&self) -> Option<usize> {
        self.pinned
    }

    pub const fn unpin(&mut self) {
        self.pinned = None;
    }
}

/// Layout + threshold parameters for the panel.
///
/// Construct via a preset (e.g. [`PanelConfig::FRAME_MS`]) or build
/// manually. No `Default` impl — bar thresholds are workload-specific
/// and silently picking ms thresholds for a non-ms workload would
/// hide bugs.
pub struct PanelConfig {
    /// Capacity of the caller's history ring buffer. The bars + line
    /// plots reserve `history_capacity` slots; missing frames at the
    /// left edge render as empty.
    pub history_capacity: usize,
    /// Value below which the bars render green.
    pub bar_good_threshold: f64,
    /// Value above which the bars render red. Between good and warn
    /// renders yellow.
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
