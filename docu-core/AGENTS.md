# Document parsing

- This crate owns format detection, containers, extraction, crypto primitives, and shared Office structures. Keep macro execution and suite output policy outside it.
- Cite the public specification for offsets, record IDs, and lengths where one exists. For undocumented layouts, test the observed structure; follow the root comment rule for exceptions. Bound lengths, recursion, and allocation; test truncated and malformed inputs as well as valid records.
- Tolerant parsing must expose recovery evidence. A short or damaged signature must not silently produce the same confidence as a canonical header. Keep strict-mode coverage for fallback paths.
- Scope is Office documents and explicitly supported related containers/shortcuts. Generic HTML, image decoders, and unrelated Windows formats are not new analysis targets without a scope decision.
- Each CVE detector belongs in its own focused source, or a small shared family with the same parsing basis. Co-locate detector tests. Exact CVE labels require structural evidence of that vulnerability, not a class name, malformed object, or external verdict alone. Keep vulnerability references by the detector; case references explain sample provenance.
- Internal VBA caches are version-dependent. Do not invent version ranges or identifier mappings from neighboring values; require observed fixtures and preserve unknown values when evidence is missing.
