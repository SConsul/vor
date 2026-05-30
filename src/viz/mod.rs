//! Egui panel: frame bars (top) + puffin flame chart (middle) +
//! caller-defined metric line plots (bottom). Cursor is synced
//! across all three.
//!
//! Workload is plugged in by the caller: a `&VecDeque<R>` of records
//! plus a `&[Metric<R>]` descriptor list of what to plot from each.

mod bars;
mod color;
mod flame;
mod metric;
mod show;
mod state;

pub use crate::viz::metric::Metric;
pub use crate::viz::show::show;
pub use crate::viz::state::{PanelConfig, PanelState};
