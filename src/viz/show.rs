use std::collections::VecDeque;

use crate::viz::bars::bars_row;
use crate::viz::flame::flame_chart;
use crate::viz::metric::{LABEL_COL_W, Metric, STAT_COL_W, metric_row};
use crate::viz::state::PanelState;
use crate::viz::system::SYSTEM_METRICS;

/// Render the profiler panel.
///
/// Layout:
/// 1. Header — pinned / live indicator + resume button.
/// 2. Frame bars driven by vor's own `frame_ms` system metric
///    (green / yellow / red against `state.config.bar_*_threshold`).
///    Click any bar to pin & freeze.
/// 3. Puffin flame chart for the pinned (or latest) frame.
/// 4. System line plots (frame_ms / memory_mb / io_ms / io_MB) —
///    vor-owned, automatic.
/// 5. One line plot per caller-defined [`Metric`] in `metrics`.
///
/// Caller's `history` ring is expected to advance in lockstep with
/// [`PanelState::tick`] — push one `R` per `tick`.
pub fn show<R>(
    ui: &mut egui::Ui,
    state: &mut PanelState,
    history: &VecDeque<R>,
    metrics: &[Metric<R>],
) {
    header_row(ui, state);
    bars_row(ui, state);
    ui.separator();

    let frame_view = state.view.lock();
    flame_chart::<R>(
        ui,
        &frame_view,
        state.system.len(),
        state.pinned,
        &mut state.flame_view,
    );
    drop(frame_view);
    ui.separator();

    let plot_w = (ui.available_width() - LABEL_COL_W - STAT_COL_W - 16.0).max(120.0);
    let capacity = state.config.history_capacity;
    let selection = state.selection;
    for m in SYSTEM_METRICS {
        metric_row(
            ui,
            m,
            &state.system,
            state.pinned,
            selection,
            plot_w,
            capacity,
        );
    }
    for (name, ring) in &state.gpu_phases {
        crate::viz::metric::gpu_phase_row(
            ui,
            name,
            ring,
            state.pinned,
            selection,
            plot_w,
            capacity,
        );
    }
    for m in metrics {
        metric_row(ui, m, history, state.pinned, selection, plot_w, capacity);
    }
}

fn header_row(ui: &mut egui::Ui, state: &mut PanelState) {
    ui.horizontal(|ui| {
        let paused = state.is_paused();
        let label = if paused { "▶ resume" } else { "⏸ pause" };
        if ui.small_button(label).clicked() {
            state.toggle_pause();
        }
        ui.label(if paused {
            "paused · click any bar to inspect a different frame"
        } else {
            "live"
        });
    });
}
