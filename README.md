# typst-blood

A full, ownership-checked, zero-GC rewrite of the **[Typst](https://github.com/typst/typst)** typesetting engine (`v0.15.1`, pinned at [`e58a63af0`](UPSTREAM_PIN.txt)) in the **[Blood](https://github.com/anomalyco/blood)** programming language (`v0.0.19`), driven by a Rust differential oracle across **15 compiler, font, shaping, text-breaking, HTML/MathML, layout, SVG, raster render, PDF, and frame stages**.

> **Pure Blood engine** · **18 workspace packages** · **261 / 261 unit tests passing** · **Zero-import freestanding `wasm32-unknown-unknown` WebAssembly binary** · See **[REPORT.md](REPORT.md)** for full engineering analysis and benchmarks.

## Live Differential Scoreboard

All numbers below are verified directly against the pinned Rust `typst 0.15.1` oracle (`e58a63af0`) by `./_build/runner <stage>` and `python3 tools/classify.py <stage>` with **zero crashes** and **zero skipped/missing cases**:

| Phase | Stage | Byte-Identical Pass | Pass Rate | Status |
| :--- | :--- | ---: | ---: | :--- |
| **P1** | `syntax` — lexer, parser, green/red tree, spans, diagnostics | **3,792 / 3,792** | **100.00%** | Complete |
| **P1** | `ast` — typed AST + `Lines` byte/UTF-16/line conversions | **3,792 / 3,792** | **100.00%** | Complete |
| **P1** | `reparse` — incremental `Source::edit` / `replace` (30,336 edits) | **3,792 / 3,792** | **100.00%** | Complete |
| **P2** | `eval` — VM, closures, modules, stdlib, CMYK ICC | **3,782 / 3,792** | **99.74%** | **100% non-plugin**\* |
| **P3** | `realize` — show/set rules, regex rules, grid validation, raw highlight | **3,784 / 3,792** | **99.79%** | Near-complete |
| **P3** | `html` — HTML5 + MathML + BibTeX/CSL + frames + base64 images | **508 / 508** | **100.00%** | Complete |
| **P4** | `font` — OpenType SFNT/glyf/CFF/CFF2/gvar/fvar/HVAR/MVAR/COLRv1 (85 faces) | **86 / 86** | **100.00%** | Complete |
| **P4** | `break` — UAX#14/29/9 Bidi + Hypher tries + ICU Thai LSTM | **12,734 / 12,734** | **100.00%** | Complete |
| **P4** | `shape` — OpenType GDEF/GSUB/GPOS shaping | **4,598 / 4,598** | **100.00%** | Complete |
| **P4** | `shape-hb` — HarfBuzz conformance shaping suite | **2,250 / 2,250** | **100.00%** | Complete |
| **P4** | `svg` — byte-identical vector SVG + glyph outline emission | **1,910 / 2,299** | **83.08%** | Active climb (Wave 13) |
| **P4** | `render` — exact SHA-256 RGBA8 pixmap rasterization | **1,922 / 2,299** | **83.60%** | Active climb (Wave 13) |
| **P4** | `pdf-semantic` — PDF 1.7 semantic extraction & annotations | **1,928 / 2,299** | **83.86%** | Active climb (Wave 13) |
| **P4** | `pdftags` — PDF/UA tagged structure trees | **103 / 133** | **77.44%** | Active climb (Wave 13) |
| **P4** | `paged` — `typst-frame-v1` IEEE-754 bit-exact frame dump | **698 / 2,299** | **30.36%** | Active climb (Wave 13) |

*\*All 10 remaining `eval` failures are `foundations/plugin.txt` cases requiring an embedded WebAssembly (`wasmi`) plugin VM. **3,782 / 3,782 (100.00%)** of all non-plugin Typst evaluation cases are byte-identical.*

### Additional P4 Artifacts

- **Native CLI (`_build/typst-blood`):** Compiles `.typ` documents to **`.svg`**, **`.html`**, **`.pdf` (v1.7)**, and **`.png` (RGBA8)** with bundled OpenType fonts (`5.96 MB` arm64 binary, builds in `4.29s`).
- **Freestanding WebAssembly (`_build/typst_blood.wasm`):** `--target wasm32-unknown-unknown --emit cdylib` (`6.45 MB` raw / **`2.03 MiB` gzip-9**, builds in `5.48s`, **0 host imports**), verified executing live in JavaScriptCore (`typst_render_svg`, `typst_render_html`, `typst_render_pdf`, `typst_eval_repr`).

## Quickstart

### Prerequisites
- [Blood `v0.0.19`](https://github.com/anomalyco/blood) (`blood --version`)
- Optional for `wasm32`: `lld` (`wasm-ld` via `brew install lld`)
- Optional for differential oracle goldens: Rust toolchain + shallow clone of `typst/typst` at `e58a63af0` in `.upstream/typst`

### Check, Test & Build CLI
```sh
blood check
blood test
mkdir -p _build
blood build cli.main -o _build/typst-blood

# Compile a Typst document to SVG, HTML, PDF, or PNG
./_build/typst-blood compile doc.typ doc.svg
./_build/typst-blood compile doc.typ doc.html
./_build/typst-blood compile doc.typ doc.pdf
./_build/typst-blood compile doc.typ doc.png --ppi 144
```

### Build Freestanding `wasm32-unknown-unknown` cdylib
```sh
BLOOD_WASM_LD=/opt/homebrew/opt/lld/bin/wasm-ld \
  blood build wasm.root --emit cdylib --target wasm32-unknown-unknown \
  -o _build/typst_blood.wasm
```

### Run the Differential Test Runner
```sh
blood build runner.main -o _build/runner
./_build/runner eval && python3 tools/classify.py eval 30
./_build/runner realize && python3 tools/classify.py realize 30
./_build/runner html && python3 tools/classify.py html 30
./_build/runner font
./_build/runner break
./_build/runner svg && python3 tools/classify.py svg 25
./_build/runner paged && python3 tools/classify.py paged 25
```

## Workspace Architecture (`145,060 LoC` across 18 packages)

| Package | Files | Blood LoC | Responsibility |
| :--- | ---: | ---: | :--- |
| `pkg/unicode` | 4 | 2,452 | Unicode property tables & full UAX#29 grapheme segmentation |
| `pkg/syntax` | 17 | 12,792 | Lexer, parser, green/red syntax tree, spans, `Lines`, typed AST, incremental reparser, highlighter |
| `pkg/utils` | 6 | 1,213 | Scalar math, rounding, SipHash-1-3, bitsets, formatting |
| `pkg/library` | 23 | 40,559 | Standard library (144 elements, 301 functions, 39 types, codex symbols, CMYK ICC A2B0 LUT, `calc`, `str`, `array`/`dict`, `color`/`gradient`/`tiling`, JSON/TOML/YAML/CSV/XML/CBOR, 114 typed HTML tags) |
| `pkg/eval` | 16 | 8,141 | Virtual machine, scopes, closures, modules/imports, show/set rules, context builtins, math evaluation |
| `pkg/realize` | 9 | 6,893 | Show/set realization, regex/text show rules with revocation links, grid/table validation, Typst raw highlighting |
| `pkg/html` | 12 | 14,575 | HTML5 DOM/encoder, full MathML IR & emitter, footnotes, tables, BibTeX/CSL citations, base64 images, inline SVG frames |
| `pkg/otf` | 20 | 12,414 | OpenType SFNT, `cmap`, `glyf`, `CFF`, `CFF2`, `fvar`/`avar`/`gvar`/`HVAR`/`VVAR`/`MVAR`, `COLR` v0/v1, `MATH`, bitmap fonts |
| `pkg/shape` | 8 | 6,242 | OpenType GDEF/GSUB/GPOS shaping engine + Unicode normalization |
| `pkg/textbreak` | 14 | 12,503 | UAX#14 line breaking, UAX#9 BiDi, UAX#29 word breaking, Hypher hyphenation tries, ICU4X Thai LSTM segmenter |
| `pkg/frame` | 2 | 571 | `Frame`, `FrameItem`, `PagedDocument`, `Transform`, `Curve`, `Shape`, `TextItem` |
| `pkg/layout` | 9 | 12,671 | Multi-page flow, balanced columns, floats, grids/tables, inline text & font book, math layout, shapes |
| `pkg/svg` | 5 | 1,613 | Byte-identical SVG path, paint/gradient/tiling, `<defs>` glyph outline deduplication & merged-page export |
| `pkg/pdf` | 3 | 1,057 | Multi-page PDF 1.7 writer (vector glyph outlines, curves, strokes, fills, clips, metadata) |
| `pkg/render` | 4 | 1,171 | RGBA8 vector/glyph rasterizer + DEFLATE/PNG encoder |
| `pkg/wasm` | 2 | 160 | Freestanding `wasm32-unknown-unknown` `@export` entrypoints |
| `cli` | 2 | 530 | `typst-blood` CLI (`compile`, `parse`, `eval`, `--ppi`, `--font-path`, `--version`) |
| `tools/runner` | 13 | 9,503 | Native Blood 10-stage differential test runner |

## Documentation

- [REPORT.md](REPORT.md) — Detailed engineering report, hill-climb progression, Rust vs MoonBit vs Blood comparison, and remaining P4 roadmap
- [BLOOD_CHEATSHEET.md](BLOOD_CHEATSHEET.md) — Battle-tested Blood `v0.0.19` syntax & ownership guide
- [COMPILER_NOTES.md](COMPILER_NOTES.md) — Blood `v0.0.19` compiler, ownership-checker, and wasm32 notes
- [UPSTREAM_PIN.txt](UPSTREAM_PIN.txt) — Exact pinned upstream `typst/typst` revision (`e58a63af09032a486b12241d08ebd04131483221`)

## License & Attribution

Licensed under the **Apache License, Version 2.0** ([LICENSE](LICENSE)).

- Ported directly from [typst/typst](https://github.com/typst/typst) (Apache-2.0, `v0.15.1`, commit `e58a63af09032a486b12241d08ebd04131483221`).
- Staged differential oracle architecture inspired by [moonbitlang/typst.mbt](https://github.com/moonbitlang/typst.mbt) (Apache-2.0).
