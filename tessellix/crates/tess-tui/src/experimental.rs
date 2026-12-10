//! Re-export shim over [`tess_core::experimental`] — the curated
//! EXPERIMENTAL entry table (the posting surface for original
//! patterns, shared by the TUI pane and the GUI pane) lives in
//! zero-dep tess-core; this module re-exports it so the TUI's
//! `crate::experimental::…` call sites stay unchanged.
//!
//! The one test that CANNOT live in tess-core stays here: registry
//! membership of the base tilings needs `tess_tilings::registry()`,
//! which tess-core must not depend on. See the tess-core module for
//! the pane charter, the schema (including the `origin` field), the
//! admission bar, and the table's own count pin.

pub use tess_core::experimental::*;

#[cfg(test)]
mod tests {
    /// The shim identity: the TUI handle and the tess-core table
    /// agree in length and in the ordered ids — behavioral equality
    /// only (a const table referenced from two crates may be
    /// duplicated statically in the binaries, so pointer equality is
    /// never asserted).
    #[test]
    fn reexport_matches_tess_core() {
        let here = crate::experimental::entries();
        let core = tess_core::experimental::entries();
        assert_eq!(here.len(), core.len(), "shim len diverged");
        let a: Vec<&str> = here.iter().map(|e| e.id).collect();
        let b: Vec<&str> = core.iter().map(|e| e.id).collect();
        assert_eq!(a, b, "shim ids diverged");
    }

    /// Every entry renders on a registered built-in tiling: the pane
    /// is a listing of configs of shipped cards, never of invented
    /// tiling ids (which would silently miss the registry). Stays in
    /// tess-tui: tess-core is zero-dep and cannot see the registry
    /// (vacuous-green if a ruled drop ever empties the table).
    #[test]
    fn every_entry_tiling_is_registered() {
        let registry = crate::export_registry();
        for e in crate::experimental::entries() {
            assert!(
                registry.get(e.tiling).is_some(),
                "entry {} names unregistered tiling {}",
                e.id,
                e.tiling
            );
        }
    }
}
