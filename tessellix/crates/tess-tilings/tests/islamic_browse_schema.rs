//! E6 — the Islamic browse schema, fed by the REAL `tess_tilings`
//! classification.
//!
//! This replaces the hand-maintained `islamic_specs()` mirror that used
//! to live in `tess-core`'s `browse.rs` test module (a ~80-row copy of
//! the islamic classification arms, frozen at M307's 54/48/33).
//! `tess-core` cannot depend on `tess-tilings` (cycle), so the mirror had
//! to be kept in sync by hand and every islamic landing had to update it;
//! when it drifted, the failure surfaced in the *wrong crate*. This
//! integration binary depends on both crates, so it feeds
//! `tess_core::browse::browse_tabs_with` the live `tess_tilings::
//! classification` and any drift now fails here, with the cause in the
//! crate that owns it.
//!
//! The assertions mirror the deleted tess-core tests: the full-family
//! section partition, the on-tab Islamic tab partition, the edge cases
//! that make the `islamic_section_key` mapping non-trivial (the
//! method-less classic residual and the `[p,q]`-substrate guard that
//! outranks a borrowed Hankin motif method), the first-appearance section
//! order, and the contiguous on-tab runs.
//!
//! The pinned counts below track the live registry (85 family / 55 tab
//! after the 2026-12-15 wave-2 consolidation and the M436 gap-grid
//! registration) and are cross-guarded by the tess-tilings census
//! `scope_gate_covers_exactly_the_85_islamic_ids`.
//! When an islamic landing changes the family, update both here and that
//! census.

use tess_core::browse::islamic_section_key;
use tess_core::category::TilingCategory;
use tess_core::classify::FAMILY_ISLAMIC;
use tess_core::{browse_tabs_with, section_key, CardMeta, Tab};
use tess_tilings::{classification, registry};

/// Every Islamic-family card across all tabs, in browse order. The islamic
/// family declares no secondary categories, so each member appears in
/// exactly one tab and this list has no duplicates.
fn all_islamic_cards(tabs: &[Tab]) -> Vec<&CardMeta> {
    tabs.iter()
        .flat_map(|t| &t.cards)
        .filter(|c| c.class.in_family(FAMILY_ISLAMIC))
        .collect()
}

/// The five section keys `islamic_section_key` can return.
const SECTIONS: [&str; 5] = [
    "§1 — Classic compositions",
    "§2 — Girih tiles",
    "§3 — Hankin constructions",
    "§4 — Najm templates",
    "Andritz σ-frame walks",
];

#[test]
fn islamic_browse_schema_follows_live_classification() {
    let reg = registry();
    let tabs = browse_tabs_with(&reg, classification);

    // The Islamic tab must exist.
    let isl = tabs
        .iter()
        .find(|t| t.category == TilingCategory::Islamic)
        .expect("the Islamic tab must exist");

    // ---- full family across all tabs ------------------------------------
    let cards = all_islamic_cards(&tabs);

    // Partition the full family over the five sections. Unknown keys are
    // skipped here and caught by the structural-invariant assert below, so
    // a future drift reports the offending id rather than a bare index.
    let mut full = [0usize; 5];
    for c in &cards {
        let k = islamic_section_key(*c);
        if let Some(i) = SECTIONS.iter().position(|s| *s == k) {
            full[i] += 1;
        }
    }

    // ---- on-tab (Islamic tab) partition + first-appearance runs ----------
    let mut on_tab = [0usize; 5];
    let mut on_tab_seen: Vec<&'static str> = Vec::new();
    let mut on_tab_runs: Vec<(&'static str, usize)> = Vec::new();
    {
        let mut i = 0;
        while i < isl.cards.len() {
            let k = section_key(TilingCategory::Islamic, &isl.cards[i]);
            let mut j = i + 1;
            while j < isl.cards.len()
                && section_key(TilingCategory::Islamic, &isl.cards[j]) == k
            {
                j += 1;
            }
            on_tab_runs.push((k, j - i));
            i = j;
        }
        for c in &isl.cards {
            let k = section_key(TilingCategory::Islamic, c);
            if let Some(x) = SECTIONS.iter().position(|s| *s == k) {
                on_tab[x] += 1;
            }
            if !k.is_empty() && !on_tab_seen.contains(&k) {
                on_tab_seen.push(k);
            }
        }
    }

    // ---- structural invariant: every family card maps to a known section.
    for c in &cards {
        let k = islamic_section_key(*c);
        assert!(
            SECTIONS.contains(&k),
            "{}: unexpected islamic section key {k:?}",
            c.id
        );
    }

    // ---- edge cases that make the mapping non-trivial --------------------
    let key_of = |id: &str| -> Option<&'static str> {
        cards.iter().find(|c| c.id == id).map(|c| islamic_section_key(*c))
    };
    assert_eq!(
        key_of("hexagram"),
        Some("§1 — Classic compositions"),
        "the method-less hexagram falls to the classic residual bucket"
    );
    assert_eq!(
        key_of("najm-63-motifs"),
        Some("§4 — Najm templates"),
        "the [p,q]-substrate motif variant sorts under §4 despite the Hankin motif method"
    );
    assert_eq!(
        key_of("girih-quasiperiodic"),
        Some("§2 — Girih tiles"),
        "the off-tab quasiperiodic Darb-i-Imam card"
    );
    assert_eq!(
        key_of("girih-decagon-patch"),
        Some("§2 — Girih tiles"),
        "the off-tab finite-patch Darb-i-Imam card"
    );
    assert_eq!(
        key_of("girih-isfahan-portal"),
        Some("§2 — Girih tiles"),
        "the off-tab finite-patch Isfahan portal card (LS07 Fig. S7B)"
    );
    assert_eq!(
        key_of("zellij-vcvc-filler-patch"),
        Some("§1 — Classic compositions"),
        "the off-tab VCVC filler patch falls to the classic residual bucket"
    );
    assert_eq!(
        key_of("andritz-bowtie-hexagon"),
        Some("Andritz σ-frame walks"),
        "the off-tab σ-frame walk"
    );

    // ---- pinned counts (live registry; replaces the frozen 54/48/33) -----
    // Family total: 85 Islamic-family cards (69 + the 16 M436 gap-grid
    // cards, all Experimental-primary).
    assert_eq!(cards.len(), 85, "the islamic family is 85 cards");
    // Full-family section partition §1/§2/§3/§4/Andritz (the 13 absorbed
    // θ-field cards were all §3 Hankin; the 16 M436 gap-grid cards are
    // all §3 Hankin greedy inference).
    assert_eq!(full, [11, 9, 56, 5, 4], "full-family section partition");
    // On-tab (Islamic tab) total + partition. The 16 gap-grid cards are
    // Experimental-primary, so the Islamic tab is unchanged; Andritz has
    // no on-tab member.
    assert_eq!(isl.cards.len(), 55, "the Islamic tab is 55 cards");
    assert_eq!(on_tab, [6, 6, 38, 5, 0], "on-tab section partition");
    // On-tab sections appear in first-appearance order (Andritz is off-tab).
    assert_eq!(
        on_tab_seen,
        vec![
            "§1 — Classic compositions",
            "§2 — Girih tiles",
            "§3 — Hankin constructions",
            "§4 — Najm templates",
        ],
        "on-tab sections must appear in first-appearance order"
    );
    // Exactly four contiguous on-tab runs, in first-appearance order.
    assert_eq!(
        on_tab_runs,
        vec![
            ("§1 — Classic compositions", 6),
            ("§2 — Girih tiles", 6),
            ("§3 — Hankin constructions", 38),
            ("§4 — Najm templates", 5),
        ],
        "exactly four contiguous runs in first-appearance order"
    );
}
