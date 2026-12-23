//! Stub for the `shape` stage.
//!
//! Full shaping-call recording requires patching `rustybuzz` with a tap crate
//! (as `.upstream/typst.mbt/oracle/rustybuzz-tap` does against a local
//! `rustybuzz` checkout). This stub keeps the `shape` CLI subcommand wired
//! cleanly without vendoring `rustybuzz` or hardcoding local registry paths.

use std::path::Path;

pub fn dump_shape(_suite: &Path, _out: &Path) {
    eprintln!(
        "error: the `shape` stage requires a patched rustybuzz-tap build (not enabled in typst-blood/oracle)"
    );
    std::process::exit(2);
}
