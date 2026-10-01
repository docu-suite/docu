# VBA tests

Synthetic fixtures live in `vba-macro/tests/generated/`. Public document bodies and extracted VBA assets live in the separate `docu-set/tests/public/<sha256>/` checkout. The companion harness owns root `file-info.yml` and unified `trace.txt`; this crate checks isolated source parsing and emulation.

```text
vba-macro/tests/generated/generic/<fixture>/
  case.yml
  scripts/       # .bas, .cls, .frm and companion .frx files
  ast.yml
  trace.txt      # optional isolated emulator snapshot
docu-set/tests/public/<sha256>/
  case.yml
  sample.zip
  file-info.yml
  trace.txt
  vba-macro/
    scripts/
    ast.yml
    trace.txt
  vba-pcode/
    trace.txt
```

## Rust checks

Generated source fixtures need no Office installation and run in the default workspace tests:

```sh
cargo test -p vba-macro --test generated
cargo test -p vba-macro --test generated_emulator
```

Public checks require the companion corpus and are explicitly opt-in. Missing data or an empty `DOCU_TEST_CASE` selection fails the check:

```sh
cargo test -p vba-macro --test public public_parser_snapshots_match -- --ignored --exact
cargo test -p vba-macro --test public public_emulator_traces_match -- --ignored --exact
```

Only generated cases containing `trace.txt` opt into emulator snapshots. Public trace checks likewise select cases with an isolated source trace. Source traces reject `SemanticViolation` output; do not accept a snapshot merely because the new text matches an expected file.

After an intentional change, regenerate only the relevant artifacts and review their diffs:

```sh
cargo test -p vba-macro --test generated generate_generated_parser_snapshots -- --ignored --exact --nocapture
cargo test -p vba-macro --test generated_emulator generate_generated_emulator_traces -- --ignored --exact --nocapture
cargo test -p vba-macro --test public generate_public_extracted_scripts -- --ignored --exact --nocapture
cargo test -p vba-macro --test public generate_public_parser_snapshots -- --ignored --exact --nocapture
cargo test -p vba-macro --test public generate_public_emulator_traces -- --ignored --exact --nocapture
```

Never run every ignored test together. Some write snapshots; others launch real Office.

## Windows and Excel

The optional PowerShell checker uses Excel/VBIDE COM to import reviewed synthetic modules, compile them, and execute only fixture macros listed in `run_macros`. It requires Excel and trusted access to the VBA project object model. Never point it at corpus malware.

```powershell
powershell -ExecutionPolicy Bypass -File vba-macro/tests/generated/CheckExcel.ps1
powershell -ExecutionPolicy Bypass -File vba-macro/tests/generated/CheckExcel.ps1 -KeepWorkbooks
```

`-KeepWorkbooks` saves compiled `.xlsm` files under the OS temporary directory, or under `-OutputRoot <dir>`. Use generated workbooks as P-code evidence, not as new tracked binary fixtures by default.

The repeatable P-code probe compiles fixtures, extracts artifacts with `docu-vba`, and checks rendering:

```sh
cargo test -p vba-macro --test generated_pcode generated_excel_pcode_traces_have_no_stale_opcode_rendering -- --ignored --exact --nocapture
```

`VBA_PCODE_FIXTURE_ROOT` selects the synthetic fixture input. `VBA_PCODE_WORKBOOK_ROOT` and `VBA_PCODE_OUTPUT_ROOT` select output base directories. Each probe creates and prints a fresh run subdirectory; existing files are never cleared. Retained results can be removed manually after review.

## Fixture review

- Prefer real VBA source for syntax and runtime behavior, with compact fixtures grouped by mechanism. Keep parser, binder, runtime, and host-input concerns distinct.
- Keep exported UserForm `.frm` and `.frx` files together. The checker imports forms before ordinary modules.
- `vba_check: false` is for parser-only syntax that cannot be represented as an Excel VBA project. Keep emulator-only behavior separate from Office-executable fixtures.
- `run_macros`, `success_flags`, and `fail_flags` define the Office oracle. Use safe runner macros; success flags must be truthy workbook names and fail flags absent.
- Check non-trivial grammar and semantics against MS-VBAL, MS-OVBA, or documented host observations. Parser snapshots should preserve source shape and precise recoverable diagnostics, not malware verdicts.
- Public `emulator_entrypoints` support focused source review without changing default Office entrypoint recognition. Preserve host input provenance for document text, worksheet values, and controls.
- Review the relevant side artifacts and unified trace after a fix. See the [corpus review guide](https://github.com/docu-suite/docu-set/blob/master/tests/README.md) for the complete case workflow.
