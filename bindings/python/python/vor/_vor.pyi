"""Type stubs for the compiled `vor._vor` extension module."""

from types import TracebackType

def enable() -> None:
    """Turn collection on; arm the recorder when ``VOR_RECORD`` is set."""

def frame_mark() -> None:
    """Mark a frame boundary (one captured record per call)."""

def record_metric(name: str, value: float) -> None:
    """Record the latest value of a named scalar for the current frame."""

def record_metric_unit(name: str, unit: str) -> None:
    """Register a metric's unit once, for the plotted row's label."""

def flush() -> None:
    """Flush captured frames to the ``VOR_RECORD`` stream before exit."""

class Scope:
    """Context manager over a runtime-named profiling scope."""

    def __init__(self, name: str) -> None: ...
    def __enter__(self) -> Scope: ...
    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_value: BaseException | None,
        traceback: TracebackType | None,
    ) -> bool: ...

class Frame:
    """One captured frame."""

    system: list[float]  # aligned to Reader.columns
    user: dict[str, float]  # named scalars this frame
    flame: bytes | None  # raw puffin frame, or None

class Reader:
    """Streaming reader over a .vor capture; iterate for `Frame`s."""

    def __init__(self, path: str) -> None: ...
    @property
    def columns(self) -> list[tuple[str, str]]: ...  # system (name, unit)
    @property
    def user_columns(self) -> list[tuple[str, str]]: ...  # user (name, unit)
    @property
    def flame_enabled(self) -> bool: ...
    def __iter__(self) -> Reader: ...
    def __next__(self) -> Frame: ...
