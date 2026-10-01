# XLM semantics

- Read `tests/README.md` before changing fixtures or expected traces. `docs/xlm-function-inventory.md` is maintained manually; do not regenerate it from handler presence alone.
- Check arity, coercion, return values, and control-flow effects against public Excel/XLM documentation or reviewed Office fixtures. A malware call shape is not automatically valid language semantics.
- Prefer compact workbook fixtures for cell-oriented behavior and Rust unit tests for internal invariants. Use multiple success/fail flags to cover related mechanics without a catch-all fixture.
- Keep Excel-executable fixtures separate from emulator-only behavior. Deterministic fake host values, native calls, or simulated file operations require an appropriate `excel_check: false` category, not execution in Office.
- Default semantic checks stay strict. Do not accept parser/error markers or replace concrete output with partial evaluation without reviewing the regression. Preserve ordinary spaces and tabs in expected output.
- Put clock, random, dialog, and host-state assumptions in the environment model, not ordinary formula handlers. Use environment trace records to explain a branch decision.
- For localized Excel function names in `src/function_aliases_data.rs`, use the [Excel function aliases skill](../.agents/skills/excel-function-aliases/SKILL.md).
