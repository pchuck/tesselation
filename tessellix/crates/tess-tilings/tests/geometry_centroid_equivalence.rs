//! Review R6 equivalence guard (medium reuse): the canonical
//! `Polygon::signed_area` / `Polygon::centroid` helpers (tess-core
//! geometry, lifted verbatim from the production bodies they replaced)
//! are **bit-for-bit identical** to the legacy per-module laws over every
//! polygon every registered tiling emits at default parameters.
//!
//! `paint::tile_centroid` is private to tess-core, where its
//! unit-level delegation to `Polygon::centroid` is pinned directly; this
//! binary inlines its legacy body verbatim (plus the legacy shoelace law
//! shared by `theta_search::shoelace_area`, `najm::signed_area` and the
//! pentagon modules' `signed_area2`) and compares against the canonical
//! helpers across the live registry. Measured result at authoring time:
//! 0 mismatches, max delta 0.0 (bit-identity holds, not just tolerance).

use tess_core::app::{mean_tile_side, preview_window};
use tess_core::geometry::{BBox, Vec2};
use tess_core::params::ParamSet;
use tess_core::tiling::{Query, Tiling, Tile};

/// The pre-R6 `paint::tile_centroid` body, inlined verbatim: signed-area
/// centroid with the vertex-mean fallback on degenerate rings and the
/// origin on the empty ring.
fn legacy_tile_centroid(pts: &[Vec2]) -> Vec2 {
    let n = pts.len();
    if n == 0 {
        return Vec2::ZERO;
    }
    let mut a2 = 0.0;
    let mut sx = 0.0;
    let mut sy = 0.0;
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        let cr = p.x * q.y - p.y * q.x;
        a2 += cr;
        sx += (p.x + q.x) * cr;
        sy += (p.y + q.y) * cr;
    }
    if !a2.is_finite() || a2.abs() < 1e-12 {
        let mut s = Vec2::ZERO;
        for p in pts {
            s.x += p.x;
            s.y += p.y;
        }
        return s / n as f64;
    }
    Vec2::new(sx / (3.0 * a2), sy / (3.0 * a2))
}

/// The legacy shoelace law shared by the migrated `&[Vec2]` helpers
/// (`theta_search::shoelace_area`, `najm::signed_area`; the pentagon
/// modules' `signed_area2` is this law ×2, pinned in their module tests).
fn legacy_shoelace(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut acc = 0.0;
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        acc += a.x * b.y - b.x * a.y;
    }
    acc * 0.5
}

/// Every tile a tiling emits at its default parameters, in a preview
/// window sized to its own tile scale (same adaptation as the
/// family-tag census; shrinks on refusal).
fn preview_tiles(t: &dyn Tiling) -> Vec<Tile> {
    let params = ParamSet::default_for(t.params());
    let probe = t.generate(
        &params,
        &Query {
            region: BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0)),
        },
    );
    let mut window = preview_window(probe.periodic, mean_tile_side(&probe.tiles), 4.0 / 3.0);
    let mut result = t.generate(&params, &Query { region: window });
    let mut shrink = 0.4;
    while (result.message.is_some() || result.tiles.is_empty()) && shrink > 0.01 {
        let cx = (window.min.x + window.max.x) / 2.0;
        let cy = (window.min.y + window.max.y) / 2.0;
        let hx = (window.max.x - window.min.x) / 2.0 * shrink;
        let hy = (window.max.y - window.min.y) / 2.0 * shrink;
        window = BBox::new(Vec2::new(cx - hx, cy - hy), Vec2::new(cx + hx, cy + hy));
        result = t.generate(&params, &Query { region: window });
        shrink *= 0.4;
    }
    result.tiles
}

#[test]
fn canonical_helpers_are_bit_identical_over_the_whole_registry() {
    let registry = tess_tilings::registry();
    let mut cards = 0usize;
    let mut tiles = 0usize;
    let mut centroid_mismatches = 0usize;
    let mut area_mismatches = 0usize;
    let mut max_centroid_delta = 0.0f64;
    let mut max_area_delta = 0.0f64;

    for t in registry.iter() {
        cards += 1;
        for tile in preview_tiles(t) {
            tiles += 1;
            let pts = &tile.poly.pts;

            // Centroid: canonical == legacy tile_centroid law, bit-for-bit.
            let canonical = tile.poly.centroid();
            let legacy = legacy_tile_centroid(pts);
            if (canonical.x.to_bits(), canonical.y.to_bits()) != (legacy.x.to_bits(), legacy.y.to_bits()) {
                centroid_mismatches += 1;
                if centroid_mismatches <= 5 {
                    panic!(
                        "centroid mismatch on tiling {} seed {}: canonical {canonical:?} vs legacy {legacy:?}",
                        t.id(),
                        tile.seed
                    );
                }
            }
            max_centroid_delta = max_centroid_delta.max((canonical - legacy).length());

            // Signed area: canonical == legacy shoelace, bit-for-bit; and
            // |signed| == Polygon::area(), bit-for-bit (area() untouched).
            let sa = tile.poly.signed_area();
            let ls = legacy_shoelace(pts);
            if sa.to_bits() != ls.to_bits() {
                area_mismatches += 1;
                if area_mismatches <= 5 {
                    panic!(
                        "signed-area mismatch on tiling {} seed {}: canonical {sa:?} vs legacy {ls:?}",
                        t.id(),
                        tile.seed
                    );
                }
            }
            max_area_delta = max_area_delta.max((sa - ls).abs());
            assert_eq!(
                tile.poly.area().to_bits(),
                sa.abs().to_bits(),
                "area() vs |signed_area()| on tiling {} seed {}",
                t.id(),
                tile.seed
            );
        }
    }

    // Sanity: the sweep actually covered the registry.
    assert!(cards > 200, "registry coverage: {cards} cards");
    assert!(tiles > 1000, "registry coverage: {tiles} tiles");
    assert_eq!(centroid_mismatches, 0, "centroid bit-identity");
    assert_eq!(area_mismatches, 0, "signed-area bit-identity");
    // Bit-identity held, so both deltas are exactly zero; the accumulators
    // are reported for the record.
    assert_eq!(max_centroid_delta, 0.0);
    assert_eq!(max_area_delta, 0.0);
    eprintln!(
        "geometry_centroid_equivalence: {cards} cards / {tiles} tiles; \
         max centroid delta {max_centroid_delta:e}, max area delta {max_area_delta:e} (bit-identical)"
    );
}