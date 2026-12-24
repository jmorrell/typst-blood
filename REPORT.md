# `typst-blood` — Full Rewrite Engineering Report (Round 4)

> **Upstream target:** `typst/typst` `v0.15.1` (`e58a63af09032a486b12241d08ebd04131483221`)
> **Language & toolchain:** Blood `v0.0.19` (`#54f5e63e`, store vintage `#c0ae8ad1`) — zero-GC, ownership-checked systems language
> **Repository:** [`jmorrell/typst-blood`](https://github.com/jmorrell/typst-blood) (Apache-2.0)

---

## Executive Summary

`typst-blood` is a ground-up, zero-GC, ownership-checked rewrite of the **Typst** typesetting engine in **Blood**, validated byte-for-byte against a Rust differential oracle compiling directly against upstream `typst 0.15.1`.

Across **18 Blood packages** (`226` `.blood` files, **276,095 LoC**, **354 commits**, **268 / 268** unit tests passing), **Round 4** ran **11 consecutive zero-conflict 5-worker parallel waves (Waves 15–25, 55 disjoint Gemini Helium XHigh branches + finishing pass)** to drive every visual & tagging stage past **97.5%–100.00%**, adding **+1,369** byte-identical differential passes with **zero regressions** and **zero compiler ICEs**:

- **9 differential stages at 100.00% byte-identical:** `syntax` (3,792/3,792), `ast` (3,792/3,792), `reparse` (3,792/3,792 across 30,336 edits), `font` (86/86 across all 85 OTF/TTF/CFF2/variable/COLRv1 faces), `break` (12,734/12,734 including UAX#14/29/9 Bidi, Hypher tries, and ICU4X Thai LSTM), `shape` (4,598/4,598), `shape-hb` (2,250/2,250 HarfBuzz conformance), `html` (508/508), and **`pdftags` (133/133 PDF/UA tagged structure trees — up from 104/133 in Round 3!)**.
- **2 more compiler/realization stages at 99.74%–99.82% byte-identical:**
  - `eval`: **3,782 / 3,792 (99.74%)** — **100.00% of all non-`wasmi`-plugin cases**.
  - `realize`: **3,785 / 3,792 (99.82%, +1)**.
- **All 5 P4 visual, PDF, tagging, and frame stages surged in Round 4 (+1,368 P4 passes):**
  - `pdftags` (PDF/UA structure trees): `104 →` **`133 / 133` (100.00%, +29)** — complete byte-identical parity on all 133 tagged PDF structure-tree tests (tables, grids, citations, bibliography `Em`, floating grids, nested parbreak block-promoted `Link`/`Quote`, hidden lists, footnotes, TOC).
  - `pdf-semantic`: `1,943 →` **`2,248 / 2,299` (97.78%, +305)** — only 51 failing cases left (47 non-PDF-image); includes pure-Blood indexed PNG, GIF87a/89a, and `VP8`/`VP8X` WebP embedding (`pdf_webp.blood`), vector SVG-to-PDF with linked asset preloading, exact link bounding boxes, and **22–108 ms** PDF export on multi-page stress docs.
  - `render` (exact SHA-256 RGBA8 pixmaps): `1,948 →` **`2,243 / 2,299` (97.56%, +295)** — only 56 failing cases left (51 non-PDF-image/non-panic); includes full variable font `gvar`/`CFF2`/`avar` outlines, `tiny-skia 0.12.0` quad/cubic `EdgeClipper`, COLRv1 highp layer compositing, and pure-Blood scalar `VP8`/`VP8X`/`ALPH` WebP decoding (`img_webp.blood`).
  - `svg`: `1,920 →` **`2,242 / 2,299` (97.52%, +322)** — only 57 failing cases left (53 non-PDF-image); includes pure-Blood `usvg`/`kurbo` 25/25 SVG-in-OT emoji normalization (`color_glyph.blood`), kurbo 0.13.1 stroked bboxes, **100.0% `math` (403/403)**, **100.0% `visualize/gradient` (70/70)**, **100.0% non-PDF `visualize` (230/234)**, **100.0% `layout/page` (51/51)**, **100.0% `layout/container` (45/45)**, **100.0% `layout/inline/bidi` (14/14)**, and **100.0% `model/list` (55/55)**.
  - `paged` (`typst-frame-v1` IEEE-754 bit-exact frame dump): `783 →` **`1,200 / 2,299` (52.20%, +417)** — driven by upstream `y_advance_raw` vertical math glyph accumulation (+35), cell `tag-start` flags (+91), `tag-end` `RawContent::hash` keying, localized page supplements, `ArtifactElem` bodies, `ContextElem` closure keys, and math span stamping.
- **Grand total across all 15 stages:** **`47,185 / 48,479` byte-identical (`97.33%`)**, 0 crashes, 0 missing, in `166.68s` total wall time.
- **Smallest freestanding Wasm32 binary of all 3 languages (`10.66 MiB` raw / `3.95 MiB` gzip-9, `0` host imports):** Built in `12.58s` incremental / `19.28s` clean (+ `8.25s` `wasm-opt -Oz --enable-simd`), instantiating in **`5.4 ms`** in Node.js v26/V8 and compiling **all 4 real multi-page corpus documents** (matching upstream's exact page counts on `02-academic-paper` 11p, `03-magpie-anthology` 41p, and `04-stress-tables-math` 20p) with **100% byte-for-byte parity** against the native arm64 CLI at **`1.03×–1.17×`** native latency.

---

## 1. Stage-by-Stage Differential Scoreboard (All 15 Stages)

Measured directly on `main` with `./_build/runner <stage>` and `python3 tools/classify.py <stage>`:

```
syntax       [████████████████████] 100.00%  ( 3,792 /  3,792)   1.91s
ast          [████████████████████] 100.00%  ( 3,792 /  3,792)   2.40s
reparse      [████████████████████] 100.00%  ( 3,792 /  3,792)   2.45s
font         [████████████████████] 100.00%  (    86 /     86)  13.68s
break        [████████████████████] 100.00%  (12,734 / 12,734)   4.93s
shape        [████████████████████] 100.00%  ( 4,598 /  4,598)   0.60s
shape-hb     [████████████████████] 100.00%  ( 2,250 /  2,250)   0.21s
html         [████████████████████] 100.00%  (   508 /    508)   2.22s
pdftags      [████████████████████] 100.00%  (   133 /    133)   1.75s
realize      [████████████████████]  99.82%  ( 3,785 /  3,792)  14.94s
eval         [████████████████████]  99.74%  ( 3,782 /  3,792)  12.53s  (100% non-plugin)
pdf-semantic [███████████████████▌]  97.78%  ( 2,248 /  2,299)  19.79s
render       [███████████████████▌]  97.56%  ( 2,243 /  2,299)  41.00s
svg          [███████████████████▌]  97.52%  ( 2,242 /  2,299)  28.64s
paged        [██████████▍         ]  52.20%  ( 1,200 /  2,299)  19.63s
───────────────────────────────────────────────────────────────────────
TOTAL        [███████████████████▌]  97.33%  (47,185 / 48,479) 166.68s  (0 crashes, 0 missing)
```

### Round 4 Wave-by-Wave Progression (Waves 15–25 + Finish, Gemini Helium XHigh Only)

| Stage | Round 3 (`0c8cfcb`) | W15 | W16 | W17 | W18 | W19 | W20 | W21 | W22 | W23 | W24 | W25 | **Final (`1bb2045`)** | Round 4 Gain |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `pdftags` (`/133`) | 104 (78.20%) | 107 | 111 | 117 | 118 | 119 | 124 | 127 | 130 | 131 | 131 | 132 | **133 (100.00%)** | **+29** |
| `pdf-semantic` (`/2,299`) | 1,943 (84.52%) | 1,993 | 2,011 | 2,029 | 2,067 | 2,095 | 2,122 | 2,155 | 2,187 | 2,207 | 2,230 | 2,247 | **2,248 (97.78%)** | **+305** |
| `render` (`/2,299`) | 1,948 (84.73%) | 1,990 | 2,019 | 2,047 | 2,083 | 2,107 | 2,141 | 2,174 | 2,198 | 2,213 | 2,231 | 2,242 | **2,243 (97.56%)** | **+295** |
| `svg` (`/2,299`) | 1,920 (83.51%) | 1,959 | 1,993 | 2,025 | 2,073 | 2,094 | 2,124 | 2,157 | 2,182 | 2,206 | 2,228 | 2,240 | **2,242 (97.52%)** | **+322** |
| `paged` (`/2,299`) | 783 (34.06%) | 812 | 946 | 1,004 | 1,031 | 1,067 | 1,071 | 1,099 | 1,124 | 1,150 | 1,160 | 1,199 | **1,200 (52.20%)** | **+417** |
| `realize` (`/3,792`) | 3,784 (99.79%) | 3,784 | 3,784 | 3,784 | 3,784 | 3,784 | 3,784 | 3,785 | 3,785 | 3,785 | 3,785 | 3,785 | **3,785 (99.82%)** | **+1** |
| **Total** (`/48,479`) | 45,816 (94.51%) | 45,979 | 46,198 | 46,340 | 46,490 | 46,600 | 46,700 | 46,831 | 46,940 | 47,026 | 47,099 | 47,179 | **47,185 (97.33%)** | **+1,369** |

### Visual Pass Rate by Upstream Test Directory (`svg` / `render` / `pdf-semantic`)

| Directory | `svg` | `render` | `pdf-semantic` | Highlights |
| :--- | ---: | ---: | ---: | :--- |
| `math` | **403 / 403 (100.0%)** | **403 / 403 (100.0%)** | **403 / 403 (100.0%)** | **100% across all 3 stages** (multiline pagebreaking 28/28, matrices, scripts, accents, stretching) |
| `syntax` / `pdf` / `format` / `symbols` / `html` / `loading` | **36 / 36 (100.0%)** | **36 / 36 (100.0%)** | **36 / 36 (100.0%)** | **100% across all 3 stages** |
| `visualize` | **230 / 234 (98.3%)** | 229 / 234 (97.9%) | **230 / 234 (98.3%)** | **100% non-PDF** (`gradient` 70/70, `rect`/`square`/`circle`/`curve`/`image` non-PDF 100%; 4 remaining are `image-pdf-*`) |
| `text` | 161 / 164 (98.2%) | **163 / 164 (99.4%)** | 161 / 164 (98.2%) | Variable fonts (`fvar`/`gvar`/`CFF2`/`HVAR`), `shift`, `space`, `deco`, `lang`, `smartquote` |
| `styling` | 91 / 93 (97.9%) | **92 / 93 (98.9%)** | **92 / 93 (98.9%)** | `set` 12/12, `show-text` 39/39 `pdf-semantic`, `show-where` 100% |
| `scripting` | 41 / 42 (97.6%) | 41 / 42 (97.6%) | 41 / 42 (97.6%) | `recursion` 100%, `loop` 100% |
| `layout` | 785 / 808 (97.2%) | 787 / 808 (97.4%) | **788 / 808 (97.5%)** | `page` 51/51, `container` 45/45, `bidi` 14/14, `inline/text` 16/16, `line-numbers` 22/22, `pagebreak` 17/17, `grid/rtl` 16/16, `table` 23/23 |
| `model` | **290 / 299 (97.0%)** | 285 / 299 (95.3%) | 288 / 299 (96.3%) | `list` 55/55, `numbering`/`quote`/`ref`/`bibliography`/`link`/`title`/`divider` 100% |
| `foundations` | 35 / 37 (94.6%) | 35 / 37 (94.6%) | 35 / 37 (94.6%) | `eval`, `decimal`, `dict`/`array`, `content` |
| `introspection` | 61 / 65 (93.9%) | 61 / 65 (93.9%) | 60 / 65 (92.3%) | `state` 3/3, `locate` 100%, `parent_loc` grid insertion order |
| `pdftags` (visual) | 109 / 118 (92.4%) | 111 / 118 (94.1%) | **114 / 118 (96.6%)** | `pdftags` structure trees **133 / 133 (100.0%)**; `list`/`disable`/`break`/`query` 100% |

### Major Architectural Milestones in Round 4 (Waves 15–25)
1. **Complete variable font pipeline:** `fvar`/`avar` axis resolution in `font_book.blood`, `HVAR`/`GDEF VarStore` advances in `inline.blood`, `gvar`/`CFF2` outline interpolation in `svg.blood` & `render`, and variable-face `opsz` preservation.
2. **Pure-Blood `usvg`/`kurbo` SVG-in-OT emoji normalizer & `tiny-skia 0.12.0` rasterizer:** `pkg/svg/src/color_glyph.blood` (25/25 SVG-in-OT emoji byte-identical), kurbo 0.13.1 stroked bboxes, quad/cubic `EdgeClipper`, COLRv1 highp layer compositing, and pure-Blood scalar WebP (`VP8`/`VP8X`/`ALPH`), indexed PNG, and GIF87a/89a decoders in both `pkg/render` (`img_webp.blood`) and `pkg/pdf` (`pdf_webp.blood`).
3. **Live `EvalWorld`/`Introspector`/`measure_cache` threading across every layout container:** Threaded `InlKernCache` through `grid`, `table`, `list`, `enum`, `terms`, `stack`, `box`, `pad`, `place`, `quote`, `figure`, floating shapes, and dynamic page marginals, plus upstream `parent_loc` `start_insertion`/`end_insertion` introspector ordering and batched `measure_misses` realization.
4. **100.00% PDF/UA Tagged Structure Trees (`133 / 133`):** Full `BuiltinHide` list/enum realization, queried footnote deduplication, bibliography `Em` wrapping, floating grid cells, empty hidden `LI -> Lbl + LBody` synthesis, block-promoted `Link` (`/Placement: Block`) wrapping multi-paragraph `Quote` + `Code` runs, and zero-width trailing-space link boxes.
5. **100.00% `math` (`403 / 403`) & Breakable Multiline Display Equations:** Full multi-piece breakable numbered & unnumbered display equations (`math/multiline` 28/28), math-embedded `RawElem` token splitting (`math/mat` 100%), and upstream `y_advance_raw` vertical assembly glyph accumulation across `svg`/`render`/`pdf`/`math` (+35 `paged`).

---

## 2. Real-World 4-Doc Corpus Benchmark (Native CLI & Node/V8 Wasm32)

All 4 real multi-page documents from `typst-workers-bench/docs-corpus/` were compiled with the exact 17 corpus fonts (`9.23 MiB`) and 4 embedded assets (`photo.jpg`, `diagram.png`, `chart.svg`, `refs.bib`) on Apple Silicon `arm64`, using both the native Blood arm64 CLI (`_build/typst-blood`, `11.23 MiB`) and the zero-import freestanding WebAssembly binary (`_build/typst_blood.opt.wasm`, `10.66 MiB` raw / `3.95 MiB` gzip-9) in Node.js v26.13.0 (V8).

### Full Native CLI vs. Freestanding Wasm32 (Node/V8) Results

Every single one of the **8** PDF and SVG outputs produced by `_build/typst_blood.opt.wasm` in V8 matched the native arm64 CLI **100% byte-for-byte** (`0` bad PDF xref offsets across all 4 PDFs; valid `%PDF-1.7` + `%%EOF`):

| Document | Format | Pages (Ref) | Output Bytes (Native == Wasm32) | Native CLI (`eval / layout / export = total`) | Node/V8 Wasm32 (Cold / **Warm**) | Wasm32 / Native | PDF Xref Check |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | :--- |
| `01-magazine-essay` | PDF | 10 (11) | `3,164,446` B | `33 / 6,647 / 22` = **`6,706 ms`** | `7,663` / **`7,237 ms`** | `1.08×` | 470/470 ok |
| `01-magazine-essay` | SVG | 10 (11) | `5,793,665` B | `33 / 6,566 / 1,180` = **`7,782 ms`** | `8,978` / **`8,735 ms`** | `1.12×` | valid SVG |
| `02-academic-paper` | PDF | **11** (11) | `9,044,913` B | `67 / 15,729 / 70` = **`15,870 ms`** | `18,410` / **`18,058 ms`** | `1.14×` | 753/753 ok |
| `02-academic-paper` | SVG | **11** (11) | `6,539,213` B | `69 / 15,789 / 2,267` = **`18,129 ms`** | `21,195` / **`20,756 ms`** | `1.14×` | valid SVG |
| `03-magpie-anthology` | PDF | **41** (41) | `6,278,283` B | `62 / 41,456 / 68` = **`41,589 ms`** | `54,317` / **`42,913 ms`** | **`1.03×`** | 1,803/1,803 ok |
| `03-magpie-anthology` | SVG | **41** (41) | `14,199,073` B | `62 / 41,484 / 3,166` = **`44,717 ms`** | `59,652` / **`47,446 ms`** | **`1.06×`** | valid SVG |
| `04-stress-tables-math` | PDF | **20** (20) | `9,291,965` B | `128 / 52,179 / 108` = **`52,417 ms`** | `62,958` / **`60,932 ms`** | `1.16×` | 704/704 ok |
| `04-stress-tables-math` | SVG | **20** (20) | `7,804,651` B | `129 / 52,017 / 1,008` = **`53,165 ms`** | `64,127` / **`62,063 ms`** | `1.17×` | valid SVG |

*(Accuracy milestone: Round 4's layout/math/introspection fixes converged `03-magpie-anthology` from 42p → **exact 41p** and `04-stress-tables-math` from 25p → **exact 20p**, matching upstream Rust Typst's page count on 3 of 4 real multi-page documents! Note that Round 4's full live `InlKernCache` realization inside grid/table/list cells & heading prefix measurement increased uncached layout latency vs. Round 3 — highlighting `comemo`-style memoization as the single highest-leverage future performance win, while PDF export remains blazingly fast at **`22–108 ms`**.)*

---

## 3. 3-Way WebAssembly Comparison: Rust vs. MoonBit vs. Blood

Comparing `typst-blood` (`_build/typst_blood.opt.wasm`, Node/V8 on Apple Silicon `arm64`) directly against the published local `workerd` (V8) numbers for upstream Rust WASM (`opt-level = "z"`, full LTO) and MoonBit (`typst.mbt`, WasmGC & Linear WASM) from `typst-workers-bench/BENCHMARK.md`:

### Bundle Size, Build Speed & Instantiation

| Metric | Rust WASM (`opt-level="z"`, LTO) | MoonBit Linear WASM | MoonBit WasmGC | **Blood (`typst-blood`, Round 4)** |
| :--- | ---: | ---: | ---: | ---: |
| Memory Model | Zero-GC ownership (`dlmalloc`) | Linear RC | V8 WasmGC nursery | **Zero-GC ownership (linear)** |
| Raw `.wasm` (pre-`wasm-opt`) | 21.00 MiB | 26.24 MiB | 17.47 MiB | **11.46 MiB** |
| **`wasm-opt -Oz` Raw Size** | 19.02 MiB | 23.56 MiB | 15.26 MiB | **10.66 MiB** (smallest!) |
| **`wasm-opt -Oz` Gzip-9 Size** | 7.67 MiB | 5.34 MiB | 5.06 MiB | **3.95 MiB** (**1.94× smaller than Rust, 1.28× smaller than WasmGC!**) |
| `code` Section Raw | 10.09 MiB | 4.85 MiB | 4.68 MiB | 9.30 MiB |
| `data` Section Raw | 8.87 MiB | 18.66 MiB | 0.78 MiB (+9.41 MiB imports) | **1.36 MiB** |
| Host Imports | `0` | `0` | JS string builtins (`wasm:js-string`) | **`0` (pure freestanding)** |
| Wasm Compile Time | 74.17s clean / 38.62s inc | 4.81s clean / 2.61s inc | 4.37s clean / 2.27s inc | **19.28s clean / 12.58s inc** (`wasm-opt`: 8.25s) |
| V8 Instantiation | **1 ms** | 6 ms | 29 ms | **5.4 ms** |

**Honest 3-way architectural takeaway:**
- **Bundle size winner: Blood (`3.95 MiB` gzip-9, `0` host imports).** Even after adding full pure-Blood WebP decoding, variable-font `gvar`/`CFF2`, `usvg`/`kurbo` SVG-in-OT normalization, and 100% PDF/UA tagging, Blood ships the smallest standalone WebAssembly Typst binary by a wide margin — well under Cloudflare Workers' 10 MiB compressed limit.
- **Native-to-Wasm parity & codegen efficiency:** Blood's Wasm32 codegen executes within **`1.03×–1.17×`** of native arm64 across all 8 real-document workloads (aided by automatic LLVM Wasm SIMD `v128` vectorization), with 100% byte-identical PDF & SVG output.
- **Remaining gap vs. Rust/MoonBit:** Multi-page execution latency and peak linear memory (`292 MiB` on `01-magazine-essay`, `1.78 GiB` on 41p `03-magpie-anthology`) remain higher than Rust WASM / MoonBit WasmGC because `typst-blood` does not yet implement `comemo` incremental memoization across convergence passes or reuse `MthBBoxCache`/`InlKernCache` across grid cells and equations, and Blood's `wasm32` allocator retains high-water heap memory between passes.

---

## 4. Honest Analysis of Remaining Failures

### `eval` (`3,782 / 3,792`, 99.74%) & `realize` (`3,785 / 3,792`, 99.82%)
- **10/10** remaining `eval` failures are `foundations/plugin.txt` (requires an embedded `wasmi` WebAssembly plugin VM).
- **7** remaining `realize` failures: `4` plugin cases, `2` `tiling-relative-polygon`/`tiling-relative-stack` validation cases, `1` `measure-counter-width`.

### `svg` (`2,242 / 2,299`), `render` (`2,243 / 2,299`), `pdf-semantic` (`2,248 / 2,299`)
Only **`40`** cases fail across all three stages simultaneously (and **4** of those are `visualize/image.txt::image-pdf-*`, requiring a `hayro` PDF-as-image rasterizer — leaving only **36 non-PDF-image all-3 failures** across the entire 2,299-test Typst suite!):
1. **PDF-as-image (`visualize/image.txt`, 4 cases) & `<panic>` golden (`visualize/tiling.txt::tiling-negative-area`, 1 `render`-only):** Irreducible without embedding a PDF rasterizer (`hayro`) or deliberately crashing on 0×0 pixmaps.
2. **Complex multi-page footnotes, balanced columns & grid header/footer overflow (~12 all-3 cases):** `footnote-{break-across-pages-float,duplicate,in-table}`, `issue-5496-footnote-never-fits-multiple`, `columns-balanced-{figures,footnotes}`, `grid-header-lack-of-space`, `grid-header-too-large-repeating-orphan-with-footer`, `grid-header-and-footer-lack-of-space`, `grid-rowspan-split-15`, `place-float-{clearance-empty,counter}`.
3. **Remaining introspection / figure / outline / par / delayed-error edges (~16 all-3 cases):** `issue-4966-figure-float-counter`, `figure-theorem`, `counter-display-matching-numbering-{full,wrong}`, `issue-3726-query-show-set`, `tags-grouping`, `issue-7188-grid-counter-order`, `measure-citation-deeply-nested`, `issue-6822-layout-multiple`, `transform-rotate-relative-sizing`, `baseline-breakable-display-math`, `par-{first-line-indent,semantic-align}`, `issue-785-cite-locate`, `issue-4476-outline-rtl-title-ending-in-ltr-text`, `heading-hanging-indent-auto-cj-punct`, `terms-rtl`, `coma`, plus `context-in-show-rule-query` & `get-rule-assertion-failure` (detached span on delayed assertion failures).
4. **Single-stage residual diffs (`9` `svg`-only, `7` `pdf`-only, `12` `render`-only):**
   - `svg`-only (`9`): 4 sub-ULP `columns-balanced*` `translate(x 0)` diffs, `issue-5024-spill-backlog`, `show-bare-basic` (1-ULP `text.size` hash), and 3 outer-vs-inner translate splits (`figure-and-caption-show`, `figure-tags-block-equation-with-caption`, `figure-tags-additional-caption-inside-table`).
   - `render`-only (`12`): 10 stem from `paged` frame-group flattening (`f32` per-group `pre_translate` rounding), 1 is `<panic>` (`tiling-negative-area`), and 1 is SVG-in-OT anti-aliasing (`show-in-show`).
   - `pdf`-only (`7`): 3 missing nested heading outline tags (`issue-5719-{enum,list}-nested`, `heading-syntax-at-start`), `issue-5723-grid-heading-numbering` bookmark order, `convergence-query-first-and-unique`, `issue-5496-footnote-in-float-never-fits`, and `logical-children-tags-hide-around-footnote`.

### `paged` (`1,200 / 2,299`, 52.20%)
`paged` enforces strict IEEE-754 64-bit hex equality (`f64:...`) on every coordinate, exact source spans, and exact frame item counts (`TagStart`/`TagEnd` nesting). Of the `1,042` cases that already pass `svg` byte-for-byte yet fail `paged`, the remaining gaps are primarily `frame:nitems` (~520, missing internal `pdf-marker-tag` / cell/list/block soft-group nesting), `frame:size` 1-ULP rounding (~165), `content:par` repr normalization (~38), and `diagnostics` warning hints (~50).

---

## 5. Package Inventory (`276,095 LoC`, `226` Files)

| Package | Files | Blood LoC | Role |
| :--- | ---: | ---: | :--- |
| `pkg/layout` | 10 | 55,920 | Flow, balanced columns, floats, footnotes, grids/tables, inline shaping/wrapping, font book, OpenType `MATH` (403/403), shapes/gradients/transforms |
| `pkg/library` | 25 | 42,291 | 144 elements, 301 functions, 39 types, codex symbols, CMYK ICC A2B0 LUT, 15 colormaps, 114 HTML tags, JSON/TOML/YAML/CSV/XML/CBOR |
| `pkg/shape` | 32 | 28,216 | 100% HarfBuzz-conformant OpenType GDEF/GSUB/GPOS shaper across all major scripts |
| `pkg/render` | 21 | 23,750 | Exact RGBA8 Bezier/hairline/gradient/tiling/glyph rasterizer, PNG/JPEG/GIF/WebP/SVG/COLR/SVGinOT decoders, PNG encoder |
| `pkg/pdf` | 6 | 20,682 | Fast PDF 1.7 exporter, **100% PDF/UA tagged structure trees (133/133)**, indexed PNG/GIF/WebP & vector SVG-to-PDF renderer, outlines/links |
| `pkg/realize` | 13 | 16,584 | Show/set realization, regex show rules, grid validation, outlines, citations, footnotes, cross-wrapper space collapse, raw highlight |
| `pkg/html` | 12 | 14,967 | 100% byte-identical HTML5 DOM/encoder, MathML IR, BibTeX/CSL, base64 images, inline SVG frames |
| `tools/runner` | 16 | 13,622 | 15-stage native Blood differential test runner + test prelude |
| `pkg/textbreak` | 14 | 12,828 | 100% byte-identical UAX#14/29/9 Bidi, Hypher tries, ICU4X Thai LSTM |
| `pkg/syntax` | 17 | 12,792 | 100% byte-identical lexer, parser, red/green tree, spans, `Lines`, typed AST, incremental reparser |
| `pkg/otf` | 20 | 12,487 | 100% byte-identical SFNT, `cmap`, `glyf`, `CFF`, `CFF2`, variable font tables, `COLR` v0/v1, `MATH`, `SVG ` |
| `pkg/eval` | 16 | 9,091 | 100% non-plugin VM, scopes, closures, modules/imports, rules, context/introspection builtins |
| `pkg/svg` | 7 | 7,457 | Byte-identical SVG exporter, pure-Blood `usvg`/`kurbo` SVG-in-OT normalizer, O(1) `<defs>` dedup, fast integer coordinate formatting |
| `pkg/unicode` | 4 | 2,452 | Generated Unicode property tables & UAX#29 grapheme clusters |
| `pkg/utils` | 6 | 1,213 | Scalar math, rounding, SipHash-1-3, bitsets |
| `cli` | 2 | 742 | `typst-blood` CLI (`compile`, `parse`, `eval`, `--root`, `--font-path`, `--ppi`) |
| `pkg/frame` | 2 | 642 | `Frame`, `FrameItem`, `PagedDocument`, `Transform`, `Curve`, `Shape`, `TextItem` |
| `pkg/wasm` | 2 | 356 | Zero-import freestanding `wasm32-unknown-unknown` `@export` entrypoints |
| `workspace.blood` | 1 | 3 | Workspace manifest |
| **Total** | **226** | **276,095** | **268 / 268 Blood unit tests passing · 354+ commits · 0 compiler ICEs** |
