# docu

`docu` is a Rust suite for fast, deep analysis of Microsoft Office documents. It combines recursive static inspection, macro deobfuscation, deterministic emulation, Office crypto handling, and detector-oriented outputs in one set of focused CLI tools.

The project is built for malware research and triage: inspect document structure, recover macro behavior, surface payload strings and host-facing actions, and keep parser/runtime uncertainty visible instead of hiding it.

[Website and demo cases](https://docu-suite.github.io/) | [Contributing](CONTRIBUTING.md)

## Highlights

- Recursive static analysis for classic Office CFB files, OOXML packages, RTF, embedded OLE objects, OneNote sections, and related Office containers.
- Side-effect-free emulation for Excel 4.0/XLM, source VBA, and compiled VBA P-code, with a unified document trace when behavior crosses subsystems.
- Focused macro tools for isolated XLM and VBA/P-code review when a full document trace is too broad.
- Office crypto helpers for password verification, selected decryption flows, and hashcat-ready exports.
- Structured analyst outputs backed by protobuf models: [file_info.proto](docu/proto/docu/file_info.proto) and [trace.proto](docu/proto/docu/trace.proto).

## CLI Tools

Every tool has `--help`; the examples below are the common starting points.

| Tool | Role | Example |
| --- | --- | --- |
| `docu` | quick document summary and next-step hints | `docu sample.docm` |
| `docu-file` | recursive static file information | `docu-file sample.docm` |
| `docu-emul` | unified whole-document emulation | `docu-emul sample.xlsm` |
| `docu-xlm` | focused Excel 4.0/XLM tracing | `docu-xlm trace sample.xls` |
| `docu-vba` | VBA extraction and focused VBA/P-code emulation | `docu-vba sample.docm --macro` |
| `docu-crypto` | Office password and crypto workflows | `docu-crypto brute-pass sample.xls --word infected` |

Useful focused commands:

```sh
docu-file sample.docm --full
docu-vba sample.docm --output-dir out-vba --no-print
docu-vba sample.docm --pcode
docu-crypto decrypt sample.xlsx --password infected --output sample.decrypted.xlsx
```

Install from source with Rust 1.99 or newer and your platform's Rust linker/build tools:

```sh
git clone https://github.com/docu-suite/docu.git
cd docu
cargo install --path docu --locked
```

This installs the six analysis CLIs. Cargo installs executables into its `bin` directory, which must be on `PATH`. For local development, use `cargo build --workspace --locked` and run tools from `target/debug/` instead. See [development setup](CONTRIBUTING.md) for prerequisites and test profiles.

## Supported Formats

Coverage is intentionally driven by public and malware corpora:

- CFB containers and classic Office files: `.doc`, `.xls`, `.ppt`, `.pub`, `.msg`, `.oft`, `.tpl`, plus embedded MS-OLEDS OLE object wrappers.
- OOXML ZIP packages: `.docx`, `.docm`, `.xlsx`, `.xlsm`, `.xlsb`, `.pptx`, `.pptm`, and embedded OPC packages.
- Macro surfaces: Excel 4.0/XLM macros, source VBA, and compiled VBA P-code.
- Embedded and related formats: RTF, SYLK/SLK, MIME/EML, OneNote `.one` sections, OLE Package streams, CLSID metadata, OOXML relationships, DDE evidence, and selected Office crypto schemes.

## Design Notes

`docu` does not execute Office, shell commands, OLE actions, downloaded payloads, or native code. Emulators are deterministic translators/runtimes that try to recover analyst-useful behavior while preserving unresolved values, recovery warnings, and semantic uncertainty in the output.

Whole-document emulation coordinates supported macro subsystems. Focused tools remain available for narrow review: `docu-xlm` for XLM, `docu-vba --macro` for source VBA, and `docu-vba --pcode` for compiled VBA P-code.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for crate ownership, runtime design, unified traces, and refactoring rules. Office crypto and hashcat workflows live in [docs/crypto-guide.md](docs/crypto-guide.md).

Public corpus samples and generated review artifacts live in the companion repository [docu-set](https://github.com/docu-suite/docu-set). For corpus tests or regeneration, clone it manually into the repository root as `docu-set/`. The main repository intentionally ignores that directory. The corpus contains malware; read its handling warning before cloning.

## Scope

The suite is useful for research, triage, and parser/runtime investigation, but it is not intended to be a proactive or bypass-resistant primary detection engine.

The project is pre-1.0: Rust APIs, CLI output, and protobuf field numbers and enum values may change. Pin a revision when integrating with the suite.

The project is built with help from AI tools, especially for automation and runtime-behavior research. The development policy avoids copying or inspecting copyleft-protected implementation code from similar projects. The main inputs are public specifications, public infosec writeups, corpus research, and black-box comparisons with Microsoft Office and other tools. The project is licensed under Apache-2.0.

## Acknowledgements

This project stands on work and test material from:

- [oletools](https://github.com/decalage2/oletools)
- [pcodedmp](https://github.com/bontchev/pcodedmp)
- [XLMMacroDeobfuscator](https://github.com/DissectMalware/XLMMacroDeobfuscator)
- [Macrome](https://github.com/michaelweber/Macrome)
- [msoffcrypto-tool](https://github.com/nolze/msoffcrypto-tool)
- [pterror/ooxml](https://github.com/pterror/ooxml)
- [hashcat](https://hashcat.net/hashcat/)
- [js-xls](https://github.com/BobBarkre/js-xls)
- [Calamine](https://github.com/tafia/calamine)
