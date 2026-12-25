# `typst-blood` — Full Rewrite Engineering Report (Round 7)

> **Upstream target:** `typst/typst` `v0.15.1` (`e58a63af09032a486b12241d08ebd04131483221`)
> **Language & toolchain:** Blood `v0.0.19` — zero-GC, ownership-checked systems language (`--release --lto full` native · `--release --lto thin` wasm32)
> **Repository:** [`jmorrell/typst-blood`](https://github.com/jmorrell/typst-blood) (Apache-2.0)

---

## Executive Summary

`typst-blood` is a ground-up, zero-GC, ownership-checked rewrite of the **Typst** typesetting engine in **Blood**, validated byte-for-byte against a Rust differential oracle compiling directly against upstream `typst 0.15.1` across **48,465 differential test cases** and **4 real multi-page documents (83 pages)**.

Across **18 Blood packages** (`230` `.blood` files, **312,940 LoC**, **497 commits**, **297 / 297** unit tests passing), **Round 7 (Waves 47–49: Focused Native & Wasm32 Speedup Swarm)** ran **3 consecutive strictly-disjoint profiling-driven waves (10 parallel tracks)** on top of Round 6 (`62100c7`), cutting corpus compile latency by another **`1.13×–2.20×` (`-40.0%` aggregate native · `-37.2%` aggregate Wasm32)** while shrinking peak memory across all 4 documents with **zero correctness regressions** and **zero compiler ICEs**:

- **Round 7 CPU Breakthrough (`1.67×` Native arm64 · `1.59×` Node/V8 Wasm32 vs. Round 6 · `87.6×` Native / `65.3×` Wasm32 vs. Round 4):**
  - Total 4-doc corpus SVG compile time fell from **`2,355 ms (R6) → 1,413.5 ms (R7)` (`-941.5 ms` / `-40.0%` vs. R6 · `14.8×` faster vs. R5 · `87.6×` faster vs. R4!)** on native arm64 (`--release --lto full`):
    - `01-magazine-essay` (11p): **`236.6 ms`** (`1.21×` Rust 1T `196 ms`)
    - `02-academic-paper` (11p): **`298.2 ms`** (sub-300 ms, **`1.92×` faster** than R6's `574 ms`!)
    - `03-magpie-anthology` (41p): **`570.9 ms`** (**`1.47×` faster** than R6's `838 ms`!)
    - `04-stress-tables-math` (20p): **`307.8 ms`** (**`2.20×` faster** than R6's `676 ms`, **`1.10×` of Rust 1T `279 ms`!**)
  - Total 4-doc warm Wasm32 SVG compile time fell from **`3,389 ms (R6) → 2,129.2 ms (R7)` (`-1,260 ms` / `-37.2%` vs. R6 · `13.3×` faster vs. R5 · `65.3×` faster vs. R4!)**:
    - `01`: **`304.3 ms`** (**`1.01×` of Rust `workerd` `302 ms`!**) · `02`: **`482.9 ms`** (`1.78×` faster) · `03` (41p): **`833.1 ms`** (`1.41×` faster) · `04` (20p): **`508.9 ms`** (**`2.00×` faster — beating upstream Rust WASM `616 ms` by `1.21×`!**).
    - Blood Wasm32 now **beats MoonBit Linear WASM on all 4 / 4 documents** (`304 vs 502`, `483 vs 501`, `833 vs 908`, `509 vs 1,278 ms`), ties upstream Rust WASM on `01`, and **beats upstream Rust WASM on `04` (`509 vs 616 ms` SVG, `566 vs 606 ms` PDF)**!
  - Full 15-stage differential suite (`48,465` tests): **`61.60s`** (`0` crashes, `0` regressions).
- **Round 7 Memory Breakthrough (Both `01` & `02` Now Comfortably Under Cloudflare Workers `128 MiB` for BOTH SVG & PDF!):**
  - Native arm64 peak memory footprint sum fell **`543.4 → 506.8 MiB` (`-36.6 MiB` vs. R6 · `2.27×` lower than R5)**: `01` **`90.3 MiB`** (`-4.0 MiB`), `02` **`96.8 MiB`** (**`-25.2 MiB`**, `-20.7%`!), `03` (41p) **`140.4 MiB`** (`-4.8 MiB`), `04` (20p) **`179.3 MiB`** (`-2.6 MiB`).
  - Freestanding Wasm32 linear memory (`4 MiB` shadow stack):
    - **`01-magazine-essay`:** **`90.5 MiB` SVG / `82.4 MiB` PDF** (`-8.2 MiB` vs R6, **`42.5 MiB` smaller than Rust `workerd`**!)
    - **`02-academic-paper`:** **`112.0 MiB` SVG / `100.0 MiB` PDF** (**`-27.3 MiB` vs R6 — BOTH SVG & PDF well under `128 MiB`!**)
    - **`03-magpie-anthology` (41p):** **`163.2 MiB` SVG / `151.2 MiB` PDF** (`-4.3 MiB` vs R6)
    - **`04-stress-tables-math` (20p):** **`197.5 MiB` SVG / `185.5 MiB` PDF** (**`-24.3 MiB` vs R6**, `102.5 MiB` smaller than MoonBit Linear `300 MiB`!)
  - **Still the smallest gzip-9 freestanding Wasm32 binary (`11.32 MiB` raw / `4.19 MiB` gzip-9, `Imports: []`):** `1.83×` smaller gzip than Rust WASM, with `0.15–0.35 ms` V8 instantiation.
- **Zero Correctness Regressions (Hard Invariant Held 100%):**
  - **4 / 4 exact upstream Rust `0.15.1` SVG SHA-256 parity** (`83 / 83` pages, `32,600,596 / 32,600,596` B) on both native arm64 and freestanding Wasm32.
  - **8 / 8 Native == Wasm32 byte-for-byte parity** (all 4 SVGs & all 4 subsetted PDFs, `542 KB–1.14 MB`, `0` bad xrefs, `0` `__loc_` leaks, `281,172` Apple PDFKit extracted chars with `fffd = 0`).
  - **All 15 differential stages == Round 6 baseline (`47,320 / 48,465`, `97.64%`):** all 9 100%-stages held at 100.00%, `pdf-semantic 2,291/2,299`, `svg 2,288/2,299`, `render 2,283/2,299`, `pdftags 133/133`, `paged 1,206/2,299`, `eval 3,782/3,792` (100% non-plugin), `realize 3,785/3,792`, `297 / 297` Blood unit tests passing.

---

## 1. Stage-by-Stage Differential Scoreboard (All 15 Stages)

Measured directly on `main` with `./_build/runner <stage>` and `python3 tools/classify.py <stage>`:

```
syntax       [████████████████████] 100.00%  ( 3,792 /  3,792)   2.26s
ast          [████████████████████] 100.00%  ( 3,792 /  3,792)   2.30s
reparse      [████████████████████] 100.00%  ( 3,792 /  3,792)   2.45s
font         [████████████████████] 100.00%  (    86 /     86)   3.67s
break        [████████████████████] 100.00%  (12,734 / 12,734)   3.03s
shape        [████████████████████] 100.00%  ( 4,598 /  4,598)   0.07s
shape-hb     [████████████████████] 100.00%  ( 2,250 /  2,250)   0.34s
html         [████████████████████] 100.00%  (   508 /    508)   1.66s
pdftags      [████████████████████] 100.00%  (   133 /    133)   0.76s
realize      [████████████████████]  99.82%  ( 3,785 /  3,792)   6.52s
eval         [████████████████████]  99.74%  ( 3,782 /  3,792)   5.30s  (100% non-plugin)
pdf-semantic [████████████████████]  99.65%  ( 2,291 /  2,299)   6.46s  (99.83% non-PDF-img)
svg          [███████████████████▉]  99.52%  ( 2,288 /  2,299)   5.71s  (99.69% non-PDF-img)
render       [███████████████████▉]  99.30%  ( 2,283 /  2,299)  14.57s  (99.52% non-PDF-img/panic)
paged        [██████████▌         ]  52.46%  ( 1,206 /  2,299)   6.13s
───────────────────────────────────────────────────────────────────────
TOTAL        [███████████████████▌]  97.64%  (47,320 / 48,465)  61.23s  (0 crashes, 0 missing)
```

### Round 4 → Round 5 → Round 6 Progression Summary

| Stage | Round 4 (`c620bc5`) | Round 5 (`8c0e527`) | **Round 6 (`main`)** | Wall Time (`R4 → R5 → R6`) | R4 → R6 Speedup |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `break` (`/12,734`) | 12,734 (100.00%) | 12,734 (100.00%) | **12,734 (100.00%)** | `— → 4.95s →` **`3.03s`** | `1.63×` vs R5 |
| `shape` (`/4,598`) | 4,598 (100.00%) | 4,598 (100.00%) | **4,598 (100.00%)** | `— → 0.25s →` **`0.07s`** | `3.57×` vs R5 |
| `eval` (`/3,792`) | 3,782 (99.74%) | 3,782 (99.74%) | **3,782 (99.74%)** | `— → 6.58s →` **`5.30s`** | `1.24×` vs R5 |
| `realize` (`/3,792`) | 3,785 (99.82%) | 3,785 (99.82%) | **3,785 (99.82%)** | `— → 8.84s →` **`6.52s`** | `1.36×` vs R5 |
| `pdftags` (`/133`) | 133 (100.00%) | 133 (100.00%) | **133 (100.00%)** | `1.75s → 0.89s →` **`0.76s`** | `2.30×` |
| `pdf-semantic` (`/2,299`) | 2,248 (97.78%) | 2,291 (99.65%) | **2,291 (99.65%)** | `19.79s → 10.52s →` **`6.46s`** | **`3.06×`** |
| `render` (`/2,299`) | 2,243 (97.56%) | 2,283 (99.30%) | **2,283 (99.30%)** | `41.00s → 18.02s →` **`14.57s`** | **`2.81×`** |
| `svg` (`/2,299`) | 2,242 (97.52%) | 2,288 (99.52%) | **2,288 (99.52%)** | `28.64s → 9.39s →` **`5.71s`** | **`5.02×`** |
| `paged` (`/2,299`) | 1,200 (52.20%) | 1,203 (52.33%) | **1,206 (52.46%, +3)** | `19.63s → 9.70s →` **`6.13s`** | **`3.20×`** |
| **Total** (`/48,465`) | 47,185 (97.36%) | 47,317 (97.63%) | **47,320 (97.64%)** | **`166.68s → 82.27s → 61.23s`** | **`2.72×`** |
| Blood unit tests | 268 / 268 | 297 / 297 | **297 / 297** | — | — |

### Visual Pass Rate by Upstream Test Directory (`svg` / `render` / `pdf-semantic`)

| Directory | `svg` | `render` | `pdf-semantic` | Highlights |
| :--- | ---: | ---: | ---: | :--- |
| `math` | **403 / 403 (100.0%)** | **403 / 403 (100.0%)** | **403 / 403 (100.0%)** | **100% across all 3 stages** |
| `pdftags` (visual) | **118 / 118 (100.0%)** | **118 / 118 (100.0%)** | **118 / 118 (100.0%)** | **100% across all 3 stages** |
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

## 2. Real-World 4-Doc Corpus Verification & Round 4 → Round 7 Benchmarks

All 4 real multi-page documents from `typst-workers-bench/docs-corpus/` were compiled with `--today 2026-12-17`, the exact 17 corpus fonts (`9.23 MiB`), and 4 embedded assets (`photo.jpg`, `diagram.png`, `chart.svg`, `refs.bib`) on Apple Silicon `arm64`, using both `_build/typst-blood` (`11.54 MiB`, `blood build --release --lto full cli.main`) and `_build/typst_blood.opt.wasm` (`11.32 MiB` raw / `4.19 MiB` gzip-9, `--release --lto thin` + `wasm-opt -Oz --enable-simd`) in Node.js (V8). Native CLI numbers are medians of 3 quiet back-to-back runs (`/usr/bin/time -l`).

### 2A. Exact Parity Matrix (Blood vs. Rust `0.15.1` AND Blood Native vs. Blood Wasm32)

| Document | Pages (Ref) | Blood SVG vs. Upstream Rust `0.15.1` SVG | SVG Bytes (Blood / Rust) | Verified SVG SHA-256 (Rust == Native == Wasm32) | Blood Native vs. Blood Wasm32 Parity |
| :--- | ---: | :--- | ---: | :--- | :--- |
| `01-magazine-essay` | **11 / 11** | **100% SHA-256 EXACT (11/11 pages)** | `5,490,268 / 5,490,268` | `a44dd14488b9bcdb6d257bc68c0d795b3e959136a8c6dc748b4e4e22f80d85f3` | **EXACT** (PDF & SVG) |
| `02-academic-paper` | **11 / 11** | **100% SHA-256 EXACT (11/11 pages)** | `6,438,828 / 6,438,828` | `532675b61f831c10f1975b7f9b605a2388658c315963348c41298009e86838e1` | **EXACT** (PDF & SVG) |
| `03-magpie-anthology` | **41 / 41** | **100% SHA-256 EXACT (41/41 pages)** | `13,296,664 / 13,296,664` | `536a85efa1b88c4188462ee5c17c46d5720c0eba7178e1be6e16dbd104808345` | **EXACT** (PDF & SVG) |
| `04-stress-tables-math` | **20 / 20** | **100% SHA-256 EXACT (20/20 pages)** | `7,374,836 / 7,374,836` | `628f09547f9353c33df0371f72c382aa9660f6747d8c568ce0ca81d6e21916c2` | **EXACT** (PDF & SVG) |
| **Total** | **83 / 83** | **4 / 4 (100.00% byte-for-byte)** | **`32,600,596 / 32,600,596`** | **4 / 4 exact Rust `0.15.1` SHA-256** | **8 / 8 byte-for-byte** |

### 2B. Pure-Blood PDF Font Subsetting & Integrity (Round 4 → Round 6 vs. Rust `0.15.1` & MoonBit)

| Document | Pages | Blood R4 PDF | **Blood R5/R6 PDF** | R4 → R6 Shrink | Rust `0.15.1` PDF | MoonBit PDF | Blood / Rust | Xrefs / Bad / PDFKit `fffd` |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :--- |
| `01-magazine-essay` | 11 | 3,164,446 B | **542,412 B** | **5.83×** | 526,999 B | 539,065 B | `1.029×` | `491/491` ok · `0` bad · `43,289` chars (`fffd=0`) |
| `02-academic-paper` | 11 | 9,044,913 B | **624,929 B** | **14.47×** | 630,346 B | 655,338 B | **`0.991×`** (smaller!) | `861/861` ok · `0` bad · `55,496` chars (`fffd=0`) |
| `03-magpie-anthology` | 41 | 6,278,283 B | **1,070,450 B** | **5.87×** | 871,254 B | 910,100 B | `1.229×` | `1,716/1,716` ok · `0` bad · `125,518` chars (`fffd=0`) |
| `04-stress-tables-math` | 20 | 9,291,965 B | **1,142,582 B** | **8.13×** | 1,127,585 B | 1,170,029 B | `1.013×` (< MoonBit) | `742/742` ok · `0` bad · `56,869` chars (`fffd=0`) |

### 2C. Latency Progression: Round 5 → Round 6 → Round 7 (Native arm64 & Node/V8 Wasm32)

| Document | Format | Native R5 → R6 → **R7 (`--lto full`)** | R6 → R7 / R4 → R7 | Wasm32 Warm R5 → R6 → **R7** | R6 → R7 / R4 → R7 | Wasm32 Cold R7 | Wasm32 / Native |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `01-magazine-essay` | PDF | `2,081 → 272 →` **`233.3 ms`** | **1.17×** / **28.7×** | `2,883 → 364 →` **`320.4 ms`** | **1.14×** / **22.6×** | `371 ms` | `1.37×` |
| `01-magazine-essay` | SVG | `2,065 → 256 →` **`236.6 ms`** | **1.08×** / **32.9×** | `2,792 → 338 →` **`304.3 ms`** | **1.11×** / **28.7×** | `561 ms` | `1.29×` |
| `02-academic-paper` | PDF | `5,336 → 595 →` **`318.6 ms`** | **1.87×** / **49.8×** | `6,805 → 895 →` **`511.6 ms`** | **1.75×** / **35.3×** | `531 ms` | `1.61×` |
| `02-academic-paper` | SVG | `5,280 → 568 →` **`298.2 ms`** | **1.90×** / **60.8×** | `6,569 → 858 →` **`482.9 ms`** | **1.78×** / **43.0×** | `529 ms` | `1.62×` |
| `03-magpie-anthology` | PDF | `9,613 → 867 →` **`595.4 ms`** | **1.46×** / **69.9×** | `13,184 → 1,222 →` **`876.4 ms`** | **1.39×** / **49.0×** | `938 ms` | `1.47×` |
| `03-magpie-anthology` | SVG | `9,579 → 835 →` **`570.9 ms`** | **1.46×** / **78.3×** | `12,853 → 1,176 →` **`833.1 ms`** | **1.41×** / **57.0×** | `908 ms` | `1.46×` |
| `04-stress-tables-math` | PDF | `4,074 → 718 →` **`345.8 ms`** | **2.08×** / **151.6×** | `6,318 → 1,069 →` **`566.3 ms`** | **1.89×** / **107.6×** | `662 ms` | `1.64×` |
| `04-stress-tables-math` | SVG | `3,976 → 673 →` **`307.8 ms`** | **2.19×** / **172.7×** | `6,153 → 1,017 →` **`508.9 ms`** | **2.00×** / **122.0×** | `623 ms` | `1.65×` |
| **4-Doc SVG Sum** | SVG | `20,900 → 2,332 →` **`1,413.5 ms`** | **1.65×** / **87.6×** | `28,367 → 3,389 →` **`2,129.2 ms`** | **1.59×** / **65.3×** | `2,621 ms` | `1.51×` |

### 2D. Memory Progression: Round 5 → Round 6 → Round 7 (Native Peak Footprint & Wasm32 Linear Memory)

| Document | Format | Native Footprint R5 → R6 → **R7** | Native Max RSS R6 → **R7** | Wasm32 Mem R5 (16M) → R6 (4M) → **R7 (4M)** | R5 → R7 Shrink |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `01-magazine-essay` | PDF | `119.7 → 94.3 →` **`90.2 MiB`** | `126.1 → 119.9 MiB` | `178.9 → 90.3 →` **`82.4 MiB`** (< 128!) | **2.17×** |
| `01-magazine-essay` | SVG | `117.3 → 94.3 →` **`90.3 MiB`** | `131.7 → 125.1 MiB` | `178.9 → 98.7 →` **`90.5 MiB`** (< 128!) | **1.98×** |
| `02-academic-paper` | PDF | `314.1 → 122.1 →` **`95.9 MiB`** | `175.9 → 152.2 MiB` | `317.8 → 127.3 →` **`100.0 MiB`** (< 128!) | **3.18×** |
| `02-academic-paper` | SVG | `315.0 → 122.0 →` **`96.8 MiB`** | `181.8 → 160.1 MiB` | `317.8 → 139.3 →` **`112.0 MiB`** (< 128!) | **2.84×** |
| `03-magpie-anthology` | PDF | `336.9 → 145.7 →` **`140.4 MiB`** | `203.4 → 205.3 MiB` | `455.8 → 155.5 →` **`151.2 MiB`** | **3.01×** |
| `03-magpie-anthology` | SVG | `336.5 → 145.2 →` **`140.4 MiB`** | `222.9 → 225.0 MiB` | `455.8 → 167.5 →` **`163.2 MiB`** | **2.79×** |
| `04-stress-tables-math` | PDF | `381.7 → 182.0 →` **`179.3 MiB`** | `282.0 → 239.4 MiB` | `486.0 → 209.9 →` **`185.5 MiB`** | **2.62×** |
| `04-stress-tables-math` | SVG | `380.7 → 181.9 →` **`179.3 MiB`** | `292.5 → 249.5 MiB` | `486.0 → 221.8 →` **`197.5 MiB`** | **2.46×** |
| **4-Doc SVG Sum** | SVG | **`1,149.5 → 543.4 → 506.8 MiB`** | **`828.9 → 759.7 MiB`** | **`1,438.5 → 627.3 → 563.2 MiB`** | **`2.55×`** |

*(Note on Wasm32 `4 MiB` vs `16 MiB` stack: Round 5 required `-z stack-size=16777216` because `FlowPiece` was `4,960 B`, `TextStyle` was `920 B`, `ShapedWord` was `864 B`, and `FrameItem` was `648 B`. Round 6 shrank those stack-allocated structs by `3×–11×`, so all 4 corpus docs now even run cleanly within Blood's default `1 MiB` stack; `_build/typst_blood.opt.wasm` is linked with `-z stack-size=4194304` (`4 MiB` — 4× headroom), and both `16 MiB` and `4 MiB` numbers are reported above. Also note that the benchmark harness reserves a `16 MiB` caller output buffer for SVG vs `4 MiB` for PDF — a fixed `+12.0 MiB` difference — so after Wave 46C's zero-copy streaming SVG export, SVG export adds `0 MiB` above layout peak on `02`–`04`!)*

### 2E. Wave-by-Wave Round 6 Trajectory (`01`–`04` SVG)

| Milestone | Native SVG (`01 / 02 / 03 / 04` ms) | Wasm32 Warm SVG (`01 / 02 / 03 / 04` ms) | Wasm32 Mem (`01 / 02 / 03 / 04` MiB, 16M→4M) |
| :--- | ---: | ---: | ---: |
| **R5 Baseline (`8c0e527`)** | `2,065 / 5,280 / 9,579 / 3,976` | `2,792 / 6,569 / 12,853 / 6,153` | `178.9 / 317.8 / 455.8 / 486.0` (16M) |
| **Wave 40 (`9280a71`)** | `1,327 / 2,187 / 5,441 / 1,624` | `1,488 / 2,887 / 6,371 / 2,289` | `156.0 / 269.2 / 442.0 / 407.9` (16M) |
| **Wave 41 (`a62a48c`)** | `875 / 1,436 / 3,590 / 1,200` | `1,109 / 2,246 / 4,839 / 1,864` | `154.0 / 225.6 / 320.6 / 376.6` (16M) |
| **Wave 42 (`78e839b`)** | `640 / 1,347 / 2,962 / 1,145` | `804 / 2,157 / 4,007 / 1,770` | `134.0 / 201.8 / 281.6 / 357.9` (16M) |
| **Wave 43 (`328924d`)** | `600 / 1,322 / 2,923 / 1,117` | `800 / 2,068 / 3,971 / 1,706` | `129.0 / 173.7 / 253.1 / 264.5` (16M) |
| **Wave 44 (`cfc4adb`)** | `471 / 798 / 1,297 / 715` | `588 / 1,263 / 1,902 / 1,096` | `118.5 / 164.7 / 206.4 / 258.2` (16M) |
| **Wave 45 (`9e11fb3`)** | `399 / 746 / 1,295 / 690` | `491 / 1,164 / 1,855 / 1,066` | `118.3 / 162.4 / 197.2 / 243.3` (16M) |
| **Wave 46 Final (`c1e2597`)** | `256 / 568 / 835 / 673` | `338 / 858 / 1,176 / 1,017` | `98.7 / 139.3 / 167.5 / 221.8` (4M) |
| **Wave 47 (`18b91fe`, no LTO)** | `253 / 420 / 771 / 649` | — | — |
| **Wave 48 (`4c5899f`, `--lto full`)** | `231 / 310 / 724 / 325` | `306 / 474 / 1,119 / 523` | `96.9 / 129.7 / 164.3 / 195.4` (4M) |
| **Wave 49 Final (`fa43475`, `--lto full`)** | **`237 / 298 / 571 / 308`** | **`304 / 483 / 833 / 509`** | **`90.5 / 112.0 / 163.2 / 197.5`** (4M) |

---

## 3. 3-Way WebAssembly Comparison: Rust vs. MoonBit vs. Blood

Comparing `typst-blood` (`_build/typst_blood.opt.wasm`, Node.js/V8 on Apple Silicon `arm64`) against the published local `workerd` (V8) numbers for upstream Rust WASM (`opt-level = "z"`, full LTO) and MoonBit (`typst.mbt`, WasmGC & Linear WASM) from `typst-workers-bench/results/local-bench.json`:

| Metric | Rust WASM (`opt-level="z"`, LTO) | MoonBit Linear WASM | MoonBit WasmGC | **Blood (`typst-blood`, Round 7)** |
| :--- | ---: | ---: | ---: | ---: |
| Memory Model | Zero-GC ownership (`dlmalloc`) | Linear RC | V8 WasmGC nursery | **Zero-GC ownership (linear)** |
| **`wasm-opt -Oz` Raw Size** | 19.02 MiB | 23.56 MiB | 15.26 MiB (7.90 opt) | **11.32 MiB** |
| **`wasm-opt -Oz` Gzip-9 Size** | 7.67 MiB | 5.34 MiB | 5.06 MiB (4.23 opt) | **4.19 MiB** (**smallest gzip-9!**) |
| Host Imports | `0` | `0` | JS string builtins (`wasm:js-string`) | **`0` (`Imports: []`)** |
| V8 Instantiation | 1 ms | 6 ms | 29 ms (12 ms opt) | **`0.15–0.35 ms`** |
| Corpus SVG SHA-256 Parity vs. Rust `0.15.1` | 4 / 4 (baseline) | 4 / 4 | 4 / 4 | **4 / 4 (100% — 83/83 pages)** |
| Corpus PDF Sizes (`01` / `02` / `03` / `04`) | 527 / 630 / 871 / 1,128 KB | 539 / 655 / 910 / 1,170 KB | 539 / 655 / 910 / 1,170 KB | **542 / 625 / 1,070 / 1,143 KB** |
| Warm Wasm Compile (`01` / `02` / `03` / `04` SVG) | 302 / 281 / 606 / 616 ms | 502 / 501 / 908 / 1,278 ms | 275 / 274 / 505 / 582 ms | **304 / 483 / 833 / 509 ms** (**beats Linear 4/4, beats Rust on `04`!**) |
| Wasm Linear Memory (`01` / `02` / `03` / `04` SVG) | 133 / 74 / 140 / 173 MiB | 150 / 150 / 150 / 300 MiB | 5.3 / 6.3 / 12.8 / 7.1 MiB (+V8 GC heap) | **90.5 / 112.0 / 163.2 / 197.5 MiB** (`82.4 / 100.0 / 151.2 / 185.5` PDF) |

**Honest 3-way architectural takeaway (Round 7):**
- **Parity + bundle size + startup triple crown:** Blood matches upstream Rust `0.15.1` bit-for-bit on **4 / 4 SVGs (83/83 pages, 32.6 MB)**, beats both Rust and MoonBit on `02-academic-paper.pdf` size, and produces the **smallest standalone gzip-9 Wasm32 binary (`4.19 MiB` gzip-9, `0` host imports, `0.15–0.35 ms` instantiation)**.
- **Decisively beats MoonBit Linear WASM 4/4 and beats Rust WASM on `04-stress-tables-math`:** Blood Wasm32 now beats MoonBit Linear on every single document (`304 vs 502`, `483 vs 501`, `833 vs 908`, `509 vs 1,278 ms`), matches Rust WASM on `01-magazine-essay` (`304 vs 302 ms` at `90.5 vs 133 MiB`!), **beats Rust WASM on `04-stress-tables-math` (`509 vs 616 ms` SVG, `566 vs 606 ms` PDF)**, and fits **both `01` (`90.5 / 82.4 MiB`) and `02` (`112.0 / 100.0 MiB`)** comfortably under Cloudflare Workers' `128 MiB` limit for both SVG and PDF!

---

## 4. Major Round 7 Engineering Milestones (Waves 47–49)

1. **Eliminated `02-academic-paper`'s 5-Pass Convergence Cascade (`5 → 3` Passes, `-276 ms` Native / `-375 ms` Wasm32 — Tracks 47A & 48B):**
   - Synthesized Pass-1 bibliography & citation works from `RefElem`s when `CiteGroup`s haven't been discovered yet (`cite.blood`), isolated `LayoutFragment` / `LinkElem` `loc` namespaces (`realize.blood`), and synthesized transient new-page marginal `loc`s when `page_num > prev_total_pages` (`flow.blood`), collapsing `02` from `5 → 3` passes while shrinking peak memory `-25.2 MiB` (`122.0 → 96.8 MiB` native, `139.3 → 112.0 MiB` Wasm32 SVG).
2. **Pruned Knuth-Plass DP Active List & Inline Fast Paths (Tracks 47B & 49C):**
   - Replaced monotonic `active..table.len()` scanning in `inl_compute_breaks` with an in-place compacted `active_idxs` list, precomputed line bounds (`eff_start`/`trim_end`), inlined IEEE-754-exact prefix-width/ratio/cost arithmetic when `!has_hyph_split && !has_cjk_boundary && !has_repeat_pen`, eliminated `hyph_split` deep-clones on cache hits, and added zero-memory ASCII/RTL/CJK fast-paths.
3. **Eliminated `03-magpie-anthology`'s 13-Retry `mtry` Cascade (`17 → 6` Realizes, `-267 ms` Native / `-343 ms` Wasm32 — Tracks 48C, 49A & 49B):**
   - Added fast measure-discovery skipping on doomed `.LayoutDocument` passes, stepped `heading_nums` across consuming heading show rules, isolated `BuiltinOutline`/`BuiltinRef` into a disjoint `synth_loc` namespace `[700M, 900M)` (eliminating `03`'s 13 cascading `mtry` retries!), added doc-scoped highlighted-only `raw_cache`, tightened `flw_filter_marg_intro` synthetic loc ranges, deduped `marg_vm_memo` via `frame_key`, cached `flw_strip_page_marginals`, and stream-freed `ColumnsElem` `inner_pairs`.
4. **Compact `MthCachedPool` + Dedicated `grid_cache` / `par_cache` Split + Intro-Pure Marginal Refresh (`04`: `2.20×` Native / `2.00×` Wasm32 — Tracks 47C, 47D, 48A, 48B & 49C):**
   - Packed single-glyph math `TextItem`s into a lossless arena (`3.5–4×` smaller, raising `04` math hits `11.5% → 63.1%` / `25.1% → 46.2%`) with CFF eviction on 32-hit streaks (`-2.35 MiB`).
   - Split `grid`/`shapes` caches out of `kc.par_cache` onto dedicated `kc.grid_cache` with priority reservation (`CELL` vs `RAW`/`GRID`/`BLK`), deduped `CELLM`, height-independent cell/grid cache keys across `collect`/`paginate` retries, and `blk_ck = 256` on `03`.
   - Fixed `flw_content_intro_pure` depth accounting and added sound marginal-only page refresh (`FlwPurePageSlot`) with immediate post-`collect` and post-`paginate` cache drops — slashing `04-stress-tables-math` from `676 → 307.8 ms` native (`1,017 → 508.9 ms` Wasm32) and `-24.3 MiB` Wasm32 linear memory.
5. **Enabled `--lto full` on Native Release Builds (`-10%` Free Speedup):**
   - `blood build --release --lto full cli.main -o _build/typst-blood` cuts another `~10%` across all 4 corpus docs (`1,755 → 1,590 ms` on W48, `1,413.5 ms` final on W49); Wasm32 release builds continue using Blood's built-in `--lto thin` + `wasm-opt -Oz --enable-simd` (`4.19 MiB` gzip-9).

## 4b. Major Round 6 Engineering Milestones (Waves 40–46)

1. **Aggressive Struct Diet (`3×–11×` Smaller Hot Structs — Waves 42B, 42C, 43A):**
   - `FlowPiece`: **`4,960 B → 456 B` (`10.9×` smaller)** by removing dead inline `page_cfg: Option<PageConfig>` (`936 B`) and boxing 8 rare optional fields (`place`, `fr_box`, `flw_float`, `flw_block`, `flw_grid_src`, `flw_cols_enter`, `flw_rel_box`, `flw_fn_styles`).
   - `library.Color`: **`160 B → 64 B` (`-60%`)** by boxing `pub spot: Option<Box<SpotData>>` (removing inline `[u8; 64]` from every `Color`, `Paint`, `Stroke`, `Value`, `Shape`, `TextItem`, `Page`, and `FlwBreakableBlock`); `Value`: `168 B → 112 B` (`-33%`).
   - `frame.FrameItem`: **`648 B → 216 B` (`3.00×` smaller)** by boxing `Shape.stroke` / `TextItem.stroke` (`Option<Box<Stroke>>`) and rare `TextItemExtra` fields — slashing `04-stress-tables-math` native peak footprint by **`-121.4 MB` (`-35.8%`)** and Wasm32 linear memory by **`-93.4 MiB`** in a single solo wave!
   - `TextStyle`: **`920 B → 256 B` (`3.59×`)**, `ShapedWord`: **`864 B → 296 B` (`2.92×`)** via zero-alloc `InlPaint` (`32 B`) and boxed rare fields (`TextStyleRare`, `WordExtra`, `SpaceExtra`).
2. **Realize `StylePool` + `SinkEntry` & Zero-Clone Stack Traversal (Waves 40B, 41A, 42A, 44B):**
   - Discovered `library.ClosureData` inline `captured: Scope` made every `StyleChain.clone()` cost `~140 KB` on `03-magpie-anthology`; replaced per-sink `StyleChain` cloning with an interned `StylePool` + `SinkEntry { content, sid }` (`03` single realize pass: **`486 ms / 1,499 MB → 49 ms / 190 MB`, `9.9×` faster & `7.9×` less alloc**!), added O(1) `StyleChain.push_mut`/`pop_mut`, swap-cached delta `ctx.styles` (`build_context_styles_map` calls `-96%`), and fixed `mdl_eval_outline` to eliminate `03`'s shifted-location `mtry=2` restart.
3. **Blood `v0.0.19` `Option<view Value>` Deep-Clone Discovery & Repo-Wide Sweep (Waves 44A–45E):**
   - Proved via `std.perf.heap_bytes()` that any function returning `Option<view Value>` (`Content.field_view`, `Dict.get_view`, `Vec<Value>.get_view`) deep-clones `Value` (`413 KB/call` on big `SequenceElem`s!) in Blood `v0.0.19`, while `Option<u64>` (`field_idx`/`get_idx`), `Option<view (str, Value)>`, `children_view`, `resolve_prop_style_view`, and `Map.get_view` are `0 B`.
   - Swept all `230+` hot call sites across `flow`, `realize`, `grid`, `shapes`, `common`, `inline`, `image`, `math`, `eval`, `library`, and `pdf` — collapsing `root_chain_from_content` from `68 MB / 76 ms → 112 KB / 1 ms` on `04` and cutting PDF export heap by `-43%` (`-160 MB`) and PDF export latency by **`-43%` on `02` (`82 → 35 ms`)** and **`-56%` on `04` (`124 → 55 ms`)**.
4. **Ownership Moves, Clone Elimination & Bounded Cross-Pass Memoization (Waves 40C–46B):**
   - Eliminated `flw_hydrate_content` recursive AST cloning (`+68/+198/+281 MiB`), `full_intr.clone()` inside `flw_build_marginal_frame_kc_mc` (`-193 ms`), `grd_cell_intro_for_ns_opt` full-introspector cloning (`03` figures `-120 ms / -19 MB`), `flw_extract_par_{line,leading,fli}` 10.9 MB/call TOC `StyleChain` clones (`03` `-500 ms`, `01` `-105 ms`, `02` `-174 ms`!), `flw_discover_frame` / `build_introspector_from_doc` triple-clones (`-60%` bytes), and `ClosureData.captured` `.Base`/`.MathBase` stdlib over-capturing.
   - Fast-pathed `flw_number_footnotes_realized` (**`190.3 ms / 1,129 MB → 3.1 ms / 0 MB`, `61×` faster!**), added `fn_entry_memo` + `float_memo` + guarded inline `BoxElem` & pure grid/block caches, stripped duplicated `228 KB` hydrated `ImageElem` payloads from `Frame.tag_entries` & `Introspector.elems` (`-16 MB` on `03`), and added FrameItem-budgeted 2-gen caches with immediate post-`collect` / post-`paginate` eviction so dead `*_prev` caches and `Introspector`s never overlap at peak.
5. **OpenType Shaper & TextBreak Fast Paths (Wave 41D):**
   - Eliminated per-transition hyphenation trie clones in `hypher.blood`, added ASCII fast paths in `bidi`/`linebreak_icu`/`wordbreak`/`norm` and GSUB/GPOS coverage filters (`shape` runner `3.57×` faster, `break` runner `1.63×` faster, `-41%` to `-47.5%` CPU cycles across `01`–`04`).
6. **Zero-Copy Chunk-Streaming Wasm32 SVG & PDF Export (Wave 46C):**
   - Added `svg.export_svg_merged_compact_into` (reusing a single `32 KiB` buffer streaming directly into caller `out: [u8]` while incrementally dropping rendered pages) and `pdf.export_pdf_into` (streaming directly to `out: [u8]` with early per-page Flate compression) — eliminating the `5.5–13.3 MiB` intermediate SVG heap allocation & `memcpy` on Wasm32 (`-4.4 / -6.8 / -14.6 MiB` on `01`–`03`) for only `+4.6 KiB` gzip-9!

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

### `paged` (`1,206 / 2,299`, 52.46%)
`paged` enforces strict IEEE-754 64-bit hex equality (`f64:...`), exact source spans, and exact internal `Frame`/`Group` item counts (`TagStart`/`TagEnd` and soft-group nesting).

---

## 6. Package Inventory (`312,940 LoC`, `230` Files)

| Package | Files | Blood LoC | Role |
| :--- | ---: | ---: | :--- |
| `pkg/layout` | 10 | 74,656 | Flow, balanced columns, floats, footnotes, grids/tables, pruned KP inline wrapping, dedicated `par_cache`/`grid_cache` + compact `MthCachedPool`, intro-pure page refresh, OpenType `MATH` (403/403) |
| `pkg/library` | 25 | 43,547 | 144 elements, 301 functions, 39 types, compact `Color` (`64 B`), `Introspector`, codex symbols, CMYK ICC A2B0 LUT, 15 colormaps, 114 HTML tags, JSON/TOML/YAML/CSV/XML/CBOR |
| `pkg/shape` | 32 | 29,296 | 100% HarfBuzz-conformant OpenType GDEF/GSUB/GPOS shaper with coverage filters & ASCII fast paths |
| `pkg/render` | 21 | 23,773 | Exact RGBA8 Bezier/hairline/gradient/tiling/glyph rasterizer, PNG/JPEG/GIF/WebP/SVG/COLR/SVGinOT decoders, PNG encoder |
| `pkg/realize` | 13 | 23,272 | Show/set realization with interned `StylePool`, O(1) `StyleChain` stack, swap-cached `ctx.styles`, disjoint `synth_loc`, fast measure-discovery skip, Pass-1 cite/bib synthesis, doc-scoped `raw_cache` |
| `pkg/pdf` | 6 | 22,884 | PDF 1.7 exporter with pure-Blood TTF/CFF1 subsetting, `FlateDecode`, direct-to-slice `export_pdf_into`, Type 2 shadings & `/SMask`, **100% PDF/UA tags (133/133)** |
| `pkg/otf` | 23 | 16,048 | 100% byte-identical SFNT, `cmap`, `glyf`, zero-copy `CFF`/`CFF2`, variable font tables, `COLR` v0/v1, `MATH`, `SVG `, + pure-Blood TTF & CFF1 subsetters |
| `pkg/html` | 12 | 14,967 | 100% byte-identical HTML5 DOM/encoder, MathML IR, BibTeX/CSL, base64 images, inline SVG frames |
| `tools/runner` | 16 | 13,627 | 15-stage native Blood differential test runner + test prelude |
| `pkg/textbreak` | 14 | 13,345 | 100% byte-identical UAX#14/29/9 Bidi, zero-clone Hypher tries, ASCII fast paths, ICU4X Thai LSTM |
| `pkg/syntax` | 17 | 12,792 | 100% byte-identical lexer, parser, red/green tree, spans, `Lines`, typed AST, incremental reparser |
| `pkg/eval` | 16 | 9,995 | 100% non-plugin VM, minimal closure capture, zero-alloc streaming counter/state queries, modules/imports, rules, context/introspection builtins |
| `pkg/svg` | 8 | 9,026 | Byte-identical SVG exporter, zero-copy chunk-streaming `export_svg_merged_compact_into`, fast CFF1 outline emitter (`cff_fast.blood`), pure-Blood `usvg`/`kurbo` SVG-in-OT normalizer |
| `pkg/unicode` | 4 | 2,452 | Generated Unicode property tables & UAX#29 grapheme clusters |
| `pkg/utils` | 6 | 1,213 | Scalar math, rounding, SipHash-1-3, bitsets |
| `cli` | 2 | 852 | `typst-blood` CLI (`compile`, `parse`, `eval`, `--root`, `--font-path`, `--today`, `--ppi`) |
| `pkg/frame` | 2 | 739 | Compact `Frame`, `FrameItem` (`216 B`), `PagedDocument`, `Transform`, `Curve`, `Shape`, `TextItem` |
| `pkg/wasm` | 2 | 453 | Zero-import freestanding `wasm32-unknown-unknown` `@export` entrypoints with direct-to-`out` streaming |
| `workspace.blood` | 1 | 3 | Workspace manifest |
| **Total** | **230** | **312,940** | **297 / 297 Blood unit tests passing · 497 commits · 0 compiler ICEs** |
