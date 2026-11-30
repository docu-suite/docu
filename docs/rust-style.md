# Rust style in docu

## Modules and imports

- Group imports in this order: standard library, dependencies (including workspace crates), local modules. Leave one blank line between groups and after the last import, before the next item's documentation or attributes.
- Import a type or module where you use it. Keep the enum name on its variants. Use an alias for a name collision. Keep full paths where Rust needs them, such as `$crate` in exported macros.

```rust
// Bad
use crate::packet::Header;
#[derive(Debug)]
struct Frame(crate::packet::Kind, Header);

// Good
use crate::packet::{Header, Kind};

#[derive(Debug)]
struct Frame(Kind, Header);
```

## Names and control flow

- Use the format's terms. Name the version instead of saying `legacy`. Name units and offset origins when they could be confused.
- Decode wire values in the format reader. Elsewhere, use named fields or variants.
- Keep the normal path easy to follow. Return early for failed prerequisites. Prefer a loop to an iterator chain when the order of reads, mutations or fallbacks matters.
- Extract a helper for a distinct operation, not to meet a line count. Keep it private unless another module needs it. Borrow inputs while reading them. Take ownership when the result must outlive the input.
- Use a struct when callers could swap tuple fields of the same type. Use an enum for alternatives and flags for independent facts. Match variants explicitly when a new variant should force a decision.

For a lossless primitive conversion, write `value as Target`. When passing a conversion as a function, prefer `.map(Target::from)` to a closure that only converts its argument. Use `try_from` when narrowing or changing sign can fail. Keep byte decoding (`from_le_bytes`, `from_be_bytes`) explicit.

## Constants and literals

- Name values a reader would have to look up or infer, even if used once: file signatures, protocol padding, flag masks and probe budgets. Keep each constant with the format or policy that defines it. Cite the specification for wire values; do not present an implementation limit as a format rule.
- Include units in limit names. Derive reads, comparisons and diagnostics from one value. Explain boundary tricks such as reading one extra byte to distinguish an exact fit from overflow.
- Share a constant when callers mean the same thing, not just when the bytes match. Distinguish a prefix probe from a full record signature. Leave obvious arithmetic, clearly labelled table entries and independent test vectors literal.

## Parsing and errors

- Check lengths, counts and offsets before slicing or allocating. Use checked arithmetic and fallible narrowing conversions. Validate fixed-size records once. Bound traversal and make each loop advance or stop.
- Input and I/O errors must not panic. Propagate them with `?` or handle them under the parser's recovery policy. If only a programming error can cause failure, prefer a type that guarantees success. Otherwise, use `expect` to state the invariant. In tests, `unwrap()` is fine when failure should fail the test.
- Keep absence distinct from failure. Use `Option<T>` for an optional value and `Result<Option<T>, E>` when looking it up can also fail.

```rust
// Bad: corrupt input looks like a missing entry.
let entry = find_entry(bytes).ok().flatten();

// Good: None means absent; the caller receives the parse error.
let entry = find_entry(bytes)?;
```

- Reuse the owning layer's error type and result alias. Use a standard type such as `io::Result<T>` when it fits. If callers need to distinguish failures, expose typed variants and preserve the underlying cause. Reserve boxed errors for callers that only report them.

## Analysis results

- Keep each finding attached to the object that produced it. Distinguish observed facts, inferences, recovered data and unknown values. A shallow probe cannot stand in for strict parsing.
- Emulators read time, randomness and host state from the simulated environment. Renderers and bindings consume the structured model without inferring missing facts or changing the order of actions.

## Comment decisions, not syntax

- Use `//!` for a short crate overview or a module-wide invariant. Omit a module header that only repeats its name. Use `///` for a public API's contract, including non-obvious units, errors and side effects.
- Put module documentation before imports and leave a blank line after it. Within an import block, comment only on the import itself. Otherwise put the comment directly above the code it explains, separated from the preceding block by a blank line.
- Use `//` beside a decision to explain why it is correct. Cite the relevant specification section or describe the observation behind undocumented behavior. A version-specific layout is an ordinary format rule.
- Only when a corpus case requires departing from the specified or normal algorithm, write `// special case: <why the normal rule fails>` at the branch. Follow it with `// sha256: <hash>` for each cited case and verify that it exists in `docu-set`.

## Review

Run rustfmt and review Clippy diagnostics. Keep lint exceptions local. For readability changes, run focused tests and compare affected public output. For behavior changes, add an inert regression test and explain any snapshot differences. Include a negative or truncated input when it shows the boundary of the fix.
