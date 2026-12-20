//! The eleven tiling families — the unit of parallel work in this crate.
//!
//! Every tiling belongs to exactly one family; a family owns its tiling
//! modules, its `TILINGS` table (the family's single registration
//! source: ids, culling labels, constructors), its classification arms
//! and its census pin (see the `census` test in each family file).
//! Adding a tiling to an existing family touches only that family's
//! file and the new tiling module — the registry-wide census sync
//! surface is a separate, orchestrator-owned edit: the [`census`](crate::census)
//! constants, the `lib.rs` census pins/guards, the TUI/GUI test totals,
//! the pinned integration tests and the README/INDEX/TAXONOMY prose.
//! Adding a family is an orchestrator edit: a module
//! here, one line in the `registry()` chain in `lib.rs`, one in
//! `classify_into` below, one feature in `Cargo.toml`.
//!
//! The chain order in `lib.rs::registry()` is the within-tab card order
//! base: cards inside a tab appear in family-chain order, then in the
//! family's own registration order — EXCEPT where a browse.rs per-tab
//! stable sort reorders them (E9/M207: Arrangements, Quasiperiodic,
//! Aperiodic, Nonperiodic rank by a declared-field key with
//! registry-stable order inside each bucket). The family chain remains
//! the registration backbone and the docs' catalog tables still follow
//! it; do not reorder the chain without updating the docs' catalog
//! tables.
#[cfg(feature = "uniform")]
pub mod uniform;
#[cfg(feature = "quasiperiodic")]
pub mod quasiperiodic;
#[cfg(feature = "arrangements")]
pub mod arrangements;
#[cfg(feature = "pentagons")]
pub mod pentagons;
#[cfg(feature = "laves")]
pub mod laves;
#[cfg(feature = "kuniform")]
pub mod kuniform;
#[cfg(feature = "reptiles")]
pub mod reptiles;
#[cfg(feature = "aperiodic")]
pub mod aperiodic;
#[cfg(feature = "pavers")]
pub mod pavers;
#[cfg(feature = "islamic")]
pub mod islamic;
#[cfg(feature = "isohedral")]
pub mod isohedral;

use tess_core::Registry;
use tess_core::classify::TilingClass;

/// The classification composer's walk order (family chain; first family
/// with an arm for the id wins — arms are disjoint, guarded by the
/// classify coverage tests).
// `id` is unused only in degenerate subset builds with no families enabled.
#[allow(unused_variables)]
pub fn classify_into(id: &str) -> Option<TilingClass> {
    #[cfg(feature = "uniform")]
    {
        if let Some(c) = uniform::classification(id) {
            return Some(c);
        }
    }
    #[cfg(feature = "quasiperiodic")]
    {
        if let Some(c) = quasiperiodic::classification(id) {
            return Some(c);
        }
    }
    #[cfg(feature = "arrangements")]
    {
        if let Some(c) = arrangements::classification(id) {
            return Some(c);
        }
    }
    #[cfg(feature = "pentagons")]
    {
        if let Some(c) = pentagons::classification(id) {
            return Some(c);
        }
    }
    #[cfg(feature = "laves")]
    {
        if let Some(c) = laves::classification(id) {
            return Some(c);
        }
    }
    #[cfg(feature = "kuniform")]
    {
        if let Some(c) = kuniform::classification(id) {
            return Some(c);
        }
    }
    #[cfg(feature = "reptiles")]
    {
        if let Some(c) = reptiles::classification(id) {
            return Some(c);
        }
    }
    #[cfg(feature = "aperiodic")]
    {
        if let Some(c) = aperiodic::classification(id) {
            return Some(c);
        }
    }
    #[cfg(feature = "pavers")]
    {
        if let Some(c) = pavers::classification(id) {
            return Some(c);
        }
    }
    #[cfg(feature = "islamic")]
    {
        if let Some(c) = islamic::classification(id) {
            return Some(c);
        }
    }
    #[cfg(feature = "isohedral")]
    {
        if let Some(c) = isohedral::classification(id) {
            return Some(c);
        }
    }
    None
}

/// Cards whose implementation draws its own strapwork — the interlace
/// is emitted as ink tiles by the card itself (a feature of the original
/// implementation), so the strapwork-bands algorithm must never engage
/// (user ruling 2026-12-17: the toggle "shouldn't even appear on that
/// tiling's pane" — the bands render would only clutter the built-in
/// drawing). Both cards are reproduction panels: girih-w85 (Wichmann
/// W85) and girih-star-cross carry their drawn straps as unit-cell tiles.
pub fn has_builtin_strapwork(id: &str) -> bool {
    matches!(id, "girih-w85" | "girih-star-cross")
}

#[cfg(test)]
mod tests {
    use super::has_builtin_strapwork;

    /// The built-in strapwork cards (user ruling 2026-12-17): the two
    /// reproduction panels that emit their own interlace as ink tiles.
    #[test]
    fn builtin_strapwork_cards_are_named_exactly() {
        assert!(has_builtin_strapwork("girih-w85"));
        assert!(has_builtin_strapwork("girih-star-cross"));
    }

    /// The predicate is an id whitelist, not a family scan: other
    /// islamic cards (and non-islamic ones) are never built-in.
    #[test]
    fn other_cards_are_never_builtin_strapwork() {
        for id in ["hexagram", "pic-3-6-3-6", "square", "khatam-girih"] {
            assert!(!has_builtin_strapwork(id), "{id} is not a built-in strapwork card");
        }
    }
}

/// The registration chain (see the module docs): families register in
/// this order; `lib.rs::registry()` threads the builder through them.
// `mut` is unneeded only in degenerate subset builds with no families.
#[allow(unused_mut)]
pub fn chain(mut r: Registry) -> Registry {
    #[cfg(feature = "uniform")]
    {
        r = uniform::register(r);
    }
    #[cfg(feature = "quasiperiodic")]
    {
        r = quasiperiodic::register(r);
    }
    #[cfg(feature = "arrangements")]
    {
        r = arrangements::register(r);
    }
    #[cfg(feature = "pentagons")]
    {
        r = pentagons::register(r);
    }
    #[cfg(feature = "laves")]
    {
        r = laves::register(r);
    }
    #[cfg(feature = "kuniform")]
    {
        r = kuniform::register(r);
    }
    #[cfg(feature = "reptiles")]
    {
        r = reptiles::register(r);
    }
    #[cfg(feature = "aperiodic")]
    {
        r = aperiodic::register(r);
    }
    #[cfg(feature = "pavers")]
    {
        r = pavers::register(r);
    }
    #[cfg(feature = "islamic")]
    {
        r = islamic::register(r);
    }
    #[cfg(feature = "isohedral")]
    {
        r = isohedral::register(r);
    }
    r
}
