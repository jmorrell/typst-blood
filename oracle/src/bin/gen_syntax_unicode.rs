//! Generates Blood syntax-stage Unicode tables (`tables_gen.blood`) from the
//! exact same Rust crates upstream Typst uses.
//!
//! Usage:
//!   `gen_syntax_unicode [--namespace <ns>] [path/to/unicode-segmentation-1.12.0/src/tables.rs] > tables_gen.blood`

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::PathBuf;

use unicode_script::UnicodeScript;

fn chars() -> impl Iterator<Item = char> {
    (0u32..=0x10FFFF).filter_map(char::from_u32)
}

/// Collapse a predicate into inclusive ranges.
fn ranges(pred: impl Fn(char) -> bool) -> Vec<(u32, u32)> {
    valued(|c| pred(c).then_some(1u32))
        .into_iter()
        .map(|(a, b, _)| (a, b))
        .collect()
}

/// Collapse a classification into inclusive ranges with a value. `None` is
/// the default and not stored.
fn valued(f: impl Fn(char) -> Option<u32>) -> Vec<(u32, u32, u32)> {
    let mut out: Vec<(u32, u32, u32)> = Vec::new();
    for c in chars() {
        let Some(v) = f(c) else { continue };
        let cp = c as u32;
        if let Some(last) = out.last_mut()
            && last.1 + 1 == cp
            && last.2 == v
        {
            last.1 = cp;
            continue;
        }
        out.push((cp, cp, v));
    }
    out
}

fn emit_set(out: &mut String, name: &str, doc: &str, r: &[(u32, u32)]) {
    let count = r.len() * 2;
    writeln!(out, "/// {doc}\npub const {name}: [u32; {count}] = [").unwrap();
    for chunk in r.chunks(6) {
        out.push_str("    ");
        for (a, b) in chunk {
            write!(out, "0x{a:X}u32, 0x{b:X}u32, ").unwrap();
        }
        out.push('\n');
    }
    out.push_str("]\n\n");
}

fn emit_valued(out: &mut String, name: &str, doc: &str, r: &[(u32, u32, u32)]) {
    let count = r.len() * 3;
    writeln!(out, "/// {doc}\npub const {name}: [u32; {count}] = [").unwrap();
    for chunk in r.chunks(4) {
        out.push_str("    ");
        for (a, b, v) in chunk {
            write!(out, "0x{a:X}u32, 0x{b:X}u32, {v}u32, ").unwrap();
        }
        out.push('\n');
    }
    out.push_str("]\n\n");
}

fn emit_names(out: &mut String, name: &str, doc: &str, names: &[&str]) {
    let count = names.len();
    writeln!(out, "/// {doc}\npub const {name}: [str; {count}] = [").unwrap();
    for n in names {
        writeln!(out, "    {n:?},").unwrap();
    }
    out.push_str("]\n\n");
}

/// Parse `grapheme_cat_table` out of unicode-segmentation's `tables.rs`.
fn grapheme_table(src: &str) -> (Vec<(u32, u32, u32)>, Vec<String>) {
    let start = src.find("const grapheme_cat_table").expect("grapheme table");
    let start = start + src[start..].find("= &[").unwrap();
    let body = &src[start..];
    let body = &body[..body.find("];").unwrap()];
    let mut names: Vec<String> = vec!["GC_Any".into()];
    let mut out = Vec::new();
    for item in body.split("('").skip(1) {
        let parts: Vec<&str> = item.splitn(3, ',').collect();
        let parse = |s: &str| {
            let s = s.trim().trim_matches('\'');
            let hex = s.trim_start_matches("\\u{").trim_end_matches('}');
            u32::from_str_radix(hex, 16).unwrap()
        };
        let lo = parse(parts[0]);
        let hi = parse(parts[1]);
        let cat = parts[2].trim();
        let cat = &cat[..cat.find(')').unwrap()];
        let idx = match names.iter().position(|n| n == cat) {
            Some(i) => i,
            None => {
                names.push(cat.to_string());
                names.len() - 1
            }
        };
        out.push((lo, hi, idx as u32));
    }
    (out, names)
}

/// Parse a `const <name>: &[(char, char)]` table out of `tables.rs`.
fn char_range_table(src: &str, name: &str) -> Vec<(u32, u32)> {
    let start = src.find(&format!("const {name}")).expect("table");
    let start = start + src[start..].find("= &[").unwrap();
    let body = &src[start..];
    let body = &body[..body.find("];").unwrap()];
    let parse = |s: &str| {
        let s = s.trim().trim_matches(|c| c == '\'' || c == ')' || c == '(');
        let hex = s.trim_start_matches("\\u{").trim_end_matches('}');
        u32::from_str_radix(hex, 16).unwrap()
    };
    body.split("('")
        .skip(1)
        .map(|item| {
            let mut parts = item.splitn(3, ',');
            (parse(parts.next().unwrap()), parse(parts.next().unwrap()))
        })
        .collect()
}

fn debug_escapes(c: char, prefix: &str) -> bool {
    let s = format!("{prefix}{c}");
    let dbg = format!("{s:?}");
    dbg != format!("\"{s}\"") || matches!(c, '"' | '\\')
}

fn locate_tables_rs() -> PathBuf {
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap()).join(".cargo"));
    let src_dir = home.join("registry/src");
    if let Ok(entries) = std::fs::read_dir(&src_dir) {
        for entry in entries.flatten() {
            let candidate = entry
                .path()
                .join("unicode-segmentation-1.12.0/src/tables.rs");
            if candidate.exists() {
                return candidate;
            }
        }
    }
    panic!(
        "unicode-segmentation-1.12.0/src/tables.rs not found in {}; pass its path as an argument",
        src_dir.display()
    );
}

fn main() {
    let mut namespace = "unicode".to_string();
    let mut tables_rs: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--namespace" {
            namespace = args.next().expect("missing namespace after --namespace");
        } else if tables_rs.is_none() {
            tables_rs = Some(PathBuf::from(arg));
        } else {
            eprintln!("unexpected argument: {arg}");
            std::process::exit(2);
        }
    }

    let tables_rs = tables_rs.unwrap_or_else(locate_tables_rs);
    let seg_src = std::fs::read_to_string(&tables_rs).unwrap_or_else(|e| {
        panic!("failed to read {}: {e}", tables_rs.display());
    });

    let mut out = String::new();
    writeln!(out, "// Generated by oracle/src/bin/gen_syntax_unicode.rs. Do not edit.").unwrap();
    writeln!(out, "namespace {namespace}\n").unwrap();

    emit_set(
        &mut out,
        "XID_START",
        "XID_Start (unicode-ident).",
        &ranges(unicode_ident::is_xid_start),
    );
    emit_set(
        &mut out,
        "XID_CONTINUE",
        "XID_Continue (unicode-ident).",
        &ranges(unicode_ident::is_xid_continue),
    );
    emit_set(
        &mut out,
        "WHITE_SPACE",
        "Rust `char::is_whitespace`.",
        &ranges(char::is_whitespace),
    );
    emit_set(
        &mut out,
        "ALPHABETIC",
        "Rust `char::is_alphabetic`.",
        &ranges(char::is_alphabetic),
    );
    emit_set(
        &mut out,
        "NUMERIC",
        "Rust `char::is_numeric`.",
        &ranges(char::is_numeric),
    );
    emit_set(
        &mut out,
        "LOWERCASE",
        "Rust `char::is_lowercase`.",
        &ranges(char::is_lowercase),
    );
    emit_set(
        &mut out,
        "UPPERCASE",
        "Rust `char::is_uppercase`.",
        &ranges(char::is_uppercase),
    );
    emit_set(
        &mut out,
        "CONTROL",
        "Rust `char::is_control`.",
        &ranges(char::is_control),
    );
    emit_set(
        &mut out,
        "DEBUG_ESCAPE",
        "Characters escaped by Rust's `Debug for str` when not at the start.",
        &ranges(|c| debug_escapes(c, "a")),
    );
    emit_set(
        &mut out,
        "DEBUG_ESCAPE_FIRST",
        "Characters escaped by Rust's `Debug for str` at the start of a string.",
        &ranges(|c| debug_escapes(c, "")),
    );

    // Scripts.
    let mut script_names: BTreeMap<String, u32> = BTreeMap::new();
    for c in chars() {
        let name = format!("{:?}", c.script());
        let n = script_names.len() as u32;
        script_names.entry(name).or_insert(n);
    }
    let mut names = vec![String::new(); script_names.len()];
    for (name, &i) in &script_names {
        names[i as usize] = name.clone();
    }
    let unknown = script_names["Unknown"];
    emit_valued(
        &mut out,
        "SCRIPT_TABLE",
        "Script property (unicode-script); value indexes `SCRIPT_NAMES`. Missing = `SCRIPT_UNKNOWN`.",
        &valued(|c| {
            let v = script_names[&format!("{:?}", c.script())];
            (v != unknown).then_some(v)
        }),
    );
    let name_refs: Vec<&str> = names.iter().map(String::as_str).collect();
    emit_names(&mut out, "SCRIPT_NAMES", "Script names indexed by `SCRIPT_TABLE`.", &name_refs);
    writeln!(out, "/// Script index for `Unknown`.\npub const SCRIPT_UNKNOWN: u32 = {unknown}u32\n")
        .unwrap();

    // Math classes (with Typst's overrides).
    let classes = [
        "Normal", "Alphabetic", "Binary", "Closing", "Diacritic", "Fence", "GlyphPart",
        "Large", "Opening", "Punctuation", "Relation", "Space", "Unary", "Vary", "Special",
    ];
    emit_valued(
        &mut out,
        "MATH_CLASS_TABLE",
        "`typst_utils::default_math_class`; value indexes `MATH_CLASS_NAMES`.",
        &valued(|c| {
            typst_utils::default_math_class(c).map(|mc| {
                let name = format!("{mc:?}");
                classes.iter().position(|n| *n == name).unwrap() as u32
            })
        }),
    );
    emit_names(
        &mut out,
        "MATH_CLASS_NAMES",
        "Math class names indexed by `MATH_CLASS_TABLE`.",
        &classes,
    );

    // Grapheme cluster break categories.
    let (gc, gc_names) = grapheme_table(&seg_src);
    emit_valued(
        &mut out,
        "GRAPHEME_CAT_TABLE",
        "Grapheme categories (unicode-segmentation 1.12); value indexes `GRAPHEME_CAT_NAMES`.",
        &gc,
    );
    let gc_refs: Vec<&str> = gc_names.iter().map(String::as_str).collect();
    emit_names(
        &mut out,
        "GRAPHEME_CAT_NAMES",
        "Grapheme category names indexed by `GRAPHEME_CAT_TABLE`.",
        &gc_refs,
    );
    emit_set(
        &mut out,
        "INCB_EXTEND",
        "InCB=Extend (unicode-segmentation 1.12).",
        &char_range_table(&seg_src, "InCB_Extend_table"),
    );

    print!("{out}");
}
