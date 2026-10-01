# vba-pcode

`vba-pcode` is the compiled VBA P-code decoder and conservative runtime frontend used by the `docu` workspace. It handles the bytecode side of VBA projects: stream decoding, operation lifting, procedure/control-flow recovery, source/P-code comparison, and trace extraction from compiled code.

Source VBA and compiled VBA P-code are separate frontends in this suite. `vba-macro` handles source text; `vba-pcode` handles compiled bytecode; `docu` adapts both into the unified document trace model. Shared document/container helpers live in `docu-core`, and shared Windows API/runtime behavior lives in `docu-win-rt`. See `../docs/ARCHITECTURE.md` for the suite architecture.

## Capabilities

- Decode compiled VBA module line tables and instruction streams.
- Render review artifacts such as disassembly, lifted IR, CFG, identifier summaries, and focused P-code traces.
- Recover procedure and identifier names only from trusted compiled metadata or guarded source/P-code correlation.
- Detect likely source/P-code stomping so whole-document emulation can prefer compiled P-code when source text is misleading.
- Emulate proven runtime operations for literals, scalars, strings, byte arrays, local calls, environment reads, and host-facing actions.
- Keep unknown or unproven behavior symbolic instead of guessing from nearby source text or strings.

## Tests

Run crate tests:

```sh
cargo test -p vba-pcode
```
