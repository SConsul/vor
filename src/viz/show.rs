use std::collections::VecDeque;

use web_time::Instant;

use crate::viz::bars::bars_row;
use crate::viz::flame::flame_chart;
use crate::viz::metric::{LABEL_COL_W, Metric, STAT_COL_W, metric_row};
use crate::viz::state::PanelState;
use crate::viz::system::SYSTEM_METRICS;

/// Render the profiler panel.
///
/// Layout:
/// 1. Header — pinned / live indicator + resume button, and a
///    corner chip toggling vor's own per-frame load readout.
/// 2. Frame bars driven by vor's own `frame_ms` system metric
///    (green / yellow / red against `state.config.bar_*_threshold`).
///    Click any bar to pin & freeze.
/// 3. Puffin flame chart for the pinned (or latest) frame.
/// 4. System line plots (frame_ms / memory_mb / io_ms / io_MB /
///    gpu_*) — vor-owned, automatic, hidden via the header chip.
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
    let started = Instant::now();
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
    if state.show_system_metrics {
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
    }
    for m in metrics {
        metric_row(ui, m, history, state.pinned, selection, plot_w, capacity);
    }

    state.record_render_ns(started.elapsed().as_nanos() as u64);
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
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .selectable_label(state.show_system_metrics, "📊 metrics")
                .on_hover_text("vor's own system rows (frame / memory / io / gpu)")
                .clicked()
            {
                state.toggle_system_metrics();
            }
            profiler_load_chip(ui, state);
        });
    });
}

/// Corner readout of vor's own per-frame main-thread cost
/// (`tick` + this render). Click to toggle the number; the GPU
/// poller runs off-thread and is not counted.
fn profiler_load_chip(ui: &mut egui::Ui, state: &mut PanelState) {
    if ui
        .selectable_label(state.show_profiler_load, "⚙ load")
        .on_hover_text("vor's own per-frame cost (tick + render)")
        .clicked()
    {
        state.toggle_profiler_load();
    }
    if !state.show_profiler_load {
        return;
    }
    let load_ms = state.profiler_load_ns / 1e6;
    let frame_ns = state.system.back().map_or(0, |s| s.frame_ns);
    let text = if frame_ns > 0 {
        let pct = state.profiler_load_ns / frame_ns as f64 * 100.0;
        format!("+{load_ms:.2} ms · {pct:.0}%")
    } else {
        format!("+{load_ms:.2} ms")
    };
    ui.label(text);
}
