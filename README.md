# typst-blood

A full, ownership-checked, zero-GC rewrite of the **[Typst](https://github.com/typst/typst)** typesetting engine (`v0.15.1`, pinned at [`e58a63af0`](UPSTREAM_PIN.txt)) in the **[Blood](https://github.com/anomalyco/blood)** programming language (`v0.0.19`), validated against a Rust differential oracle across **15 compiler, font, shaping, text-breaking, HTML/MathML, layout, SVG, raster render, PDF, PDF/UA tags, and frame stages** (**48,479** test cases).

> **247,034 LoC of pure Blood (`221` files)** · **18 workspace packages** · **261 / 261 unit tests passing** · **Zero-import freestanding `wasm32-unknown-unknown` WebAssembly binary (`9.57 MiB` raw / `3.54 MiB` gzip-9 — smaller than both Rust WASM and MoonBit WasmGC)** · See **[REPORT.md](REPORT.md)** for full Round 3 engineering report and 3-way benchmarks.

## Live Differential Scoreboard

All numbers below are verified directly against the pinned Rust `typst 0.15.1` oracle (`e58a63af0`) by `./_build/runner <stage>` and `python3 tools/classify.py <stage>` with **zero crashes** and **zero skipped/missing cases**:

| Phase | Stage | Byte-Identical Pass | Pass Rate | Wall Time | Status |
| :--- | :--- | ---: | ---: | ---: | :--- |
| **P1** | `syntax` — lexer, parser, green/red tree, spans, diagnostics | **3,792 / 3,792** | **100.00%** | 1.60s | Complete |
| **P1** | `ast` — typed AST + `Lines` byte/UTF-16/line conversions | **3,792 / 3,792** | **100.00%** | 1.82s | Complete |
| **P1** | `reparse` — incremental `Source::edit` / `replace` (30,336 edits) | **3,792 / 3,792** | **100.00%** | 2.38s | Complete |
| **P2** | `eval` — VM, closures, modules, stdlib, CMYK ICC | **3,782 / 3,792** | **99.74%** | 12.94s | **100% non-plugin**\* |
| **P3** | `realize` — show/set rules, regex rules, grid validation, raw highlight | **3,784 / 3,792** | **99.79%** | 16.06s | Near-complete |
| **P3** | `html` — HTML5 + MathML + BibTeX/CSL + frames + base64 images | **508 / 508** | **100.00%** | 2.06s | Complete |
| **P4** | `font` — OpenType SFNT/glyf/CFF/CFF2/gvar/fvar/HVAR/MVAR/COLRv1 (85 faces) | **86 / 86** | **100.00%** | 13.82s | Complete |
| **P4** | `break` — UAX#14/29/9 Bidi + Hypher tries + ICU Thai LSTM | **12,734 / 12,734** | **100.00%** | 5.04s | Complete |
| **P4** | `shape` — OpenType GDEF/GSUB/GPOS shaping | **4,598 / 4,598** | **100.00%** | 0.60s | Complete |
| **P4** | `shape-hb` — HarfBuzz conformance shaping suite | **2,250 / 2,250** | **100.00%** | 0.36s | Complete |
| **P4** | `render` — exact SHA-256 RGBA8 pixmap rasterization (incl. COLR/SVGinOT) | **1,948 / 2,299** | **84.73%** | 40.12s | Round 3 (Wave 14) |
| **P4** | `pdf-semantic` — PDF 1.7 semantic extraction, vector SVG, annotations | **1,943 / 2,299** | **84.52%** | 18.86s | Round 3 (Wave 14) |
| **P4** | `svg` — byte-identical vector SVG + glyph outline emission | **1,920 / 2,299** | **83.51%** | 27.70s | Round 3 (Wave 14) |
| **P4** | `pdftags` — PDF/UA tagged structure trees | **104 / 133** | **78.20%** | 1.83s | Round 3 (Wave 14) |
| **P4** | `paged` — `typst-frame-v1` IEEE-754 bit-exact frame dump | **783 / 2,299** | **34.06%** | 18.48s | Round 3 (Wave 14) |
| **Total** | **All 15 Differential Stages** | **45,816 / 48,479** | **94.51%** | **163.67s** | 0 crashes |

*\*All 10 remaining `eval` failures are `foundations/plugin.txt` cases requiring an embedded WebAssembly (`wasmi`) plugin VM. **3,782 / 3,782 (100.00%)** of all non-plugin Typst evaluation cases are byte-identical.*

SVG highlights by category: `math` **95.3%** (384/403), `visualize` **90.2%** (211/234), `foundations` **91.9%** (34/37), `layout` **83.9%** (678/808), `text/deco` **100%** (12/12), `model/divider` **100%** (6/6), `text/lang` **100%** (7/7).

### Native CLI & Freestanding WebAssembly (`wasm32-unknown-unknown`)

- **Native CLI (`_build/typst-blood`):** Compiles real multi-page `.typ` documents to **`.svg`**, **`.html`**, **`.pdf` (v1.7)**, and **`.png` (RGBA8)** in a **10.09 MiB** native arm64 binary (e.g., 11-page `01-magazine-essay` PDF in **`1.99s`** with `19ms` PDF export; 42-page `03-magpie-anthology` PDF in `25.9s` with `53ms` PDF export).
- **Freestanding WebAssembly (`_build/typst_blood.opt.wasm`):** `--target wasm32-unknown-unknown --emit cdylib` + `wasm-opt -Oz --enable-simd` produces **`9.57 MiB` raw / `3.54 MiB` gzip-9** with **`0` host imports** (`Imports: []`, `4.8 ms` V8 instantiation) — **2.17× smaller gzip than Rust WASM (7.67 MiB)** and **1.43× smaller gzip than MoonBit WasmGC (5.06 MiB)**. Verified live in Node.js v26/V8 compiling all 4 real multi-page corpus documents to byte-identical PDF & SVG outputs against the native arm64 CLI (`01-magazine-essay` PDF in `2.10s` warm, `1.06×` native speed).

## Quickstart

### Prerequisites
- [Blood `v0.0.19`](https://github.com/anomalyco/blood) (`blood --version`)
- Optional for `wasm32`: `lld` (`wasm-ld` via `brew install lld`) and Binaryen (`wasm-opt`)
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

wasm-opt -Oz --enable-simd --enable-bulk-memory --enable-sign-ext \
  --enable-mutable-globals --enable-nontrapping-float-to-int \
  _build/typst_blood.wasm -o _build/typst_blood.opt.wasm
```

*(Note: for deep multi-page documents in `wasm32`, pass `-z stack-size=16777216` to `wasm-ld` to override Blood's 1 MiB default shadow stack; see [COMPILER_NOTES.md](COMPILER_NOTES.md).)*

### Run the Differential Test Runner
```sh
blood build runner.main -o _build/runner
./_build/runner eval && python3 tools/classify.py eval 30
./_build/runner realize && python3 tools/classify.py realize 30
./_build/runner html && python3 tools/classify.py html 30
./_build/runner font
./_build/runner break
./_build/runner shape
./_build/runner shape-hb
./_build/runner svg && python3 tools/classify.py svg 25
./_build/runner render && python3 tools/classify.py render 25
./_build/runner pdf-semantic && python3 tools/classify.py pdf-semantic 25
./_build/runner pdftags && python3 tools/classify.py pdftags 25
./_build/runner paged && python3 tools/classify.py paged 25
```

## Workspace Architecture (`247,034 LoC` across `221` files, 18 packages)

| Package | Files | Blood LoC | Responsibility |
| :--- | ---: | ---: | :--- |
| `pkg/layout` | 10 | 44,819 | Multi-page flow, balanced columns, floats, footnotes, grids/tables, inline shaping/wrapping, font book, full OpenType `MATH` layout, shapes/gradients/transforms |
| `pkg/library` | 25 | 42,211 | Standard library (144 elements, 301 functions, 39 types, codex symbols, CMYK ICC A2B0 LUT, `calc`, `str`, `array`/`dict`, `color`/`gradient`/`tiling`, JSON/TOML/YAML/CSV/XML/CBOR, 114 typed HTML tags) |
| `pkg/shape` | 32 | 28,216 | 100% HarfBuzz-conformant OpenType GDEF/GSUB/GPOS shaping (Latin, Arabic, Indic, Hangul, Khmer, Myanmar, USE, Hebrew, Thai) + Unicode normalization |
| `pkg/render` | 19 | 18,639 | Exact tiny-skia-compatible RGBA8 Bezier/hairline/gradient/tiling/glyph rasterizer, PNG/JPEG/GIF/SVG/COLR/SVGinOT decoders & DEFLATE/PNG encoder |
| `pkg/pdf` | 5 | 15,116 | Fast multi-page PDF 1.7 exporter, PDF/UA tagged structure trees, outlines/destinations/links, raster & pure-Blood vector SVG-to-PDF rendering |
| `pkg/html` | 12 | 14,967 | 100% byte-identical HTML5 DOM/encoder, full MathML IR, footnotes, tables, BibTeX/CSL citations, base64 images, inline SVG frames |
| `pkg/realize` | 13 | 14,068 | Show/set realization, regex/text show rules with revocation chains, grid validation, outlines, citations, footnotes, Typst raw highlighting |
| `tools/runner` | 16 | 13,069 | Native Blood 15-stage differential test runner + test prelude |
| `pkg/textbreak` | 14 | 12,828 | 100% byte-identical UAX#14 line breaking, UAX#9 BiDi, UAX#29 word breaking, Hypher hyphenation tries, ICU4X Thai LSTM segmenter |
| `pkg/syntax` | 17 | 12,792 | 100% byte-identical lexer, parser, green/red syntax tree, spans, `Lines`, typed AST, incremental reparser, highlighter |
| `pkg/otf` | 20 | 12,414 | 100% byte-identical SFNT, `cmap`, `glyf`, `CFF`, `CFF2`, `fvar`/`avar`/`gvar`/`HVAR`/`VVAR`/`MVAR`, `COLR` v0/v1, `MATH`, bitmap & SVGinOT fonts |
| `pkg/eval` | 16 | 9,039 | 100% non-plugin VM, scopes, closures, modules/imports, rules, context & introspection builtins, math evaluation |
| `pkg/svg` | 5 | 3,462 | Byte-identical SVG path, paint/gradient/tiling, O(1) `<defs>` glyph outline deduplication & fast merged-page export |
| `pkg/unicode` | 4 | 2,452 | Generated Unicode property tables & full UAX#29 grapheme segmentation |
| `pkg/utils` | 6 | 1,213 | Scalar math, rounding, SipHash-1-3, bitsets, formatting |
| `cli` | 2 | 742 | `typst-blood` CLI (`compile`, `parse`, `eval`, `--ppi`, `--root`, `--font-path`, `--version`) |
| `pkg/frame` | 2 | 628 | `Frame`, `FrameItem`, `PagedDocument`, `Transform`, `Curve`, `Shape`, `TextItem` |
| `pkg/wasm` | 2 | 356 | Freestanding `wasm32-unknown-unknown` `@export` entrypoints (with packed fonts & assets) |

## Documentation

- [REPORT.md](REPORT.md) — Detailed Round 3 engineering report, wave-by-wave progression, 3-way Rust vs MoonBit vs Blood Workers/Wasm32 benchmarks, and remaining roadmap
- [BLOOD_CHEATSHEET.md](BLOOD_CHEATSHEET.md) — Battle-tested Blood `v0.0.19` syntax & ownership guide
- [COMPILER_NOTES.md](COMPILER_NOTES.md) — Blood `v0.0.19` compiler, ownership-checker, clone-elimination, and `wasm32-unknown-unknown` notes
- [UPSTREAM_PIN.txt](UPSTREAM_PIN.txt) — Exact pinned upstream `typst/typst` revision (`e58a63af09032a486b12241d08ebd04131483221`)

## License & Attribution

Licensed under the **Apache License, Version 2.0** ([LICENSE](LICENSE)).

- Ported directly from [typst/typst](https://github.com/typst/typst) (Apache-2.0, `v0.15.1`, commit `e58a63af09032a486b12241d08ebd04131483221`).
- Staged differential oracle architecture inspired by [moonbitlang/typst.mbt](https://github.com/moonbitlang/typst.mbt) (Apache-2.0).
