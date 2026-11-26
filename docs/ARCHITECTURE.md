# Architecture

## Rust crates

- `docu-core`: shared document/container detection, shallow Office summaries, CFB/OLE/OOXML/RTF/VBA/OneNote extraction helpers, crypto helpers, CLSID metadata, format-neutral report escaping, and common Excel primitives such as cell references, ranges, sheet-shaped data, and formula values.
- `docu-win-rt`: shared Windows runtime model for document emulation sessions. It owns sparse memory, selected WinAPI-like fake returns, captured memory writes, and DLL-call trace records.
- `xlm-macro`: Excel 4.0/XLM parser and emulator. It owns XLM formula parsing, BIFF/XLS/XLSB/XLSM macro workbook loading, XLM function semantics, generated formula installation, XLM environment emulation, branching, and XLM trace records.
- `vba-macro`: VBA parser and emulator. It owns VBA source storage, lexing, parsing, ASTs, recoverable diagnostics, and the deobfuscation-oriented VBA runtime.
- `vba-pcode`: compiled VBA p-code decoder, lifter, control-flow scheduler, and P-code runtime-operation frontend. It owns compiled-module byte interpretation and source/P-code comparison helpers, then hands typed operations to `docu` for shared trace rendering and host/runtime bridges.
- `docu`: command-line suite and orchestration layer. It owns CLI commands, whole-document runtime state, file-info output, bridges between VBA/XLM/WINRT, reusable corpus rendering helpers, and user-facing rendering.
- `docu-wasm`: experimental browser boundary over the in-memory `docu-core` summary API. It serializes the existing `DocumentSummary` model, without macro emulation. The separate `docu-site` repository owns the UI and Worker lifecycle; see [browser build and limits](../docu-wasm/README.md).

## Corpus repository

[docu-set](https://github.com/docu-suite/docu-set) owns public sample layout, `case.yml`, `sample.zip`, generated review artifacts, public snapshot regeneration, and corpus inspection tools.

## Data model

The detailed structure and emulation models live in `docu/proto/docu/`. Their CLI and test outputs are human-readable projections of those protobuf schemas. The `docu` crate exports their source text as `COMMON_PROTO`, `FILE_INFO_PROTO`, and `TRACE_PROTO` for consumers that generate bindings. Quick summaries use `docu_core::DocumentSummary`, also serialized directly by the experimental browser API.

### File info

The static file-info model lives in `file_info.proto`. `docu-file` renders this model for users, and public corpus snapshots store the same projection in each case's `file-info.yml`. The default YAML projection is compact and omits false/null/empty fields; `docu-file --full` keeps the complete projection for schema-level review.

### Emulation trace

The unified trace model lives in `trace.proto`. The focused tools render their own views. In the companion corpus, the root trace covers the document; side artifacts cover individual macro runtimes:

- `docu-emul` for unified whole-document emulation; also generated in root `trace.txt` of docu-set cases.
- `docu-xlm trace` for isolated XLM macro emulation; `xlm-macro/` is reserved for optional XLM side artifacts.
- `docu-vba --macro` for isolated source-VBA macro emulation; also generated in `vba-macro/trace.txt` of docu-set cases.
- `docu-vba --pcode` for isolated compiled VBA P-code emulation; also generated in `vba-pcode/trace.txt` of docu-set cases.

## CLI tools and suite roles

### Quick analysis

`docu` is the main quick-look CLI. It detects the document format, prints a short summary, and suggests deeper tools for static inspection, macro tracing, crypto handling, or whole-document emulation.

### Static analysis

`docu-file` inspects document structure recursively. Findings belong to the object that contains the evidence; a parent can inherit an exploit flag without inheriting the child's CVE record.

### Dynamic analysis

#### Emulation model

The suite does not execute Office, shell commands, OLE actions, or embedded payloads. Emulators are deterministic translators/runtimes that try to recover observable document behavior and useful payload strings without performing host side effects.

The common trace philosophy is:

- preserve concrete evaluated values when reliable;
- preserve partially evaluated formula/source text when the exact runtime value is unknown but analyst-useful text is available;
- emit explicit diagnostics for unresolved origins, semantic uncertainty, anomaly recovery, and runtime limits;
- trace host-facing actions separately from ordinary value computation;
- partially emulate and keep system API calls visible through `WINRT` records when macros call DLLs.

#### Unified document emulation

`docu-emul` is the top-level document emulator. It selects dynamic entrypoints, coordinates transitions between runtime subsystems such as XLM and VBA, and uses `DocumentRuntime` context such as cell values, extracted document text, form controls, and sheet-shaped data.

For example, when VBA calls `Application.ExecuteExcel4Macro(...)`, `docu-emul` bridges the formula into an inline XLM evaluator and prints the resulting XLM/WINRT records in the unified trace.

`docu-emul` accepts explicit entrypoints: `--xlm-start-point` chooses the XLM start cell, `--vba-entry` chooses one or more VBA procedures, and `--vba-execution-source` chooses the VBA frontend (`auto`, `source`, or `pcode`). It does not have a global "run only this subsystem" selector; use focused tools such as `docu-xlm` and `docu-vba --macro`/`--pcode` for isolated subsystem review.

#### XLM macro emulator

`docu-xlm` is the focused XLM macro emulator CLI.

XLM execution is cell-oriented. The interpreter starts from an entry cell, evaluates formulas, follows macro control-flow functions, mutates workbook state, and can explore branches when conditions are uncertain.

Native calls from XLM `CALL`/`REGISTER` flow through `docu-win-rt`.

#### VBA macro and P-code tools

`docu-vba` extracts VBA projects, prints or writes recovered source modules, and can run focused source-VBA emulation with `--macro` or focused compiled VBA P-code emulation with `--pcode`.

When a document contains VBA source, the `vba-macro` crate parses project text into ASTs, records recoverable diagnostics, and provides a deobfuscation-focused runtime for isolated source emulation.

When a document also contains compiled VBA P-code, the `vba-pcode` crate decodes compiled module streams, lifts instructions into typed lines/statements, builds conservative CFG and scheduled block data, recovers proven names and values from compiled metadata, and emits typed runtime operations for string/scalar/object state, environment reads, local calls, and host-facing actions.

VBA entrypoint handling is confidence-tiered. Standard Office auto/open procedures and host-bound events take precedence. Without those, call-graph inference can select outer procedures that reach host actions or suspicious APIs. The trace distinguishes exact, call-graph-inferred, and preview flows: inferred or preview execution is useful deobfuscation evidence, not proof that Office would start there. Explicit entrypoints remain available for focused investigation.
