# `typst-blood` — Full Rewrite Engineering Report (Round 5)

> **Upstream target:** `typst/typst` `v0.15.1` (`e58a63af09032a486b12241d08ebd04131483221`)
> **Language & toolchain:** Blood `v0.0.19` — zero-GC, ownership-checked systems language
> **Repository:** [`jmorrell/typst-blood`](https://github.com/jmorrell/typst-blood) (Apache-2.0)

---

## Executive Summary

`typst-blood` is a ground-up, zero-GC, ownership-checked rewrite of the **Typst** typesetting engine in **Blood**, validated byte-for-byte against a Rust differential oracle compiling directly against upstream `typst 0.15.1` across **48,479 differential test cases** and **4 real multi-page documents (83 pages)**.

Across **18 Blood packages** (`230` `.blood` files, **297,004 LoC**, **444+ commits**, **297 / 297** unit tests passing), **Round 5** ran **14 consecutive zero-conflict parallel waves (Waves 26–39, Gemini Helium XHigh tracks + final PDF visual polish)** conquering all three Round 5 hills with **zero regressions** and **zero compiler ICEs**:

- **Hill A — 4 / 4 Real-World Corpus SVG SHA-256 Parity with Upstream Rust `0.15.1` + ≥99.3% Across All Visual/PDF Stages:**
  - **Blood vs. Upstream Rust `0.15.1` SVG parity (`4 / 4` — 100.00%):** Every single page (**`83 / 83` pages**) and every byte (**`32,600,596 / 32,600,596` B**) of all 4 corpus SVGs (`01-magazine-essay` 11p, `02-academic-paper` 11p, `03-magpie-anthology` 41p, `04-stress-tables-math` 20p) matches upstream Rust `typst 0.15.1` bit-for-bit by SHA-256 — on **both** native arm64 and freestanding Wasm32.
  - **Visual/PDF differential stages surged past 99.3%–99.65%:**
    - `pdf-semantic`: `2,248 →` **`2,291 / 2,299` (`99.65%`, +43)** — **`99.83%`** of all non-PDF-image tests (`2,291 / 2,295`).
    - `svg`: `2,242 →` **`2,288 / 2,299` (`99.52%`, +46)** — **`99.69%`** of all non-PDF-image tests (`2,288 / 2,295`).
    - `render`: `2,243 →` **`2,283 / 2,299` (`99.30%`, +40)** — **`99.52%`** of all non-PDF-image/non-panic tests (`2,283 / 2,294`).
    - `paged`: `1,200 →` **`1,203 / 2,299` (`52.33%`, +3)**.
  - **Non-PDF-image all-3 test failures cut 94.4% (`36 → 2`):** Only `columns-balanced-figures` and `issue-785-cite-locate` remain across the entire 2,299-test Typst visual suite.
  - **All 9 100%-passing stages held at 100.00% (`0` regressions):** `syntax` (3,792/3,792), `ast` (3,792/3,792), `reparse` (3,792/3,792), `font` (86/86), `break` (12,734/12,734), `shape` (4,598/4,598), `shape-hb` (2,250/2,250), `html` (508/508), and `pdftags` (133/133), alongside `eval` (3,782/3,792, 100% non-plugin) and `realize` (3,785/3,792).
  - **Grand total across all 15 stages:** **`47,317 / 48,479` (`97.60%`, +132)** in **`82.27s`** total wall time (**`2.03×` faster** than Round 4's `166.68s`), 0 crashes, 0 missing.
- **Hill B — Pure-Blood TrueType + CFF1 PDF Font Subsetting (`5.8×–14.5×` Smaller PDFs):**
  - Implemented pure-Blood TrueType (`glyf`/`loca`/`hmtx`/`head`/`hhea`/`maxp`/`cmap`/`name`/`OS/2`/`post` + transitive composite-glyph closure) and CFF1 font subsetting (`pkg/otf/src/{subset,subset_cff,subset_tests}.blood`), `FlateDecode` stream compression, PDF Type 2 axial shadings & `/SMask`, O(1) destination lookup, and per-glyph vertical `Tm` assembly positioning (`y_offset` + `y_advance_raw`) in `pkg/pdf`.
  - Corpus PDF sizes dropped from **`3.16–9.29 MiB` → `542 KiB–1.14 MiB`**: **`02-academic-paper.pdf` (`624,929 B`) is now smaller than both upstream Rust (`630,346 B`) and MoonBit (`655,338 B`)**, and `04-stress-tables-math.pdf` (`1,142,582 B`) beats MoonBit (`1,170,029 B`) and is within `1.3%` of Rust (`1,127,585 B`).
  - All 4 PDFs pass strict xref auditing (`0` bad xrefs, `0` `__loc_` leaks), exact page counts (`11, 11, 41, 20`), Apple PDFKit text extraction (`281,172` extracted chars, **`fffd = 0`**), and visual PNG inspection across covers, tables, 2-column footnotes, IEEE bibliographies, and stretched multi-part math delimiters.
- **Hill C — Convergence-Pass & Layout Memoization + Memory Trim (`3.0×–13.5×` Faster, `4.0×–5.4×` Lower Peak Memory on `03`):**
  - Eliminated hot-path cloning (`saved_scopes.base.clone()` in `eval`, pooled `FlowPiece.page_cfg`), reused `RealizeSession` across convergence passes, added deterministic `FlwPairMemo` + `marg_frame_memo` + hoisted `PageElem.{header,footer}` marginal slot extraction, added zero-copy CFF1 parsing and `cff_fast.blood` SVG path emission (`8–12 ms` SVG export — **`84×–317×` faster** than Round 4's `1.0–3.2s`!).
  - Native arm64 compile times fell **`3.0×–13.5×`** (`6.7–53.2s → 2.1–9.6s`); Wasm32 warm compile times fell **`2.5×–10.0×`** (`7.2–62.1s → 2.8–13.2s`); Wasm32 peak linear memory on 41-page `03-magpie-anthology` dropped **`4.0×`** (`1.78 GiB → 455.8 MiB`) and native peak footprint dropped **`5.4×`** (`1,897 MB → 353 MB`).
  - **Smallest freestanding Wasm32 binary of all 3 languages (`11.31 MiB` raw / `4.19 MiB` gzip-9, `Imports: []`):** V8 compiles in `5.87 ms`, instantiates in **`0.16 ms`**, and achieves **8 / 8 byte-for-byte Native == Wasm32 parity** across all 4 PDFs & 4 SVGs.

---

## 1. Stage-by-Stage Differential Scoreboard (All 15 Stages)

Measured directly on `main` with `./_build/runner <stage>` and `python3 tools/classify.py <stage>`:

```
syntax       [████████████████████] 100.00%  ( 3,792 /  3,792)   2.36s
ast          [████████████████████] 100.00%  ( 3,792 /  3,792)   2.48s
reparse      [████████████████████] 100.00%  ( 3,792 /  3,792)   2.52s
font         [████████████████████] 100.00%  (    86 /     86)   3.68s
break        [████████████████████] 100.00%  (12,734 / 12,734)   4.95s
shape        [████████████████████] 100.00%  ( 4,598 /  4,598)   0.25s
shape-hb     [████████████████████] 100.00%  ( 2,250 /  2,250)   0.32s
html         [████████████████████] 100.00%  (   508 /    508)   1.76s
pdftags      [████████████████████] 100.00%  (   133 /    133)   0.89s
realize      [████████████████████]  99.82%  ( 3,785 /  3,792)   8.84s
eval         [████████████████████]  99.74%  ( 3,782 /  3,792)   6.58s  (100% non-plugin)
pdf-semantic [████████████████████]  99.65%  ( 2,291 /  2,299)  10.52s  (99.83% non-PDF-img)
svg          [███████████████████▉]  99.52%  ( 2,288 /  2,299)   9.39s  (99.69% non-PDF-img)
render       [███████████████████▉]  99.30%  ( 2,283 /  2,299)  18.02s  (99.52% non-PDF-img/panic)
paged        [██████████▌         ]  52.33%  ( 1,203 /  2,299)   9.70s
───────────────────────────────────────────────────────────────────────
TOTAL        [███████████████████▌]  97.60%  (47,317 / 48,479)  82.27s  (0 crashes, 0 missing)
```

### Round 4 → Round 5 Progression Summary

| Stage | Round 3 (`0c8cfcb`) | Round 4 (`c620bc5`) | **Round 5 (`main`)** | Round 5 Gain | Wall Time (R4 → R5) |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `pdftags` (`/133`) | 104 (78.20%) | 133 (100.00%) | **133 (100.00%)** | ±0 (held) | `1.75s → 0.89s` (1.97×) |
| `pdf-semantic` (`/2,299`) | 1,943 (84.52%) | 2,248 (97.78%) | **2,291 (99.65%)** | **+43** | `19.79s → 10.52s` (1.88×) |
| `render` (`/2,299`) | 1,948 (84.73%) | 2,243 (97.56%) | **2,283 (99.30%)** | **+40** | `41.00s → 18.02s` (2.28×) |
| `svg` (`/2,299`) | 1,920 (83.51%) | 2,242 (97.52%) | **2,288 (99.52%)** | **+46** | `28.64s → 9.39s` (3.05×) |
| `paged` (`/2,299`) | 783 (34.06%) | 1,200 (52.20%) | **1,203 (52.33%)** | **+3** | `19.63s → 9.70s` (2.02×) |
| **Total** (`/48,479`) | 45,816 (94.51%) | 47,185 (97.33%) | **47,317 (97.60%)** | **+132** | **`166.68s → 82.27s` (2.03×)** |
| Blood unit tests | 268 / 268 | 268 / 268 | **297 / 297** | **+29** | — |

### Visual Pass Rate by Upstream Test Directory (`svg` / `render` / `pdf-semantic`)

| Directory | `svg` | `render` | `pdf-semantic` | Highlights |
| :--- | ---: | ---: | ---: | :--- |
| `math` | **403 / 403 (100.0%)** | **403 / 403 (100.0%)** | **403 / 403 (100.0%)** | **100% across all 3 stages** |
| `pdftags` (visual) | **118 / 118 (100.0%)** | **118 / 118 (100.0%)** | **118 / 118 (100.0%)** | **100% across all 3 stages** (up from 109/111/114 in R4) |
| `styling` | **93 / 93 (100.0%)** | **93 / 93 (100.0%)** | **93 / 93 (100.0%)** | **100% across all 3 stages** |
| `scripting` | **42 / 42 (100.0%)** | **42 / 42 (100.0%)** | **42 / 42 (100.0%)** | **100% across all 3 stages** |
| `foundations` | **37 / 37 (100.0%)** | **37 / 37 (100.0%)** | **37 / 37 (100.0%)** | **100% across all 3 stages** |
| `syntax` / `pdf` / `format` / `symbols` / `html` / `loading` | **36 / 36 (100.0%)** | **36 / 36 (100.0%)** | **36 / 36 (100.0%)** | **100% across all 3 stages** |
| `text` | **164 / 164 (100.0%)** | 163 / 164 (99.4%) | **164 / 164 (100.0%)** | 100% `svg` & `pdf-semantic`; 1 `render`-only `f32` group rounding (`coma`) |
| `introspection` | **65 / 65 (100.0%)** | **65 / 65 (100.0%)** | 64 / 65 (98.5%) | 100% `svg` & `render`; 1 `pdf`-only (`convergence-query-first-and-unique`) |
| `model` | **298 / 299 (99.7%)** | 294 / 299 (98.3%) | **298 / 299 (99.7%)** | Only `issue-785-cite-locate` fails `svg`/`pdf`; 4 more `render`-only `f32` rounding |
| `layout` | 802 / 808 (99.3%) | 803 / 808 (99.4%) | **806 / 808 (99.8%)** | 1 all-3 (`columns-balanced-figures`), 4 1-ULP `columns-balanced*` in `svg`, 1 `svg`-only (`issue-622`), 1 `pdf`-only (`footnote-break-across-pages-float`) |
| `visualize` | 230 / 234 (98.3%) | 229 / 234 (97.9%) | 230 / 234 (98.3%) | **100% of all non-PDF images** (4 `image-pdf-*` + 1 `<panic>` golden in `render`) |

---

## 2. Real-World 4-Doc Corpus Verification & Before/After Benchmarks

All 4 real multi-page documents from `typst-workers-bench/docs-corpus/` were compiled with `--today 2026-12-17`, the exact 17 corpus fonts (`9.23 MiB`), and 4 embedded assets (`photo.jpg`, `diagram.png`, `chart.svg`, `refs.bib`) on Apple Silicon `arm64`, using both `_build/typst-blood` (`11.83 MiB`) and `_build/typst_blood.opt.wasm` (`11.31 MiB` raw / `4.19 MiB` gzip-9) in Node.js v26.13.0 (V8).

### 2A. Exact Parity Matrix (Distinguishing Blood vs. Rust `0.15.1` AND Blood Native vs. Blood Wasm32)

| Document | Pages (Ref) | Blood SVG vs. Upstream Rust `0.15.1` SVG | SVG Bytes (Blood / Rust) | Verified SVG SHA-256 (Rust == Native == Wasm32) | Blood Native vs. Blood Wasm32 Parity |
| :--- | ---: | :--- | ---: | :--- | :--- |
| `01-magazine-essay` | **11 / 11** | **100% SHA-256 EXACT (11/11 pages)** | `5,490,268 / 5,490,268` | `a44dd14488b9bcdb6d257bc68c0d795b3e959136a8c6dc748b4e4e22f80d85f3` | **EXACT** (PDF & SVG) |
| `02-academic-paper` | **11 / 11** | **100% SHA-256 EXACT (11/11 pages)** | `6,438,828 / 6,438,828` | `532675b61f831c10f1975b7f9b605a2388658c315963348c41298009e86838e1` | **EXACT** (PDF & SVG) |
| `03-magpie-anthology` | **41 / 41** | **100% SHA-256 EXACT (41/41 pages)** | `13,296,664 / 13,296,664` | `536a85efa1b88c4188462ee5c17c46d5720c0eba7178e1be6e16dbd104808345` | **EXACT** (PDF & SVG) |
| `04-stress-tables-math` | **20 / 20** | **100% SHA-256 EXACT (20/20 pages)** | `7,374,836 / 7,374,836` | `628f09547f9353c33df0371f72c382aa9660f6747d8c568ce0ca81d6e21916c2` | **EXACT** (PDF & SVG) |
| **Total** | **83 / 83** | **4 / 4 (100.00% byte-for-byte)** | **`32,600,596 / 32,600,596`** | **4 / 4 exact Rust `0.15.1` SHA-256** | **8 / 8 byte-for-byte** |

### 2B. Pure-Blood PDF Font Subsetting & Integrity (Round 4 → Round 5 vs. Rust `0.15.1` & MoonBit)

| Document | Pages | Blood R4 PDF | **Blood R5 PDF** | R4 → R5 Shrink | Rust `0.15.1` PDF | MoonBit PDF | Blood R5 / Rust | Xrefs / Bad / PDFKit `fffd` |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |
| `01-magazine-essay` | 11 | 3,164,446 B | **542,412 B** | **5.83×** | 526,999 B | 539,065 B | `1.029×` | `491/491` ok · `0` bad · `43,289` chars (`fffd=0`) |
| `02-academic-paper` | 11 | 9,044,913 B | **624,929 B** | **14.47×** | 630,346 B | 655,338 B | **`0.991×`** (smaller!) | `861/861` ok · `0` bad · `55,496` chars (`fffd=0`) |
| `03-magpie-anthology` | 41 | 6,278,283 B | **1,070,450 B** | **5.87×** | 871,254 B | 910,100 B | `1.229×` | `1,716/1,716` ok · `0` bad · `125,518` chars (`fffd=0`) |
| `04-stress-tables-math` | 20 | 9,291,965 B | **1,142,582 B** | **8.13×** | 1,127,585 B | 1,170,029 B | `1.013×` (< MoonBit) | `742/742` ok · `0` bad · `56,869` chars (`fffd=0`) |

*(Note: PDF outputs are not expected to match Rust's PDF SHA-256 because Rust uses `krilla`'s object numbering and stream layout while `typst-blood` uses its own pure-Blood PDF 1.7 writer; all 4 PDFs pass 100% xref validation, 0 `__loc_` leaks, 0 `U+FFFD` text extraction failures in Apple PDFKit, and visual inspection of rendered PNG pages.)*

### 2C. Latency & Memory Before (Round 4) vs. After (Round 5) — Native arm64 & Node/V8 Wasm32

| Document | Format | Native CLI R4 → **R5** (Speedup) | Native Export R4 → **R5** | Node/V8 Wasm32 Warm R4 → **R5** (Speedup) | Wasm32 Cold R5 | Wasm32 / Native | Wasm32 Linear Mem R4 → **R5** | Native Peak Footprint R5 |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `01-magazine-essay` | PDF | `6,706 →` **`2,081 ms`** (**3.22×**) | `22 → 35 ms` | `7,237 →` **`2,883 ms`** (**2.51×**) | `3,126 ms` | `1.39×` | `292 →` **`178.9 MiB`** | `119.7 MiB` |
| `01-magazine-essay` | SVG | `7,782 →` **`2,065 ms`** (**3.77×**) | `1,180 →` **`9 ms`** (131×) | `8,735 →` **`2,792 ms`** (**3.13×**) | `2,851 ms` | `1.35×` | `292 →` **`178.9 MiB`** | `117.3 MiB` |
| `02-academic-paper` | PDF | `15,870 →` **`5,336 ms`** (**2.97×**) | `70 → 82 ms` | `18,058 →` **`6,805 ms`** (**2.65×**) | `6,933 ms` | `1.28×` | **`317.8 MiB`** | `314.1 MiB` |
| `02-academic-paper` | SVG | `18,129 →` **`5,280 ms`** (**3.43×**) | `2,267 →` **`8 ms`** (283×) | `20,756 →` **`6,569 ms`** (**3.16×**) | `6,786 ms` | `1.24×` | **`317.8 MiB`** | `315.0 MiB` |
| `03-magpie-anthology` | PDF | `41,589 →` **`9,613 ms`** (**4.33×**) | `68 → 76 ms` | `42,913 →` **`13,184 ms`** (**3.25×**) | `13,307 ms` | `1.37×` | `1,823 →` **`455.8 MiB`** (**4.00×**) | `336.9 MiB` |
| `03-magpie-anthology` | SVG | `44,717 →` **`9,579 ms`** (**4.67×**) | `3,166 →` **`10 ms`** (317×) | `47,446 →` **`12,853 ms`** (**3.69×**) | `13,265 ms` | `1.34×` | `1,823 →` **`455.8 MiB`** (**4.00×**) | `336.5 MiB` |
| `04-stress-tables-math` | PDF | `52,417 →` **`4,074 ms`** (**12.87×**) | `108 → 124 ms` | `60,932 →` **`6,318 ms`** (**9.64×**) | `7,072 ms` | `1.55×` | **`486.0 MiB`** | `381.7 MiB` |
| `04-stress-tables-math` | SVG | `53,165 →` **`3,976 ms`** (**13.37×**) | `1,008 →` **`12 ms`** (84×) | `62,063 →` **`6,153 ms`** (**10.09×**) | `6,963 ms` | `1.55×` | **`486.0 MiB`** | `380.7 MiB` |

*(Note: `01-magazine-essay` in Round 4 only produced 10 pages due to a 2-column float/footnote divergence; Round 5 produces the exact 11-page layout while still running 3.2×–3.8× faster.)*

---

## 3. 3-Way WebAssembly Comparison: Rust vs. MoonBit vs. Blood

Comparing `typst-blood` (`_build/typst_blood.opt.wasm`, Node.js v26/V8 on Apple Silicon `arm64`) against the published local `workerd` (V8) numbers for upstream Rust WASM (`opt-level = "z"`, full LTO) and MoonBit (`typst.mbt`, WasmGC & Linear WASM) from `typst-workers-bench/results/local-bench.json`:

| Metric | Rust WASM (`opt-level="z"`, LTO) | MoonBit Linear WASM | MoonBit WasmGC | **Blood (`typst-blood`, Round 5)** |
| :--- | ---: | ---: | ---: | ---: |
| Memory Model | Zero-GC ownership (`dlmalloc`) | Linear RC | V8 WasmGC nursery | **Zero-GC ownership (linear)** |
| Raw `.wasm` (pre-`wasm-opt`) | 21.00 MiB | 26.24 MiB | 17.47 MiB | **12.16 MiB** |
| **`wasm-opt -Oz` Raw Size** | 19.02 MiB | 23.56 MiB | 15.26 MiB | **11.31 MiB** (smallest!) |
| **`wasm-opt -Oz` Gzip-9 Size** | 7.67 MiB | 5.34 MiB | 5.06 MiB | **4.19 MiB** (**1.83× smaller than Rust, 1.21× smaller than WasmGC!**) |
| `code` / `data` Sections Raw | 10.09 / 8.87 MiB | 4.85 / 18.66 MiB | 4.68 / 0.78 MiB (+9.41 MiB) | **9.94 / 1.36 MiB** |
| Host Imports | `0` | `0` | JS string builtins (`wasm:js-string`) | **`0` (`Imports: []`)** |
| V8 Instantiation | 1 ms | 6 ms | 29 ms | **`0.16 ms`** (`5.87 ms` compile) |
| Corpus SVG SHA-256 Parity vs. Rust `0.15.1` | 4 / 4 (baseline) | 4 / 4 | 4 / 4 | **4 / 4 (100% — 83/83 pages)** |
| Corpus PDF Sizes (`01` / `02` / `03` / `04`) | 527 / 630 / 871 / 1,128 KB | 539 / 655 / 910 / 1,170 KB | 539 / 655 / 910 / 1,170 KB | **542 / 625 / 1,070 / 1,143 KB** |
| Warm Wasm Compile (`01` / `02` / `03` / `04` SVG) | 302 / 281 / 606 / 616 ms | 502 / 501 / 908 / 1,278 ms | 275 / 274 / 505 / 582 ms | **2,792 / 6,569 / 12,853 / 6,153 ms** |
| Wasm Linear Memory (`01` / `02` / `03` / `04` SVG) | 133 / 74 / 140 / 173 MiB | 150 / 150 / 150 / 300 MiB | 5.3 / 6.3 / 12.8 / 7.1 MiB (+V8 GC heap) | **179 / 318 / 456 / 486 MiB** |

**Honest 3-way architectural takeaway:**
- **Correctness parity achieved:** All three engines (Rust `0.15.1`, MoonBit `typst.mbt`, and Blood `typst-blood`) now produce **100% bit-for-bit identical SVGs (4/4 SHA-256, 83/83 pages, 32.6 MB)** and comparable subsetted PDFs (`542 KB–1.14 MB`, with Blood smallest of all three on `02-academic-paper.pdf`).
- **Bundle size & zero-import startup winner:** Blood remains the smallest standalone WebAssembly Typst binary (`4.19 MiB` gzip-9, `0` host imports, `0.16 ms` V8 instantiation) — well under Cloudflare Workers' 10 MiB compressed limit.
- **Remaining performance & memory gap vs. Rust/MoonBit:** Despite Round 5's `3.0×–13.5×` speedup and `4.0×` Wasm32 memory reduction on `03`, Blood's warm Wasm32 compile latency (`2.8–12.9s`) and peak linear memory (`179–486 MiB`) remain roughly `9×–21×` slower and `1.3×–4.3×` higher in linear memory than Rust `workerd` (`0.28–0.62s`, `74–173 MiB`). Closing that remaining gap requires full `comemo`-style tracked cross-pass memoization on `realize` / `inline` / `grid` subtrees (avoiding re-shaping unchanged paragraphs across convergence passes) and region/arena reclamation in Blood's `wasm32` allocator so transient pass frames return to the free list instead of raising linear memory high-water marks.

---

## 4. Major Round 5 Engineering Milestones (Waves 26–39)

1. **4 / 4 Real-World Corpus Exact SHA-256 Parity (`01`–`04`, `83 / 83` pages):**
   - `01-magazine-essay` (`10p → 11p`, exact `5,490,268 B`): Fixed multi-column `ColumnsElem` parent-scoped bottom float anchoring, footnote origin migration prohibition inside `ColumnsElem` (`in_cols_elem`), `rz_wrap_layout_fragment_pairs` common `StyleChain` trunk preservation (`trunk_from_pairs`), `grd_layout_figure_elem_kc` natural-width centering + hyphen overhang accounting, raw TS-in-JS brace-space tokenization (`raw_langs.blood`), and show-raw/footnote realization.
   - `02-academic-paper` (exact `6,438,828 B`): Achieved 25/25 IEEE bibliography entry parity (`cite.blood` + `Breakpoint::Normal.trim` trailing-space trimming in `inline.blood`), unsplit breakable auto grid-row splitting (`grd_pager_layout_row`), and `eq:plancherel` math sizing.
   - `03-magpie-anthology` (exact `13,296,664 B`): Fixed URL line breaking, footnote/link realization, and raw-in-strong/footnote styling across all 41 pages.
   - `04-stress-tables-math` (exact `7,374,836 B`): Fixed inner-to-outer `Length` folding (`raw.blood`) and `Em(0.85)` relative font scaling in `flow.blood` to eliminate the final 1-ULP `<symbol id>` hash mismatch.
2. **Pure-Blood OpenType Font Subsetter & Modern PDF Export (`pkg/otf`, `pkg/pdf`):**
   - Added pure-Blood TrueType (`pkg/otf/src/subset.blood`) and CFF1 (`pkg/otf/src/subset_cff.blood`) subsetters with transitive composite-glyph closure and 29 new unit tests (`subset_tests.blood`).
   - Added `FlateDecode` stream compression, PDF Type 2 axial shadings & `/SMask` transparency, O(1) destination maps, `PagedPosition::ORIGIN` fallback, and multi-glyph vertical `Tm` emission for stretched math delimiters (`y_offset` + `y_advance_raw`).
3. **Convergence-Pass Memoization, Zero-Copy CFF1 & Fast SVG Export (`pkg/layout`, `pkg/otf`, `pkg/svg`, `pkg/eval`, `pkg/realize`):**
   - Added `FlwPairMemo`, `marg_frame_memo`, hoisted `PageElem.{header,footer}` marginal slot extraction (`flw_extract_marg_slots_content`), `RealizeSession` reuse across convergence passes, pooled `FlowPiece.page_cfg`, eliminated `saved_scopes.base.clone()` in `pkg/eval/src/call.blood`, and implemented zero-copy CFF1 parsing + `pkg/svg/src/cff_fast.blood` (`8–12 ms` SVG export across 11–41 pages).
4. **Closing 34 of 36 Non-PDF-Image All-3 Failures (`36 → 2`) & Unmasking Delayed Assertions:**
   - Fixed `query-within` heading-body tracking and `parent_loc` footnote grouping, unmasking `"Assertion failed"` delayed-error checking in `tools/runner/src/{svg,render,pdf}_stage.blood`, while resolving balanced-column, footnote, grid-header/footer, outline, and introspection edge cases to lift `svg` to `99.52%`, `render` to `99.30%`, and `pdf-semantic` to `99.65%`.

---

## 5. Honest Analysis of Remaining Failures

### `eval` (`3,782 / 3,792`, 99.74%) & `realize` (`3,785 / 3,792`, 99.82%)
- **10 / 10** remaining `eval` failures are `foundations/plugin.txt` (requires an embedded `wasmi` WebAssembly plugin VM).
- **7** remaining `realize` failures: 4 plugin cases, 2 `tiling-relative-*` validation cases, 1 `measure-counter-width`.

### `svg` (`2,288 / 2,299`), `render` (`2,283 / 2,299`), `pdf-semantic` (`2,291 / 2,299`)
Across the entire 2,299-test Typst visual suite, **only 2 non-PDF-image tests fail all three stages simultaneously** (`layout/columns.txt::columns-balanced-figures` and `model/cite.txt::issue-785-cite-locate`):
1. **PDF-as-image (`visualize/image.txt::image-pdf-*`, 4 cases across all 3 stages) & `<panic>` golden (`visualize/tiling.txt::tiling-negative-area`, 1 `render`-only):** Requires an embedded PDF-as-image rasterizer (`hayro`) or deliberately panicking on negative-area tilings.
2. **Remaining non-PDF-image all-3 failures (2 cases):** `layout/columns.txt::columns-balanced-figures` (balanced-column figure placement) and `model/cite.txt::issue-785-cite-locate` (citation location height).
3. **Single-stage residual diffs (`5` `svg`-only, `2` `pdf`-only, `9` `render`-only):**
   - `svg`-only (`5`): 4 sub-ULP `columns-balanced*` `translate(x 0)` rounding diffs + `layout/hide.txt::issue-622-hide-meta-cite`.
   - `pdf`-only (`2`): `introspection/convergence.txt::convergence-query-first-and-unique` and `layout/flow/footnote.txt::footnote-break-across-pages-float` (link destination coordinates).
   - `render`-only (`9`): `f32` per-group `pre_translate` rounding from frame-group nesting (`linebreak-link`, `linebreak-link-ip-host`, `footnote-nested`, `footnote-in-list`, `list-mix`, `issue-5719-terms-nested`, `terms-built-in-loop`, `outline-indent-auto`, `coma`) — all 9 already pass `svg` AND `pdf-semantic` byte-identically.

### `paged` (`1,203 / 2,299`, 52.33%)
`paged` enforces strict IEEE-754 64-bit hex equality (`f64:...`), exact source spans, and exact internal `Frame`/`Group` item counts (`TagStart`/`TagEnd` and soft-group nesting). Of the `1,085` cases that already pass `svg` byte-for-byte yet fail `paged`, the remaining gaps are primarily internal soft-group / `pdf-marker-tag` item counts, 1-ULP `frame:size` hex differences, `content:par` repr formatting, and diagnostic hint lines.

---

## 6. Package Inventory (`297,004 LoC`, `230` Files)

| Package | Files | Blood LoC | Role |
| :--- | ---: | ---: | :--- |
| `pkg/layout` | 10 | 65,947 | Flow, balanced columns, floats, footnotes, grids/tables, inline shaping/wrapping, convergence-pass memoization, OpenType `MATH` (403/403) |
| `pkg/library` | 25 | 42,512 | 144 elements, 301 functions, 39 types, codex symbols, CMYK ICC A2B0 LUT, 15 colormaps, 114 HTML tags, JSON/TOML/YAML/CSV/XML/CBOR |
| `pkg/shape` | 32 | 29,029 | 100% HarfBuzz-conformant OpenType GDEF/GSUB/GPOS shaper across all major scripts |
| `pkg/render` | 21 | 23,762 | Exact RGBA8 Bezier/hairline/gradient/tiling/glyph rasterizer, PNG/JPEG/GIF/WebP/SVG/COLR/SVGinOT decoders, PNG encoder |
| `pkg/pdf` | 6 | 22,249 | PDF 1.7 exporter with pure-Blood TTF/CFF1 subsetting, `FlateDecode`, Type 2 shadings & `/SMask`, multi-glyph vertical `Tm`, **100% PDF/UA tags (133/133)** |
| `pkg/realize` | 13 | 19,552 | Show/set realization with `RealizeSession` reuse, regex show rules, grid validation, outlines, citations, footnotes, syntax highlighting |
| `pkg/otf` | 23 | 16,048 | 100% byte-identical SFNT, `cmap`, `glyf`, zero-copy `CFF`/`CFF2`, variable font tables, `COLR` v0/v1, `MATH`, `SVG `, + pure-Blood TTF & CFF1 subsetters |
| `pkg/html` | 12 | 14,967 | 100% byte-identical HTML5 DOM/encoder, MathML IR, BibTeX/CSL, base64 images, inline SVG frames |
| `tools/runner` | 16 | 13,618 | 15-stage native Blood differential test runner + test prelude |
| `pkg/textbreak` | 14 | 12,828 | 100% byte-identical UAX#14/29/9 Bidi, Hypher tries, ICU4X Thai LSTM |
| `pkg/syntax` | 17 | 12,792 | 100% byte-identical lexer, parser, red/green tree, spans, `Lines`, typed AST, incremental reparser |
| `pkg/eval` | 16 | 9,295 | 100% non-plugin VM, scopes, closures, modules/imports, rules, context/introspection builtins |
| `pkg/svg` | 8 | 8,788 | Byte-identical SVG exporter, fast CFF1 outline emitter (`cff_fast.blood`), pure-Blood `usvg`/`kurbo` SVG-in-OT normalizer, O(1) `<defs>` dedup |
| `pkg/unicode` | 4 | 2,452 | Generated Unicode property tables & UAX#29 grapheme clusters |
| `pkg/utils` | 6 | 1,213 | Scalar math, rounding, SipHash-1-3, bitsets |
| `cli` | 2 | 852 | `typst-blood` CLI (`compile`, `parse`, `eval`, `--root`, `--font-path`, `--today`, `--ppi`) |
| `pkg/frame` | 2 | 642 | `Frame`, `FrameItem`, `PagedDocument`, `Transform`, `Curve`, `Shape`, `TextItem` |
| `pkg/wasm` | 2 | 455 | Zero-import freestanding `wasm32-unknown-unknown` `@export` entrypoints |
| `workspace.blood` | 1 | 3 | Workspace manifest |
| **Total** | **230** | **297,004** | **297 / 297 Blood unit tests passing · 444+ commits · 0 compiler ICEs** |
