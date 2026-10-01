---
name: excel-function-aliases
description: Maintain localized Excel function-name mappings in xlm-macro using Microsoft documentation. Use when adding languages, correcting aliases, or investigating localized-name resolution and ambiguous translations.
---

# Maintain Excel function aliases

Work on `xlm-macro/src/function_aliases_data.rs`, its lookup in `function_aliases.rs`, and normalization in `semantics.rs`. Paths in this skill are relative to the repository root. Read `xlm-macro/AGENTS.md` first.

## Sources

The table was independently collected from Microsoft Support documentation on 2026-10-04. The previous LibreOffice-derived table was used only afterward to compare coverage, not as input. Keep only function identifiers, language tags, and source paths, not documentation prose or translation catalogs. One-off collection scripts and downloaded pages stay outside the repository; automated collection must not be described as manual authorship.

- Start with Microsoft's [English alphabetical index](https://support.microsoft.com/en-us/excel/excel-functions-alphabetical) or [category index](https://support.microsoft.com/en-us/excel/excel-functions-by-category). Match localized and English names by their linked function article, never by row order or guessed translations.
- Consult localized category references and individual function pages. A `// MS: excel/functions/sqrtpi-function` source path opens under `https://support.microsoft.com/<locale>/`, for example the [Finnish SQRTPI page](https://support.microsoft.com/fi-fi/excel/functions/sqrtpi-function).
- When headings or index labels disagree, check syntax and formula examples. The Finnish index labels `ROUND` as `KIERROS`, but its [syntax](https://support.microsoft.com/fi-fi/excel/functions/round-function) uses `PYÖRISTÄ`. Do not accept a disputed alias from a heading alone.
- If documentation remains contradictory, leave the mapping unresolved or use an explicitly authorized, reviewed synthetic Excel fixture. Missing pages do not prove an alias invalid; do not fill gaps from third-party translation catalogs.

Existing language tags map to these documentation locales:

| Table tag | Microsoft locale |
| --- | --- |
| `cs` | `cs-cz` |
| `da` | `da-dk` |
| `de` | `de-de` |
| `es` | `es-es` |
| `fi` | `fi-fi` |
| `fr` | `fr-fr` |
| `hu` | `hu-hu` |
| `it` | `it-it` |
| `nb` | `nb-no` |
| `nl` | `nl-nl` |
| `pl` | `pl-pl` |
| `pt` | `pt-pt` |
| `pt-BR` | `pt-br` |
| `ru` | `ru-ru` |
| `sv` | `sv-se` |
| `tr` | `tr-tr` |

This is not complete language/version coverage or a table validated exhaustively in native Excel. Add locales only with evidence; an omitted locale does not mean Microsoft lacks it.

## Edit and verify

1. Keep a Microsoft article path beside every entry. Uppercase identifiers without losing accents, sort unique rows by `(localized, canonical)`, and keep language tags sorted and unique. Extend the locale mapping above when adding a language.
2. Preserve compatibility-function identity: French `LOI.BETA` maps to `BETADIST`, while `LOI.BETA.N` maps to `BETA.DIST`. Runtime-specific English aliases apply after localization; do not encode those shortcuts into the data table.
3. Preserve English-name priority and exclude aliases that collide with English function identifiers. Retain documented cross-language ambiguities without choosing a winner: the resolver has no requested locale and must return unresolved for conflicting canonical names.
4. Add regression coverage in `function_aliases.rs` and/or `semantics_tests.rs` for changed names, Unicode/case behavior, ambiguity, or normalization as applicable. Run `cargo test -p xlm-macro --lib --locked` and `cargo fmt --all -- --check` from the repository root.
5. If emulation results change, run the relevant generated/corpus profile from `CONTRIBUTING.md` and review the output differences. Report unsupported or disputed names instead of claiming complete translation coverage.
