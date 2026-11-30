# Python bindings

Install the `docu_suite-…whl` for your system with `python -m pip install <path-to-wheel>`. CI builds wheels for standard CPython 3.11 and newer on Windows x86-64, Linux x86-64 (glibc 2.28+), and macOS arm64. They are CI artifacts and, for new tagged builds, assets of the draft GitHub release. There is no PyPI publication step. No Office installation, Rust toolchain, CLI binaries, or Python runtime dependencies are needed to use a wheel.

## Inspect a document

```python
from docu_suite import Document, EmulationOptions

doc = Document.open("sample.docm")  # accepts pathlib.Path as well
summary = doc.summary()
print(summary.format, summary.vba_project, summary.warnings)

report = doc.file_info(offsets=True)
for child in doc.embedded_objects():
    nested = Document.from_bytes(child.data, name=child.filename or "document")
    print(child.location, nested.summary().format)

for project in doc.vba_projects():
    for module in project.modules:
        print(module.name, module.source)
        cache = module.pcode()
        if cache is not None:
            print(cache.disassemble())

trace = doc.emulate(EmulationOptions(vba_execution_source="auto"))
for event in trace.host_actions():
    print(event.kind, event.location, event.text)
```

`Document` owns the bytes and performs only the requested operation. Results preserve Rust's warnings and uncertainty. A structured host-call argument list is available as `event.arguments` when recorded; a display string is not reverse-parsed to manufacture one. `trace.text` is the engine's normal text rendering. The suite simulates host calls. A native parser is not a sandbox: impose process-level memory and time limits when handling untrusted uploads.

## API coverage

| Analyst task | Python API | Result or limit |
| --- | --- | --- |
| Triage and static inspection | `summary()`, `file_info()` | Format, direct vs. inherited signals, metadata, relationships, DDE links, structural CVE evidence, unsupported features and warnings. The full recursive report preserves false values omitted from compact CLI YAML. |
| Inspect CFB and OLE | `cfb_layout()`, `read_stream(path)` | Directory slots including unused and unreachable entries, raw FILETIMEs, FAT and mini-FAT links. Read named streams by reachable storage path; the raw directory view does not assign an invented path to an orphan. |
| Extract objects | `embedded_objects()` | Immediate children with bytes and location: RTF objdata, native OLE, indexed OOXML parts, CFB packages and recognized embedded documents, MSG attachment data, decoded MIME parts, OneNote file data and the recognized TNEF OLE attachment. No filesystem writes. For OOXML extraction the aggregate child limit is 64 MiB; damaged unindexed packages can still be inspected with `file_info()`. |
| Inspect VBA and forms | `vba_projects()`, `project.metadata()`, `module.source_bytes` | Project provenance, codepage, references, forms, warnings and module source. `vba.parse_module()`, `parse_expression()` and `identifiers()` work without a container. |
| Static macro triage | `vba.scan(source)` | Source lines for recognized auto-entrypoints, host identifiers and URL/IPv4 literals. These are observations, not a malware verdict or a clone of every olevba/MacroRaptor heuristic. Use emulation to investigate computed values. |
| Compiled VBA | `module.pcode()`, `pcode.decode(compiled, layout)` | Structured instructions and diagnostics; disassembly, lifted IR, control flow, reconstructed statements and focused replay for a prepared module. Raw decoding requires explicit layout evidence. |
| Macro emulation | `doc.emulate()`, `vba.emulate()`, `xlm.analyze()` | Whole-document flow or individual language runtimes. XLM exposes workbook data, cell records, files, captured memory and native calls. `xlm.parse_formula()` needs no workbook. |
| Encryption | `encryption()`, `recover_password(candidates)`, `decrypt(password)` | Inspect the scheme, test password candidates or export a supported hashcat hash. Full-file decryption follows the [Rust crypto guide](../docs/crypto-guide.md); Excel BIFF stream decryption has a separately named method. |

Use `EmulationOptions` for entrypoints, environment assignments, per-object SHA-256 password maps, step limits and strict modes. For example, `doc.emulate(EmulationOptions(vba_execution_source="pcode", vba_entrypoints=("AutoOpen",)))` explicitly selects the compiled frontend. Public return types have docstrings and ship with type information.

`OSError` covers file access, `AnalysisError` covers failed analysis, `UnsupportedFormatError` reports recognized unsupported operations, and `InvalidPasswordError` reports a failed password check during explicit decryption. Warnings remain data when the Rust engine can continue. Results and field names may change before 1.0.

This is an API for the docu engine, not a drop-in implementation of oletools. In particular it does not supply a GUI, a standalone Flash analyzer, or a promise of identical keyword or IOC verdicts. For development, wheel testing and releases, see [Contributing](../CONTRIBUTING.md#python-bindings).
