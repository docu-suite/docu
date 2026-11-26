# vba-macro

`vba-macro` parses VBA source modules and emulates them against a simulated Office host. For compiled bytecode, see [vba-pcode](../vba-pcode/README.md).

## Capabilities

- Tokenize and parse exported VBA modules with spans and recoverable diagnostics.
- Preserve common declarations, procedures, attributes, statements, control-flow blocks, expressions, UserForm metadata, and malformed-source fallbacks in a typed AST.
- Emulate a deterministic deobfuscation subset: assignments, arrays, local calls, common string/numeric helpers, control flow, environment values, and host-facing actions.
- Use caller-supplied document context to resolve simple workbook cells/ranges and Word document text referenced from VBA.
- Emit trace records that can be reviewed directly or merged into the whole-document trace model.

## Tests

```sh
cargo test -p vba-macro --locked
```

The default tests use synthetic fixtures. See the [fixture guide](tests/README.md) for optional corpus checks, snapshot regeneration, and Excel validation.
