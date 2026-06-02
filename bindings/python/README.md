# vor (Python)

Headless profiling capture for Python, on top of the Rust
[vor](https://github.com/SConsul/vor) crate. Instrument a training or
inference loop, capture per-step system + GPU + named metrics (and
opt-in flame frames) to a `.vor` stream, and read it back with the Rust
vor tooling.

## Install

```sh
uv add vor        # or: pip install vor
```

## Use

```python
import vor

vor.enable()                                   # arms the recorder if VOR_RECORD is set
vor.record_metric_unit("throughput", "tok/s")  # optional, once

@vor.profile                                   # mirrors #[vor::profile]
def train_step(batch):
    ...

for batch in loader:
    loss = train_step(batch)
    vor.record_metric("loss", loss)            # named scalar this step
    vor.frame_mark()                           # one record per step
vor.flush()                                    # write the tail before exit
```

```sh
VOR_RECORD=/scratch/run.vor uv run train.py    # capture
uv run train.py                                # no recording, instrumentation only
```

`@vor.profile` wraps each call in a flame scope named `module.qualname`;
`with vor.profile_scope("name"): ...` mirrors `profile_scope!`. Reading
and replaying the `.vor` capture stay in the Rust vor tooling.

A runnable version of the above is in `examples/train.py`.

## API

| function | purpose |
| --- | --- |
| `enable()` | turn collection on; arm the recorder when `VOR_RECORD` is set |
| `frame_mark()` | mark a step boundary (one captured record) |
| `record_metric(name, value)` | record a named scalar for this step |
| `record_metric_unit(name, unit)` | label a metric's row, once |
| `flush()` | flush captured frames before exit |
| `@profile` / `profile_scope(name)` | flame scope for a function / block |

## Building from source

Needs [maturin](https://www.maturin.rs/):

```sh
maturin develop                 # metrics-only, cross-platform
maturin develop --features mac  # + Apple Silicon GPU rows (IOKit/IOReport)
maturin build --release --features cuda   # + NVIDIA GPU rows (NVML)
```
