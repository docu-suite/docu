"""Document-level entry points."""
from __future__ import annotations

from collections.abc import Iterable, Mapping
from dataclasses import asdict
from os import PathLike
from pathlib import Path

from . import _native
from .models import CfbLayout, EmbeddedObject, EmulationOptions, Event, FileInfo, Summary, Trace


class Document:
    """A named, immutable input buffer. Opening it does not run analysis."""

    __slots__ = ("_name", "_data")

    def __init__(self, name: str, data: bytes) -> None:
        if not isinstance(data, bytes):
            raise TypeError("data must be bytes")
        self._name = name
        self._data = data

    @classmethod
    def open(cls, path: str | PathLike[str]) -> Document:
        """Read a path once. File access errors are ordinary Python OSError subclasses."""
        file = Path(path)
        return cls(file.name, file.read_bytes())

    @classmethod
    def from_bytes(cls, data: bytes | bytearray | memoryview, *, name: str = "document") -> Document:
        """Own a snapshot of a buffer. An optional filename provides a format hint."""
        if not isinstance(data, (bytes, bytearray, memoryview)):
            raise TypeError("data must be a bytes-like buffer")
        return cls(name, bytes(data))

    def summary(self, *, strict: bool = False) -> Summary:
        """Identify the format, features, diagnostics and embedded signals."""
        return Summary(**_native.summary(self._name, self._data, strict))

    def file_info(self, *, strict: bool = False, offsets: bool = False,
                  password: str | None = None, passwords: Mapping[str, str] | None = None) -> FileInfo:
        """Inspect nested structures, forms, DDE, encryption and structural exploit evidence."""
        return _native.file_info(self._name, self._data, {
            "strict": strict, "offsets": offsets, "password": password, "passwords": dict(passwords or {}),
        })

    def embedded_objects(self) -> list[EmbeddedObject]:
        """Extract immediate children in memory. Reopen a child explicitly to recurse."""
        return [EmbeddedObject(*obj) for obj in _native.embedded_objects(self._name, self._data)]

    def cfb_layout(self) -> CfbLayout:
        """Inspect physical directory slots, reachability, raw FILETIMEs and allocation tables."""
        return _native.cfb_layout(self._data)

    def read_stream(self, path: str) -> bytes:
        """Read a reachable CFB stream by its container path, not a filesystem path."""
        return _native.read_stream(self._data, path)

    def vba_projects(self) -> list[_native.VbaProject]:
        """Extract source modules and access compiled caches where present."""
        return _native.vba_projects(self._name, self._data)

    def emulate(self, options: EmulationOptions | None = None) -> Trace:
        """Simulate macro behavior. The suite never dispatches calls to the host OS."""
        name, digest, records, text = _native.emulate(self._name, self._data, asdict(options or EmulationOptions()))
        return Trace(name, digest, tuple(Event(**r) for r in records), text)

    def encryption(self) -> _native.Encryption:
        """Prepare a reusable scheme-specific password verifier."""
        return _native.encryption(self._data)

    def recover_password(self, candidates: Iterable[str]) -> str | None:
        """Return the first supplied candidate that verifies; stop consuming candidates on success."""
        enc = self.encryption()
        return next((word for word in candidates if enc.verify(word)), None)

    def decrypt(self, password: str) -> bytes:
        """Return a complete decrypted document only for layouts supported by the Rust suite."""
        return _native.decrypt(self._data, password)
