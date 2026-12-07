//! FormPly3D's fix preset (`core::fixes()` in FormPly3D's `crates/smlib/src/core.rs`): every
//! `UpstreamFixes` flag on. A fix that is broken is fixed or removed in plycore, never held
//! off in FormPly3D.
//!
//! Other crates' tests include this file by path (`#[path]`), each using part of it.
#![allow(dead_code)] // a test helper

use plycore::kernel::UpstreamFixes;

/// Every `UpstreamFixes` flag on, as FormPly3D runs.
pub fn formply_fixes() -> UpstreamFixes {
    UpstreamFixes::all()
}

/// The names of the flags [`formply_fixes`] turns on, sorted by name (as
/// `UpstreamFixes::NAMES`).
pub fn formply_fix_names() -> Vec<&'static str> {
    formply_fixes()
        .flags()
        .filter(|&(_, on)| on)
        .map(|(name, _)| name)
        .collect()
}
