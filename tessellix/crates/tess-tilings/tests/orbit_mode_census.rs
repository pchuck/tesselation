//! Focus: the `orbit` color mode (B1) — the isohedral symmetry-orbit
//! reading. This is the mode's reason to exist: each IH aspect (the
//! engine's transitivity class) is one tile-orbit, and the mode paints
//! one orbit per ramp slot. The brief pins the per-card orbit count and
//! the family gate rather than "it compiles".
//!
//! Pins:
//! - per IH card, the distinct orbit classes equal the engine's aspect
//!   count (NA): ih1/ih10 → 1, ih7 → 3, ih6/ih27/ih29 → 4;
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

/// The six shipped IH cards with their engine aspect count (NA).
const IH_CARDS: [(&str, usize); 6] = [
    ("ih1-p1-hexagon", 1),
    ("ih7-p3-hexagon", 3),
    ("ih10-p3-hexagon", 1),
    ("ih6-pgg-hexagon", 4),
    ("ih27-pgg-pentagon", 4),
    ("ih29-p4g-pentagon", 4),
];

fn tiles_for(id: &str) -> Vec<tess_core::tiling::Tile> {
    let registry = tess_tilings::registry();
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
    for &(id, na) in &IH_CARDS {
        let tiles = tiles_for(id);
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
        // Each orbit is a distinct ramp color, all inside the ramp.
        let colors: BTreeSet<u32> = tiles.iter().map(|t| tile_rgb(ColorMode::Orbit, t)).collect();
        assert_eq!(colors.len(), na, "{id}: orbit colors != NA");
        for &c in &colors {
            assert!(ORBIT_PALETTE.contains(&c), "{id}: orbit color {c:#08x} off the ramp");
        }
        // The seed IS the slot (NA <= 4, no fold).
        for t in &tiles {
            assert_eq!(orbit_index(t), t.seed as usize, "{id}: slot != seed");
        }
    }
}

#[test]
fn orbit_class_is_some_seed_for_every_ih_tile_registry_wide() {
    // Every Isohedral-tagged tile in the whole registry reads Some(seed),
    // regardless of seed value — no IH tile is silently dropped.
    let registry = tess_tilings::registry();
    let region = BBox::new(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0));
    let mut ih_cards = 0usize;
    for t in registry.iter() {
        let params = ParamSet::default_for(t.params());
        let result = t.generate(&params, &Query { region });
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
    // All six shipped IH cards are covered (they are the registry's only
    // IH-taggable generators outside the duals).
    assert!(ih_cards >= IH_CARDS.len(), "expected the 6 IH cards, saw {ih_cards}");
}

#[test]
fn orbit_class_is_none_for_every_non_ih_tile() {
    // The gate is total: no non-isohedral tile anywhere in the registry
    // ever reads Some — the seed overload (reptile orientations, pinwheel
    // child slots) must never dispatch through the orbit path.
    let registry = tess_tilings::registry();
    let region = BBox::new(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0));
    let mut non_ih_tiles = 0usize;
    for t in registry.iter() {
        let params = ParamSet::default_for(t.params());
        let result = t.generate(&params, &Query { region });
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
    // paint's `orbit_index` land on the same slot. Covers both IH cards
    // (orbit slots) and non-IH cards (shape-class fallback).
    let palette: Vec<u8> = (0..4u8).collect();
    for &(id, _) in &IH_CARDS {
        for tile in &tiles_for(id) {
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
    // A non-IH card too: the fallback slot survives the raster round-trip.
    for tile in &tiles_for("square") {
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
    for &(id, _) in &IH_CARDS {
        let tiles = tiles_for(id);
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
    let tiles = tiles_for("square");
    for t in &tiles {
        assert_eq!(orbit_class(t), None, "square is not isohedral");
        assert!(
            ORBIT_PALETTE.contains(&tile_rgb(ColorMode::Orbit, t)),
            "square fallback must stay on the orbit ramp"
        );
    }
}
