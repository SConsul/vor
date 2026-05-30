use std::collections::VecDeque;

use crate::viz::bars::bars_row;
use crate::viz::flame::flame_chart;
use crate::viz::metric::{LABEL_COL_W, Metric, STAT_COL_W, metric_row};
use crate::viz::state::{PanelConfig, PanelState};

/// Render the profiler panel.
///
/// Layout:
/// 1. Header row — pause / resume / reset.
/// 2. Frame bars driven by `metrics[0]` (green / yellow / red against
///    `config.bar_*_threshold`). Click any bar to pin & freeze.
/// 3. Puffin flame chart for the pinned (or latest) frame.
/// 4. One line plot per [`Metric`] in `metrics`, with a numeric
///    readout at the cursor.
///
/// Panics if `metrics` is empty — the bar row needs a driving metric.
pub fn show<R>(
    ui: &mut egui::Ui,
    state: &mut PanelState,
    history: &VecDeque<R>,
    metrics: &[Metric<R>],
    config: &PanelConfig,
) {
    assert!(!metrics.is_empty());
    let bar = metrics[0];

    egui::ScrollArea::vertical().show(ui, |ui| {
        header_row(ui, state);
        bars_row(ui, history, &mut state.pinned, &bar, config);
        ui.separator();

        let frame_view = state.view.lock();
        flame_chart::<R>(ui, &frame_view, history.len(), state.pinned);
        drop(frame_view);
        ui.separator();

        let plot_w = (ui.available_width() - LABEL_COL_W - STAT_COL_W - 16.0).max(120.0);
        for m in metrics {
            metric_row(
                ui,
                m,
                history,
                state.pinned,
                plot_w,
                config.history_capacity,
            );
        }
    });
}

fn header_row(ui: &mut egui::Ui, state: &mut PanelState) {
    ui.horizontal(|ui| {
        if state.pinned.is_some() && ui.small_button("▶ resume").clicked() {
            state.pinned = None;
        }
        ui.label(match state.pinned {
            Some(_) => "paused · click any bar to pin a different frame",
            None => "live",
        });
    });
}
