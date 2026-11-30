# Python bindings

Keep container parsing and simulation in the owning Rust crates. Bind the structured model; do not invoke CLI binaries, parse their text output, or infer missing names, arguments or findings in Python. Use owned inputs or immutable bytes when detaching from the interpreter.

Update the Python signature or extension stub, docstring, capability table and installed-wheel test together. Use inert, self-contained inputs in CI. Do not ship corpus data, automatically save extracted objects, or put live IOCs in examples.

Build from the root pyproject.toml. Test the exact abi3 wheel in a fresh environment outside the source tree and keep the three release assets separate from the CLI archives. A wheel build is not a PyPI publication.
