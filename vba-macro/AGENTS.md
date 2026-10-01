# Source VBA

- Keep source storage, lexer/parser, AST, binding, semantics, and runtime responsibilities distinct. The emulator already exists; parser changes must be checked against runtime behavior too.
- Parser snapshots preserve source structure and recoverable diagnostics, not malware verdicts. Source-VBA traces live separately from compiled P-code traces and the unified document trace.
- Prefer reviewed VBA source fixtures for grammar and semantics. Keep UserForm `.frm` and `.frx` pairs together. See `tests/README.md` for parser, emulator, and opt-in Excel/VBIDE checks.
- Explicit case entrypoints are evidence for a focused investigation, not permission to broaden Office auto-entrypoint recognition. Keep inferred flow confidence visible.
- Do not use real Office on corpus samples. The generated P-code probe is an explicit Office test; it writes fresh run directories and must never clear a user-provided output root.
