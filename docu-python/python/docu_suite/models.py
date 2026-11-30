"""Structured views of the engine's results. Names inside the reports are untrusted."""
from __future__ import annotations

from collections.abc import Iterator
from dataclasses import dataclass, field
from typing import Any, Literal, TypedDict


class DirectorySlot(TypedDict):
    """One physical MS-CFB directory entry; indices refer to other slots, not filesystem paths."""

    id: int
    name: str | None
    object_type: int
    reachable: bool
    left: int
    right: int
    child: int
    clsid: str | None
    created_filetime: int
    modified_filetime: int
    start_sector: int
    stream_size: int


class CfbLayout(TypedDict):
    """Directory stream and raw allocation links, including unused slots."""

    major_version: int
    sector_size: int
    fat: list[int]
    mini_fat: list[int]
    directory: list[DirectorySlot]


class FileInfo(TypedDict):
    """Recursive file report, before the CLI's compact-YAML display filter."""

    file: dict[str, Any]


@dataclass(frozen=True, slots=True)
class Summary:
    """Initial format identification, direct evidence and separate recursive signals."""

    file_name: str
    size: int
    metadata: dict[str, Any]
    container: str
    format: str
    office_family: str
    encrypted: bool
    vba_project: bool
    xlm_macros: bool | None
    dde_indicators: bool
    dde: list[dict[str, Any]]
    exploits: list[dict[str, Any]]
    embedded_objects: int
    external_relationships: int
    recursive_signals: dict[str, Any]
    part_count: int | None
    stream_count: int | None
    storage_count: int | None
    warnings: list[str]
    unsupported_features: list[dict[str, Any]]
    hints: list[str]


@dataclass(frozen=True, slots=True)
class EmbeddedObject:
    """Bytes at a specific container location. A filename is evidence, not an output path."""

    location: str
    filename: str | None
    data: bytes = field(repr=False)


@dataclass(frozen=True, slots=True, kw_only=True)
class EmulationOptions:
    """Selection, environment, limits and strict gates for whole-document emulation."""

    password: str | None = field(default=None, repr=False)
    passwords: dict[str, str] = field(default_factory=dict, repr=False)
    vba_execution_source: Literal["auto", "source", "pcode"] = "auto"
    vba_entrypoints: tuple[str, ...] = ()
    xlm_start_point: str = ""
    environment: tuple[str, ...] = ()
    trace_environment: bool = False
    timeout: int = 0
    max_emulation_steps: int | None = None
    max_vba_steps: int | None = None
    max_vba_loop_iterations: int | None = None
    strict: bool = False
    strict_semantics: bool = False


@dataclass(frozen=True, slots=True)
class Event:
    """One trace record in engine order, with the original typed context and detail."""

    status: str
    location: str
    context: dict[str, Any]
    detail: dict[str, Any] | None
    text: str
    indent: int
    raw_status: str | None

    @property
    def kind(self) -> str:
        """Return a more specific host-action kind when the engine has one."""
        detail = self.detail or {}
        return detail.get("HostAction", {}).get("kind") or self.status

    @property
    def arguments(self) -> tuple[str, ...] | None:
        """Return recorded native-call arguments; never infer arguments from display text."""
        call = (self.detail or {}).get("WindowsRuntimeCall")
        if call is None:
            return None
        return tuple(arg["rendered_value"] for arg in call["arguments"])


@dataclass(frozen=True, slots=True)
class Trace:
    """Unified simulated trace; absence of a host action does not establish safety."""

    source_name: str | None
    source_sha256: str | None
    records: tuple[Event, ...]

    text: str = field(repr=False)

    def host_actions(self) -> Iterator[Event]:
        """Iterate over host actions and native calls in original order."""
        return (r for r in self.records if r.status in ("HostAction", "CallDLL"))
