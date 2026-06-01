//! Minimal in-browser vor panel. The wasm counterpart of
//! `examples/live_panel.rs`: same instrumented workload, drawn into a
//! canvas via eframe's `WebRunner`.
//!
//! Run with [trunk](https://trunkrs.dev):
//!
//!   cd examples/web && trunk serve --open
//!
//! GPU rows don't appear (browsers expose no GPU telemetry); this
//! verifies the `web` build, the panel, and the `tracing` -> DevTools
//! timeline path end to end.

use std::collections::VecDeque;

use eframe::egui;
use vor::viz::{Metric, PanelConfig, PanelState, show};
use wasm_bindgen::JsCast;

#[derive(Clone, Copy)]
struct WorkRecord {
    ops: u32,
}

const fn ops_of(r: &WorkRecord) -> f64 {
    r.ops as f64
}
const METRICS: &[Metric<WorkRecord>] = &[Metric::new("ops", ops_of, "ops").as_integer()];

struct Workload {
    seed: u32,
}

#[vor::all_functions]
impl Workload {
    fn spin(&self, n: u32) -> u32 {
        let mut acc = self.seed ^ n;
        for k in 0..n {
            acc = acc.wrapping_mul(2_654_435_761).wrapping_add(k);
        }
        acc
    }
}

struct App {
    state: PanelState,
    history: VecDeque<WorkRecord>,
    workload: Workload,
    frame: u32,
}

impl App {
    fn new() -> Self {
        Self {
            state: PanelState::new(PanelConfig::FRAME_MS),
            history: VecDeque::with_capacity(PanelConfig::FRAME_MS.history_capacity),
            workload: Workload { seed: 0x9E37_79B9 },
            frame: 0,
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Skip the work + tick + push while paused so every graph
        // freezes together (matches examples/live_panel.rs).
        if !self.state.is_paused() {
            let ops = 50_000 + (self.frame % 240) * 4_000;
            std::hint::black_box(self.workload.spin(ops));

            self.state.tick();
            if self.history.len() >= PanelConfig::FRAME_MS.history_capacity {
                self.history.pop_front();
            }
            self.history.push_back(WorkRecord { ops });
            self.frame = self.frame.wrapping_add(1);
        }

        show(ui, &mut self.state, &self.history, METRICS);
        ui.ctx().request_repaint();
    }
}

fn main() {
    vor::enable();
    let canvas = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id("vor_canvas")
        .unwrap()
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .unwrap();
    wasm_bindgen_futures::spawn_local(async {
        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|_cc| Ok(Box::new(App::new()))),
            )
            .await
            .unwrap_or_else(|e| panic!("eframe web start: {e:?}"));
    });
}
