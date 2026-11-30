# docu

`docu` is a suite of Rust tools for investigating suspicious Microsoft Office documents without opening Office or executing a payload.

- Identify the document format and inspect its streams, parts, and relationships.
- Unpack embedded files and extract VBA source for separate analysis.
- Emulate and trace text VBA scripts, compiled VBA P-code, and Excel 4.0 macros (XLM) in a partially simulated Windows environment.
- Find DDE links and structural evidence of specific Office exploits.
- Identify encryption schemes, recover weak passwords, export hashes for hashcat, and decrypt supported files.

[Quick file analysis](https://docu-suite.github.io/analysis/) (in browser, no upload)

> [!NOTE]
> `docu` is under active development. Before 1.0, Rust APIs, CLI output, and protobuf field numbers and enum values can change. Pin a revision if another tool depends on them.

## Highlights

[Explore demo cases](https://docu-suite.github.io/examples/) for a guided look at selected documents. The [docu-set corpus](https://github.com/docu-suite/docu-set#readme) covers many more cases.

### One document, two versions of a macro

In this [VBA stomping case](https://docu-suite.github.io/examples/#case-stomping), the same Word document contains two versions of `AutoOpen`. Compare the visible VBA source with the compiled P-code (location and status columns omitted):

```console
$ docu-vba sample.docm --macro
MsgBox("Fake, fake, so fake!") -> 1

$ docu-emul sample.docm
DownloadAndExecute()
oStream[ADODB.Stream].SaveToFile("C:\\Users\\Public\\Temp\\test222.exe", 2)
```

The source trace stops at the message box. Whole-document emulation selects P-code and shows where the macro would write an executable. No file is written by the emulated macro.

### An Equation Editor exploit inside an Excel workbook

In this [XLSX case](https://docu-suite.github.io/examples/#case-equation-structure), `docu-file sample.xlsx` follows the workbook's embedded object at `xl/embeddings/oleObject1.bin`. Its static report identifies the exploit inside that object:

```yaml
exploits:
- cve: CVE-2018-0798
  location: cfb/EqUaTiON natiVE
```

The workbook inherits the exploit flag. The CVE and stream location tell the analyst which object to inspect.

## Quick start

Install the six CLI tools from source with Rust 1.99 or newer and your platform's [build tools](CONTRIBUTING.md#setup):

```sh
git clone https://github.com/docu-suite/docu.git
cd docu
cargo install --path docu --locked
```

With Cargo's `bin` directory on your `PATH`, start with a document you already have:

```sh
docu path/to/document.docm
```

The summary identifies the format and suggests what to inspect next. You do not need the sample corpus to use the tools.

### Python

The [Python API](docu-python/README.md) exposes the same analysis engine without invoking the CLIs. Install the wheel for your platform from a CI run or a release that includes Python assets; no Rust toolchain is needed.

```python
from docu_suite import Document

doc = Document.open("sample.docm")
print(doc.summary().format)
for event in doc.emulate().host_actions():
    print(event.location, event.text)
```

## CLI tools

| Tool | What you get | Example |
| --- | --- | --- |
| `docu` | A document summary and suggested next steps | `docu sample.docm` |
| `docu-file` | The container structure, embedded objects, and findings for each object | `docu-file sample.docm` |
| `docu-emul` | One behavior trace across the document's supported macro runtimes | `docu-emul sample.xlsm` |
| `docu-xlm` | A trace of Excel 4.0 (XLM) macro execution | `docu-xlm trace sample.xls` |
| `docu-vba` | Extracted VBA source, or a trace of source VBA (`--macro`) or compiled P-code (`--pcode`) | `docu-vba sample.docm --pcode` |
| `docu-crypto` | Password checks, decryption for supported Office formats, and hashcat exports | `docu-crypto decrypt sample.xlsx --password example --output plain.xlsx` |

Each tool has `--help`. For password checks, decryption, and hashcat examples, see the [Office crypto guide](docs/crypto-guide.md).

## Supported formats

- **Office binary files:** Word, Excel, PowerPoint, Publisher, and Outlook files in CFB containers, including `.doc`, `.xls`, `.ppt`, `.pub`, `.msg`, `.oft`, and `.tpl`.
- **Office packages:** Word, Excel, and PowerPoint OOXML packages, including macro-enabled documents and `.xlsb` workbooks.
- **Other inputs:** RTF, SYLK (`.slk`), CSV, MIME email (`.eml`), OneNote sections (`.one`), and Windows shortcuts (`.lnk` and `.url`).

Static inspection follows embedded OLE objects and nested Office packages. Depending on the format, it can expose DDE fields, class identifiers, relationships, and encryption details. Deterministic emulation covers XLM, source VBA, and compiled VBA P-code. Warnings and unresolved values remain visible in the results.

Use `docu` for research and triage, not as a primary malware detector. An empty trace does not establish that a document is safe.

## Development

The [architecture guide](docs/ARCHITECTURE.md) describes the crates and how the macro runtimes share a trace. The protobuf schemas define the [static findings](docu/proto/docu/file_info.proto) and [emulation trace](docu/proto/docu/trace.proto). See [Contributing](CONTRIBUTING.md) to build the workspace and run its tests.

> [!CAUTION]
> The optional [docu-set corpus](https://github.com/docu-suite/docu-set#readme) contains real malware. Read its handling warning before cloning it. Corpus tests and snapshot regeneration expect the checkout at `docu-set/` inside this repository.

### Use of AI

We use AI tools for tasks such as writing code, investigating Office behavior, and building regression tests. Contributors are responsible for understanding their changes, checking their sources, and validating the results.

## License

`docu` is licensed under [Apache-2.0](LICENSE). We base our implementations on public specifications, published research, and black-box comparisons with Microsoft Office and other tools. Our [research policy](CONTRIBUTING.md#research-and-contribution-policy) rules out copying or inspecting competing copyleft implementations and decompiling or disassembling proprietary software.

## Acknowledgements

These projects contributed research tools or test material:

- [oletools](https://github.com/decalage2/oletools)
- [pcodedmp](https://github.com/bontchev/pcodedmp)
- [XLMMacroDeobfuscator](https://github.com/DissectMalware/XLMMacroDeobfuscator)
- [Macrome](https://github.com/michaelweber/Macrome)
- [msoffcrypto-tool](https://github.com/nolze/msoffcrypto-tool)
- [pterror/ooxml](https://github.com/pterror/ooxml)
- [hashcat](https://hashcat.net/hashcat/)
- [js-xls](https://github.com/BobBarkre/js-xls)
- [Calamine](https://github.com/tafia/calamine)
