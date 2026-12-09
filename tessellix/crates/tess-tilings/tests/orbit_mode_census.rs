//! Focus: the `orbit` color mode (B1) — the isohedral symmetry-orbit
//! reading. This is the mode's reason to exist: each IH aspect (the
//! engine's transitivity class) is one tile-orbit, and the mode paints
//! one orbit per ramp slot. The brief pins the per-card orbit count and
//! the family gate rather than "it compiles".
//!
//! Pins:
//! - per IH card, the distinct orbit classes equal the engine's aspect
//!   count (NA) — every aspect appears in the test window; the ramp slot
//!   is the seed itself while NA fits the 4-slot ramp and the documented
//!   fold (class % 4) beyond it (11 cards have NA > 4);
//! - `orbit_class` is `Some(seed)` for EVERY isohedral tile (any seed is
//!   a legal orbit label), and `None` for every non-isohedral tile in
//!   the whole registry (the seed overload must never leak);
//! - `tile_rgb(Orbit)` reads the orbit ramp (never the rainbow — hazard
//!   2), and `color_index(Orbit)` agrees slot-for-slot (the M192 paint/
//!   raster sync);
//! - the Orbit mode is NOT an identity mode: a non-IH tile keeps its
//!   shape-class fallback slot, folded into the 4-entry ramp.
use std::collections::BTreeSet;
use tess_core::geometry::{BBox, Vec2};
use tess_core::paint::{orbit_class, orbit_index, tile_rgb, ORBIT_PALETTE};
use tess_core::params::ParamSet;
use tess_core::raster;
use tess_core::tiling::{FamilyTag, Query};
use tess_core::view::ColorMode;

/// All 81 IH cards with their engine aspect count (NA).
const IH_CARDS: [(&str, usize); 81] = [
    ("ih1-p1-hexagon", 1),
    ("ih2-pg-hexagon", 2),
    ("ih3-pg-hexagon", 2),
    ("ih4-p2-hexagon", 2),
    ("ih5-pgg-hexagon", 4),
    ("ih6-pgg-hexagon", 4),
    ("ih7-p3-hexagon", 3),
    ("ih8-p2-hexagon", 1),
    ("ih9-pgg-hexagon", 2),
    ("ih10-p3-hexagon", 1),
    ("ih11-p6-hexagon", 1),
    ("ih12-cm-hexagon", 1),
    ("ih13-pmg-hexagon", 2),
    ("ih14-cm-hexagon", 1),
    ("ih15-pmg-hexagon", 2),
    ("ih16-p31m-hexagon", 3),
    ("ih17-cmm-hexagon", 1),
    ("ih18-p31m-hexagon", 1),
    ("ih20-p6m-hexagon", 1),
    ("ih21-p6-pentagon", 6),
    ("ih22-cm-pentagon", 2),
    ("ih23-p2-pentagon", 2),
    ("ih24-pmg-pentagon", 4),
    ("ih25-pgg-pentagon", 4),
    ("ih26-cmm-pentagon", 2),
    ("ih27-pgg-pentagon", 4),
    ("ih28-p4-pentagon", 4),
    ("ih29-p4g-pentagon", 4),
    ("ih30-p31m-quadrilateral", 6),
    ("ih31-p6-quadrilateral", 6),
    ("ih32-p6m-quadrilateral", 6),
    ("ih33-p3-quadrilateral", 3),
    ("ih34-p6-quadrilateral", 3),
    ("ih36-p31m-quadrilateral", 3),
    ("ih37-p6m-quadrilateral", 3),
    ("ih38-p31m-triangle", 6),
    ("ih39-p6-triangle", 6),
    ("ih40-p6m-triangle", 6),
    ("ih41-p1-quadrilateral", 1),
    ("ih42-pm-quadrilateral", 2),
    ("ih43-pg-quadrilateral", 2),
    ("ih44-pg-quadrilateral", 2),
    ("ih45-cm-quadrilateral", 2),
    ("ih46-p2-quadrilateral", 2),
    ("ih47-p2-quadrilateral", 2),
    ("ih49-pmg-quadrilateral", 4),
    ("ih50-pmg-quadrilateral", 4),
    ("ih51-pgg-quadrilateral", 4),
    ("ih52-pgg-quadrilateral", 4),
    ("ih53-pgg-quadrilateral", 4),
    ("ih54-cmm-quadrilateral", 4),
    ("ih55-p4-quadrilateral", 4),
    ("ih56-p4g-quadrilateral", 8),
    ("ih57-p2-quadrilateral", 1),
    ("ih58-pmg-quadrilateral", 2),
    ("ih59-pgg-quadrilateral", 2),
    ("ih61-p4-quadrilateral", 2),
    ("ih62-p4-quadrilateral", 1),
    ("ih64-pm-quadrilateral", 1),
    ("ih66-pmg-quadrilateral", 2),
    ("ih67-cmm-quadrilateral", 2),
    ("ih68-cm-quadrilateral", 1),
    ("ih69-pmg-quadrilateral", 2),
    ("ih71-p4g-quadrilateral", 4),
    ("ih72-pmm-quadrilateral", 1),
    ("ih73-p4g-quadrilateral", 2),
    ("ih74-cmm-quadrilateral", 1),
    ("ih76-p4m-quadrilateral", 1),
    ("ih77-p6m-triangle", 12),
    ("ih78-cmm-triangle", 4),
    ("ih79-p4-triangle", 4),
    ("ih81-p4g-triangle", 8),
    ("ih82-p4m-triangle", 4),
    ("ih83-cm-triangle", 2),
    ("ih84-p2-triangle", 2),
    ("ih85-pmg-triangle", 4),
    ("ih86-pgg-triangle", 4),
    ("ih88-p6-triangle", 6),
    ("ih90-p6-triangle", 2),
    ("ih91-cmm-triangle", 2),
    ("ih93-p6m-triangle", 2),
];

// ---------------------------------------------------------------------------
// PERF (test-only) — the registry-wide sweep below used to rebuild the whole
// registry once PER CARD (`tiles_for` called `tess_tilings::registry()` every
// time), and the eager card construction dominates this suite. Each test now
// builds the registry a single time and shares it immutably across a small
// scoped thread pool: `generate` takes `&self` and every `Tiling` is
// `Send + Sync` (the same fan-out `tess_core::browse::browse_tabs_with_parallel`
// uses), so a card's tiles can be produced off the main thread and the
// results reassembled by original index. All assertions still run on the main
// thread in the original card order, so the census counts, messages, and
// ordering are byte-identical to the serial sweep; a worker panic propagates
// through `scope` and fails the test exactly as the serial assert would have.
// ---------------------------------------------------------------------------

/// The fixed, small fan-out for the scoped sweep (brief: 4–6 threads).
const PAR_THREADS: usize = 6;

/// Map `items` through `f` on a small scoped thread pool, reassembling the
/// results by original index (chunk order is preserved, so `out[i]` is the
/// result for `items[i]`). `f` must be `Sync` (it is shared immutably); a
/// worker panic propagates through `scope`.
fn par_map<T: Sync, R: Send, F>(items: &[T], f: F) -> Vec<R>
where
    F: Fn(&T) -> R + Sync,
{
    if items.len() <= 1 {
        return items.iter().map(|x| f(x)).collect();
    }
    let chunk = (items.len() + PAR_THREADS - 1) / PAR_THREADS;
    let f_ref = &f;
    let mut partials: Vec<Vec<R>> = Vec::new();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for part in items.chunks(chunk) {
            handles.push(scope.spawn(move || {
                part.iter().map(|x| f_ref(x)).collect::<Vec<R>>()
            }));
        }
        for handle in handles {
            partials.push(handle.join().expect("orbit-mode census worker panicked"));
        }
    });
    partials.into_iter().flatten().collect()
}

/// Generate one card's tiles from an ALREADY-BUILT registry (no rebuild).
/// Keeps `tiles_for`'s non-empty guard verbatim.
fn tiles_for_in(registry: &tess_core::Registry, id: &str) -> Vec<tess_core::tiling::Tile> {
    let t = registry.get(id).expect("tiling exists");
    let params = ParamSet::default_for(t.params());
    let region = BBox::new(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0));
    let result = t.generate(&params, &Query { region });
    assert!(!result.tiles.is_empty(), "{id} produced tiles");
    result.tiles
}

#[test]
fn ih_cards_separate_their_orbits() {
    // Per-card: the distinct orbit classes equal NA, every class is a
    // real seed value, and every orbit paints a distinct orbit-ramp
    // slot (the mode's reason to exist — one color per orbit).
    // PERF: one registry build for the whole sweep; the per-card
    // generation runs on the scoped pool, the assertions stay on the
    // main thread in card order.
    let registry = tess_tilings::registry();
    let ids: Vec<&str> = IH_CARDS.iter().map(|&(id, _)| id).collect();
    let all_tiles = par_map(&ids, |id| tiles_for_in(&registry, id));
    for (&(id, na), tiles) in IH_CARDS.iter().zip(all_tiles.iter()) {
        let classes: BTreeSet<usize> = tiles
            .iter()
            .map(|t| orbit_class(t).expect("{id}: IH tiles must gate in"))
            .collect();
        assert_eq!(
            classes.len(),
            na,
            "{id}: distinct orbit classes != NA ({na}): {classes:?}"
        );
        // Classes are exactly 0..NA (the aspect index space).
        let want: BTreeSet<usize> = (0..na).collect();
        assert_eq!(classes, want, "{id}: orbit classes are not 0..NA");
        // Each orbit reads a ramp color, all inside the ramp; distinct
        // orbits stay distinct while NA fits the ramp (the mode's reason
        // to exist) and fold through it (`orbit_index` = class % 4) for
        // the 11 cards whose NA exceeds the 4-slot ramp.
        let colors: BTreeSet<u32> = tiles.iter().map(|t| tile_rgb(ColorMode::Orbit, t)).collect();
        assert_eq!(
            colors.len(),
            na.min(ORBIT_PALETTE.len()),
            "{id}: orbit colors != min(NA, ramp)"
        );
        for &c in &colors {
            assert!(ORBIT_PALETTE.contains(&c), "{id}: orbit color {c:#08x} off the ramp");
        }
        for t in tiles {
            assert_eq!(
                orbit_index(t),
                t.seed as usize % ORBIT_PALETTE.len(),
                "{id}: slot != seed folded into the ramp"
            );
        }
    }
}

#[test]
fn orbit_class_is_some_seed_for_every_ih_tile_registry_wide() {
    // Every Isohedral-tagged tile in the whole registry reads Some(seed),
    // regardless of seed value — no IH tile is silently dropped.
    // PERF: the per-tiling generation runs on the scoped pool (the registry
    // is built once, as before); the per-tile assertions and the census
    // counter stay on the main thread in registry order, so the result and
    // the `ih_cards >= 81` sanity gate are unchanged.
    let registry = tess_tilings::registry();
    let region = BBox::new(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0));
    let tilings: Vec<&dyn tess_core::tiling::Tiling> = registry.iter().collect();
    let all_results = par_map(&tilings, |t| {
        let params = ParamSet::default_for(t.params());
        t.generate(&params, &Query { region })
    });
    let mut ih_cards = 0usize;
    for (t, result) in tilings.iter().zip(all_results.iter()) {
        if result.tiles.iter().any(|tile| tile.family == FamilyTag::Isohedral) {
            ih_cards += 1;
            for tile in &result.tiles {
                assert_eq!(
                    orbit_class(tile),
                    Some(tile.seed as usize),
                    "{}: isohedral tile must read Some(seed)",
                    t.id()
                );
            }
        }
    }
    // All 81 IH cards are covered (they are the registry's only
    // IH-taggable generators outside the duals).
    assert!(ih_cards >= IH_CARDS.len(), "expected the 81 IH cards, saw {ih_cards}");
}

#[test]
fn orbit_class_is_none_for_every_non_ih_tile() {
    // The gate is total: no non-isohedral tile anywhere in the registry
    // ever reads Some — the seed overload (reptile orientations, pinwheel
    // child slots) must never dispatch through the orbit path.
    // PERF: as above — parallel generation, sequential assertions and the
    // `non_ih_tiles > 1000` census sanity gate on the main thread.
    let registry = tess_tilings::registry();
    let region = BBox::new(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0));
    let tilings: Vec<&dyn tess_core::tiling::Tiling> = registry.iter().collect();
    let all_results = par_map(&tilings, |t| {
        let params = ParamSet::default_for(t.params());
        t.generate(&params, &Query { region })
    });
    let mut non_ih_tiles = 0usize;
    for (t, result) in tilings.iter().zip(all_results.iter()) {
        for tile in &result.tiles {
            if tile.family != FamilyTag::Isohedral {
                non_ih_tiles += 1;
                assert_eq!(
                    orbit_class(tile),
                    None,
                    "{}: non-isohedral tile ({:?}) must not read the orbit path",
                    t.id(),
                    tile.family
                );
            }
        }
    }
    assert!(non_ih_tiles > 1000, "census sanity: {non_ih_tiles} non-IH tiles");
}

#[test]
fn orbit_paint_and_raster_agree_slot_for_slot() {
    // M192 sync (via the public raster path): rasterizing each tile alone
    // with a 4-entry identity ramp yields `orbit_index(tile)` on every
    // non-boundary pixel — raster's private `color_index(Orbit)` and
    // paint's `orbit_index` land on the same slot. Covers the IH cards
    // (orbit slots) and non-IH cards (shape-class fallback).
    // PERF: one registry build; per-card generation on the scoped pool,
    // the raster checks and assertions on the main thread in card order.
    let registry = tess_tilings::registry();
    let palette: Vec<u8> = (0..4u8).collect();
    let ids: Vec<&str> = IH_CARDS.iter().map(|&(id, _)| id).collect();
    let all_tiles = par_map(&ids, |id| tiles_for_in(&registry, id));
    // A non-IH card too: the fallback slot survives the raster round-trip.
    let square_tiles = tiles_for_in(&registry, "square");
    for (id, tiles) in ids.iter().zip(all_tiles.iter()) {
        for tile in tiles {
            let want = orbit_index(tile) as u8;
            let ab = tile.poly.aabb();
            let padx = ((ab.max.x - ab.min.x) * 0.1).max(1e-6);
            let pady = ((ab.max.y - ab.min.y) * 0.1).max(1e-6);
            let bb = BBox::new(
                Vec2::new(ab.min.x - padx, ab.min.y - pady),
                Vec2::new(ab.max.x + padx, ab.max.y + pady),
            );
            let out = raster::raster(std::slice::from_ref(tile), &bb, 25, 25, ColorMode::Orbit, &palette);
            let mut colored = 0usize;
            for &v in &out.pixels {
                if v == raster::BORDER || v == raster::GAP {
                    continue;
                }
                assert_eq!(v, want, "{id}: raster slot {v} != orbit_index {want}");
                colored += 1;
            }
            assert!(colored > 0, "{id}: nothing colored");
        }
    }
    for tile in &square_tiles {
        let want = orbit_index(tile) as u8;
        let ab = tile.poly.aabb();
        let padx = ((ab.max.x - ab.min.x) * 0.1).max(1e-6);
        let pady = ((ab.max.y - ab.min.y) * 0.1).max(1e-6);
        let bb = BBox::new(
            Vec2::new(ab.min.x - padx, ab.min.y - pady),
            Vec2::new(ab.max.x + padx, ab.max.y + pady),
        );
        let out = raster::raster(std::slice::from_ref(tile), &bb, 25, 25, ColorMode::Orbit, &palette);
        for &v in &out.pixels {
            if v == raster::BORDER || v == raster::GAP {
                continue;
            }
            assert_eq!(v, want, "square: raster fallback {v} != orbit_index {want}");
        }
    }
}

#[test]
fn orbit_mode_is_not_the_rainbow_and_not_identity() {
    // Hazard 2: for an IH card, Orbit must NOT reproduce Pattern (the
    // rainbow). The orbit ramp and PALETTE are disjoint (pinned in the
    // paint unit tests), so no Orbit color is ever a Pattern color.
    // PERF: one registry build; per-card generation on the scoped pool,
    // the color-set assertions on the main thread in card order.
    let registry = tess_tilings::registry();
    let ids: Vec<&str> = IH_CARDS.iter().map(|&(id, _)| id).collect();
    let all_tiles = par_map(&ids, |id| tiles_for_in(&registry, id));
    for (id, tiles) in ids.iter().zip(all_tiles.iter()) {
        let orbit: BTreeSet<u32> = tiles.iter().map(|t| tile_rgb(ColorMode::Orbit, t)).collect();
        let pattern: BTreeSet<u32> = tiles.iter().map(|t| tile_rgb(ColorMode::Pattern, t)).collect();
        // Orbit is entirely on its own ramp.
        assert!(orbit.iter().all(|c| ORBIT_PALETTE.contains(c)), "{id}: Orbit off-ramp");
        // And disjoint from the Pattern rainbow the IH card would otherwise
        // paint — the mode is a distinct reading, not a Pattern alias.
        assert!(
            orbit.is_disjoint(&pattern),
            "{id}: Orbit color set {orbit:?} overlaps the Pattern set {pattern:?}"
        );
    }
    // A non-IH card keeps its shape-class fallback (never the family slot):
    // square (Uniform-tagged, non-IH) reads the folded shape class.
    let tiles = tiles_for_in(&registry, "square");
    for t in &tiles {
        assert_eq!(orbit_class(t), None, "square is not isohedral");
        assert!(
            ORBIT_PALETTE.contains(&tile_rgb(ColorMode::Orbit, t)),
            "square fallback must stay on the orbit ramp"
        );
    }
}
