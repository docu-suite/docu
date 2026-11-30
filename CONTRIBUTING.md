# Contributing

For Rust changes, start with the [Rust style guide](docs/rust-style.md). It covers how we name format fields, read untrusted bytes, model uncertainty, and document exceptions.

## Setup

Use Rust 1.99 or newer. The repository pins the tested 1.99.0 toolchain with rustfmt and Clippy; rustup installs it automatically. Keep Cargo.lock checked in for reproducible suite builds.

Install your platform's linker/build tools: Visual Studio Build Tools with the C++ workload and Windows SDK on Windows, Xcode Command Line Tools on macOS, or a C/C++ compiler and linker on Linux. Native dependencies may need additional platform packages. Office, Python, and PowerShell are not required for the default Rust checks.

```sh
cargo build --workspace --locked
cargo run -p docu --bin docu -- --help
```

If a local Cargo configuration injects nightly-only flags, clear them for the stable build. For example, in PowerShell set `$env:RUSTFLAGS = ' '` for that terminal; do not change another developer's global configuration.

## Self-contained checks

The [CI workflow](.github/workflows/ci.yml) runs on pull requests, pushes to `master` or `v*` tags, and manual dispatch. Linux, Windows, and macOS run the workspace tests and build all six release CLIs with the pinned Rust toolchain. Download the archive for your OS and architecture from the workflow run's **Artifacts** section (retained for seven days). Linux also checks formatting, examples, Clippy, rustdoc, and the `wasm32-unknown-unknown` build of `docu-wasm`. CI does not clone the malware corpus or run Office.

Run from the main repository root:

```sh
cargo fmt --all -- --check
cargo check --workspace --examples --locked
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
cargo clippy --workspace --all-targets --locked
```

These commands do not need the malware corpus or real Office. Tests requiring external data are explicitly ignored, not silently counted as passing. Review Clippy output; the existing style-warning backlog is not a request to suppress lints or refactor unrelated code.

For warning-free rustdoc validation, set `RUSTDOCFLAGS=-D warnings` in the environment. See [browser bindings](docu-wasm/README.md) for the separate WASM build and browser-boundary limits, and [fuzzing](fuzz/README.md) for the opt-in nightly workflow.

## External test profiles

Read the [docu-set safety warning](https://github.com/docu-suite/docu-set#readme) before obtaining the corpus. In an isolated research environment, clone it to exactly `docu-set/` beneath this repository; sibling paths and environment-based corpus roots are not supported.

```sh
git clone https://github.com/docu-suite/docu-set.git docu-set
cargo test --manifest-path docu-set/Cargo.toml --test public --locked
cargo test -p vba-macro --test public public_parser_snapshots_match --locked -- --ignored --exact
cargo test -p vba-macro --test public public_emulator_traces_match --locked -- --ignored --exact
cargo test -p xlm-macro --test corpus public_xlm_cases_are_processable --locked -- --ignored --exact
```

The XLM corpus test is a smoke check, not a replacement for the companion repository's document snapshots: malformed or unsupported workbook loading can be an expected corpus condition. Set `DOCU_TEST_CASE` to a hash substring for targeted main/VBA/XLM corpus checks and `DOCU_TEST_JOBS` to bound parallelism. An empty selection is an error.

Generated VBA source/parser checks run by default. XLM workbook-backed checks require generated files first; use the [XLM fixture guide](xlm-macro/tests/README.md). The [VBA fixture guide](vba-macro/tests/README.md) documents the separate Windows/Excel oracle and P-code probe.

```sh
cargo test -p xlm-macro --test generated generated_outputs_match_expected --locked -- --ignored --exact
```

Never run a blanket `--ignored` command: ignored tests also include snapshot writers and Office automation. Regeneration commands belong to the relevant test guide, and must be followed by diff review. Strict static processing and dynamic semantic checks are enabled by default; do not relax them to approve unexplained output.

## Python bindings

Use standard CPython 3.11 or newer and run `python -m pip wheel --no-deps . -w target/python-wheels` from the root. The PEP 517 backend uses the workspace lockfile. Test the installed wheel, not the source directory: `python docu-python/tests/check_wheel.py target/python-wheels win_amd64` (Linux CI uses `manylinux_2_28_x86_64`; macOS uses `'macosx_*_arm64'`). The wheel directory should contain only the artifact under test. Run `python -m mypy docu-python/python` to check annotations and the private extension stub.

## Releases

CI names each CLI archive `docu-v<version>-<rust-target>`, using the version reported by `docu --version`. Linux and macOS use `.tar.gz`; Windows uses `.zip`. For example: `docu-v0.1.0-aarch64-apple-darwin.tar.gz` and `docu-v0.1.0-x86_64-pc-windows-msvc.zip`. A release tag must match the CLI version in `docu/Cargo.toml`.

Tag the release commit (for example, `git tag v0.1.1`) and push that tag (`git push <remote> v0.1.1`). Once all CI checks pass, the tag run creates a draft with generated release notes and six assets: the three CLI archives and three CPython wheels tested on 3.11 and 3.15. Review the notes and assets under **Releases**, then select **Publish release**. CI never publishes a release or overwrites an existing draft. If an upload fails partway through, inspect the draft and attach any missing assets from that run before publishing. Wheel filenames retain their Python compatibility tags. Keep the versions in `docu/Cargo.toml` and `docu-python/Cargo.toml` in sync. CI does not publish to PyPI.

## Research and contribution policy

Use public format specifications, public research articles, and black-box observations of Office or comparison tools. Do not copy or inspect copyleft-protected competing implementation code, or decompile/disassemble proprietary implementations. Keep source citations near non-obvious parsing and semantic decisions.

Data imports, generated tables, and sample bodies have provenance and licensing questions of their own. Record the source, revision, license, and transformation; do not assume a Rust rewrite removes those obligations.

Synthetic tests must use inert payloads and reserved example values. When exact suspicious syntax is necessary, assemble it at runtime from harmless fragments to avoid shipping contiguous weaponized source literals. Never execute corpus macros or extracted commands. Office automation is for reviewed synthetic fixtures only.

AI-assisted changes follow the same rules. Authors are responsible for understanding the patch, checking its sources, and validating the result. Root and scoped AGENTS.md files carry repository rules; optional skills in `.agents/skills/` describe recurring investigation workflows. Agents without skill discovery should read those files directly.

## Before sending a change

- Keep the diff scoped and add a regression test for the observed mechanism.
- Explain behavior changes, evidence, and uncertainty. Review changed flags, warnings, traces, and extracted artifacts.
- Run the relevant checks above and report skipped profiles explicitly.
- Keep sample bodies and generated malware artifacts in `docu-set`, not this repository.
- Check new files for credentials, personal paths, temporary output, unlicensed imports, and unintended binaries.
- Update the existing guide or CLI help when the public behavior changes. Rust APIs and protobuf numbering are pre-1.0 and may change together.

Report bugs with the revision, platform, command, expected/actual result, and a minimal inert reproducer or sample hash. Do not upload malware or sensitive documents to public issues.
