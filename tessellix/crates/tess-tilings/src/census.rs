//! The registry census — the ONE hand-pinned source for the
//! registry-wide membership counts.
//!
//! Every test pin that quotes a registry-wide count (built-ins, tab
//! memberships, per-tab sizes, per-tiling doc files) reads its expected
//! value from a constant here, so a registry-membership landing updates
//! exactly one place: the constants below. New pins must read from here;
//! any pre-existing local mirror still found in the tree folds in at the
//! next census landing. The historical census ledger
//! comment block in `lib.rs` records each landing (built-ins/memberships/
//! per-tab deltas per milestone) but is never re-derived — it is history,
//! not a pin.
//!
//! Family-level pins are deliberately NOT mirrored here — they belong to
//! the family's own edit, not the registry-wide census: a family's
//! `family_census_matches` count (in its family file), the islamic
//! `LATTICE_ORDER` roster, and the `ISLAMIC_IDS` scope-gate list (in
//! `lib.rs`). Update those alongside the family table row, then the
//! registry-wide counts here, then the orchestrator-owned cross-cutting
//! pins (TUI/GUI test totals, integration-test pins, the guard-checked
//! README/INDEX/TAXONOMY prose).

/// The number of built-in tilings in the registry (`registry().len()`).
pub const REGISTRY_SIZE: usize = 294;

/// The number of tab memberships: one per card in its primary tab plus
/// one per declared secondary category
/// (`Σ over browse tabs of cards.len()`).
pub const TAB_MEMBERSHIPS: usize = 389;

/// The per-tab card counts, in `TilingCategory::ALL` (canonical
/// browse-tab) order: Uniform, Two-Uniform, Laves (Duals & variants),
/// Wallpaper, Pentagon types, Isohedral, Islamic, Arrangements (Bonds &
/// dissections), Quasiperiodic, Aperiodic, Nonperiodic, Experimental.
pub const PER_TAB_SIZES: [usize; 12] = [12, 20, 112, 17, 15, 81, 55, 8, 23, 6, 25, 15];

/// The number of per-tiling documents (`docs/tilings/*.md`) — exactly
/// one per registered tiling (guarded by
/// `tiling_docs_metadata_tokens_match_registry` and the `docs/INDEX.md`
/// per-tiling-documents count pin).
pub const TILING_DOC_FILES: usize = 294;

#[cfg(test)]
mod tests {
    use super::*;

    /// The constants must be internally consistent with each other, so
    /// updating one without the others fails here (with the registry
    /// itself, the lib.rs census pins catch any remaining drift).
    #[test]
    fn census_constants_are_internally_consistent() {
        assert_eq!(
            PER_TAB_SIZES.iter().sum::<usize>(),
            TAB_MEMBERSHIPS,
            "per-tab sizes must sum to the membership census"
        );
        assert_eq!(
            REGISTRY_SIZE, TILING_DOC_FILES,
            "one per-tiling doc per registered tiling"
        );
    }
}