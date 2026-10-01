---
name: macro-semantics
description: Investigate and change XLM, source-VBA, or compiled-VBA semantics using specifications, deterministic traces, and safe synthetic Office fixtures. Use for runtime regressions, uncertain coercion or control flow, and new opcode or handler behavior.
---

# Prove the behavior before broadening it

1. Read the owning crate's AGENTS.md and test guide. State the failing observable result and which layer should own the fix.
2. Find the first divergent value or control-flow decision. For environment-dependent XLM behavior, use the companion `inspect_case --trace-environment` option. Distinguish parsing, binding, host-input preparation, and evaluation failures.
3. Check public specifications and observable Office behavior. Record what is documented, what is tolerated malformed input, and what remains unknown. Use other tools only as black boxes; do not inspect their protected implementation code.
4. Build the smallest safe fixture that distinguishes the hypotheses. Use inert strings and success/fail flags. Keep Office-executable fixtures separate from emulator-only host effects. Real Office validation requires explicit authorization and reviewed generated inputs, never malware.
5. Implement at the owning layer, keep strict checks enabled, and add a regression test. Use deterministic environment overrides rather than sample-shaped hardcoded values.
6. Run targeted checks, then the relevant generated/corpus profile from CONTRIBUTING.md. Review affected structure, diagnostics, isolated traces, and unified output. Do not regenerate references until the changed behavior is explained.
7. Finish with the evidence, tests run, and remaining uncertainty. Missing version/layout evidence is a reason to keep a value unresolved, not to extend a mapping speculatively.
