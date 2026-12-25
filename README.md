# typst-blood

A full, ownership-checked, zero-GC rewrite of the **[Typst](https://github.com/typst/typst)** typesetting engine (`v0.15.1`, pinned at [`e58a63af0`](UPSTREAM_PIN.txt)) in the **[Blood](https://github.com/anomalyco/blood)** programming language (`v0.0.19`), validated against a Rust differential oracle across **15 compiler, font, shaping, text-breaking, HTML/MathML, layout, SVG, raster render, PDF, PDF/UA tags, and frame stages** (**48,479** test cases) plus a **4-document, 83-page real-world typesetting corpus**.

> **297,004 LoC of pure Blood (`230` files)** · **18 workspace packages** · **297 / 297 unit tests passing** · **9 differential stages at 100.00%** · **`pdf-semantic` 99.65% / `svg` 99.52% / `render` 99.30%** (only **2** non-PDF-image all-3 failures left across 2,299 tests) · **4 / 4 real-world corpus SVGs (`83 / 83` pages, `32,600,596` bytes) 100% byte-for-byte SHA-256 identical to upstream Rust `typst 0.15.1`** · **Pure-Blood TrueType + CFF1 PDF font subsetting (5.8×–14.5× smaller PDFs, smaller than Rust on `02-academic-paper.pdf`)** · **Zero-import freestanding `wasm32-unknown-unknown` binary (`11.31 MiB` raw / `4.19 MiB` gzip-9 — 1.83× smaller gzip than Rust WASM and 1.21× smaller than MoonBit WasmGC)** · See **[REPORT.md](REPORT.md)** for full Round 5 engineering report and 3-way benchmarks.

## Live Differential Scoreboard

All numbers below are verified directly against the pinned Rust `typst 0.15.1` oracle (`e58a63af0`) by `./_build/runner <stage>` and `python3 tools/classify.py <stage>` with **zero crashes** and **zero skipped/missing cases**:

| Phase | Stage | Byte-Identical Pass | Pass Rate | Wall Time | Status |
| :--- | :--- | ---: | ---: | ---: | :--- |
| **P1** | `syntax` — lexer, parser, green/red tree, spans, diagnostics | **3,792 / 3,792** | **100.00%** | 2.36s | Complete |
| **P1** | `ast` — typed AST + `Lines` byte/UTF-16/line conversions | **3,792 / 3,792** | **100.00%** | 2.48s | Complete |
| **P1** | `reparse` — incremental `Source::edit` / `replace` (30,336 edits) | **3,792 / 3,792** | **100.00%** | 2.52s | Complete |
| **P2** | `eval` — VM, closures, modules, stdlib, CMYK ICC | **3,782 / 3,792** | **99.74%** | 6.58s | **100% non-plugin**\* |
| **P3** | `realize` — show/set rules, regex rules, grid validation, raw highlight | **3,785 / 3,792** | **99.82%** | 8.84s | Near-complete |
| **P3** | `html` — HTML5 + MathML + BibTeX/CSL + frames + base64 images | **508 / 508** | **100.00%** | 1.76s | Complete |
| **P4** | `font` — OpenType SFNT/glyf/CFF/CFF2/gvar/fvar/HVAR/MVAR/COLRv1 (85 faces) | **86 / 86** | **100.00%** | 3.68s | Complete |
| **P4** | `break` — UAX#14/29/9 Bidi + Hypher tries + ICU Thai LSTM | **12,734 / 12,734** | **100.00%** | 4.95s | Complete |
| **P4** | `shape` — OpenType GDEF/GSUB/GPOS shaping | **4,598 / 4,598** | **100.00%** | 0.25s | Complete |
| **P4** | `shape-hb` — HarfBuzz conformance shaping suite | **2,250 / 2,250** | **100.00%** | 0.32s | Complete |
| **P4** | `pdftags` — PDF/UA tagged structure trees | **133 / 133** | **100.00%** | 0.89s | Complete |
| **P4** | `pdf-semantic` — PDF 1.7 semantic extraction, vector SVG, annotations | **2,291 / 2,299** | **99.65%** | 10.52s | Round 5 (**99.83%** non-PDF-img) |
| **P4** | `render` — exact SHA-256 RGBA8 pixmap rasterization (incl. COLR/SVGinOT/WebP) | **2,283 / 2,299** | **99.30%** | 18.02s | Round 5 (**99.52%** non-PDF-img/panic) |
| **P4** | `svg` — byte-identical vector SVG + glyph outline emission | **2,288 / 2,299** | **99.52%** | 9.39s | Round 5 (**99.69%** non-PDF-img) |
| **P4** | `paged` — `typst-frame-v1` IEEE-754 bit-exact frame dump | **1,203 / 2,299** | **52.33%** | 9.70s | Round 5 |
| **Total** | **All 15 Differential Stages** | **47,317 / 48,479** | **97.60%** | **82.27s** | 0 crashes (2.03× faster than R4) |

*\*All 10 remaining `eval` failures are `foundations/plugin.txt` cases requiring an embedded WebAssembly (`wasmi`) plugin VM. **3,782 / 3,782 (100.00%)** of all non-plugin Typst evaluation cases are byte-identical.*

Visual stage highlights by upstream directory: **13 of 16 directories at 100.0% in `svg`** (`math` 403/403, `text` 164/164, `pdftags` 118/118, `styling` 93/93, `introspection` 65/65, `scripting` 42/42, `foundations` 37/37, `syntax` 13/13, `pdf` 11/11, `format` 4/4, `symbols` 4/4, `html` 2/2, `loading` 2/2), `model` **99.7%** (298/299 in `svg` & `pdf-semantic`), `layout` **99.8%** `pdf-semantic` (806/808) / **99.4%** `render` (803/808) / **99.3%** `svg` (802/808), and `visualize` **98.3%** (230/234 — 100% of all non-PDF images).

## Real-World Corpus Parity & Round 5 Highlights

Across all 4 real multi-page documents in `typst-workers-bench/docs-corpus/` (`--today 2026-12-17`, 17 fonts, 4 embedded assets):

- **Blood vs. Upstream Rust `typst 0.15.1` SVG SHA-256 Parity (`4 / 4` — 100.00%):** Every page (`83 / 83`) and every byte (`32,600,596 / 32,600,596` B) of all 4 corpus SVGs matches upstream Rust `typst 0.15.1` bit-for-bit (`01-magazine-essay` 11p `a44dd14488b9…`, `02-academic-paper` 11p `532675b61f83…`, `03-magpie-anthology` 41p `536a85efa1b8…`, `04-stress-tables-math` 20p `628f09547f93…`) — on **both** native arm64 and freestanding Wasm32.
- **Blood Native arm64 vs. Blood Freestanding Wasm32 Parity (`8 / 8` — 100.00%):** All 4 PDFs and all 4 SVGs produced by `_build/typst_blood.opt.wasm` in Node.js v26/V8 are 100% byte-identical to `_build/typst-blood` on arm64.
- **Pure-Blood PDF Font Subsetting (TrueType + CFF1) & Compression:** Slashed corpus PDFs **5.8×–14.5×** (`3.16–9.29 MiB → 542 KiB–1.14 MiB`, `0` bad xrefs, `0` replacement chars across `281,172` Apple PDFKit-extracted characters, visually verified in PDFKit) — beating both Rust (`630,346 B`) and MoonBit (`655,338 B`) on `02-academic-paper.pdf` (`624,929 B`), and beating MoonBit (`1,170,029 B`) on `04-stress-tables-math.pdf` (`1,142,582 B`).
- **Speedup & Memory Trim:** Round 5 memoization, `RealizeSession` reuse, zero-copy CFF1 parsing, and `cff_fast.blood` SVG export cut native corpus compile times **3.0×–13.5×** (`6.7–53.2s → 2.1–9.6s`), SVG export **84×–317×** (`1,008–3,166 ms → 8–12 ms`), Wasm32 warm compile times **2.5×–10.0×**, and Wasm32 peak linear memory on 41-page `03-magpie-anthology` **4.0×** (`1.78 GiB → 455.8 MiB`).
- **Smallest Freestanding WebAssembly Binary (`0` Host Imports):** `_build/typst_blood.opt.wasm` (`--target wasm32-unknown-unknown --emit cdylib` + `wasm-opt -Oz --enable-simd`) is **`11.31 MiB` raw / `4.19 MiB` gzip-9** with `Imports: []` and **`0.16 ms`** V8 instantiation (`5.87 ms` compile) — **1.83× smaller gzip than Rust WASM (`7.67 MiB`)** and **1.21× smaller than MoonBit WasmGC (`5.06 MiB`)**.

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
  blood build --release --target wasm32-unknown-unknown --emit cdylib wasm.root \
  -o _build/typst_blood.wasm

wasm-opt -Oz --enable-simd --enable-bulk-memory --enable-sign-ext \
  --enable-mutable-globals --enable-nontrapping-float-to-int \
  _build/typst_blood.wasm -o _build/typst_blood.opt.wasm
```

*(Note: for deep multi-page documents in `wasm32`, pass `-z stack-size=16777216` via a `BLOOD_WASM_LD` wrapper to override Blood's 1 MiB default shadow stack; see [COMPILER_NOTES.md](COMPILER_NOTES.md).)*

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

## Workspace Architecture (`297,004 LoC` across `230` files, 18 packages)

| Package | Files | Blood LoC | Responsibility |
| :--- | ---: | ---: | :--- |
| `pkg/layout` | 10 | 65,947 | Multi-page flow, balanced columns, floats, footnotes, grids/tables, inline shaping/wrapping, convergence-pass memoization (`FlwPairMemo`, `marg_frame_memo`, `MthBBoxCache`), OpenType `MATH` (403/403) |
| `pkg/library` | 25 | 42,512 | Standard library (144 elements, 301 functions, 39 types, codex symbols, CMYK ICC A2B0 LUT, `calc`, `str`, `array`/`dict`, `color`/`gradient`/`tiling`, JSON/TOML/YAML/CSV/XML/CBOR, 114 typed HTML tags) |
| `pkg/shape` | 32 | 29,029 | 100% HarfBuzz-conformant OpenType GDEF/GSUB/GPOS shaping (Latin, Arabic, Indic, Hangul, Khmer, Myanmar, USE, Hebrew, Thai) + Unicode normalization |
| `pkg/render` | 21 | 23,762 | Exact tiny-skia-compatible RGBA8 Bezier/hairline/gradient/tiling/glyph rasterizer, pure-Blood PNG/JPEG/GIF/WebP/SVG/COLR/SVGinOT decoders & DEFLATE/PNG encoder |
| `pkg/pdf` | 6 | 22,249 | Multi-page PDF 1.7 exporter with pure-Blood TTF/CFF1 subset embedding, `FlateDecode`, Type 2 axial shadings & `/SMask`, multi-glyph vertical `Tm` math assemblies, **100% PDF/UA tags (133/133)**, O(1) destinations |
| `pkg/realize` | 13 | 19,552 | Show/set realization with `RealizeSession` reuse, regex/text show rules, grid validation, outlines, IEEE/CSL citations, footnotes, cross-wrapper space collapse, syntax highlighting |
| `pkg/otf` | 23 | 16,048 | 100% byte-identical SFNT, `cmap`, `glyf`, zero-copy `CFF`/`CFF2`, variable font tables, `COLR` v0/v1, `MATH`, SVGinOT, plus pure-Blood TrueType + CFF1 font subsetter (`subset`, `subset_cff`) |
| `pkg/html` | 12 | 14,967 | 100% byte-identical HTML5 DOM/encoder, full MathML IR, footnotes, tables, BibTeX/CSL citations, base64 images, inline SVG frames |
| `tools/runner` | 16 | 13,618 | Native Blood 15-stage differential test runner + test prelude & asset preloader |
| `pkg/textbreak` | 14 | 12,828 | 100% byte-identical UAX#14 line breaking, UAX#9 BiDi, UAX#29 word breaking, Hypher hyphenation tries, ICU4X Thai LSTM segmenter |
| `pkg/syntax` | 17 | 12,792 | 100% byte-identical lexer, parser, green/red syntax tree, spans, `Lines`, typed AST, incremental reparser, highlighter |
| `pkg/eval` | 16 | 9,295 | 100% non-plugin VM, scopes, closures, modules/imports, rules, context & introspection builtins, math evaluation |
| `pkg/svg` | 8 | 8,788 | Byte-identical SVG exporter, fast CFF1 outline path emitter (`cff_fast.blood`, `8–12 ms` export), pure-Blood `usvg`/`kurbo` SVG-in-OT normalizer, O(1) `<defs>` deduplication |
| `pkg/unicode` | 4 | 2,452 | Generated Unicode property tables & full UAX#29 grapheme segmentation |
| `pkg/utils` | 6 | 1,213 | Scalar math, rounding, SipHash-1-3, bitsets, formatting |
| `cli` | 2 | 852 | `typst-blood` CLI (`compile`, `parse`, `eval`, `--ppi`, `--root`, `--font-path`, `--today`, `--version`) |
| `pkg/frame` | 2 | 642 | `Frame`, `FrameItem`, `PagedDocument`, `Transform`, `Curve`, `Shape`, `TextItem` |
| `pkg/wasm` | 2 | 455 | Freestanding `wasm32-unknown-unknown` `@export` entrypoints (with packed fonts, assets, and deterministic `--today`) |

## Documentation

- [REPORT.md](REPORT.md) — Detailed Round 5 engineering report, Hill A/B/C before-vs-after benchmarks, 4/4 Rust `0.15.1` SHA-256 corpus verification, 3-way Rust vs. MoonBit vs. Blood benchmarks, and honest gap analysis
- [BLOOD_CHEATSHEET.md](BLOOD_CHEATSHEET.md) — Battle-tested Blood `v0.0.19` syntax & ownership guide
- [COMPILER_NOTES.md](COMPILER_NOTES.md) — Blood `v0.0.19` compiler, ownership-checker, clone-elimination, and `wasm32-unknown-unknown` notes
- [UPSTREAM_PIN.txt](UPSTREAM_PIN.txt) — Exact pinned upstream `typst/typst` revision (`e58a63af09032a486b12241d08ebd04131483221`)

## License & Attribution

Licensed under the **Apache License, Version 2.0** ([LICENSE](LICENSE)).

- Ported directly from [typst/typst](https://github.com/typst/typst) (Apache-2.0, `v0.15.1`, commit `e58a63af09032a486b12241d08ebd04131483221`).
- Staged differential oracle architecture inspired by [moonbitlang/typst.mbt](https://github.com/moonbitlang/typst.mbt) (Apache-2.0).
