//! Review E5 guard (REVIEW-2026-12-12 §2.2): global id uniqueness over
//! the full built-in registry. The per-family census pins each family's
//! id list, but nothing pinned that no two registrations anywhere share
//! an id. `Registry::register` now panics on a duplicate in every build
//! profile (tess-core/src/registry.rs); this binary is the release-mode
//! census over `registry()`'s id multiset: every id occurs exactly once.
//! Lives in tess-tilings because only that crate can construct the full
//! registry (tess-core cannot depend on it — cycle).

use std::collections::HashMap;

#[test]
fn every_registry_id_occurs_exactly_once() {
    let registry = tess_tilings::registry();

    let mut counts: HashMap<&str, usize> = HashMap::new();
    for t in registry.iter() {
        *counts.entry(t.id()).or_insert(0) += 1;
    }

    // The multiset covers the whole registry — nothing dropped or extra.
    assert_eq!(counts.values().sum::<usize>(), registry.len());

    let mut dups: Vec<(&str, usize)> = counts
        .iter()
        .filter(|(_, &c)| c > 1)
        .map(|(&id, &c)| (id, c))
        .collect();
    dups.sort();
    assert!(dups.is_empty(), "duplicate registry ids: {dups:?}");
}