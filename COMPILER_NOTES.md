# Blood Compiler Notes (`v0.0.19`)

Real-world findings, idioms, and edge cases encountered while porting **145,060 LoC** of the Typst typesetting engine (`18` packages, `169` `.blood` files, native CLI + freestanding `wasm32-unknown-unknown` cdylib) to **Blood `v0.0.19`** (`#54f5e63e, store vintage #c0ae8ad1`).

Overall experience: Blood's query-cached incremental compiler (`blood check` + `blood test` + `blood build`) handled a 145k-LoC workspace remarkably well — incremental CLI builds take **4.29s** and freestanding `wasm32-unknown-unknown` cdylib builds take **5.48s** on Apple Silicon, with zero compiler ICEs across the entire project.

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
- **Workaround:** Prefix private helpers in large multi-file packages by submodule (`inl_*`, `fb_*`, `grd_*`, `mth_*`, `shp_*`, `flw_*`). This enabled 4 parallel agents to edit 4 sibling files inside `pkg/layout` simultaneously with zero symbol collisions on merge.

---

## 2. Type System & Stdlib Ergonomics

### 2.1 `std.text.Char` vs `u32` Conversion in Compound Expressions
- **Observation:** `std.text.decode_char(s, i)` returns `Decoded { c: std.text.Char, len: u64 }`. Placing `d.c` directly inside a tuple or `Option<u32>` can trigger a type mismatch against `u32`.
- **Workaround:** Bind `let cp: u32 = d.c` on its own line before returning `(cp, d.len)`.

### 2.2 Wrapping Arithmetic (`@overflow(wrap)`)
- **Observation:** Integer arithmetic traps on overflow by default. Hash and PRNG implementations (SipHash-1-3, FNV-1a, SplitMix64, CRC32/Adler32) need explicit `@overflow(wrap)` annotations or `std.u64.wrapping_mul` / `wrapping_add`.
- **Status:** Works cleanly and predictably once annotated.

### 2.3 Structural `.clone()` Without `@derive(Clone)`
- **Observation:** `.clone()` is built in structurally; adding `@derive(Clone)` is an error. Value types use `@derive(Copy, Eq, Show)`.

---

## 3. Target & Build System Findings

### 3.1 `wasm32-unknown-unknown` vs `wasm32-wasip1`
- **Observation:** Compiling with `--target wasm32-wasip1` failed at link time when `provide { std.sys.Host }` was pulled in (unresolved WASI `write` symbol), whereas freestanding `--target wasm32-unknown-unknown --emit cdylib` (with `BLOOD_WASM_LD=/opt/homebrew/opt/lld/bin/wasm-ld`) compiled and linked the entire 145k-LoC Typst engine cleanly in **5.48s** with **0 host imports** (`Imports (0): []`) and executed cleanly inside macOS JavaScriptCore (`jsc`).
- **Note:** Pure `caps: []` `@export` entrypoints plus Blood's built-in `blood_alloc`/`blood_free` exports made zero-import WebAssembly integration trivial.

### 3.2 Concurrent Worktree Store Isolation
- **Observation:** Parallel builds sharing one `.blood/store` directory contend on cache locks.
- **Workaround:** Give each parallel worker its own `git worktree` (so each worktree gets its own `.blood/store`), symlinking read-only `.upstream/` and `goldens/` directories. Zero store contention across up to 5 concurrent workers.

### 3.3 Incremental Cache Performance
- Full `blood check` + `blood test` across all 18 packages (242 tests, 145k LoC) executes in seconds when warm, and incremental single-package edits recompile `_build/runner` in ~4.7s.
