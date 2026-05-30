//! Minimal example: define a caller-specific frame record + metric
//! list, push values from any thread via the built-in I/O
//! accumulator, and confirm both the panel state and the puffin
//! frame view see them.
//!
//! Build with: `cargo run --features viz --example custom_metrics`

use std::collections::VecDeque;

use vor::viz::{Metric, PanelConfig, PanelState};

#[derive(Clone, Copy)]
struct AppFrame {
    frame_ms: f64,
    visible: u32,
    custom_mb: f64,
}

const METRICS: &[Metric<AppFrame>] = &[
    Metric::new("frame_ms", frame_ms_of, "ms"),
    Metric::new("visible", visible_of, "splats").as_integer(),
    Metric::new("custom_mb", custom_mb_of, "MB"),
];

const fn frame_ms_of(r: &AppFrame) -> f64 {
    r.frame_ms
}
const fn visible_of(r: &AppFrame) -> f64 {
    r.visible as f64
}
const fn custom_mb_of(r: &AppFrame) -> f64 {
    r.custom_mb
}

#[vor::profile]
fn fake_work(i: u32) -> u32 {
    let mut acc = i;
    for k in 0..1_000u32 {
        acc = acc.wrapping_mul(k).wrapping_add(1);
    }
    acc
}

fn main() {
    vor::enable();
    let _state = PanelState::new();
    let config = PanelConfig::FRAME_MS;
    let mut history: VecDeque<AppFrame> = VecDeque::with_capacity(config.history_capacity);

    for i in 0..3 {
        let _ = fake_work(i);
        vor::record_io(123_456, 1024);
        vor::frame_mark();
        let io = vor::drain_io();
        history.push_back(AppFrame {
            frame_ms: 14.7 + i as f64,
            visible: 1_500_000 + i * 100,
            custom_mb: io.bytes as f64 / 1e6,
        });
    }

    println!("metrics defined: {}", METRICS.len());
    println!("history: {} frames", history.len());
    println!(
        "first frame.frame_ms = {:.2}",
        (METRICS[0].get)(&history[0])
    );
}
