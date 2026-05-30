use egui::{Color32, Rect, Sense, Stroke, Vec2, pos2};

use crate::viz::color::health_color;
use crate::viz::state::{PanelConfig, PanelState};

const BARS_H: f32 = 80.0;

pub(super) fn bars_row(ui: &mut egui::Ui, state: &mut PanelState) {
    let PanelConfig {
        history_capacity,
        bar_good_threshold,
        bar_warn_threshold,
    } = state.config.clone();

    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), BARS_H), Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 2.0, Color32::from_gray(18));
    if state.system.is_empty() {
        return;
    }

    let slot_w = rect.width() / history_capacity as f32;
    let bar_w = (slot_w - 1.0).max(1.0);
    let y_max = (bar_warn_threshold * 1.5) as f32;

    let y_good = rect.bottom() - rect.height() * (bar_good_threshold as f32 / y_max);
    painter.line_segment(
        [pos2(rect.left(), y_good), pos2(rect.right(), y_good)],
        Stroke::new(1.0, Color32::from_rgb(46, 204, 113)),
    );
    let y_warn = rect.bottom() - rect.height() * (bar_warn_threshold as f32 / y_max);
    painter.line_segment(
        [pos2(rect.left(), y_warn), pos2(rect.right(), y_warn)],
        Stroke::new(1.0, Color32::from_rgb(231, 76, 60)),
    );

    let n = state.system.len();
    let base_x = rect.right() - n as f32 * slot_w;
    for (i, sample) in state.system.iter().enumerate() {
        let frame_ms = sample.frame_ns as f64 / 1e6;
        let x = base_x + i as f32 * slot_w;
        let h = (frame_ms as f32 / y_max).clamp(0.02, 1.0) * rect.height();
        let bar_rect =
            Rect::from_min_max(pos2(x, rect.bottom() - h), pos2(x + bar_w, rect.bottom()));
        painter.rect_filled(
            bar_rect,
            0.0,
            health_color(frame_ms, bar_good_threshold, bar_warn_threshold),
        );
    }

    let cursor_x = |idx: usize| base_x + idx as f32 * slot_w + bar_w * 0.5;
    match state.pinned {
        Some(idx) if idx < n => {
            let x = cursor_x(idx);
            painter.line_segment(
                [pos2(x, rect.top()), pos2(x, rect.bottom())],
                Stroke::new(1.5, Color32::WHITE),
            );
        }
        Some(_) | None => {
            if let Some(pos) = resp.hover_pos() {
                let rel = (pos.x - base_x) / slot_w;
                if rel >= 0.0 && (rel as usize) < n {
                    let x = cursor_x(rel as usize);
                    painter.line_segment(
                        [pos2(x, rect.top()), pos2(x, rect.bottom())],
                        Stroke::new(1.0, Color32::from_gray(180)),
                    );
                }
            }
        }
    }

    if resp.clicked()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let rel = (pos.x - base_x) / slot_w;
        if rel >= 0.0 && (rel as usize) < n {
            state.pinned = Some(rel as usize);
        }
    }
}
