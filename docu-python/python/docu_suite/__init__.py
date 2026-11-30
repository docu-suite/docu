"""Inspect Office documents and simulate their macros using the docu Rust engine."""
from importlib.metadata import version

from . import pcode, vba, xlm
from ._native import (
    AnalysisError, Encryption, InvalidPasswordError, PcodeModule,
    UnsupportedFormatError, VbaModule, VbaProject,
)
from .document import Document
from .models import CfbLayout, DirectorySlot, EmbeddedObject, EmulationOptions, Event, FileInfo, Summary, Trace

__version__ = version("docu-suite")
__all__ = [
    "AnalysisError", "CfbLayout", "DirectorySlot", "Document", "EmbeddedObject", "EmulationOptions", "Encryption",
    "Event", "FileInfo", "InvalidPasswordError", "PcodeModule", "Summary", "Trace",
    "UnsupportedFormatError", "VbaModule", "VbaProject", "pcode", "vba", "xlm",
]
