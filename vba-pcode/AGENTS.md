# Compiled VBA

- Keep decoding, typed lifting, control-flow scheduling, and runtime operations distinct. Shared host actions and user-facing unified trace rendering belong to `docu`.
- Require version/layout evidence before adding opcode, identifier, or type mappings. Use generated Office fixtures and black-box outputs, not other tools' implementation code.
- Preserve unknown instructions and incomplete values as diagnostics. Do not turn a plausible decompilation into a claim of proven execution, or erase source/P-code mismatch evidence.
- Add focused byte/layout tests and test public rendering when changing lifting or scheduling. Unexpected `db`, unresolved identifiers/types, stale opcode spelling, or fallback text in public traces needs investigation.
- For compiled fixture validation, follow `vba-macro/tests/README.md`; never open malware in Office to obtain an oracle.
