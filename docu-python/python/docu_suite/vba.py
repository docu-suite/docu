"""Source-VBA parsing and deterministic emulation independent of an Office container."""
from collections.abc import Mapping, Sequence
from typing import Any

from . import _native


def parse_module(source: str) -> dict[str, Any]:
    """Parse a source module into statements, procedures and parser diagnostics."""
    return _native.parse_module(source)


def scan(source: str) -> list[dict[str, Any]]:
    """Report auto-entrypoint declarations, host identifiers, URL and IPv4 literals with source lines."""
    return _native.scan_source(source)


def parse_expression(source: str) -> dict[str, Any]:
    """Parse a standalone VBA expression."""
    return _native.parse_expression(source)


def identifiers(source: str) -> dict[str, Any] | None:
    """Collect identifier roles, counts and source locations."""
    return _native.identifiers(source)


def emulate(modules: Mapping[str, str], *, entrypoints: Sequence[str] = (), environment: Sequence[str] = (),
            max_steps: int = 20_000, max_loop_iterations: int = 10_000) -> dict[str, Any]:
    """Simulate named source modules together; return the flow, records and warnings."""
    return _native.emulate_vba(list(modules.items()), list(entrypoints), max_steps, max_loop_iterations, list(environment))
