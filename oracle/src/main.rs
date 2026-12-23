//! Reference-output generator for typst-blood.
//!
//! Walks the upstream test suite, splits every file into test cases exactly
//! like `tests/src/collect.rs` + `tests/src/notes.rs` do, and dumps the
//! upstream results so that the Blood port can be checked against them
//! without needing Rust at test time.
//!
//! Default build (fast):
//!   `typst-oracle <syntax|ast|reparse> <suite-dir> <out-dir>`
//!   `typst-oracle <parse|ast-file|reparse-file> <file>`
//!   `typst-oracle reparse-edit <text> <start> <end> <with>`
//!
//! Full build (`--features full`):
//!   `typst-oracle <eval|realize|html|bundle|font|break|paged|svg|render|usvg-images|pdf-semantic|pdftags|shape> <suite-dir> <out-dir>`
//!   `typst-oracle fonts <out-file>`
//!   `typst-oracle packages <docs-dir> <packages-dir> <out-dir>`
//!   `typst-oracle <pdf-extract|pdftags-file> <pdf-file>`

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use typst_syntax::{DiagSpanKind, Source, SyntaxDiagnostic};

mod ast_dump;
mod collect;
mod reparse;

#[cfg(feature = "full")]
mod breaking;
#[cfg(feature = "full")]
mod bundle;
#[cfg(feature = "full")]
mod eval;
#[cfg(feature = "full")]
mod font;
#[cfg(feature = "full")]
mod fonts;
#[cfg(feature = "full")]
mod html;
#[cfg(feature = "full")]
mod packages;
#[cfg(feature = "full")]
mod paged;
#[cfg(feature = "full")]
mod pdf_semantic;
#[cfg(feature = "full")]
mod pdftags;
#[cfg(feature = "full")]
mod realize;
#[cfg(feature = "full")]
mod render;
#[cfg(feature = "full")]
mod shape;
#[cfg(feature = "full")]
mod svg;
#[cfg(feature = "full")]
mod usvg_images;
#[cfg(feature = "full")]
mod world;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("syntax") => {
            let suite = PathBuf::from(&args[2]);
            let out = PathBuf::from(&args[3]);
            dump(&suite, &out, syntax_report);
        }
        Some("ast") => {
            let suite = PathBuf::from(&args[2]);
            let out = PathBuf::from(&args[3]);
            dump(&suite, &out, ast_dump::ast_report);
        }
        Some("reparse") => {
            let suite = PathBuf::from(&args[2]);
            let out = PathBuf::from(&args[3]);
            dump(&suite, &out, reparse::reparse_report);
        }
        Some("parse") => {
            let text = std::fs::read_to_string(&args[2]).unwrap();
            print!("{}", syntax_report(&text));
        }
        Some("reparse-file") => {
            let text = std::fs::read_to_string(&args[2]).unwrap();
            print!("{}", reparse::reparse_report(&text));
        }
        Some("reparse-edit") => {
            let mut source = Source::detached(args[2].as_str());
            let range = source.edit(
                args[3].parse().unwrap()..args[4].parse().unwrap(),
                &args[5],
            );
            if range == (0..source.text().len()) {
                println!("All");
            } else {
                println!("Incr({:?})", &source.text()[range]);
            }
        }
        Some("ast-file") => {
            let text = std::fs::read_to_string(&args[2]).unwrap();
            print!("{}", ast_dump::ast_report(&text));
        }
        #[cfg(feature = "full")]
        Some("eval") => {
            let suite = PathBuf::from(&args[2]);
            let out = std::path::absolute(PathBuf::from(&args[3])).unwrap();
            let upstream = std::path::absolute(&suite).unwrap();
            let root = upstream.ancestors().nth(2).unwrap().to_path_buf();
            std::env::set_current_dir(&root).unwrap();
            let rel = upstream.strip_prefix(&root).unwrap();
            eval::dump_eval(rel, &out);
        }
        #[cfg(feature = "full")]
        Some("html") => {
            let suite = PathBuf::from(&args[2]);
            let out = std::path::absolute(PathBuf::from(&args[3])).unwrap();
            let upstream = std::path::absolute(&suite).unwrap();
            let root = upstream.ancestors().nth(2).unwrap().to_path_buf();
            std::env::set_current_dir(&root).unwrap();
            let rel = upstream.strip_prefix(&root).unwrap();
            html::dump_html(rel, &out);
        }
        #[cfg(feature = "full")]
        Some("bundle") => {
            let suite = PathBuf::from(&args[2]);
            let out = std::path::absolute(PathBuf::from(&args[3])).unwrap();
            let upstream = std::path::absolute(&suite).unwrap();
            let root = upstream.ancestors().nth(2).unwrap().to_path_buf();
            std::env::set_current_dir(&root).unwrap();
            let rel = upstream.strip_prefix(&root).unwrap().to_path_buf();
            std::thread::Builder::new()
                .stack_size(1 << 30)
                .spawn(move || bundle::dump_bundle(&rel, &out))
                .unwrap()
                .join()
                .unwrap();
        }
        #[cfg(feature = "full")]
        Some("realize") => {
            let suite = PathBuf::from(&args[2]);
            let out = std::path::absolute(PathBuf::from(&args[3])).unwrap();
            let upstream = std::path::absolute(&suite).unwrap();
            let root = upstream.ancestors().nth(2).unwrap().to_path_buf();
            std::env::set_current_dir(&root).unwrap();
            let rel = upstream.strip_prefix(&root).unwrap().to_path_buf();
            std::thread::Builder::new()
                .stack_size(1 << 30)
                .spawn(move || realize::dump_realize(&rel, &out))
                .unwrap()
                .join()
                .unwrap();
        }
        #[cfg(feature = "full")]
        Some("font") => {
            // Accept either `font <out-dir>` or `font <ignored> <out-dir>`.
            let out = if args.len() >= 4 {
                PathBuf::from(&args[3])
            } else {
                PathBuf::from(&args[2])
            };
            font::dump_font(&out);
        }
        #[cfg(feature = "full")]
        Some("fonts") => {
            let out = PathBuf::from(&args[2]);
            std::fs::create_dir_all(out.parent().unwrap()).unwrap();
            std::fs::write(&out, fonts::manifest()).unwrap();
        }
        #[cfg(feature = "full")]
        Some("paged") => {
            let suite = PathBuf::from(&args[2]);
            let out = std::path::absolute(PathBuf::from(&args[3])).unwrap();
            let revision = read_upstream_rev();
            let manifest_sha = fonts::sha256_hex(fonts::manifest().as_bytes());
            let upstream = std::path::absolute(&suite).unwrap();
            let root = upstream.ancestors().nth(2).unwrap().to_path_buf();
            std::env::set_current_dir(&root).unwrap();
            let rel = upstream.strip_prefix(&root).unwrap().to_path_buf();
            std::thread::Builder::new()
                .stack_size(1 << 30)
                .spawn(move || paged::dump_paged(&rel, &out, &revision, &manifest_sha))
                .unwrap()
                .join()
                .unwrap();
        }
        #[cfg(feature = "full")]
        Some("packages") => {
            let docs = PathBuf::from(&args[2]);
            let packages = PathBuf::from(&args[3]);
            let out = PathBuf::from(&args[4]);
            let revision = read_upstream_rev();
            let manifest_sha = fonts::sha256_hex(fonts::manifest().as_bytes());
            std::thread::Builder::new()
                .stack_size(1 << 30)
                .spawn(move || {
                    packages::dump_packages(&docs, &packages, &out, &revision, &manifest_sha)
                })
                .unwrap()
                .join()
                .unwrap();
        }
        #[cfg(feature = "full")]
        Some("shape") => {
            let suite = PathBuf::from(&args[2]);
            let out = std::path::absolute(PathBuf::from(&args[3])).unwrap();
            shape::dump_shape(&suite, &out);
        }
        #[cfg(feature = "full")]
        Some("usvg-images") => {
            let suite = PathBuf::from(&args[2]);
            let out = std::path::absolute(PathBuf::from(&args[3])).unwrap();
            let upstream = std::path::absolute(&suite).unwrap();
            let root = upstream.ancestors().nth(2).unwrap().to_path_buf();
            std::env::set_current_dir(&root).unwrap();
            let rel = upstream.strip_prefix(&root).unwrap().to_path_buf();
            std::thread::Builder::new()
                .stack_size(1 << 30)
                .spawn(move || usvg_images::dump_usvg_images(&rel, &out))
                .unwrap()
                .join()
                .unwrap();
        }
        #[cfg(feature = "full")]
        Some("svg") => {
            let suite = PathBuf::from(&args[2]);
            let out = std::path::absolute(PathBuf::from(&args[3])).unwrap();
            let upstream = std::path::absolute(&suite).unwrap();
            let root = upstream.ancestors().nth(2).unwrap().to_path_buf();
            std::env::set_current_dir(&root).unwrap();
            let rel = upstream.strip_prefix(&root).unwrap().to_path_buf();
            std::thread::Builder::new()
                .stack_size(1 << 30)
                .spawn(move || svg::dump_svg(&rel, &out))
                .unwrap()
                .join()
                .unwrap();
        }
        #[cfg(feature = "full")]
        Some("render") => {
            let suite = PathBuf::from(&args[2]);
            let out = std::path::absolute(PathBuf::from(&args[3])).unwrap();
            let upstream = std::path::absolute(&suite).unwrap();
            let root = upstream.ancestors().nth(2).unwrap().to_path_buf();
            std::env::set_current_dir(&root).unwrap();
            let rel = upstream.strip_prefix(&root).unwrap().to_path_buf();
            std::thread::Builder::new()
                .stack_size(1 << 30)
                .spawn(move || render::dump_render(&rel, &out))
                .unwrap()
                .join()
                .unwrap();
        }
        #[cfg(feature = "full")]
        Some(stage @ ("pdf-semantic" | "pdftags")) => {
            let kind = if stage == "pdftags" {
                pdf_semantic::Kind::Tags
            } else {
                pdf_semantic::Kind::Semantic
            };
            let suite = PathBuf::from(&args[2]);
            let out = std::path::absolute(PathBuf::from(&args[3])).unwrap();
            let upstream = std::path::absolute(&suite).unwrap();
            let root = upstream.ancestors().nth(2).unwrap().to_path_buf();
            std::env::set_current_dir(&root).unwrap();
            let rel = upstream.strip_prefix(&root).unwrap().to_path_buf();
            std::thread::Builder::new()
                .stack_size(1 << 30)
                .spawn(move || pdf_semantic::dump_pdf(&rel, &out, kind))
                .unwrap()
                .join()
                .unwrap();
        }
        #[cfg(feature = "full")]
        Some("pdf-extract") => {
            let bytes = std::fs::read(&args[2]).unwrap();
            match pdf_semantic::extract(&bytes) {
                Ok(s) => print!("{s}"),
                Err(e) => println!("<extract-error {e:?}>"),
            }
        }
        #[cfg(feature = "full")]
        Some("pdftags-file") => {
            let bytes = std::fs::read(&args[2]).unwrap();
            match pdftags::format(&bytes) {
                Ok(s) => print!("{s}"),
                Err(e) => println!("<extract-error {e:?}>"),
            }
        }
        #[cfg(feature = "full")]
        Some("break") => {
            let suite = PathBuf::from(&args[2]);
            let out = PathBuf::from(&args[3]);
            breaking::dump_break(&suite, &out);
        }
        #[cfg(not(feature = "full"))]
        Some(
            cmd @ ("eval" | "html" | "bundle" | "realize" | "font" | "fonts" | "paged"
            | "packages" | "shape" | "usvg-images" | "svg" | "render" | "pdf-semantic"
            | "pdftags" | "pdf-extract" | "pdftags-file" | "break"),
        ) => {
            eprintln!("error: command `{cmd}` requires rebuilding with `--features full`");
            std::process::exit(2);
        }
        _ => {
            eprintln!(
                "usage: typst-oracle <syntax|ast|reparse> <suite-dir> <out-dir>\n\
                 \x20      typst-oracle <parse|ast-file|reparse-file> <file>\n\
                 \x20      typst-oracle reparse-edit <text> <start> <end> <with>\n\
                 full:  typst-oracle <eval|html|bundle|realize|paged|svg|render|usvg-images|pdf-semantic|pdftags|shape|break> <suite-dir> <out-dir>\n\
                 \x20      typst-oracle font <out-dir>\n\
                 \x20      typst-oracle fonts <out-file>\n\
                 \x20      typst-oracle packages <docs-dir> <packages-dir> <out-dir>\n\
                 \x20      typst-oracle <pdf-extract|pdftags-file> <pdf-file>"
            );
            std::process::exit(2);
        }
    }
}

#[cfg(feature = "full")]
fn read_upstream_rev() -> String {
    if let Ok(rev) = std::env::var("TYPST_REV") {
        let rev = rev.trim();
        if !rev.is_empty() {
            return rev.to_string();
        }
    }
    if let Ok(pin) = std::fs::read_to_string("UPSTREAM_PIN.txt") {
        for line in pin.lines() {
            if let Some(rest) = line.strip_prefix("typst/typst:") {
                let rev = rest.trim();
                if !rev.is_empty() {
                    return rev.to_string();
                }
            }
        }
    }
    if let Ok(rev) = std::fs::read_to_string("UPSTREAM_REV") {
        let rev = rev.trim();
        if !rev.is_empty() {
            return rev.to_string();
        }
    }
    panic!("cannot determine upstream Typst revision; set TYPST_REV or provide UPSTREAM_PIN.txt");
}

fn dump(suite: &Path, out: &Path, report_fn: fn(&str) -> String) {
    let mut count = 0;
    for file in collect::typ_files(suite) {
        let rel = file.strip_prefix(suite).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        let mut report = String::new();
        for test in collect::split_tests(&text) {
            writeln!(report, "=== {}", test.name).unwrap();
            report.push_str(&report_fn(&test.body));
            count += 1;
        }
        let dest = out.join(rel).with_extension("txt");
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        std::fs::write(dest, report).unwrap();
    }
    eprintln!("dumped {count} test cases");
}

/// The syntax tree (Rust pretty debug format) followed by the diagnostics.
fn syntax_report(text: &str) -> String {
    let source = Source::detached(text);
    let mut out = format!("{:#?}\n", source.root());
    let (errors, warnings) = source.root().errors_and_warnings();
    for diag in errors.iter().chain(&warnings) {
        out.push_str(&diagnostic_line(&source, diag));
    }
    out
}

fn diagnostic_line(source: &Source, diag: &SyntaxDiagnostic) -> String {
    let kind = if diag.is_error { "error" } else { "warning" };
    let mut line = format!(
        "{kind} {} {:?}\n",
        range_of(source, diag.span.get()),
        diag.message.as_str()
    );
    for hint in &diag.hints {
        writeln!(line, "  hint {} {:?}", range_of(source, hint.span.get()), hint.v.as_str())
            .unwrap();
    }
    line
}

fn range_of(source: &Source, kind: DiagSpanKind) -> String {
    match kind {
        DiagSpanKind::Detached => "-".into(),
        DiagSpanKind::Number { num, sub_range, .. } => match source.range(num, sub_range) {
            Some(r) => format!("{}..{}", r.start, r.end),
            None => "?".into(),
        },
        DiagSpanKind::Range { range, .. } => format!("{}..{}", range.start, range.end),
    }
}
