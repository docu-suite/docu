# xlm-macro

`xlm-macro` is the Excel 4.0/XLM parser and deobfuscation runtime used by the `docu` workspace. It owns XLM-capable workbook loading, formula parsing, workbook/macro-sheet analysis, deterministic XLM emulation, and trace output.

XLM-specific parsing, workbook loading, analysis, extraction, and runtime logic live in this crate. Whole-document orchestration and user-facing CLI entry points live in `docu`. Shared document/container helpers and generic Excel primitives live in `docu-core`, and shared Windows API/runtime behavior lives in `docu-win-rt`. See `../docs/ARCHITECTURE.md` for the suite architecture.

## Capabilities

- Load XLM-capable Excel workbooks from `.xls`, `.xlsb`, `.xlsm`, `.slk`, and related encrypted/decrypted containers.
- Parse text XLM formulas and render BIFF/XLSB formula records into formula text.
- Analyze workbook entry points, defined names, macro sheets, worksheet data, and external function metadata.
- Emulate XLM macro execution with deterministic environment values, branch exploration, generated formula installation, side-effect tracking, and host-action traces.
- Extract formulas and values without emulation for static review.

## Tests

Run crate tests:

```sh
cargo test -p xlm-macro
```

Check public API examples while changing crate boundaries:

```sh
cargo check -p xlm-macro --examples
```

Regenerate generated fixture traces after intentional behavior changes:

```sh
cargo test -p xlm-macro --test generated generate_generated_reference_outputs -- --ignored --nocapture
```

Review generated output changes with `xlm-macro/tests/README.md`.
