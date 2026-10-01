# vba-macro

`vba-macro` is the source-VBA parser and deobfuscation runtime used by the `docu` workspace. It owns VBA source text handling: module parsing, syntax diagnostics, source-preserving AST output, and focused emulation for common malware deobfuscation patterns.

Source VBA and compiled VBA P-code are separate frontends in this suite. `vba-macro` handles source text; `vba-pcode` handles compiled bytecode; `docu` adapts both into the unified document trace model. Shared document/container helpers live in `docu-core`, and shared Windows API/runtime behavior lives in `docu-win-rt`. See `../docs/ARCHITECTURE.md` for the suite architecture.

## Capabilities

- Tokenize and parse exported VBA modules with spans and recoverable diagnostics.
- Preserve common declarations, procedures, attributes, statements, control-flow blocks, expressions, UserForm metadata, and malformed-source fallbacks in a typed AST.
- Emulate a deterministic deobfuscation subset: assignments, arrays, local calls, common string/numeric helpers, control flow, environment values, and host-facing actions.
- Use caller-supplied document context to resolve simple workbook cells/ranges and Word document text referenced from VBA.
- Emit trace records that can be reviewed directly or merged into the whole-document trace model.

## Tests

Run crate tests:

```sh
cargo test -p vba-macro
```

Run public parser/emulation snapshot tests:

```sh
cargo test -p vba-macro --test public
```

Regenerate snapshots after intentional parser or trace changes:

```sh
cargo test -p vba-macro --test public generate_public_parser_snapshots -- --ignored --nocapture
cargo test -p vba-macro --test generated generate_generated_parser_snapshots -- --ignored --nocapture
```
