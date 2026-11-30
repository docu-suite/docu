"""Excel 4.0 macro formulas and workbook analysis."""
from typing import Any

from . import _native


def parse_formula(formula: str) -> dict[str, Any]:
    """Parse XLM formula text and retain its expression structure."""
    return _native.parse_formula(formula)


def analyze(data: bytes, *, name: str = "workbook.xls", start_point: str = "",
            max_steps: int | None = None, strict_semantics: bool = False,
            password: str | None = None, seed: int | None = None, day: int | None = None,
            timeout: int = 0, output_level: int = 0, environment: dict[str, Any] | None = None) -> dict[str, Any]:
    """Analyze a workbook and return cell traces, simulated files, memory and diagnostics."""
    return _native.analyze_xlm(name, data, {
        "start_point": start_point, "max_emulation_steps": max_steps, "strict_semantics": strict_semantics,
        "rng_seed": seed, "day": day, "timeout": timeout, "output_level": output_level,
        "environment": environment or {},
    }, password)
