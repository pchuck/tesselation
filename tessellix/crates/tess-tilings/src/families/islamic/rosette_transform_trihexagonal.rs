//! Rosette transform (trihexagonal 3.6.3.6) — Kaplan §3.8's rosette map
//! applied to the trihexagonal (3.6.3.6) substrate: the periodic sibling
//! of the quasiperiodic rosette-transform pair (`rosette-transform-penrose`,
//! `rosette-transform-ammann-beenker`), and the only rosette-transform
//! card whose substrate is a periodic lattice tiling.
//!
//! Construction: the 3.6.3.6 substrate cell table (hexagon + two
//! equilateral triangles per ⟨(2,0),(1,√3)⟩ cell — the same substrate
//! tiles as [`crate::hankin_3_6_3_6`], reproduced here verbatim) is
//! passed through [`rosette_transform::rosette_transform`] (Kaplan
//! dissertation §3.8, Figures 3.30/3.31). No Hankin inference follows —
//! unlike `hankin-4-8-8-rosette-transform` (the two-step pipeline card),
//! this card registers the transform output directly.
//!
//! ## Rule dispatch on the substrate
//!
//! * **Hexagon** (regular 6-gon, edge 1, circumradius 1): the
//!   regular-polygon rule (Figure 3.30) — concentric inner hexagon
//!   rotated by π/6 at radius r′ = cos(π/6)/(1+sin(π/6)) = √3/3, spokes
//!   of length exactly s′/2 = √3/6 (s′ = 2r′sin(π/6) = √3/3) to the six
//!   edge midpoints → 1 inner hexagon (area √3/2) + 6 pentagons
//!   (area √3/6 each). Exact over Q(√3), pinned in tests.
//! * **Triangles** (equilateral, edge 1, stored CW): n = 3 < 5, so the
//!   perpendicular-bisector rule (Figure 3.31) takes over — the engine
//!   reverses the CW winding internally. All three bisectors concur at
//!   the centroid (3 pairwise intersections cluster into 1, Kaplan's
//!   averaging heuristic exercised), so each triangle maps to 3 kites
//!   of area √3/12 each (centroid-to-edge-midpoint distance² = 1/12 =
//!   the hexagon spoke², and the mixed midpoint arms are collinear
//!   through shared edge midpoints — the conformal-seam condition,
//!   verified 0 T-junctions on the ±2 patch).
//!
//! 13 faces per lattice cell (7 + 3 + 3); Σ areas = 2√3 = |det| exact
//! over Q(√3); every vertex of every face lies on the (p+q√3)/12
//! integer grid (the least common denominator of the hexagon midpoints'
//! /2, the inner-hexagon radii's /3 and the triangle midpoints'/3 —
//! pinned by the exact table below).
//!
//! ## Staging
//!
//! Experimental-primary (the M371 lane precedent): a creative
//! composition using the registered rosette-transform machinery on a
//! classical substrate, posted for the user's visual evaluation before
//! any gallery placement. The Islamic family claim is unchanged — the
//! card is family `islamic`, tab Experimental, `method` "rosette
//! transform (Kaplan §3.8)" (no "rule 2" suffix: both rules fire on
//! this substrate), which routes it to the §1 Classic browse bucket
//! like its two quasiperiodic siblings.
//!
//! Distinct from the same-substrate cards `hankin-3-6-3-6` (Hankin
//! greedy inference at θK = 60°), `pic-3-6-3-6` (δ = 60° reflection
//! chords) and `pic-3-6-3-6-90` (δ = 90° spoke partition): same
//! substrate, different construction, different partition.

use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};
use crate::rosette_transform;

/// √3/2 (bit-exact f64 literal — the repo's standard hexagon constant,
/// identical to `hankin_3_6_3_6`'s inline value).
const H: f64 = 0.8660254037844386;
/// √3 = 2H.
const RT3: f64 = 2.0 * H;

/// Substrate tile class 0 ('hex'), CCW, in-cell position — identical to
/// `crate::hankin_3_6_3_6::TILE_0` (the same 3.6.3.6 substrate; the
/// shipped module is read-only reference, this module carries its own
/// copy).
pub(crate) static TILE_0: [Vec2; 6] = [
    Vec2::new(1.0, 0.0),
    Vec2::new(0.5, H),
    Vec2::new(-0.5, H),
    Vec2::new(-1.0, 0.0),
    Vec2::new(-0.5, -H),
    Vec2::new(0.5, -H),
];
/// Substrate tile class 1 ('tri'), CW, in-cell position (the engine's
/// bisector rule reverses CW tiles internally; emitted faces are
/// canonicalized to CCW). Identical to `crate::hankin_3_6_3_6::TILE_1`.
pub(crate) static TILE_1: [Vec2; 3] =
    [Vec2::new(1.0, 0.0), Vec2::new(0.5, H), Vec2::new(1.5, H)];
/// Substrate tile class 2 ('tri'), CW, in-cell position. Identical to
/// `crate::hankin_3_6_3_6::TILE_2`.
pub(crate) static TILE_2: [Vec2; 3] =
    [Vec2::new(0.5, H), Vec2::new(-0.5, H), Vec2::new(0.0, RT3)];

/// Lattice basis: ⟨(2,0),(1,√3)⟩, |det| = 2√3 (the substrate's lattice,
/// identical to `crate::hankin_3_6_3_6`'s).
pub(crate) const LATTICE: [Vec2; 2] = [Vec2::new(2.0, 0.0), Vec2::new(1.0, RT3)];

/// The 3.6.3.6 substrate cell table (hexagon + two triangles, in-cell
/// positions, class order 0/1/2), the input to the rosette transform.
pub(crate) fn substrate_cells() -> [Cell; 3] {
    [
        Cell {
            poly: Polygon::from_slice(&TILE_0),
            seed: 0,
        },
        Cell {
            poly: Polygon::from_slice(&TILE_1),
            seed: 1,
        },
        Cell {
            poly: Polygon::from_slice(&TILE_2),
            seed: 2,
        },
    ]
}

/// The rosette-transformed 3.6.3.6 cell table and its per-tile report:
/// 13 cells per lattice cell — 1 inner hexagon + 6 pentagons (hexagon,
/// regular-polygon rule) + 3 kites per triangle (bisector rule with the
/// centroid cluster). The table and report are what the census /
/// exact-table / coverage tests pin.
pub(crate) fn transformed_cells() -> (Vec<Cell>, rosette_transform::TransformReport) {
    rosette_transform::rosette_transform(&substrate_cells(), LATTICE)
}

/// Rosette transform (trihexagonal 3.6.3.6).
pub fn rosette_transform_trihexagonal() -> LatticeTiling {
    let (cells, trep) = transformed_cells();
    debug_assert_eq!(
        cells.len(),
        13,
        "transformed table must have 13 cells (7 hex rosette + 3 + 3 kites)"
    );
    debug_assert!(
        trep.per_tile.iter().all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
        "rosette transform face partition inexact"
    );
    debug_assert!(
        (trep.per_tile.iter().map(|t| t.area_sum).sum::<f64>() - trep.lattice_area).abs()
            < 1e-9,
        "transformed areas must sum to |det|"
    );
    LatticeTiling {
        id: "rosette-transform-trihexagonal",
        name: "Rosette Transform (Trihexagonal)",
        description: "Rosette transform (Kaplan §3.8) on the trihexagonal (3.6.3.6) substrate — hexagon to inner hexagon + 6 pentagons (regular-polygon rule, spokes √3/6 = s′/2), each triangle to 3 kites (centre-clustered bisectors) — 13 faces per ⟨(2,0),(1,√3)⟩ cell on the (p+q√3)/12 grid, Σ areas = 2√3 = |det| exact, wallpaper group p6m.",
        lattice: LATTICE,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        category: TilingCategory::Experimental,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::islamic::rosette_transform::Rule;
    use crate::tests::{check_covers, check_det, check_rotated};
    use std::collections::BTreeMap;
    use tess_core::geometry::BBox;

    /// Solve `v = (p + q√3)/12` for integers (p, q) by bounded search:
    /// for the true q the residual `12v − q√3` is an integer to within
    /// f64 noise; for any wrong q the residual sits at distance
    /// ≥ min{|k√3 − m| : 0 < |k| ≤ 2·48} ≈ 0.007 (continued-fraction
    /// margin of √3 at these heights) from an integer — the 1e-7
    /// tolerance cannot false-positive.
    fn grid12(v: f64) -> Option<(i32, i32)> {
        let u = v * 12.0;
        for q in -48..=48i32 {
            let r = u - (q as f64) * RT3;
            let p = r.round() as i32;
            if (u - (p as f64) - (q as f64) * RT3).abs() < 1e-7 {
                return Some((p, q));
            }
        }
        None
    }

    /// The transform report census: rule dispatch per substrate tile,
    /// face counts, the triangle bisector concurrency (3 intersections
    /// → 1 cluster, the averaging heuristic exercised), seeds
    /// [0×7, 1×3, 2×3] in cell order, and the exact face-area multiset
    /// {√3/2, (√3/6)×6, (√3/12)×6}.
    #[test]
    fn transform_census_pins_the_rosette_map() {
        let (cells, trep) = transformed_cells();
        assert_eq!(cells.len(), 13, "13 faces per cell (7 + 3 + 3)");

        // Per-tile reports, in substrate order.
        assert_eq!(trep.per_tile.len(), 3);
        let hex = &trep.per_tile[0];
        assert_eq!(hex.rule, Rule::RegularPolygon, "hexagon routes rule 1");
        assert_eq!((hex.n, hex.faces), (6, 7));
        assert_eq!((hex.intersections, hex.clusters, hex.clustered), (0, 0, false));
        for (i, tri) in trep.per_tile[1..].iter().enumerate() {
            assert_eq!(tri.rule, Rule::Bisectors, "triangle {i} routes rule 2");
            assert_eq!((tri.n, tri.faces), (3, 3));
            assert_eq!(
                (tri.intersections, tri.clusters, tri.clustered),
                (3, 1, true),
                "triangle {i}: 3 bisector intersections cluster to the centroid"
            );
        }

        // Seeds: output order follows the substrate order; faces
        // inherit their parent's seed.
        let seeds: Vec<u32> = cells.iter().map(|c| c.seed).collect();
        assert_eq!(seeds, vec![0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 2, 2, 2]);

        // Vertex-count histogram: 1 hexagon, 6 pentagons, 6 kites.
        let mut hist: BTreeMap<usize, usize> = BTreeMap::new();
        for c in &cells {
            *hist.entry(c.poly.len()).or_insert(0) += 1;
        }
        assert_eq!(hist[&6], 1);
        assert_eq!(hist[&5], 6);
        assert_eq!(hist[&4], 6);
        assert_eq!(hist.len(), 3, "no other vertex counts");

        // Exact face areas (Q(√3) values in f64): inner hexagon √3/2,
        // six pentagons √3/6, six kites √3/12.
        let mut areas: Vec<f64> = cells.iter().map(|c| c.poly.area().abs()).collect();
        areas.sort_by(|a, b| a.to_bits().cmp(&b.to_bits()));
        let mut expected: Vec<f64> = Vec::new();
        expected.push(RT3 / 2.0);
        for _ in 0..6 {
            expected.push(RT3 / 6.0);
            expected.push(RT3 / 12.0);
        }
        expected.sort_by(|a, b| a.to_bits().cmp(&b.to_bits()));
        for (a, e) in areas.iter().zip(&expected) {
            assert!(
                (a - e).abs() < 1e-12,
                "face area {a} != exact {e}"
            );
        }

        // Per-tile closure and the global |det| census.
        for t in &trep.per_tile {
            assert!(
                (t.area_sum - t.tile_area).abs() < 1e-12,
                "tile partition inexact"
            );
        }
        let total: f64 = trep.per_tile.iter().map(|t| t.area_sum).sum();
        assert!(
            (total - trep.lattice_area).abs() < 1e-12,
            "Σ areas {total} != |det| {}",
            trep.lattice_area
        );
        assert!(
            (trep.lattice_area - 2.0 * RT3).abs() < 1e-12,
            "|det| = 2√3"
        );
    }

    /// Every emitted face is CCW (the engine canonicalizes), and every
    /// vertex lies on the (p+q√3)/12 integer grid.
    #[test]
    fn faces_are_ccw_on_the_twelfth_grid() {
        let (cells, _) = transformed_cells();
        for c in &cells {
            let pts = &c.poly.pts;
            let mut shoelace = 0.0;
            for i in 0..pts.len() {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                shoelace += a.cross(b);
            }
            assert!(shoelace > 0.0, "face must be CCW: {pts:?}");
            for p in pts {
                assert!(grid12(p.x).is_some(), "off-grid x {:?} in {pts:?}", p.x);
                assert!(grid12(p.y).is_some(), "off-grid y {:?} in {pts:?}", p.y);
            }
        }
    }

    /// Coverage + determinism + rotated-scale coverage at two regions
    /// (origin-centred and off-lattice-offset), default parameters.
    #[test]
    fn covers_region_and_deterministic() {
        let t = rosette_transform_trihexagonal();
        for region in [
            BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0)),
            BBox::new(Vec2::new(37.4, -21.8), Vec2::new(55.4, -3.8)),
        ] {
            check_covers(&t, "rosette-transform-trihexagonal", region);
            check_det(&t, "rosette-transform-trihexagonal", region);
        }
        // The p6m declaration survives a non-axis-aligned scale+rotation
        // (the rotated window must still be covered exactly once).
        check_rotated(
            &t,
            "rosette-transform-trihexagonal",
            BBox::new(Vec2::new(-8.0, -8.0), Vec2::new(8.0, 8.0)),
            1.3,
            0.37,
        );
    }

    /// The exact /12-grid table of the transform output, machine-emitted
    /// from the engine (battery output: `.scratch/rosette-next/
    /// exact_table_dump.txt`): each face is (seed, vertices), a vertex
    /// (px, qx, py, qy) meaning ((px + qx√3)/12, (py + qy√3)/12). Order
    /// = engine output order (substrate order; faces canonically sorted
    /// within each tile). The x-coordinates are all rational (qx = 0 —
    /// the substrate is mirror-symmetric about the y-axis through the
    /// hexagon centre); the √3 content lives entirely in y.
    #[cfg(test)]
    static EXPECTED_FACES: &[(u32, &[(i32, i32, i32, i32)])] = &[
        // seed 0 — pentagon, corner tile[3]: [w_2, m_2, tile[3], m_3, w_3]
        (0, &[(-12, 0, 0, 0), (-9, 0, 0, -3), (-6, 0, 0, -2), (-6, 0, 0, 2), (-9, 0, 0, 3)]),
        // seed 0 — pentagon, corner tile[4]: [w_3, m_3, tile[4], m_4, w_4]
        (0, &[(-9, 0, 0, -3), (-6, 0, 0, -6), (0, 0, 0, -6), (0, 0, 0, -4), (-6, 0, 0, -2)]),
        // seed 0 — pentagon, corner tile[2]: [w_1, m_1, tile[2], m_2, w_2]
        (0, &[(-9, 0, 0, 3), (-6, 0, 0, 2), (0, 0, 0, 4), (0, 0, 0, 6), (-6, 0, 0, 6)]),
        // seed 0 — pentagon, corner tile[5]: [w_4, m_4, tile[5], m_5, w_5]
        (0, &[(0, 0, 0, -6), (6, 0, 0, -6), (9, 0, 0, -3), (6, 0, 0, -2), (0, 0, 0, -4)]),
        // seed 0 — pentagon, corner tile[1]: [w_0, m_0, tile[1], m_1, w_1]
        (0, &[(0, 0, 0, 4), (6, 0, 0, 2), (9, 0, 0, 3), (6, 0, 0, 6), (0, 0, 0, 6)]),
        // seed 0 — pentagon, corner tile[0]: [w_5, m_5, tile[0], m_0, w_0]
        (0, &[(6, 0, 0, -2), (9, 0, 0, -3), (12, 0, 0, 0), (9, 0, 0, 3), (6, 0, 0, 2)]),
        // seed 0 — inner hexagon: (±1/2, ±√3/6), (0, ±√3/3), radius √3/3
        (0, &[(-6, 0, 0, -2), (0, 0, 0, -4), (6, 0, 0, -2), (6, 0, 0, 2), (0, 0, 0, 4), (-6, 0, 0, 2)]),
        // seed 1 — kite, corner v1 = (1/2, √3/2): [v1, M01, G, M12],
        // G = (1, √3/3) the triangle-1 centroid cluster
        (1, &[(6, 0, 0, 6), (9, 0, 0, 3), (12, 0, 0, 4), (12, 0, 0, 6)]),
        // seed 1 — kite, corner v0 = (1, 0): [M01, v0, M02, G]
        (1, &[(9, 0, 0, 3), (12, 0, 0, 0), (15, 0, 0, 3), (12, 0, 0, 4)]),
        // seed 1 — kite, corner v2 = (3/2, √3/2): [G, M02, v2, M12]
        (1, &[(12, 0, 0, 4), (15, 0, 0, 3), (18, 0, 0, 6), (12, 0, 0, 6)]),
        // seed 2 — kite, corner v1' = (-1/2, √3/2): [v1', M1', G, M0'],
        // G = (0, 2√3/3) the triangle-2 centroid cluster
        (2, &[(-6, 0, 0, 6), (0, 0, 0, 6), (0, 0, 0, 8), (-3, 0, 0, 9)]),
        // seed 2 — kite, corner v0' = (0, √3) (apex): [M0', G, M2', v0']
        (2, &[(-3, 0, 0, 9), (0, 0, 0, 8), (3, 0, 0, 9), (0, 0, 0, 12)]),
        // seed 2 — kite, corner v2' = (1/2, √3/2): [M1', v2', M2', G]
        (2, &[(0, 0, 0, 6), (6, 0, 0, 6), (3, 0, 0, 9), (0, 0, 0, 8)]),
    ];

    /// The exact-table pin: re-running the engine on the substrate table
    /// must reproduce the machine-emitted /12-grid face table exactly
    /// (seed, vertex count, and every vertex's integer (p, q) pair).
    #[test]
    fn exact_table_matches_the_engine() {
        let (cells, _) = transformed_cells();
        assert_eq!(cells.len(), EXPECTED_FACES.len(), "face count");
        for (c, (seed, verts)) in cells.iter().zip(EXPECTED_FACES) {
            assert_eq!(c.seed, *seed, "seed");
            assert_eq!(c.poly.len(), verts.len(), "vertex count");
            for (p, v) in c.poly.pts.iter().zip(*verts) {
                let (px, qx) = grid12(p.x).unwrap_or_else(|| panic!("off-grid x {}", p.x));
                let (py, qy) = grid12(p.y).unwrap_or_else(|| panic!("off-grid y {}", p.y));
                assert_eq!(
                    (px, qx, py, qy),
                    *v,
                    "vertex ({}, {}) != exact grid pair ({}, {}, {}, {})",
                    p.x,
                    p.y,
                    v.0,
                    v.1,
                    v.2,
                    v.3
                );
            }
        }
    }
}