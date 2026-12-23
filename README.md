# typst-blood

A full, byte-identical rewrite of the **[Typst](https://github.com/typst/typst)** typesetting engine (`v0.15.1`, pinned at `e58a63af0`) in the **[Blood](https://github.com/anomalyco/blood)** programming language (`v0.0.19`), driven by a Rust differential oracle across every compiler & rendering stage.

## Live Scoreboard

| Phase | Stage | Byte-Identical Pass | Status |
| :--- | :--- | ---: | :--- |
| **P0** | Scaffolding, Blood toolchain & Rust oracle | — | **Done** |
| **P1** | `syntax` (lexer, parser, green/red tree, spans, diagnostics) | **3,792 / 3,792 (100.00%)** | **Done** |
| **P1** | `ast` (typed AST + `Lines` conversions) | **3,792 / 3,792 (100.00%)** | **Done** |
| **P1** | `reparse` (incremental `Source::edit` / `replace`, 8 edits/case) | **3,792 / 3,792 (100.00%)** | **Done** |
| **P2** | `eval` (VM, closures, modules, `typst-library`) | **2,633 / 3,792 (69.44%)** | Hill-climbing |
| **P3** | `realize` (show/set rules, grouping, introspection) | **1,173 / 3,792 (30.93%)** | Hill-climbing |
| **P3** | `html` (HTML export & MathML) | **33 / 508 (6.50%)** | Hill-climbing |
| **P4** | `font` / `shape` / `break` (OpenType, shaping, UAX#14/#9) | Built (229 unit tests passing) | Wiring runner |
| **P4** | `svg` / `paged` / `pdf` / `render` | **6 / 2,299 (0.26%)** | Hill-climbing |
| **P4** | `wasm32-unknown-unknown` cdylib (`typst_blood.wasm`) | **4.0 MB raw / 1.32 MB gzip-9** | Built |

## Repository Layout

- `pkg/` — Blood workspace libraries mirroring Typst's crates (`unicode`, `syntax`, `eval`, `library`, `realize`, `html`, `font`, `shape`, `layout`, `svg`, `pdf`, `render`)
- `cli/` — `typst-blood` CLI and `wasm32-unknown-unknown` entrypoints
- `oracle/` — Rust differential oracle compiling directly against pinned upstream `typst` (`e58a63af0`)
- `tools/runner/` — Fast native Blood differential test runner
- `tools/classify.py` — Failure signature bucketing & unified diff tool
- `BLOOD_CHEATSHEET.md` — Battle-tested Blood v0.0.19 syntax & ownership reference
- `COMPILER_NOTES.md` — Log of Blood v0.0.19 compiler quirks & workarounds

## License & Attribution

Licensed under the **Apache License, Version 2.0** ([LICENSE](LICENSE)).

- Ported from [typst/typst](https://github.com/typst/typst) (Apache-2.0, commit `e58a63af09032a486b12241d08ebd04131483221`).
- Staged differential oracle architecture inspired by [moonbitlang/typst.mbt](https://github.com/moonbitlang/typst.mbt) (Apache-2.0).
