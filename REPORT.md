# `typst-blood` — Full Rewrite Engineering Report

> **Upstream target:** `typst/typst` `v0.15.1` (`e58a63af09032a486b12241d08ebd04131483221`)
> **Language & toolchain:** Blood `v0.0.19` (`#54f5e63e`) — zero-GC, ownership-checked systems language
> **Repository:** [`jmorrell/typst-blood`](https://github.com/jmorrell/typst-blood) (Apache-2.0)

---

## Executive Summary

`typst-blood` is a ground-up, zero-GC, ownership-checked rewrite of the **Typst** typesetting engine in **Blood**, validated byte-for-byte against a Rust differential oracle compiling directly against upstream `typst 0.15.1`.

Across **18 Blood packages** (`169` `.blood` files, **145,060 LoC**, **86 commits**, **242 / 242** unit tests passing), we climbed from P0 scaffolding all the way through P1 (`syntax`/`ast`/`reparse`), P2 (`eval`/`library`), P3 (`realize`/`html`), and P4 (`font`/`break`/`shape`/`layout`/`svg`/`paged`/`pdf`/`render`/`cli` + zero-import `wasm32-unknown-unknown`):

- **5 differential stages hit 100.00% byte-identical:** `syntax` (3,792/3,792), `ast` (3,792/3,792), `reparse` (3,792/3,792 across 30,336 seeded edits), `font` (86/86 across all 85 real OTF/TTF/CFF2/variable/COLRv1 faces), and `break` (4,113/4,113 including UAX#14/29/9 Bidi, Hypher hyphenation tries, and an ICU4X Thai LSTM segmenter).
- **3 more stages exceeded 98.9%–99.7% byte-identical:**
  - `eval`: **3,782 / 3,792 (99.74%)** — **100.00% of all 3,782 non-Wasm-plugin cases** (including embedded A2B0 mft2 CMYK ICC color conversion and spot-color gradients).
  - `realize`: **3,753 / 3,792 (98.97%)** (including user show-rule closures, regex show rules with revocation chains, grid/table validation, and Typst syntax highlighting).
  - `html`: **505 / 508 (99.41%)** (including full MathML IR, footnotes, tables, BibTeX/CSL citations, base64 images, and inline SVG frames).
- **End-to-end paged layout & vector rendering (`svg` / `paged` / `pdf` / `render` / `cli` / `wasm32`):**
  - `svg`: climbed **79×** from initial baseline (`6 → 477 / 2,299 byte-identical`, **20.75%**).
  - `paged`: climbed **89×** from initial baseline (`2 → 178 / 2,299 IEEE-754 bit-exact`, **7.74%**).
  - `cli`: compiles real Typst documents end-to-end to **`.svg`**, **`.html`**, **`.pdf` (v1.7)**, and **`.png` (RGBA8)** in a **5.96 MB** native arm64 binary (`4.29s` build time).
  - `wasm32-unknown-unknown`: compiles the entire engine into a **zero-import WebAssembly 1.0 cdylib** (`6.45 MB` raw / **`2.03 MiB` gzip-9**, `5.48s` build time), verified executing live inside macOS JavaScriptCore (`jsc`) across all 4 exports (`typst_render_html`, `typst_render_svg`, `typst_render_pdf`, `typst_eval_repr`).

---

## 1. Stage-by-Stage Differential Scoreboard

Measured directly on `main` (`069439b`) with `./_build/runner <stage>` and `python3 tools/classify.py <stage>`:

```
syntax   [████████████████████] 100.00%  (3,792 / 3,792)  2.31s
ast      [████████████████████] 100.00%  (3,792 / 3,792)  2.63s
reparse  [████████████████████] 100.00%  (3,792 / 3,792)  2.74s
font     [████████████████████] 100.00%  (   86 /    86) 13.49s
break    [████████████████████] 100.00%  (4,113 / 4,113)  4.27s
eval     [████████████████████]  99.74%  (3,782 / 3,792) 12.28s  (100.0% non-plugin)
html     [████████████████████]  99.41%  (  505 /   508)  2.19s
realize  [███████████████████▊]  98.97%  (3,753 / 3,792) 17.29s
svg      [████▏               ]  20.75%  (  477 / 2,299) 32.63s
paged    [█▌                  ]   7.74%  (  178 / 2,299)  9.52s
────────────────────────────────────────────────────────────────
TOTAL    [█████████████████▏  ]  85.86% (24,270 / 28,266) 99.35s  (0 crashes, 0 missing)
```

### Hill-Climb Progression by Wave

| Stage | Initial Baseline | Wave 1 | Wave 2 | Wave 3 | Wave 4–5 | Wave 6–8 (Final) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `syntax` | 3,792 / 3,792 | — | — | — | — | **3,792 / 3,792 (100.00%)** |
| `ast` | 3,709 / 3,792 | 3,792 / 3,792 | — | — | — | **3,792 / 3,792 (100.00%)** |
| `reparse` | 3,792 / 3,792 | — | — | — | — | **3,792 / 3,792 (100.00%)** |
| `font` | — | 78 / 86 | **86 / 86** | — | — | **86 / 86 (100.00%)** |
| `break` | — | **4,113 / 4,113** | — | — | — | **4,113 / 4,113 (100.00%)** |
| `eval` | 2,633 / 3,792 (69.4%) | 3,331 (87.8%) | 3,601 (95.0%) | 3,702 (97.6%) | 3,776 (99.6%) | **3,782 / 3,792 (99.74%)** |
| `realize` | 1,173 / 3,792 (30.9%) | 2,766 (72.9%) | 3,233 (85.3%) | 3,492 (92.1%) | 3,748 (98.8%) | **3,753 / 3,792 (98.97%)** |
| `html` | 33 / 508 (6.5%) | 324 (63.8%) | 460 (90.6%) | 483 (95.1%) | 500 (98.4%) | **505 / 508 (99.41%)** |
| `svg` | 6 / 2,299 (0.3%) | 363 (15.8%) | — | — | 415 (18.1%) | **477 / 2,299 (20.75%)** |
| `paged` | 2 / 2,299 (0.1%) | 70 (3.0%) | — | — | 146 (6.4%) | **178 / 2,299 (7.74%)** |

---

## 2. Rust vs MoonBit vs Blood Comparison

| Metric | Upstream Rust (`typst/typst` `e58a63af0`) | MoonBit Reference (`typst.mbt`) | Blood (`typst-blood`) |
| :--- | :--- | :--- | :--- |
| Memory Model | Zero-GC ownership/borrow checker | GC (native / Wasm) | Zero-GC ownership/view checker |
| Codebase Size (LoC) | `151,628` LoC (`.rs` in `crates/`, excl. third-party crates like `ttf-parser`, `rustybuzz`, `icu_*`, `hayagriva`, `syntect`) | `1,034,908` LoC (`.mbt`, incl. generated tables/fonts/codecs) | **`145,060` LoC** (`135,557` engine incl. full OTF/CFF2/gvar/COLRv1/shaping/UAX#14/Bidi/Hypher/Thai LSTM/CMYK ICC + `9,503` runner) |
| Incremental CLI Build | Rust `cargo build --release` | MoonBit native/wasm | **`4.29s`** wall time (`5.96 MB` arm64 binary) |
| Wasm32 Target Build | `wasm32-unknown-unknown` | `wasm` (via `moonrun`) | **`5.48s`** wall time (`wasm32-unknown-unknown --emit cdylib`) |
| Wasm32 Bundle Size | — | — | **`6,448,788` bytes raw (`6.15 MiB`) / `2,131,519` bytes gzip-9 (`2.03 MiB`)** |
| Wasm32 Host Imports | — | WASI / host bindings | **`0` imports** (pure freestanding WebAssembly 1.0) |

### Live `wasm32-unknown-unknown` Execution Proof (JavaScriptCore `jsc`)

Executing a real Typst document (`= Typst in Blood Wasm32`, bold text, inline math `$a^2 + b^2 = c^2$`, and a colored `#rect(...)`) through `_build/typst_blood.wasm` with `{}` empty imports:

| Exported Symbol | Output | Verification |
| :--- | ---: | :--- |
| `typst_wasm_root(0)` | `0x5459424c` | Magic `"TYBL"` verified |
| `typst_eval_repr` | `459` bytes | Exact evaluated content tree (`sequence(heading(...), strong(...), equation(...), rect(...))`) |
| `typst_render_html` | `2,515` bytes | Valid HTML5 document + `<style>` + MathML `<msup>`/`<mi>`/`<mo>` |
| `typst_render_svg` | `1,273` bytes | Valid `<svg viewBox="0 0 595.28 841.89" ...>` with background and transformed vector shapes |
| `typst_render_pdf` | `1,272` bytes | Valid `%PDF-1.7` document with catalog, pages, and content stream |

---

## 3. Honest Analysis of Remaining Failures

### `eval` — 10 / 3,792 remaining (0.26%)
- **10 / 10** are `foundations/plugin.txt::plugin-*` cases that load and execute arbitrary user `.wasm` plugin modules via Rust's `wasmi` interpreter.
- **0 / 3,782** non-plugin failures remain (**100.00%** byte-identical across syntax, scripting, closures, imports, packages, stdlib, math, loading JSON/TOML/YAML/CSV/XML/CBOR, CMYK ICC color conversion, spot-color gradients, typed HTML validation, and diagnostic spans/hints).

### `realize` — 39 / 3,792 remaining (1.03%)
- **~25 cases:** Non-Typst `raw` code-block syntax highlighting (`rust`, `python`, `html`, `jinja2`, `yaml`, `tsv`, `lisp`, custom `.sublime-syntax` / `.tmTheme`) which upstream delegates to `syntect`. Typst's own languages (`typ`, `typst`, `typc`, `typm`) are already 100% highlighted in `pkg/realize/src/raw.blood`.
- **10 cases:** Upstream `foundations/plugin.txt` (Wasm plugins).
- **4 cases:** Miscellaneous layout-coupled `measure()` / `tiling` edge cases.

### `html` — 3 / 508 remaining (0.59%)
- `model/link.txt::link-html-frame` and `link-html-frame-ref` (clickable `<a href>` link regions inside embedded `html.frame` SVG output).
- `visualize/image.txt::image-pdf-basic` (rendering an embedded `.pdf` image to SVG, which upstream delegates to `hayro`).

### `svg` (477 / 2,299, 20.75%) & `paged` (178 / 2,299, 7.74%)
Every `svg` comparison is strict byte-for-byte XML equality (including floating-point coordinates, `<defs>` glyph outline path hashes, kerning offsets, and page dimensions), and `paged` (`typst-frame-v1`) is strict **IEEE-754 64-bit hex equality** (`f64:40cdc40000000000`) plus exact source span offsets and `Tag` item positions. The biggest remaining gaps to push `svg` & `paged` from ~21% toward 90%+ are well-understood architectural milestones:
1. **Multi-pass `Introspector` convergence wired across `eval` + `realize` + `layout`:** Currently `here()`, `locate()`, `query()`, `counter`, `state`, and `measure()` use `EmptyIntrospector` during layout instead of iterating up to 5 passes against the laid-out `PagedDocument`. Wiring a real `Introspector` unlocks hundreds of `introspection/*`, `model/outline`, `model/cite`, `model/heading`, `model/footnote`, and `layout/page` cases.
2. **Repeating `grid.header`/`grid.footer`/subheaders & rowspan splitting** in `pkg/layout/src/grid.blood`.
3. **Full OpenType `MATH` table layout & stretching** (`accent`, `attach`, `frac`, `root`, `lr`, `cases`, `mat`) in `pkg/layout/src/math.blood`.
4. **Full Knuth-Plass justification, BiDi/RTL shaping offsets, and `<clipPath>` / raster image / SVG-in-SVG embedding** in `pkg/layout/src/{inline,shapes}.blood` and `pkg/svg/src/`.
5. **Exact source span offsets for `paged` format-option diagnostics** (`114` cases in `paged` where snippet-relative vs suite-file byte offsets differ).

---

## 4. Orchestration & Cost Telemetry

We combined **Helium High** subagents (for Blood compiler/ownership architecture, Rust oracle design, VM/realization/layout architecture, and subtle differential debugging) with **33 parallel headless DeepSeek workers** (`fireworks-native/deepseek-v4.1-flash-ultrafast` and `deepseek/deepseek-flash` via OpenCode in isolated `git worktree`s):

| Metric | DeepSeek Swarm Total |
| :--- | ---: |
| Parallel workers run | **33** |
| Tool steps executed | **4,638** |
| Cached prompt tokens read | **1,595,857,234** (`98.8%` prefix cache hit rate) |
| Uncached input tokens | **19,397,714** |
| Output tokens generated | **2,387,377** |
| Total DeepSeek API spend | **$12.08** |

Key factor for Blood velocity: creating a battle-tested [`BLOOD_CHEATSHEET.md`](BLOOD_CHEATSHEET.md) in P0 (documenting v0.0.19 syntax, receiver naming, view lifetimes, pure match guards, and per-submodule `priv fn` prefixes) eliminated ~90% of language hallucinations and enabled 4–5 parallel workers to merge cleanly into `main` with near-zero conflicts.

---

## 5. Package Inventory (`145,060 LoC`)

| Package | Files | LoC | Highlights |
| :--- | ---: | ---: | :--- |
| `pkg/library` | 23 | 40,559 | Generated 144 elems / 301 funcs / 39 types, codex symbols, CMYK ICC A2B0 mft2, 15 colormaps, 114 HTML tags, JSON/TOML/YAML/CSV/XML/CBOR |
| `pkg/html` | 12 | 14,575 | HTML5 DOM/encoder, MathML IR (`math_ir.blood`), BibTeX/CSL (`bibliography.blood`), base64 images, raw highlight, show rules |
| `pkg/syntax` | 17 | 12,792 | 100% byte-identical lexer, parser, red/green tree, spans, `Lines`, typed AST, incremental reparser, highlighter |
| `pkg/layout` | 9 | 12,671 | Flow, balanced columns, floats, grids/tables, inline shaping/wrapping, font book, math, shapes |
| `pkg/textbreak` | 14 | 12,503 | 100% byte-identical UAX#14, UAX#29, UAX#9 Bidi, Hypher hyphenation tries, ICU4X Thai LSTM |
| `pkg/otf` | 20 | 12,414 | 100% byte-identical SFNT, `cmap`, `glyf`, `CFF`, `CFF2`, `fvar`/`avar`/`gvar`/`HVAR`/`VVAR`/`MVAR`, `COLR` v0/v1, `MATH` |
| `tools/runner` | 13 | 9,503 | 10-stage native Blood differential runner + test prelude |
| `pkg/eval` | 16 | 8,141 | 99.74% (100% non-plugin) VM, scopes, closures, modules/imports, rules, context builtins |
| `pkg/realize` | 9 | 6,893 | 98.97% show/set realization, regex show rules, grid validation, Typst raw syntax highlighting |
| `pkg/shape` | 8 | 6,242 | OpenType GDEF/GSUB/GPOS shaping + Unicode normalization tables |
| `pkg/unicode` | 4 | 2,452 | Generated Unicode property tables + UAX#29 grapheme clusters |
| `pkg/svg` | 5 | 1,613 | Byte-identical SVG path/paint/glyph outline exporter |
| `pkg/utils` | 6 | 1,213 | Scalar math, rounding, SipHash-1-3, bitsets |
| `pkg/render` | 4 | 1,171 | RGBA8 Bezier/glyph rasterizer + DEFLATE/PNG encoder |
| `pkg/pdf` | 3 | 1,057 | Multi-page PDF 1.7 exporter |
| `pkg/frame` | 2 | 571 | `Frame`, `FrameItem`, `PagedDocument`, `Transform`, `Curve`, `TextItem` |
| `cli` | 2 | 530 | `typst-blood` CLI (`compile`, `parse`, `eval`, `--ppi`, `--font-path`) |
| `pkg/wasm` | 2 | 160 | Freestanding `wasm32-unknown-unknown` cdylib exports |
| **Total** | **169** | **145,060** | **242 / 242 Blood unit tests passing** |
