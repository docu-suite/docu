# docu-wasm

Experimental browser bindings for `docu-core` quick summaries. This calls the same in-memory analysis API as the native `docu` command. It does not include macro emulation, decryption options, or the full `docu-file` structure report.

## Build

Install the target and the matching binding generator, then build the browser module (Node.js is used only by the build script):

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.126 --locked
node docu-wasm/build.mjs
```

The default output is `target/docu-wasm/pkg`. An optional first argument selects another output directory. `WASM_BINDGEN` can point to a locally installed generator. Serve the generated files over HTTP; no backend is needed.

## API

```js
import init, { analyze_summary } from './docu_wasm.js';
await init();
const summary = JSON.parse(analyze_summary(file.name, new Uint8Array(buffer), false));
```

`analyze_summary(name, bytes, strict)` returns JSON serialized directly from `docu_core::DocumentSummary`. Errors throw a string. `strict: false` preserves supported tolerant recovery and its warnings; `true` rejects strict parsing failures. Neither mode certifies a file as safe.

`analyze_report(name, bytes, strict)` returns a JSON object with `summary` (the same model) and `output` (the text produced by the native `docu` summary renderer). This parses the document once and lets prepared cases and live results share one output viewer.

Run this synchronous call in a fresh dedicated Web Worker for each file, enforce an input limit before transferring bytes, and terminate the worker to cancel or enforce a deadline. The binding rejects files larger than 32 MiB; the build script caps WASM linear memory at 256 MiB. This is not a total browser-memory cap: JavaScript buffers, decoded results and engine overhead are additional. Allocator failures and parser panics can trap; discard that worker instead of reusing its instance. Bound the visible output and render all sample-derived text as text, never HTML or clickable URLs.

The browser prototype is not a hardened service for arbitrary adversarial input. Nested decompression and recursion do not yet share a complete work budget. Worker isolation and limits reduce the impact but are not a replacement for parser hardening.
