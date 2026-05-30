use std::collections::VecDeque;

use egui::{Color32, Pos2, Sense, Shape, Stroke, Vec2, pos2};

use crate::viz::color::hash_color;

/// Descriptor for one line plot.
///
/// `R` is the caller's per-frame record type. `get(&R)` extracts the
/// scalar to plot. `integer` switches the readout format between
/// `{:.2}` and `{}`.
pub struct Metric<R> {
    pub name: &'static str,
    pub unit: &'static str,
    pub get: fn(&R) -> f64,
    pub integer: bool,
}

// Manual Copy/Clone — the derived ones would imply `R: Copy + Clone`
// even though `R` is only used in a function pointer.
impl<R> Copy for Metric<R> {}
impl<R> Clone for Metric<R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R> Metric<R> {
    pub const fn new(name: &'static str, get: fn(&R) -> f64, unit: &'static str) -> Self {
        Self {
            name,
            unit,
            get,
            integer: false,
        }
    }

    pub const fn as_integer(mut self) -> Self {
        self.integer = true;
        self
    }
}

pub(super) const ROW_H: f32 = 32.0;
pub(super) const LABEL_COL_W: f32 = 96.0;
pub(super) const STAT_COL_W: f32 = 96.0;

pub(super) fn metric_row<R>(
    ui: &mut egui::Ui,
    m: &Metric<R>,
    history: &VecDeque<R>,
    pinned: Option<usize>,
    plot_w: f32,
    history_capacity: usize,
) {
    ui.horizontal(|ui| {
        ui.add_sized(Vec2::new(LABEL_COL_W, ROW_H), egui::Label::new(m.name));
        let (rect, _) = ui.allocate_exact_size(Vec2::new(plot_w, ROW_H), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 1.0, Color32::from_gray(22));

        if history.is_empty() {
            ui.add_sized(
                Vec2::new(STAT_COL_W, ROW_H),
                egui::Label::new(format!("—  {}", m.unit)),
            );
            return;
        }

        let samples: Vec<f64> = history.iter().map(m.get).collect();
        let max = samples.iter().copied().fold(0.0_f64, f64::max).max(1e-9) as f32;
        let slot_w = rect.width() / history_capacity as f32;
        let base_x = rect.right() - history.len() as f32 * slot_w;
        let usable_h = rect.height() - 4.0;
        let pts: Vec<Pos2> = samples
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let x = base_x + i as f32 * slot_w + slot_w * 0.5;
                let y = rect.bottom() - 2.0 - (v as f32 / max) * usable_h;
                pos2(x, y)
            })
            .collect();
        painter.add(Shape::line(pts, Stroke::new(1.4, hash_color(m.name))));

        if let Some(idx) = pinned
            && idx < history.len()
        {
            let x = base_x + idx as f32 * slot_w + slot_w * 0.5;
            painter.line_segment(
                [pos2(x, rect.top()), pos2(x, rect.bottom())],
                Stroke::new(1.0, Color32::WHITE),
            );
        }

        let cursor_val = match pinned.and_then(|i| samples.get(i)) {
            Some(v) => *v,
            None => *samples.last().unwrap(),
        };
        let label = if m.integer {
            format!("{}  {}", cursor_val as u64, m.unit)
        } else {
            format!("{:.2}  {}", cursor_val, m.unit)
        };
        ui.add_sized(Vec2::new(STAT_COL_W, ROW_H), egui::Label::new(label));
    });
}
