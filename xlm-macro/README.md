# xlm-macro

`xlm-macro` parses and emulates Excel 4.0 (XLM) macros. It loads macro sheets, evaluates formulas, and records changes to workbook state without running Excel.

## Capabilities

- Load XLM-capable Excel workbooks from `.xls`, `.xlsb`, `.xlsm`, `.slk`, and related encrypted/decrypted containers.
- Parse text XLM formulas and render BIFF/XLSB formula records into formula text.
- Analyze workbook entry points, defined names, macro sheets, worksheet data, and external function metadata.
- Emulate XLM macro execution with deterministic environment values, branch exploration, generated formula installation, side-effect tracking, and host-action traces.
- Extract formulas and values without emulation for static review.

## Tests

```sh
cargo test -p xlm-macro --locked
```

See the [function inventory](docs/xlm-function-inventory.md) for support by function and the [fixture guide](tests/README.md) for workbook-backed checks and snapshot regeneration.
