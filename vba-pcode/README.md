# vba-pcode

`vba-pcode` decodes compiled VBA modules and recovers control flow and runtime operations from their bytecode. For VBA source text, see [vba-macro](../vba-macro/README.md).

## Capabilities

- Decode compiled VBA module line tables and instruction streams.
- Render review artifacts such as disassembly, lifted IR, CFG, identifier summaries, and focused P-code traces.
- Recover procedure and identifier names only from trusted compiled metadata or guarded source/P-code correlation.
- Detect likely source/P-code stomping so whole-document emulation can prefer compiled P-code when source text is misleading.
- Emulate proven runtime operations for literals, scalars, strings, byte arrays, local calls, environment reads, and host-facing actions.
- Keep unknown or unproven behavior symbolic instead of guessing from nearby source text or strings.

## Tests

```sh
cargo test -p vba-pcode --locked
```

The [VBA fixture guide](../vba-macro/tests/README.md#windows-and-excel) describes the optional Excel-based P-code checks.
