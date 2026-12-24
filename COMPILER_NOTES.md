# Blood Compiler Notes (`v0.0.19`)

Real-world findings, idioms, performance lessons, and `wasm32` edge cases encountered while porting **247,034 LoC** of the Typst typesetting engine (`18` packages, `221` `.blood` files, native arm64 CLI + freestanding `wasm32-unknown-unknown` cdylib) to **Blood `v0.0.19`** (`#54f5e63e, store vintage #c0ae8ad1`).

Overall experience: Blood's query-cached incremental compiler (`blood check` + `blood test` + `blood build`) scaled smoothly from 145k to **247k LoC** with **zero compiler ICEs** across 227 commits and 7 consecutive 4-way parallel engineering waves. Full workspace `blood check` + `blood test` (`261` tests) + incremental binary builds finish in ~35–45s after multi-file merges, and freestanding `wasm32-unknown-unknown` cdylib builds complete in **`17.65s`** on Apple Silicon.

---

## 1. Ownership & View Checker Findings

### 1.1 No `.view_mut` on `std.Box<T>` for Recursive Trees
- **Observation:** `std.Box<T>` exposes `.new`, `.view`, `.get`, `.set`, and `.take`, but not mutable in-place borrowing (`.view_mut`).
- **Impact:** Recursive AST/tree wrappers like `Box<WarningWrapper>` trigger `view_escapes` when trying to mutate or return borrowed slices from nested boxed nodes.
- **Workaround:** Flatten tree metadata onto flat structs (e.g., `SyntaxNode` carries `warnings: Vec<WarningInfo>` directly) or swap subtrees cleanly via `std.mem.replace`.

### 1.2 Returning Borrowed Views from Empty-Slice Fallbacks (`view_escapes`)
- **Observation:** Returning a module-level `const EMPTY: [T] = []` fallback inside a function returning `[T] from { n }` is rejected with `view_escapes` because the const slice does not originate from `n`.
- **Workaround:** Return `Option<[T]> from { n }` (e.g. `SyntaxNode.children_opt(n) -> Option<[SyntaxNode]> from { n }`) and check `if n.children_opt() is .Some(children)`.

### 1.3 Strict Read-Only `match` Guards (`invalid_pattern_guard`)
- **Observation:** Calling any `mut`-receiver helper inside a `match` arm guard (e.g., `if s.eat_if_char('{')`) is rejected with `invalid_pattern_guard`.
- **Workaround:** Use read-only predicates in guards (`if s.at_char('{')`) and perform the mutation inside the arm body.

### 1.4 Method Receiver Naming & Reserved Keywords
- **Observation:** `self`, `region`, and `recur` are reserved keywords in Blood `v0.0.19` and cannot be used as parameter or variable names (including method receivers).
- **Workaround:** Name method receivers explicitly after their type (`vm: Vm`, `s: Scanner`, `n: SyntaxNode`). In practice this made multi-receiver helpers noticeably clearer.

### 1.5 Shared Private Namespace Across Sibling Files
- **Observation:** All `.blood` files in a package declaring the same `namespace <pkg>` share a single private symbol table — duplicate `priv fn` names in sibling files fail with `duplicate_definition`.
- **Workaround:** Prefix private helpers in large multi-file packages by submodule (`inl_*`, `fb_*`, `grd_*`, `mth_*`, `shp_*`, `flw_*`, `rsvg_*`, `psvg_*`). This enabled **7 consecutive 4-way parallel waves (29 branches)** editing sibling files inside `pkg/layout`, `pkg/render`, `pkg/pdf`, and `pkg/realize` with **zero merge conflicts and zero symbol collisions**.

---

## 2. Performance & Structural `.clone()` Lessons (Round 3)

### 2.1 Structural `.clone()` Convenience vs. Accidental O(N²) Hot Loops
- **Observation:** Blood generates structural `.clone()` automatically on every non-linear type (without `@derive(Clone)`). This is great for ergonomics, but makes it easy to accidentally deep-clone large collections (`Vec<FlowPiece>`, `EvalWorld.files` containing hundreds of KB of image assets, `FontBook.faces` with 85+ faces, `StyleChain`) inside inner loops.
- **Real-world impact & fixes in Round 3:**
  - Removing 60+ `pieces.clone()` sites in `pkg/layout/src/flow.blood` and `world.clone()` inside `flw_hydrate_*` sped up `01-magazine-essay` by **58×** (`103s → 1.9s`), `03-magpie-anthology` by **43×** (`1,103s → 25.8s`), and `04-stress-tables-math` by **189×** (`2,814s → 14.9s`).
  - Removing `book.faces.clone()` inside `inl_canonical_family` (called per character lookup) + 19 `book.clone()` calls inside Knuth-Plass DP cut inline layout time by another ~2×.
  - Using `std.mem.replace` to swap `world`/`introspector`/`cached_std_scope` in and out of sub-VM invocations in `pkg/realize/src/realize.blood` avoided rebuilding/cloning the entire standard library scope on every `counter`/`context` callback.
- **Takeaway:** A lint or compiler warning for `.clone()` on large structs inside loops would be an awesome future Blood compiler feature.

### 2.2 Number Formatting Hot Paths (`push_f64_shortest` / Integer Scaling)
- **Observation:** Iterative trial-precision float formatting (`format_float_display` / `fmt_f32_fixed`) dominated both PDF export and SVG export (`23.4s` on `04-stress-tables-math`).
- **Fix:** Switching `pkg/pdf` to `std.text.push_f32_shortest` and `pkg/svg/src/write.blood` to integer-scaled 9-decimal formatting cut PDF export to **`19–65 ms`** and SVG export by **6×–25×** (`23.4s → 0.92s`), byte-identically.

---

## 3. Type System & Stdlib Ergonomics

### 3.1 `std.text.Char` vs `u32` Conversion in Compound Expressions
- **Observation:** `std.text.decode_char(s, i)` returns `Decoded { c: std.text.Char, len: u64 }`. Placing `d.c` directly inside a tuple or `Option<u32>` can trigger a type mismatch against `u32`.
- **Workaround:** Bind `let cp: u32 = d.c` on its own line before returning `(cp, d.len)`.

### 3.2 Wrapping Arithmetic (`@overflow(wrap)`)
- **Observation:** Integer arithmetic traps on overflow by default. Hash and PRNG implementations (SipHash-1-3, FNV-1a, SplitMix64, CRC32/Adler32) need explicit `@overflow(wrap)` annotations or `std.u64.wrapping_add` / `wrapping_mul`.
- **Status:** Works cleanly and predictably once annotated.

---

## 4. Target & Build System Findings (`wasm32-unknown-unknown`)

### 4.1 Freestanding `wasm32-unknown-unknown` Codegen & Automatic Wasm SIMD
- **Observation:** Compiling the entire 247k-LoC Typst engine with `--target wasm32-unknown-unknown --emit cdylib` (`BLOOD_WASM_LD=/opt/homebrew/opt/lld/bin/wasm-ld`) builds cleanly in **`17.65s`** with **`0` host imports** (`Imports: []`) and executes at **`1.06×–1.38×`** native arm64 speed inside Node.js v26/V8.
- **SIMD note:** Blood `v0.0.19`'s LLVM wasm32 backend automatically emits WebAssembly SIMD (`v128.load`/`v128.store`) for struct copies/zeroing, so post-processing with Binaryen requires passing `--enable-simd`:
  ```sh
  wasm-opt -Oz --enable-simd --enable-bulk-memory --enable-sign-ext \
    --enable-mutable-globals --enable-nontrapping-float-to-int \
    _build/typst_blood.wasm -o _build/typst_blood.opt.wasm
  ```
  This trims the cdylib from `10.28 MiB` (`3.74 MiB` gzip-9) down to **`9.57 MiB` raw / `3.54 MiB` gzip-9**.

### 4.2 `wasm32` Shadow Stack Size (`1 MiB` Default vs. Deep Recursion)
- **Observation:** `blood build --target wasm32-unknown-unknown` passes `-z stack-size=1048576` (1 MiB) to `wasm-ld` (`global $global$0 = 1048576`). Simple 1-page documents run cleanly, but deep recursive real-world Typst documents (`01-magazine-essay`, `03-magpie-anthology`) overflow the 1 MiB shadow stack with `RuntimeError: memory access out of bounds`.
- **Workaround:** Passing `-z stack-size=16777216` (16 MiB) after Blood's `wasm-ld` flags raises `__stack_pointer` cleanly; all 4 real multi-page corpus documents then compile to byte-identical PDF & SVG outputs in V8. Exposing a first-class `--wasm-stack-size` CLI flag in `blood build` would eliminate the need for a `BLOOD_WASM_LD` wrapper.

### 4.3 `blood_alloc` / `blood_free` Wasm32 Export ABI
- **Observation:** The exported allocator symbols on `wasm32-unknown-unknown` have exact signatures `blood_alloc(size: i32, align: i32) -> i32` and `blood_free(ptr: i32, size: i32)`. Omitting the second `align` argument from JS (`blood_alloc(len)`) passes `0` and traps with `unreachable`; passing `blood_alloc(len, 8)` works cleanly.
- **Linear memory high-water mark:** On the 42-page `03-magpie-anthology`, linear memory grew to `1.46 GiB` (vs. `226 MiB` on `01-magazine-essay`) and did not shrink between calls — optimizing transient heap reuse / `free` coalescing in Blood's `wasm32` allocator is key for constrained 128 MB edge environments like Cloudflare Workers.

### 4.4 Concurrent Worktree Store Isolation
- **Observation:** Parallel builds sharing one `.blood/store` directory contend on cache locks.
- **Workaround:** Give each parallel worker its own `git worktree` (so each worktree gets its own `.blood/store`), symlinking read-only `.upstream/` and `goldens/` directories. Zero store contention across 4–5 concurrent Gemini Helium XHigh subagents throughout all 7 Round 3 waves.
