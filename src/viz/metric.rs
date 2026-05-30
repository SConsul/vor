use std::collections::VecDeque;

use egui::{Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2, pos2};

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
    selection: Option<(usize, usize)>,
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

        if let Some((lo, hi)) = selection {
            let xa = base_x + lo as f32 * slot_w;
            let xb = base_x + (hi + 1) as f32 * slot_w;
            painter.rect_filled(
                Rect::from_min_max(pos2(xa, rect.top()), pos2(xb, rect.bottom())),
                0.0,
                Color32::from_rgba_unmultiplied(120, 180, 240, 50),
            );
        }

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

        let label = stat_label(m, &samples, pinned, selection);
        ui.add_sized(Vec2::new(STAT_COL_W, ROW_H), egui::Label::new(label));
    });
}

/// Render one row for a [`record_gpu`](crate::record_gpu)-named
/// phase. Labeled `gpu::<name>`, values converted ns→ms in place.
pub(super) fn gpu_phase_row(
    ui: &mut egui::Ui,
    name: &str,
    ring: &VecDeque<u64>,
    pinned: Option<usize>,
    selection: Option<(usize, usize)>,
    plot_w: f32,
    history_capacity: usize,
) {
    let m = Metric {
        name: "",
        unit: "ms",
        get: identity_ns_to_ms,
        integer: false,
    };
    ui.horizontal(|ui| {
        let display_name = format!("gpu::{name}");
        ui.add_sized(
            Vec2::new(LABEL_COL_W, ROW_H),
            egui::Label::new(display_name.clone()),
        );
        let (rect, _) = ui.allocate_exact_size(Vec2::new(plot_w, ROW_H), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 1.0, Color32::from_gray(22));

        if ring.is_empty() {
            ui.add_sized(
                Vec2::new(STAT_COL_W, ROW_H),
                egui::Label::new(format!("—  {}", m.unit)),
            );
            return;
        }

        let samples: Vec<f64> = ring.iter().map(|&ns| ns as f64 / 1e6).collect();
        let max = samples.iter().copied().fold(0.0_f64, f64::max).max(1e-9) as f32;
        let slot_w = rect.width() / history_capacity as f32;
        let base_x = rect.right() - ring.len() as f32 * slot_w;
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

        if let Some((lo, hi)) = selection {
            let xa = base_x + lo as f32 * slot_w;
            let xb = base_x + (hi + 1) as f32 * slot_w;
            painter.rect_filled(
                Rect::from_min_max(pos2(xa, rect.top()), pos2(xb, rect.bottom())),
                0.0,
                Color32::from_rgba_unmultiplied(120, 180, 240, 50),
            );
        }
        painter.add(Shape::line(
            pts,
            Stroke::new(1.4, hash_color(&display_name)),
        ));

        if let Some(idx) = pinned
            && idx < ring.len()
        {
            let x = base_x + idx as f32 * slot_w + slot_w * 0.5;
            painter.line_segment(
                [pos2(x, rect.top()), pos2(x, rect.bottom())],
                Stroke::new(1.0, Color32::WHITE),
            );
        }

        let label = stat_label(&m, &samples, pinned, selection);
        ui.add_sized(Vec2::new(STAT_COL_W, ROW_H), egui::Label::new(label));
    });
}

const fn identity_ns_to_ms(_: &u64) -> f64 {
    // Phase rows convert ns→ms before calling `stat_label`, so the
    // extractor is never invoked. It exists only so `Metric` can be
    // built for the stat formatter.
    0.0
}

fn stat_label<R>(
    m: &Metric<R>,
    samples: &[f64],
    pinned: Option<usize>,
    selection: Option<(usize, usize)>,
) -> String {
    // Selection wins over pin: show the range's mean ± max so the
    // user gets a summary statistic while the cursor pinpoints the
    // slowest frame for the flame chart.
    if let Some((lo, hi)) = selection {
        let n = (hi - lo + 1).max(1);
        let mean: f64 = samples[lo..=hi].iter().sum::<f64>() / n as f64;
        let peak: f64 = samples[lo..=hi].iter().copied().fold(f64::MIN, f64::max);
        return if m.integer {
            format!("μ {}  · max {}  {}", mean as u64, peak as u64, m.unit)
        } else {
            format!("μ {mean:.2}  · max {peak:.2}  {}", m.unit)
        };
    }
    let v = match pinned.and_then(|i| samples.get(i)) {
        Some(v) => *v,
        None => *samples.last().unwrap(),
    };
    if m.integer {
        format!("{}  {}", v as u64, m.unit)
    } else {
        format!("{v:.2}  {}", m.unit)
    }
}
