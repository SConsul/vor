"""Headless profiling capture for Python.

Mirrors vor's Rust client surface: enable once, mark a frame per step,
record named scalars, and decorate hot functions with ``@vor.profile``
(the Python counterpart to ``#[vor::profile]``). Set ``VOR_RECORD`` to a
path to capture to a ``.vor`` stream; read/replay it with the Rust vor
tooling.

    import vor

    vor.enable()
    vor.record_metric_unit("throughput", "tok/s")

    @vor.profile
    def train_step(batch):
        ...

    for batch in loader:
        loss = train_step(batch)
        vor.record_metric("loss", loss)
        vor.frame_mark()
    vor.flush()
"""

import functools

from ._vor import (
    Scope,
    enable,
    flush,
    frame_mark,
    record_metric,
    record_metric_unit,
)

__all__ = [
    "enable",
    "flush",
    "frame_mark",
    "profile",
    "profile_scope",
    "record_metric",
    "record_metric_unit",
]


def profile(fn):
    """Wrap each call to ``fn`` in a flame scope named ``module.qualname``.

    The Python mirror of ``#[vor::profile]``: the function shows up in
    the flame chart whenever scope collection is on.
    """
    name = f"{fn.__module__}.{fn.__qualname__}"

    @functools.wraps(fn)
    def wrapper(*args, **kwargs):
        with Scope(name):
            return fn(*args, **kwargs)

    return wrapper


def profile_scope(name):
    """Context manager for an ad-hoc named scope.

    The mirror of ``profile_scope!``: ``with vor.profile_scope("x"): ...``.
    """
    return Scope(name)
