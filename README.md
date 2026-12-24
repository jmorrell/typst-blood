# typst-blood

A full, ownership-checked, zero-GC rewrite of the **[Typst](https://github.com/typst/typst)** typesetting engine (`v0.15.1`, pinned at [`e58a63af0`](UPSTREAM_PIN.txt)) in the **[Blood](https://github.com/anomalyco/blood)** programming language (`v0.0.19`), validated against a Rust differential oracle across **15 compiler, font, shaping, text-breaking, HTML/MathML, layout, SVG, raster render, PDF, PDF/UA tags, and frame stages** (**48,479** test cases).

> **276,095 LoC of pure Blood (`226` files)** · **18 workspace packages** · **268 / 268 unit tests passing** · **9 differential stages at 100.00% (including `pdftags` 133/133 and `math` 403/403)** · **Zero-import freestanding `wasm32-unknown-unknown` WebAssembly binary (`10.66 MiB` raw / `3.95 MiB` gzip-9 — 1.94× smaller gzip than Rust WASM and 1.28× smaller than MoonBit WasmGC)** · See **[REPORT.md](REPORT.md)** for full Round 4 engineering report and 3-way benchmarks.

## Live Differential Scoreboard

All numbers below are verified directly against the pinned Rust `typst 0.15.1` oracle (`e58a63af0`) by `./_build/runner <stage>` and `python3 tools/classify.py <stage>` with **zero crashes** and **zero skipped/missing cases**:

| Phase | Stage | Byte-Identical Pass | Pass Rate | Wall Time | Status |
| :--- | :--- | ---: | ---: | ---: | :--- |
| **P1** | `syntax` — lexer, parser, green/red tree, spans, diagnostics | **3,792 / 3,792** | **100.00%** | 1.91s | Complete |
| **P1** | `ast` — typed AST + `Lines` byte/UTF-16/line conversions | **3,792 / 3,792** | **100.00%** | 2.40s | Complete |
| **P1** | `reparse` — incremental `Source::edit` / `replace` (30,336 edits) | **3,792 / 3,792** | **100.00%** | 2.45s | Complete |
| **P2** | `eval` — VM, closures, modules, stdlib, CMYK ICC | **3,782 / 3,792** | **99.74%** | 12.53s | **100% non-plugin**\* |
| **P3** | `realize` — show/set rules, regex rules, grid validation, raw highlight | **3,785 / 3,792** | **99.82%** | 14.94s | Near-complete |
| **P3** | `html` — HTML5 + MathML + BibTeX/CSL + frames + base64 images | **508 / 508** | **100.00%** | 2.22s | Complete |
| **P4** | `font` — OpenType SFNT/glyf/CFF/CFF2/gvar/fvar/HVAR/MVAR/COLRv1 (85 faces) | **86 / 86** | **100.00%** | 13.68s | Complete |
| **P4** | `break` — UAX#14/29/9 Bidi + Hypher tries + ICU Thai LSTM | **12,734 / 12,734** | **100.00%** | 4.93s | Complete |
| **P4** | `shape` — OpenType GDEF/GSUB/GPOS shaping | **4,598 / 4,598** | **100.00%** | 0.60s | Complete |
| **P4** | `shape-hb` — HarfBuzz conformance shaping suite | **2,250 / 2,250** | **100.00%** | 0.21s | Complete |
| **P4** | `pdftags` — PDF/UA tagged structure trees | **133 / 133** | **100.00%** | 1.75s | **Complete** |
| **P4** | `pdf-semantic` — PDF 1.7 semantic extraction, vector SVG, annotations | **2,248 / 2,299** | **97.78%** | 19.79s | Round 4 (Wave 25) |
| **P4** | `render` — exact SHA-256 RGBA8 pixmap rasterization (incl. COLR/SVGinOT/WebP) | **2,243 / 2,299** | **97.56%** | 41.00s | Round 4 (Wave 25) |
| **P4** | `svg` — byte-identical vector SVG + glyph outline emission | **2,242 / 2,299** | **97.52%** | 28.64s | Round 4 (Wave 25) |
| **P4** | `paged` — `typst-frame-v1` IEEE-754 bit-exact frame dump | **1,200 / 2,299** | **52.20%** | 19.63s | Round 4 (Wave 25) |
| **Total** | **All 15 Differential Stages** | **47,185 / 48,479** | **97.33%** | **166.68s** | 0 crashes |

*\*All 10 remaining `eval` failures are `foundations/plugin.txt` cases requiring an embedded WebAssembly (`wasmi`) plugin VM. **3,782 / 3,782 (100.00%)** of all non-plugin Typst evaluation cases are byte-identical.*

Visual stage highlights by upstream directory: `math` **100.0%** (403/403 across `svg`, `render`, and `pdf-semantic`), `syntax` **100.0%** (13/13), `pdf` **100.0%** (11/11), `visualize` **98.3%** (230/234 — 100% of all non-PDF images, 70/70 gradients), `text` **99.4%** `render` (163/164) / **98.2%** `svg` & `pdf-semantic` (161/164), `styling` **98.9%** `render` & `pdf-semantic` (92/93), `layout` **97.5%** `pdf-semantic` (788/808 — 51/51 `page`, 45/45 `container`, 14/14 `bidi`, 16/16 `inline/text`), `model` **97.0%** `svg` (290/299 — 55/55 `list`, 100% `numbering`/`quote`/`ref`/`bibliography`/`link`), `pdftags` **100.0%** structure trees (133/133) & **96.6%** `pdf-semantic` visual cases (114/118).

### Native CLI & Freestanding WebAssembly (`wasm32-unknown-unknown`)

- **Native CLI (`_build/typst-blood`):** Compiles real multi-page `.typ` documents to **`.svg`**, **`.html`**, **`.pdf` (v1.7)**, and **`.png` (RGBA8)** in an **11.23 MiB** native arm64 binary — matching upstream Typst's exact page counts on `02-academic-paper` (11p), `03-magpie-anthology` (41p), and `04-stress-tables-math` (20p) with **`22–108 ms`** PDF export.
- **Freestanding WebAssembly (`_build/typst_blood.opt.wasm`):** `--target wasm32-unknown-unknown --emit cdylib` + `wasm-opt -Oz --enable-simd` produces **`10.66 MiB` raw / `3.95 MiB` gzip-9** with **`0` host imports** (`Imports: []`, **`5.4 ms`** V8 instantiation) — **1.94× smaller gzip than Rust WASM (7.67 MiB)** and **1.28× smaller gzip than MoonBit WasmGC (5.06 MiB)**. Verified live in Node.js v26/V8 compiling all 4 real multi-page corpus documents to **100% byte-identical** PDF & SVG outputs against the native arm64 CLI at **`1.03×–1.17×`** native speed.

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
./_build/runner pdftags
./_build/runner svg && python3 tools/classify.py svg 25
./_build/runner render && python3 tools/classify.py render 25
./_build/runner pdf-semantic && python3 tools/classify.py pdf-semantic 25
./_build/runner paged && python3 tools/classify.py paged 25
```

## Workspace Architecture (`276,095 LoC` across `226` files, 18 packages)

| Package | Files | Blood LoC | Responsibility |
| :--- | ---: | ---: | :--- |
| `pkg/layout` | 10 | 55,920 | Multi-page flow, balanced columns, floats, footnotes, grids/tables, inline shaping/wrapping, font book, full OpenType `MATH` layout (403/403), shapes/gradients/transforms |
| `pkg/library` | 25 | 42,291 | Standard library (144 elements, 301 functions, 39 types, codex symbols, CMYK ICC A2B0 LUT, `calc`, `str`, `array`/`dict`, `color`/`gradient`/`tiling`, JSON/TOML/YAML/CSV/XML/CBOR, 114 typed HTML tags) |
| `pkg/shape` | 32 | 28,216 | 100% HarfBuzz-conformant OpenType GDEF/GSUB/GPOS shaping (Latin, Arabic, Indic, Hangul, Khmer, Myanmar, USE, Hebrew, Thai) + Unicode normalization |
| `pkg/render` | 21 | 23,750 | Exact tiny-skia-compatible RGBA8 Bezier/hairline/gradient/tiling/glyph rasterizer, pure-Blood PNG/JPEG/GIF/WebP/SVG/COLR/SVGinOT decoders & DEFLATE/PNG encoder |
| `pkg/pdf` | 6 | 20,682 | Fast multi-page PDF 1.7 exporter, **100% byte-identical PDF/UA tagged structure trees (133/133)**, outlines/destinations/links, indexed PNG/GIF/WebP & vector SVG-to-PDF rendering |
| `pkg/realize` | 13 | 16,584 | Show/set realization, regex/text show rules with revocation chains, grid validation, outlines, citations, footnotes, cross-wrapper space collapse, Typst raw highlighting |
| `pkg/html` | 12 | 14,967 | 100% byte-identical HTML5 DOM/encoder, full MathML IR, footnotes, tables, BibTeX/CSL citations, base64 images, inline SVG frames |
| `tools/runner` | 16 | 13,622 | Native Blood 15-stage differential test runner + test prelude & asset preloader |
| `pkg/textbreak` | 14 | 12,828 | 100% byte-identical UAX#14 line breaking, UAX#9 BiDi, UAX#29 word breaking, Hypher hyphenation tries, ICU4X Thai LSTM segmenter |
| `pkg/syntax` | 17 | 12,792 | 100% byte-identical lexer, parser, green/red syntax tree, spans, `Lines`, typed AST, incremental reparser, highlighter |
| `pkg/otf` | 20 | 12,487 | 100% byte-identical SFNT, `cmap`, `glyf`, `CFF`, `CFF2`, `fvar`/`avar`/`gvar`/`HVAR`/`VVAR`/`MVAR`, `COLR` v0/v1, `MATH`, bitmap & SVGinOT fonts |
| `pkg/eval` | 16 | 9,091 | 100% non-plugin VM, scopes, closures, modules/imports, rules, context & introspection builtins, math evaluation |
| `pkg/svg` | 7 | 7,457 | Byte-identical SVG path, paint/gradient/tiling, pure-Blood `usvg`/`kurbo` SVG-in-OT normalizer, O(1) `<defs>` glyph outline deduplication & fast merged-page export |
| `pkg/unicode` | 4 | 2,452 | Generated Unicode property tables & full UAX#29 grapheme segmentation |
| `pkg/utils` | 6 | 1,213 | Scalar math, rounding, SipHash-1-3, bitsets, formatting |
| `cli` | 2 | 742 | `typst-blood` CLI (`compile`, `parse`, `eval`, `--ppi`, `--root`, `--font-path`, `--version`) |
| `pkg/frame` | 2 | 642 | `Frame`, `FrameItem`, `PagedDocument`, `Transform`, `Curve`, `Shape`, `TextItem` |
| `pkg/wasm` | 2 | 356 | Freestanding `wasm32-unknown-unknown` `@export` entrypoints (with packed fonts & assets) |

## Documentation

- [REPORT.md](REPORT.md) — Detailed Round 4 engineering report, wave-by-wave progression (Waves 1–25), 3-way Rust vs MoonBit vs Blood Workers/Wasm32 benchmarks, and remaining roadmap
- [BLOOD_CHEATSHEET.md](BLOOD_CHEATSHEET.md) — Battle-tested Blood `v0.0.19` syntax & ownership guide
- [COMPILER_NOTES.md](COMPILER_NOTES.md) — Blood `v0.0.19` compiler, ownership-checker, clone-elimination, and `wasm32-unknown-unknown` notes
- [UPSTREAM_PIN.txt](UPSTREAM_PIN.txt) — Exact pinned upstream `typst/typst` revision (`e58a63af09032a486b12241d08ebd04131483221`)

## License & Attribution

Licensed under the **Apache License, Version 2.0** ([LICENSE](LICENSE)).

- Ported directly from [typst/typst](https://github.com/typst/typst) (Apache-2.0, `v0.15.1`, commit `e58a63af09032a486b12241d08ebd04131483221`).
- Staged differential oracle architecture inspired by [moonbitlang/typst.mbt](https://github.com/moonbitlang/typst.mbt) (Apache-2.0).
