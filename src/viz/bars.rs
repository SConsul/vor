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

    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), BARS_H),
        Sense::click_and_drag(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 2.0, Color32::from_gray(18));
    if state.system.is_empty() {
        return;
    }

    let slot_w = rect.width() / history_capacity as f32;
    let bar_w = (slot_w - 1.0).max(1.0);
    let y_max = (bar_warn_threshold * 1.5) as f32;
    let n = state.system.len();
    let base_x = rect.right() - n as f32 * slot_w;
    let slot_to_idx = |x: f32| -> Option<usize> {
        let rel = (x - base_x) / slot_w;
        if rel < 0.0 {
            return None;
        }
        let idx = rel as usize;
        (idx < n).then_some(idx)
    };

    // 60 / 30 FPS guidelines.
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

    // Selection overlay (drawn before cursor so cursor stays on top).
    if let Some((lo, hi)) = state.selection {
        let xa = base_x + lo as f32 * slot_w;
        let xb = base_x + (hi + 1) as f32 * slot_w;
        painter.rect_filled(
            Rect::from_min_max(pos2(xa, rect.top()), pos2(xb, rect.bottom())),
            0.0,
            Color32::from_rgba_unmultiplied(120, 180, 240, 50),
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
            if let Some(pos) = resp.hover_pos()
                && let Some(idx) = slot_to_idx(pos.x)
            {
                let x = cursor_x(idx);
                painter.line_segment(
                    [pos2(x, rect.top()), pos2(x, rect.bottom())],
                    Stroke::new(1.0, Color32::from_gray(180)),
                );
            }
        }
    }

    // Drag → selection (pinning to the slowest frame inside it
    // while the drag is live so the flame chart + plots focus on
    // where the spike happened).
    if resp.drag_started()
        && let Some(pos) = resp.interact_pointer_pos()
        && let Some(idx) = slot_to_idx(pos.x)
    {
        state.selection = Some((idx, idx));
        state.pinned = Some(idx);
    }
    if resp.dragged()
        && let Some(pos) = resp.interact_pointer_pos()
        && let Some(idx) = slot_to_idx(pos.x)
        && let Some((anchor, _)) = state.selection
    {
        let (lo, hi) = if anchor <= idx {
            (anchor, idx)
        } else {
            (idx, anchor)
        };
        state.selection = Some((lo, hi));
        state.pinned = slowest_in_range(state, lo, hi).or(Some(idx));
    }
    if resp.clicked()
        && let Some(pos) = resp.interact_pointer_pos()
        && let Some(idx) = slot_to_idx(pos.x)
    {
        state.selection = None;
        state.pinned = Some(idx);
    }
}

fn slowest_in_range(state: &PanelState, lo: usize, hi: usize) -> Option<usize> {
    state
        .system
        .iter()
        .enumerate()
        .skip(lo)
        .take(hi - lo + 1)
        .max_by_key(|(_, s)| s.frame_ns)
        .map(|(i, _)| i)
}
