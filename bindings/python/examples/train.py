"""Minimal vor capture: profile an ML-style loop and record metrics.

Build the package, run this to capture, then read it back with the Rust
reader (from the repo root):

    cd bindings/python && maturin develop
    VOR_RECORD=/tmp/run.vor python examples/train.py
    cd ../.. && cargo run --example headless -- /tmp/run.vor

Add VOR_RECORD_FLAME=1 to also capture flame frames for each step.
"""

import math
import os
import time

import vor

STEPS = 200
TOKENS_PER_STEP = 4096


@vor.profile  # mirrors #[vor::profile]: each call is a flame scope
def train_step(step: int) -> float:
    # Stand-in work so the flame chart has a named scope and step time
    # is nonzero; returns a decaying "loss".
    acc = 0
    for k in range(5_000 + step * 50):
        acc = (acc * 2_654_435_761 + k) & 0xFFFFFFFF
    return 1.0 / math.sqrt(step + 1)


def main() -> None:
    vor.enable()
    vor.record_metric_unit("throughput", "tok/s")  # loss + lr are unitless
    for step in range(STEPS):
        started = time.perf_counter()
        loss = train_step(step)
        elapsed = time.perf_counter() - started
        vor.record_metric("loss", loss)
        vor.record_metric("lr", 3e-4)
        vor.record_metric("throughput", TOKENS_PER_STEP / elapsed)
        vor.frame_mark()
    vor.flush()

    dest = os.environ.get("VOR_RECORD")
    if dest:
        print(f"recorded {STEPS} steps to {dest}")
    else:
        print(f"ran {STEPS} steps (set VOR_RECORD=<path> to capture)")


if __name__ == "__main__":
    main()
