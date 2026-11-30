"""Low-level compiled VBA analysis for callers with a known module layout."""
from dataclasses import asdict, dataclass
from typing import Any

from . import _native


@dataclass(frozen=True, slots=True)
class Line:
    """One cache line descriptor, with an absolute byte offset or None for a blank line."""

    index: int
    flags: int
    length: int
    offset: int | None


@dataclass(frozen=True, slots=True, kw_only=True)
class Layout:
    """Version, architecture and line descriptors obtained from the enclosing project."""

    module_name: str
    stream_name: str
    module_kind: str
    version: int
    vba_version: int
    is_64bit: bool
    big_endian: bool
    pcode_start: int
    lines: tuple[Line, ...]
    codepage: int | None = None


def decode(compiled: bytes, layout: Layout, *, strict: bool = True) -> dict[str, Any]:
    """Decode a compiled prefix. Prefer module.pcode() when a whole project is available."""
    return _native.decode(compiled, asdict(layout), strict)
