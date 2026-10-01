# Suite orchestration

- This crate owns recursive analysis, runtime coordination, protobuf models, output projections, and CLI behavior. Put reusable format parsing in `docu-core` and language semantics in their macro crates.
- Update protobuf schemas and all projections together. Compact YAML omits false/null/empty fields; full output remains an explicit option. Keep CLI output and corpus rendering on the same implementation path.
- Preserve both static strict parsing and dynamic semantic checks. Input-preparation failure, tolerated recovery, execution uncertainty, and a proven host action must remain distinguishable.
- Recursive analysis must attribute evidence to the object that owns it. Do not add redundant caches or copied parent metadata solely to simplify one detector rule.
- Password maps identify both root and nested documents by raw-object SHA-256. Do not apply one root password to all children implicitly.
- `docu-set` owns case metadata, inventory tools, and snapshot regeneration. Expose reusable analysis/rendering helpers here, not corpus-specific commands.
