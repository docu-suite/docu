# Fuzzing

This directory is a cargo-fuzz package kept outside the normal workspace so regular `cargo test --workspace` runs do not pull in libFuzzer. Run the commands below from the repository root.

Install the runner once:

```sh
cargo install cargo-fuzz
```

On Windows/MSVC, cargo-fuzz may need the Visual Studio LLVM runtime directory on both `LIB` and `PATH` so `clang_rt.asan_*` can link and load. Adjust the versioned path for the installed Visual Studio toolchain:

```powershell
$clangRuntime = 'C:\Program Files\Microsoft Visual Studio\18\Community\VC\Tools\Llvm\x64\lib\clang\20\lib\windows'
$env:LIB = "$clangRuntime;$env:LIB"
$env:PATH = "$clangRuntime;$env:PATH"
```

Optional: the seeder extracts raw malware from the companion corpus. Read the [corpus safety warning](https://github.com/docu-suite/docu-set#readme) before using it in an isolated environment:

```sh
cargo run --manifest-path fuzz/Cargo.toml --bin seed_corpus -- --public docu-set/tests/public
```

`fuzz/corpus/` is generated and ignored because it contains raw bytes extracted from `sample.zip` files. Regenerate it locally instead of committing it. The seeder deduplicates XLM trace formulas and caps them at 4096 by default; raise that with `--max-xlm-formulas N` for longer local campaigns.

Run a target locally:

```sh
cargo +nightly fuzz run document_bytes -- -max_total_time=300
cargo +nightly fuzz run cfb_container -- -max_total_time=300
cargo +nightly fuzz run ole_object -- -max_total_time=300
cargo +nightly fuzz run xlm_formula -- -max_total_time=300
cargo +nightly fuzz run vba_module -- -max_total_time=300
```

The initial targets are intentionally parser/loader focused:

- `document_bytes`: suite-level format detection and static document analysis.
- `cfb_container`: strict and tolerant CFB/OLE2 structure recovery.
- `ole_object`: MS-OLEDS object wrappers and Ole10Native package streams.
- `xlm_formula`: XLM formula parsing and shared Excel address parsers.
- `vba_module`: VBA lexer/parser and expression parser entry points.

Keep new targets small and deterministic. A fuzz target should parse or inspect input, return on ordinary errors, and avoid macro emulation or external effects.
