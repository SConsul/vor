//! Minimal example: caller defines only workload metrics; vor
//! owns frame_ms / memory_mb / io_ms / io_MB through `PanelState`.
//!
//! Build with: `cargo run --features viz --example custom_metrics`

use std::collections::VecDeque;

use vor::viz::{Metric, PanelConfig, PanelState};

#[derive(Clone, Copy)]
struct AppFrame {
    visible: u32,
    sh_degree: u8,
}

const METRICS: &[Metric<AppFrame>] = &[
    Metric::new("visible", visible_of, "splats").as_integer(),
    Metric::new("sh_degree", sh_degree_of, "").as_integer(),
];

const fn visible_of(r: &AppFrame) -> f64 {
    r.visible as f64
}
const fn sh_degree_of(r: &AppFrame) -> f64 {
    r.sh_degree as f64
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
    let mut state = PanelState::new(PanelConfig::FRAME_MS);
    let capacity = PanelConfig::FRAME_MS.history_capacity;
    let mut history: VecDeque<AppFrame> = VecDeque::with_capacity(capacity);

    for i in 0..3 {
        let _ = fake_work(i);
        vor::record_io(123_456, 1024);
        state.tick();
        if history.len() >= capacity {
            history.pop_front();
        }
        history.push_back(AppFrame {
            visible: 1_500_000 + i * 100,
            sh_degree: 3,
        });
    }

    println!("workload metrics defined: {}", METRICS.len());
    println!("workload history: {} frames", history.len());
    println!("first frame.visible = {}", (METRICS[0].get)(&history[0]));
}
