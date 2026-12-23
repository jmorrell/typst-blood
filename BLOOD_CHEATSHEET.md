# Blood Language Cheatsheet (v0.0.19)

Battle-tested reference for writing Blood code in `typst-blood`. Derived from `.upstream/blood/skills/blood/SKILL.md` and `.upstream/blood/docs/guide/*.md`.

## 1. Module, Namespace & Visibility
- **No imports!** Every file starts with `namespace a.b` (no semicolon needed). Reference other namespaces with full dotted paths (`syntax.SyntaxKind.Text`, `std.bytes.Bytes.new()`).
- `@prelude` items resolve bare: `Vec`, `Box`, `Option`, `Result`, `Map`, `Set`, `Ordering`, `NotFound`, `Eq`, `Ord`, `Hash`, `Show`, `Copy`, `Shared`, `Mutex`, `Atomic`.
- **Dot paths ONLY, never `::`!** (`std.u64.MAX`, `Option.Some(x)`, `SyntaxKind.Text`, NOT `u64::MAX` or `Option::Some`).
- **Comments:** `//` and `///` ONLY. `/* ... */` is a **syntax error**!
- **Semicolons:** Omit trailing `;`. One statement per line. Empty block is `{}`.
- **Visibility:** Always write `pub` on exported items/struct fields, and `priv` on hidden helpers/fields.
  - Note: `priv fn helper(...)` is visible across sibling files in the same package & namespace.
  - `priv fn Type.method(...)` is ONLY visible in the same file — use free `priv fn` for cross-file package helpers.
- **Reserved keywords:** `self`, `region`, and `recur` are reserved! NEVER name a method receiver `self` — name it `s: MyType`, `n: Node`, `p: Parser`, etc. (Only `where self <= 100` uses `self`.) Use `r#region`, `r#recur`, or rename.

## 2. Variables, Types & Ownership
- `let x: u64 = 0` — **`let` is mutable by default!** NEVER write `let mut` (syntax error `old_syntax`).
- Compound assignments work: `x += 1`, `x -= 1`, `*=`, `/=`, `%=`, `|=`, `&=`, `^=`, `<<=`, `>>=`.
- **Parameter passing modes:**
  - `x: T` = read borrow (cannot mutate or move out!)
  - `mut x: T` = exclusive mutable borrow. **Repeat `mut` at call sites:** `foo(mut x)`! (Dot-call receivers supply `mut` automatically: `v.push(move item)`).
  - `move x: T` = takes ownership. **Repeat `move` at call sites:** `foo(move x)`!
- **No `usize`!** Blood uses `u64` for indices/lengths (`s.len() -> u64`, `v.len() -> u64`), plus `u8`, `u16`, `u32`, `u64`, `i8`, `i16`, `i32`, `i64`, `f32`, `f64`, `bool`, `str`.
- **No `as` casts!** Use `.to_u8()`, `.to_u16()`, `.to_u32()`, `.to_u64()`, `.to_i8()`, `.to_i16()`, `.to_i32()`, `.to_i64()`, `.to_f32()`, `.to_f64()`.
- **No `10u8` suffixes unless untyped:** Literals infer from slots (`let x: u64 = 0; x + 1`). When ambiguous, annotate the `let` or suffix (`0u64`, `1u32`, `0xFFu8`).
- **Char literals:** `'a'`, `'\n'`, `'\''`, `'\\'` are ASCII code points typed by their slot (`let b: u8 = '\n'`; `c == 'a'`). **NO `b'x'`!** Non-ASCII chars (> 127) must use `u32` hex literals (`0x2019u32`).
- **Checked arithmetic by default:** `+`, `-`, `*`, unary `-`, shifts >= width, div by 0 all trap! Put `@overflow(wrap)` on functions doing intentional wrapping math (e.g., FNV-1a / SplitMix64 hashes) or call `std.u64.wrapping_add` / `wrapping_mul`.
- **Clone & Copy:**
  - `@derive(Copy, Eq, Ord, Hash, Show, Default)` — NEVER put `Clone` in `@derive(...)` (compile error!). `.clone()` is built in structurally on every non-linear type.
  - Structs cannot contain themselves inline; use `Vec<T>` or `Box<T>`. Enums CAN recurse directly (or via `Box<T>`).
  - `Box.new(move v)`, `b.view()`, `b.get()` (clones), `b.set(move v)`, `b.take()`.

## 3. Structs, Enums, Methods & Pattern Matching
```blood
namespace typst.example

@derive(Copy, Eq, Ord, Hash, Show)
pub enum Kind {
    End
    Ident
    Num(u64)
    Pair { a: u64, b: u64 = 0 }
}

pub struct Node {
    pub kind: Kind
    pub text: str
    pub children: Vec<Node>
}

pub fn Node.new(kind: Kind, move text: str) -> Node {
    Node { kind, text, children: [] }
}

pub fn Node.push(mut n: Node, move child: Node) {
    n.children.push(move child)
}
```
- **Enum construction:** MUST use dot prefix `.Some(x)`, `.None`, `.Ok(v)`, `.Err(e)`, `.Ident`, or qualified `Option.Some(x)`, `Kind.Num(5)`. Bare `Some(x)` / `None` is a compile error!
- **Single-field named variants:** take positional arg: `.Some(x)`, `.Ok(x)`, `.Err(e)`.
- **Multi-field named variants:** use braces: `.Pair { a: 1, b: 2 }`.
- **Pattern matching:**
  - `match x { .Some(v) if v > 0 => v, .Some(_) => 0, .None => 0 }`
  - `if x is .Some(v) { ... }` (note: `is` binds tighter than `??`; keep `is` on left of `&&`)
  - `if k is .End | .Ident { ... }`
  - `let .Some(v) = x else { return }`
  - `while step() is .Some(v) { ... }`
  - Positional patterns must name every field (no `Pt(a, ..)` — write `Pt(a, _)`). Braced patterns allow `..`: `.Pair { a, .. }`.
  - Plain `match` borrows; use `match move x` to consume owned/non-Copy payloads if moving out (or read Copy fields before moving).
  - **CRITICAL — `match` guards MUST be pure read-only!** NEVER call a mutating method (`s.eat_if(...)`) inside a `match` guard (rejected with `invalid_pattern_guard`)! Either use `if / else if` chains for lexer dispatch, or put read-only `s.at_str(...)` in the guard and advance inside the arm body.

## 4. Control Flow & Loops
- `if` and `match` are expressions.
- `for i in 0..n { }` (exclusive), `for i in 1..=n { }` (inclusive) — omit binder type (`for i in 0..n`, NOT `for i: u64 in 0..n`).
- `for x in xs { }` (borrows), `for x in mut xs { }` (mutates in place; cannot alias `xs`), `for x in move xs { }` (consumes `Vec`).
- `while cond { }` works normally.
- Stateful loop:
  ```blood
  loop (i: u64 = 0, acc: u64 = 0) {
      if i >= n { break acc }
      continue(i + 1, acc + i)
  }
  ```
- Bare `return` and `break` yield `()`.

## 5. Errors, Failures & Effects
- Signature order: `pub fn f(x: T) -> U needs { S } fails { E }` (`-> U` comes FIRST!).
- `fail .NotFound` or `fail MyError { msg: "bad" }`.
- `?` propagates failures (and `.None`/`.Err(e)` when returning `Option`/`Result`).
- `??` provides fallback for failure or `.None`: `v.get(0) ?? 0`.
- `try { f()? } catch { MyError { msg } => msg, _ => ? }`
- `try f()` converts a single-error failing call into `Result<T, E>` (e.g., `while (try v.pop()).ok() is .Some(x)`).
- `main`: `pub fn main() -> u8` (returns exit code). Wrap host I/O in `provide { std.sys.Host } { ... }`.
- `std.os.args()[0]` is the FIRST CLI argument (NOT argv[0] program name!).

## 6. Strings, Bytes & UTF-8 (`str`, `std.text`, `std.bytes.Bytes`)
- `str` is UTF-8 byte-indexed (`24B`, inline SSO <= 23 bytes).
  - `s.len() -> u64`, `s.byte(i) -> u8`, `s.is_empty() -> bool`
  - `s.starts_with(p)`, `s.ends_with(p)`, `s.contains(p)`
  - `s.find(p) -> u64 fails { NotFound }`, `s.find_from(p, i) -> u64 fails { NotFound }`
  - `s.push(other)` (NO `+` on strings!)
  - `s[a..b]` -> `view str` (traps if not UTF-8 char boundary! Annotate `let sub: view str = s[a..b]` to avoid alloc, or `.clone()` to own).
  - `s.is_char_boundary(i) -> bool`, `s.floor_char_boundary(i) -> u64`
  - `std.text.decode_char(s, idx) -> std.text.Decoded` (fields: `.c: std.text.Char` (refined `u32`; assign `let cp: u32 = d.c` before putting in tuples/Option<u32>), `.len: u64`)
  - `std.text.from_scalar(c: u32) -> str`, `std.text.push_scalar(mut s: str, c: u32)`, `std.text.matches_at(s, at, needle) -> bool`
  - `std.text.Builder`: `Builder.new()`, `.push_str(s)`, `.push_line(s)`, `.push_byte(b)` (requires `< 128`), `.push_scalar(cp)`, `.push_u64(x)`, `.push_i64(x)`, `.push_hex(x, w, std.enc.Case.Lower)`, `.finish()` -> `str` (pass `move b` or dot-call `b.finish()`)
  - `s.chars()` iterates `u32` Unicode scalar values: `for c in s.chars() { ... }`
  - String interpolation: `"hello $name (${x + 1})"`. Escape `$` as `$$`. Raw strings: `r"..."`, `r#"..."#`.
- `std.bytes.Bytes` (mutable byte buffer — prefer for building strings in loops!):
  - `std.bytes.Bytes.new()`, `Bytes.with_capacity(n)`
  - `b.push_byte(u8)`, `b.push_str(str)`, `b.push_bytes([u8])`, `b.push_u64(u64)`, `b.push_i64(i64)`
  - `b.to_str() -> str fails { std.Malformed }` (already owned, do NOT `.clone()`!)
  - `std.bytes.Bytes.into_str(move b) -> str fails { std.Malformed }` (zero-copy transfer)
  - `b.clear()`, `b.truncate(n)`, `b.len()`, `b.view_of() -> [u8]`

## 7. Collections (`Vec`, `Map`, `Set`, `OrderedMap`)
- `Vec<T>`: literal `[]` or `Vec.with_capacity(n)`.
  - `v.len()`, `v.is_empty()`, `v[i]` (borrows, traps OOB), `v.get_view(i) -> Option<view T>`, `v.get_cloned(i) -> Option<T>`, `v.get(i) -> T fails { NotFound }` (clones!).
  - `v.push(move x)`, `v.pop() -> T fails { NotFound }`, `v.truncate(n)`, `v.clear()`, `v.reverse()`.
  - Replace/take slot without `move v[i]`: `std.Vec.replace(mut v, i, move x)?`, `std.Vec.take(mut v, i)?`, or `std.mem.replace(mut v[i], move x)`.
  - Sort: `v.sort()`, `v.sort_by { a, b => a.cmp(b) }` (brace closures! NO `|a, b|`).
  - Bulk move: `std.Vec.append_move(mut v, move more)`.
  - Slice: `v.view_of()[a..b]`.
- `Map<K, V>` & `Set<T>`:
  - `Map.new()`, `m.insert(move k, move v)`, `m.remove(k) -> Option<V>`, `m.contains(k)`, `m.get_view(k) -> Option<view V>`, `m.lookup(k) -> Option<V>`, `m.get(k) -> V fails { NotFound }`, `m.for_each { k, v => ... }`.
  - No `for x in m` on `Map` — use `m.for_each`.

## 8. Closures
- Second-class ONLY (cannot store in locals/fields).
- Brace syntax: `xs.filter { x => x > 0 }`, `v.sort_by { a, b => b.cmp(a) }`, `retry() { work() }`.
- In `if`/`while`/`for` headers, parenthesize: `if (xs.any { x => x > 0 }) { ... }`.

## 9. Testing & CLI Commands
```sh
export PATH="/Users/jmorrell/.blood/bin:/Users/jmorrell/.cargo/bin:/opt/homebrew/bin:/Users/jmorrell/.local/bin:$PATH"
blood load .                  # bind store once per checkout/worktree
blood test [pkg/path]         # fast inner-loop test runner (-k SUBSTR, --show-output)
blood check [pkg/path]        # full typecheck & ownership check
blood lint [pkg/path]         # soundness & dead-code lints
blood build tools.runner.main -o _build/runner   # optimized binary
blood build --dev tools.runner.main -o _build/runner  # fast dev binary
blood show std.text.decode_char  # inspect exact stdlib signature & docs
blood map --sig 'std.text.*'     # list all signatures in a std module
```
- `blood test` exits `2` if zero tests match!
- Put tests in `*_tests.blood` or inline `test "name" { assert ... }`.
- Always verify with `blood check` and `blood test` before reporting done!
