//! Rosette transform (Ammann–Beenker) — the SURVEY §22 residual card,
//! Fig. 3.42d: Kaplan's rule-2 rosette transform over the 4-D lattice.
//!
//! Survey §22's open item was "Rosette-transform variants (diss. Fig.
//! 3.42b/d)". Fig. 3.42b (the 5-D lattice, Penrose P3) landed as
//! [`super::rosette_transform_penrose`]; Fig. 3.42d is the same engine
//! over the Ammann–Beenker 4-D substrate. This card delegates substrate
//! generation to [`AmmannBeenkerTiling`] and applies
//! [`rosette_transform::transform_tile`] (Kaplan's rule-2 bisector map,
//! diss. §3.8 Fig. 3.31) to every substrate tile, emitting the
//! resulting faces as tiles.
//!
//! ## Feature note
//!
//! The substrate lives in the `quasiperiodic` family; this module is in
//! the `islamic` family. Its registry tab is `Experimental` (the
//! `rosette-transform-penrose` precedent), while this module location
//! and its `Islamic` + `Quasiperiodic` family tag are unchanged. It
//! imports [`AmmannBeenkerTiling`] directly (the substrate is a
//! compile-time unit struct, so there is no registry lookup to fail).
//! The module is declared behind `islamic` + `quasiperiodic` (the
//! cross-family coupling gate the penrose sibling introduced), so the
//! documented hygiene gate (`make check-no-features`, all families off)
//! still compiles.
//!
//! ## The transformed patch — exact combinatorics (derived, test-pinned)
//!
//! The substrate emits three tile shapes, and all three route to rule 2
//! (`transform_tile`'s dispatch takes `regular_map` only for `n >= 5`):
//!
//! ### 45° rhombus (4 vertices) → 3 faces {4, 4, 8}
//!
//! The A5 rhombus is the unit-side parallelogram with 45°/135° angles,
//! i.e. in the diagonal frame `(±a, 0), (0, ±b)` with `a = cos 22.5°`,
//! `b = sin 22.5°` (side `sqrt(a² + b²) = 1`). Its axis ratio is
//! `a/b = cot 22.5° = 1 + √2 ≈ 2.4142`, which is **greater than √3** —
//! the same "thin" regime as the Penrose thin rhombus, so of the six
//! bisector-pair intersections only the two long-axis tips land in
//! tile:
//!
//! * `X± = (±(a²−b²)/(2a), 0)`. Here `a² − b² = cos 45° = √2/2` and
//!   `2a = 2 cos 22.5°`, so `|X±| = (√2/2)/(2 cos 22.5°) = sin 22.5° = b`
//!   — the tips sit exactly at distance `b` from the centre, i.e. at the
//!   foot of the short semi-diagonal.
//! * `Y± = (0, ±(b²−a²)/(2b))` lie at `|y| = (a²−b²)/(2b) = a > b`, so
//!   both fall outside the tile (`intersections = 2`, `clusters = 2`,
//!   `clustered = false`).
//!
//! Each ray is truncated at its first in-tile meeting (`X±`), so the
//! arrangement (10 vertices: 4 original + 4 midpoints + `X±`; 12 edges)
//! splits the rhombus into exactly three faces:
//!
//! * the two **vertex quads** `[V, M₁, X±, M₂]` at the two 45° (acute)
//!   corners — one original vertex each, **convex** (measured), area
//!   `(√2 − 1)/4` each,
//! * the central **octagon** `[M, X+, M, V, M, X−, M, V]` holding the
//!   two 135° (obtuse) corners, area exactly `1/2`, and **non-convex**:
//!   each tip `X±` is a *reflex* vertex of the octagon, because
//!   `|X±| = b = sin 22.5° < 1/2` — the tip sits closer to the centre
//!   than the adjacent edge midpoints (radius `1/2`), so the boundary
//!   notches inward at both tips. (The P3 octagons are convex; this
//!   non-convergence is the honest A5 geometry.)
//!
//! Euler: `V − E + F = 10 − 12 + 3 = 1` (disk identity). This is the
//! genuinely new derivation for this repo: no repo precedent existed
//! for a 45°/135° rhombus under `bisector_map` (the P3 rhombs are
//! 72°/108°), and the face multiset {4,4,8} is reached by a different
//! route — the P3 *thick* rhombus gets 4 intersections, this one gets 2.
//!
//! ### Unit square (4 vertices) → 4 faces {4, 4, 4, 4}
//!
//! All four perpendicular bisectors of a square pass through its
//! centre, so the four adjacent-pair intersections collapse into one
//! cluster (opposite-side pairs are parallel and never meet):
//! `intersections = 4`, `clusters = 1`, `clustered = true`. Every ray
//! is truncated at the centre, and the arrangement splits the square
//! into its four quadrant squares of side `s/2`, one per original
//! vertex. (The shipped 4.8.8 periodic card pins the same shape for the
//! 4.8.8 lattice's square; this card re-derives it on the A5 substrate's
//! own square tile rather than importing that pin.)
//!
//! ### Lone boundary half-square → 4 faces {3, 3, 3, 3}
//!
//! The A5 generator pairs half-squares back into squares across shared
//! hypotenuses, and a half-square left single at the finite patch
//! boundary is emitted as the bare 45-45-90 triangle `(0,0), (1,0), (1,1)`
//! — so this substrate **does** carry boundary triangles (unlike the
//! dispatch brief's reading of the generator). Its circumcentre is the
//! hypotenuse midpoint `M₂`, which lies *on* the tile boundary, and the
//! two rays that would meet there do so at parameter `s = 0` of the
//! hypotenuse bisector, so `bisector_map`'s `RAY_TOL` rejects those
//! pairs: `intersections = 1`, `clusters = 1`, `clustered = false`. The
//! hypotenuse bisector meets nothing and takes the boundary-exit
//! fallback, running from `M₂` to the right-angle vertex. The resulting
//! arrangement (6 vertices, 9 edges) splits the triangle into four
//! triangles of area `1/8` each (a quarter of the `1/2` parent) — all
//! 45-45-90, similar to the parent at ratio 1/2 — and every one holds
//! exactly one original vertex. This
//! differs from the Penrose A-triangle ({4,4,4}, clustered) because the
//! A5 boundary triangle is right-angled and its circumcentre is on the
//! edge, not interior.
//!
//! ## Conformality — measured, not assumed
//!
//! The A5 substrate is an edge-to-edge substitution tiling, and every
//! substrate edge (square side, rhombus side, triangle leg — all length
//! 1, and the triangle's √2 hypotenuse only ever lies at the patch
//! frontier, unpaired) is subdivided by the rule-2 map at exactly its
//! midpoint, so neighbouring tiles always agree on the seam
//! subdivision. The measured consequence — pinned by `face_graph_census`
//! at the default export window and at `[-6,6]²` (and observed at
//! ±12, ±20 during derivation): **T-junction count 0, the transformed
//! patch is conformal**. This is the one place the card genuinely
//! differs from its Penrose sibling, whose O-triangle base subdivides
//! at three points {E1, M, E2} and carries 572 T-junctions; that number
//! is pinned for P3 only and is deliberately **not** imported here.
//!
//! ## Proto / seed / level
//!
//! Proto = `(contained + 1) as u8`, where `contained` is the number of
//! original substrate vertices the face contains (measured: 1 for every
//! dart, quadrant square and boundary-triangle face; 2 for the rhombus
//! octagon). The +1 shift keeps protos off 0 — `legacy_metatile_class`
//! (tess-core paint) mis-buckets `(proto == 0, seed ∈ 1..=9)` as a
//! hat-companion, and this card's substrate seeds are 0/1. Seed and
//! level are inherited from the substrate tile: `seed` = substrate proto
//! (0 square, 1 rhombus), `level` = substrate substitution depth. Under
//! the default Pattern color mode every face of one substrate tile
//! shares that tile's `seed`, so each substrate tile is painted
//! monochrome with its rosette bisector strokes as internal borders.
//! `family` is `FamilyTag::None` (procedural card, `girih-quasiperiodic`
//! precedent).

use tess_core::geometry::{Polygon, Vec2};
use tess_core::params::ParamSet;
use tess_core::symmetry::{LatticeKind, SymmetryMeta, WallpaperGroup};
use tess_core::tiling::{FamilyTag, Query, Tiling, Tile, TilingResult};
use tess_core::TilingCategory;

use crate::families::islamic::rosette_transform::transform_tile;
use crate::families::quasiperiodic::ammann_beenker::AmmannBeenkerTiling;
use crate::lattice::{MAX_TILES, SIMILARITY_PARAMS};

/// Rosette transform (Ammann–Beenker) — Kaplan rule-2 bisector map per
/// substrate tile.
pub struct RosetteTransformAmmannBeenkerTiling;

impl Tiling for RosetteTransformAmmannBeenkerTiling {
    fn id(&self) -> &'static str {
        "rosette-transform-ammann-beenker"
    }

    fn name(&self) -> &'static str {
        "Rosette Transform (Ammann–Beenker)"
    }

    fn description(&self) -> &'static str {
        "Kaplan rosette transform (bisector map, rule 2) applied per substrate tile to the Ammann–Beenker (4-D lattice) tiling: each unit square splits into four quadrant squares (all four bisectors concur at the centre), each 45° rhombus into two convex vertex quads at the acute corners plus one non-convex central octagon, each lone boundary half-square into four similar quarter-triangles; monochrome per substrate tile (seed 0 = square / half-square, seed 1 = rhombus), with its rosette bisector strokes as internal borders. The A5 substrate is edge-to-edge and every unit-length edge is halved at its midpoint, so the transformed patch is conformal (measured: 0 T-junctions)."
    }

    fn category(&self) -> TilingCategory {
        TilingCategory::Experimental
    }

    fn params(&self) -> &'static [tess_core::params::ParamSpec] {
        &SIMILARITY_PARAMS
    }

    // No `declared_symmetry` override: this is a quasiperiodic (aperiodic
    // patch) card, matching the `rosette-transform-penrose` /
    // `girih-quasiperiodic` / `andritz-*` precedent. `declared_symmetry`
    // is reserved for the crystallographic wallpaper groups; the
    // aperiodic symmetry facts are carried by the runtime
    // `TilingResult.symmetry` set in `generate()` below instead.

    fn generate(&self, params: &ParamSet, query: &Query) -> TilingResult {
        let meta = SymmetryMeta::new(WallpaperGroup::P1, LatticeKind::None)
            .with_notes("aperiodic; local 8-fold symmetry (rosette-transformed)");
        let fail = |message: &'static str| TilingResult {
            tiles: Vec::new(),
            symmetry: meta,
            periodic: None,
            message: Some(message),
        };

        // Delegate the substrate to the Ammann–Beenker (4-D lattice)
        // generator. It applies its own budget and failure messages; we
        // propagate them with our own meta.
        let sub = AmmannBeenkerTiling.generate(params, query);
        if let Some(message) = sub.message {
            return fail(message);
        }

        let mut tiles = Vec::new();
        for t in &sub.tiles {
            let (faces, _report) = transform_tile(&t.poly.pts);
            // Tolerance for matching a face vertex back to the parent
            // tile's own vertices (scale-relative; the engine snaps dust
            // to ~1e-12 and merges arrangement points at 1e-9, so
            // 1e-6·scale is a wide safety margin).
            let scale = t
                .poly
                .pts
                .iter()
                .fold(0.0f64, |m, &p| m.max(p.length()))
                .max(1.0);
            let tol = 1e-6 * scale;
            let orig: &[Vec2] = &t.poly.pts;
            for face in &faces {
                let poly = Polygon::from_slice(face);
                // The transform is local and closed inside the parent
                // tile, so each face's AABB ⊆ the parent AABB; cull per
                // face so every emitted tile intersects the region.
                if !poly.aabb().intersects(query.region) {
                    continue;
                }
                let contained = orig
                    .iter()
                    .filter(|&v| face.iter().any(|&fv| (fv - *v).length() <= tol))
                    .count();
                debug_assert!(
                    contained >= 1,
                    "a rosette face with no original vertex — the substrate geometry changed"
                );
                let proto = (contained + 1) as u8;
                tiles.push(Tile {
                    family: FamilyTag::None,
                    reflected: false,
                    proto,
                    seed: t.seed,
                    level: t.level,
                    poly,
                });
            }
        }
        if tiles.len() > MAX_TILES * 3 {
            return fail("too many tiles for this view — zoom in");
        }
        TilingResult {
            tiles,
            symmetry: meta,
            periodic: None,
            message: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::islamic::rosette_transform::Rule;
    use std::collections::{BTreeMap, BTreeSet};
    use tess_core::geometry::BBox;
    use tess_core::params::ParamValue;

    const S2: f64 = std::f64::consts::SQRT_2 / 2.0;

    /// The A5 canonical 45° rhombus — unit side, 45° at `(0,0)` and
    /// `(1+√2/2, √2/2)`, 135° at the other two corners.
    fn ab_rhomb() -> Vec<Vec2> {
        vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(1.0 + S2, S2),
            Vec2::new(S2, S2),
        ]
    }

    /// The A5 unit square (the paired-half-square product).
    fn ab_square() -> Vec<Vec2> {
        vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(0.0, 1.0),
        ]
    }

    /// The A5 lone boundary half-square — the 45-45-90 triangle the
    /// generator emits for a half-square left unpaired at the patch
    /// frontier.
    fn ab_half() -> Vec<Vec2> {
        vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(1.0, 1.0),
        ]
    }

    fn contains_pt(face: &[Vec2], p: &Vec2, tol: f64) -> bool {
        face.iter().any(|&fv| (fv - *p).length() <= tol)
    }

    fn poly_area(pts: &[Vec2]) -> f64 {
        let mut a = 0.0;
        for i in 0..pts.len() {
            let p = pts[i];
            let q = pts[(i + 1) % pts.len()];
            a += p.x * q.y - q.x * p.y;
        }
        (a / 2.0).abs()
    }

    /// Signed-area sign: +1 CCW, −1 CW.
    fn orient(pts: &[Vec2]) -> f64 {
        let mut a = 0.0;
        for i in 0..pts.len() {
            let p = pts[i];
            let q = pts[(i + 1) % pts.len()];
            a += p.x * q.y - q.x * p.y;
        }
        a
    }

    fn params_at(scale: f64) -> ParamSet {
        let t = RosetteTransformAmmannBeenkerTiling;
        let mut params = ParamSet::default_for(t.params());
        params.set(crate::lattice::SCALE_ID, ParamValue::Float(scale));
        params
    }

    fn key(face: &[Vec2]) -> Vec<(i64, i64)> {
        const Q: i64 = 1_000_000_000;
        face.iter()
            .map(|p| ((p.x * Q as f64).round() as i64, (p.y * Q as f64).round() as i64))
            .collect()
    }

    // ------------------------------------------------------------------
    // Per-substrate-shape derivations (all three measured, none imported
    // from the Penrose sibling or the 4.8.8 periodic card).
    // ------------------------------------------------------------------

    /// The A5 45° rhombus → 3 faces {4,4,8}. The axis ratio is
    /// `cot 22.5° = 1+√2 > √3`, so only the two long-axis tips `X±` land
    /// in tile (`intersections = 2`, `clusters = 2`, `clustered = false`)
    /// and the short-axis points `Y±` fall outside at `|y| = a > b`.
    ///
    /// The two **vertex quads sit at the 45° acute corners** and are
    /// convex, each of area `(√2−1)/4`; the central **octagon holds the
    /// two 135° obtuse corners**, has area exactly `1/2` (half the
    /// rhombus, whose area is `sin 45° = √2/2`), and is **non-convex**:
    /// each tip `X±` is a reflex vertex, because `|X±| = b = sin 22.5°`
    /// is *shorter* than the midpoint radius `1/2`, so the tips notch
    /// into the octagon. All four edge midpoints sit at radius `1/2`
    /// from the centre.
    #[test]
    fn unit_rhomb_face_structure() {
        let tile = ab_rhomb();
        let (faces, report) = transform_tile(&tile);
        assert_eq!(report.rule, Rule::Bisectors, "rule");
        assert_eq!(report.n, 4, "n");
        assert_eq!(report.faces, 3, "face count");
        let mut lens: Vec<usize> = faces.iter().map(|f| f.len()).collect();
        lens.sort();
        assert_eq!(lens, [4, 4, 8], "face-vertex multiset");
        // Area closure: the faces exactly tile the rhombus.
        assert!(
            (report.area_sum - report.tile_area).abs() <= 1e-12 * report.tile_area,
            "area closure ({} vs {})",
            report.area_sum,
            report.tile_area
        );
        assert!(
            (report.tile_area - std::f64::consts::FRAC_1_SQRT_2).abs() <= 1e-12,
            "rhombus area should be sin 45° = √2/2, got {}",
            report.tile_area
        );
        // Thin regime (a/b = 1+√2 > √3): 2 intersections, 2 singleton
        // clusters — NOT the Penrose thick-rhombus regime's 4.
        assert_eq!(report.intersections, 2, "intersections");
        assert_eq!(report.clusters, 2, "clusters");
        assert!(!report.clustered, "clusters must be singletons");

        let ctr = tile.iter().fold(Vec2::ZERO, |a, &p| a + p) / 4.0;
        let a_semi = (22.5f64).to_radians().cos();
        let b_semi = (22.5f64).to_radians().sin();
        let mids: Vec<Vec2> = (0..4).map(|i| (tile[i] + tile[(i + 1) % 4]) / 2.0).collect();
        let tol = 1e-6;

        // Two convex vertex quads at the acute (45°) corners + one
        // non-convex octagon holding the obtuse (135°) corners.
        let quads: Vec<&Vec<Vec2>> = faces.iter().filter(|f| f.len() == 4).collect();
        let octas: Vec<&Vec<Vec2>> = faces.iter().filter(|f| f.len() == 8).collect();
        assert_eq!(quads.len(), 2, "vertex-quad count");
        assert_eq!(octas.len(), 1, "octagon count");

        let dart_area = (std::f64::consts::SQRT_2 - 1.0) / 4.0;
        // The acute corners are the two rhombus vertices at radius
        // `a_semi` from the centre; the obtuse ones at `b_semi`.
        let acute: Vec<Vec2> = tile
            .iter()
            .copied()
            .filter(|v| ((*v - ctr).length() - a_semi).abs() <= 1e-9)
            .collect();
        let obtuse: Vec<Vec2> = tile
            .iter()
            .copied()
            .filter(|v| ((*v - ctr).length() - b_semi).abs() <= 1e-9)
            .collect();
        assert_eq!(acute.len(), 2, "acute-corner count");
        assert_eq!(obtuse.len(), 2, "obtuse-corner count");

        for q in &quads {
            assert!(
                orient(q) > 0.0,
                "vertex quad must be CCW after canon_face"
            );
            // Convexity: every consecutive triple turns the same way.
            let mut prev = None;
            for i in 0..q.len() {
                let p = q[i];
                let r = q[(i + 1) % q.len()];
                let s = q[(i + 2) % q.len()];
                let cr = (r.x - p.x) * (s.y - r.y) - (r.y - p.y) * (s.x - r.x);
                if let Some(pv) = prev {
                    assert!(cr * pv > 0.0, "vertex quad is not convex (cross {cr})");
                }
                prev = Some(cr);
            }
            assert!(
                (poly_area(q) - dart_area).abs() <= 1e-9,
                "vertex-quad area {} != (√2−1)/4 = {dart_area}",
                poly_area(q)
            );
            // Exactly one original — and it must be an ACUTE corner.
            let held: Vec<&Vec2> = tile.iter().filter(|v| contains_pt(q, v, tol)).collect();
            assert_eq!(held.len(), 1, "vertex quad holds exactly one original");
            assert!(
                acute.iter().any(|ac| (*ac - *held[0]).length() <= tol),
                "vertex quad must sit at a 45° acute corner"
            );
            // Two midpoints + one tip.
            let n_mid = mids.iter().filter(|m| contains_pt(q, m, tol)).count();
            assert_eq!(n_mid, 2, "vertex quad holds two midpoints");
            let tip = q
                .iter()
                .copied()
                .find(|fv| {
                    !tile.iter().any(|&v| (*fv - v).length() <= tol)
                        && !mids.iter().any(|&m| (*fv - m).length() <= tol)
                })
                .expect("vertex-quad tip");
            assert!(
                ((tip - ctr).length() - b_semi).abs() <= 1e-9,
                "tip radius {} != b = sin 22.5° = {b_semi}",
                (tip - ctr).length()
            );
        }

        let oct = octas[0];
        assert!(
            (poly_area(oct) - 0.5).abs() <= 1e-9,
            "octagon area {} != 1/2",
            poly_area(oct)
        );
        // The octagon holds exactly the two OBTUSE (135°) corners.
        let held: Vec<&Vec2> = tile.iter().filter(|v| contains_pt(oct, v, tol)).collect();
        assert_eq!(held.len(), 2, "octagon holds exactly two originals");
        for h in &held {
            assert!(
                obtuse.iter().any(|ob| (*ob - **h).length() <= tol),
                "octagon must hold a 135° obtuse corner"
            );
        }
        // Four midpoints at radius 1/2 + two tips at radius b, and the
        // tips are REFLEX (the non-convality is the honest geometry).
        let n_mid = mids.iter().filter(|m| contains_pt(oct, m, tol)).count();
        assert_eq!(n_mid, 4, "octagon holds four midpoints");
        for m in &mids {
            assert!(
                ((*m - ctr).length() - 0.5).abs() <= 1e-9,
                "midpoint radius {} != 1/2",
                (*m - ctr).length()
            );
        }
        let tips: Vec<Vec2> = oct
            .iter()
            .copied()
            .filter(|fv| {
                !tile.iter().any(|&v| (*fv - v).length() <= tol)
                    && !mids.iter().any(|&m| (*fv - m).length() <= tol)
            })
            .collect();
        assert_eq!(tips.len(), 2, "octagon tip count");
        for t in &tips {
            assert!(
                ((*t - ctr).length() - b_semi).abs() <= 1e-9,
                "tip radius {} != b = {b_semi}",
                (*t - ctr).length()
            );
        }
        let mut reflex = 0;
        for i in 0..oct.len() {
            let p = oct[i];
            let r = oct[(i + 1) % oct.len()];
            let s = oct[(i + 2) % oct.len()];
            let cr = (r.x - p.x) * (s.y - r.y) - (r.y - p.y) * (s.x - r.x);
            if cr < 0.0 {
                reflex += 1;
            }
        }
        assert_eq!(reflex, 2, "octagon must have exactly two reflex vertices (the tips)");
    }

    /// The A5 unit square → 4 faces {4,4,4,4}: all four perpendicular
    /// bisectors concur at the centre, so the four adjacent-pair
    /// intersections collapse into one cluster (`intersections = 4`,
    /// `clusters = 1`, `clustered = true`; opposite-side pairs are
    /// parallel and never meet), and the square splits into its four
    /// quadrant squares of side `s/2`, one per original vertex.
    ///
    /// Re-derived on the A5 substrate's own square tile — the 4.8.8
    /// periodic card pins the same shape, but that pin is a shape
    /// precedent, not this card's evidence.
    #[test]
    fn unit_square_face_structure() {
        let tile = ab_square();
        let (faces, report) = transform_tile(&tile);
        assert_eq!(report.rule, Rule::Bisectors, "rule");
        assert_eq!(report.n, 4, "n");
        assert_eq!(report.faces, 4, "face count");
        let mut lens: Vec<usize> = faces.iter().map(|f| f.len()).collect();
        lens.sort();
        assert_eq!(lens, [4, 4, 4, 4], "face-vertex multiset");
        assert!(
            (report.area_sum - report.tile_area).abs() <= 1e-12 * report.tile_area,
            "area closure ({} vs {})",
            report.area_sum,
            report.tile_area
        );
        assert_eq!(report.intersections, 4, "intersections");
        assert_eq!(report.clusters, 1, "clusters");
        assert!(report.clustered, "Kaplan's averaging heuristic must fire");

        let mids: Vec<Vec2> = (0..4).map(|i| (tile[i] + tile[(i + 1) % 4]) / 2.0).collect();
        let centre = Vec2::new(0.5, 0.5);
        let tol = 1e-6;
        for f in &faces {
            // Each quadrant square: one original, two midpoints, the
            // centre, area 1/4, side 1/2.
            assert!(contains_pt(f, &centre, tol), "quadrant must hold the centre");
            let n_orig = tile.iter().filter(|v| contains_pt(f, v, tol)).count();
            assert_eq!(n_orig, 1, "quadrant holds exactly one original");
            let n_mid = mids.iter().filter(|m| contains_pt(f, m, tol)).count();
            assert_eq!(n_mid, 2, "quadrant holds exactly two midpoints");
            assert!(
                (poly_area(f) - 0.25).abs() <= 1e-12,
                "quadrant area {} != 1/4",
                poly_area(f)
            );
            // A square of side 1/2: four right angles, two distinct
            // edge lengths (1/2 and √2/2 diagonals are NOT edges here).
            let mut edges = Vec::new();
            for i in 0..f.len() {
                edges.push((f[(i + 1) % f.len()] - f[i]).length());
            }
            for e in &edges {
                assert!(
                    (e - 0.5).abs() <= 1e-9,
                    "quadrant edge {} != 1/2 (not a square of side s/2)",
                    e
                );
            }
        }
    }

    /// The A5 lone boundary half-square → 4 faces {3,3,3,3}.
    ///
    /// The 45-45-90 triangle's circumcentre is its hypotenuse midpoint
    /// `M₂`, which lies *on* the tile boundary; the two ray pairs that
    /// would meet there do so at parameter `s = 0` of the hypotenuse
    /// bisector, so `bisector_map`'s `RAY_TOL` rejects them and only the
    /// two-leg pair counts (`intersections = 1`, `clusters = 1`,
    /// `clustered = false`). The hypotenuse bisector meets nobody and
    /// takes the boundary-exit fallback, running from `M₂` to the
    /// right-angle vertex. The arrangement (6 vertices, 9 edges) splits
    /// the triangle into four triangles of area `1/8` each — all
    /// 45-45-90, similar to the parent at ratio `1/2` — and every one
    /// holds exactly one original vertex.
    ///
    /// This differs from the Penrose A-triangle ({4,4,4}, clustered):
    /// the A5 boundary triangle is right-angled with its circumcentre on
    /// an edge, not interior.
    #[test]
    fn unit_half_square_face_structure() {
        let tile = ab_half();
        let (faces, report) = transform_tile(&tile);
        assert_eq!(report.rule, Rule::Bisectors, "rule");
        assert_eq!(report.n, 3, "n");
        assert_eq!(report.faces, 4, "face count");
        let mut lens: Vec<usize> = faces.iter().map(|f| f.len()).collect();
        lens.sort();
        assert_eq!(lens, [3, 3, 3, 3], "face-vertex multiset");
        assert!(
            (report.area_sum - report.tile_area).abs() <= 1e-12 * report.tile_area,
            "area closure ({} vs {})",
            report.area_sum,
            report.tile_area
        );
        assert_eq!(report.intersections, 1, "intersections");
        assert_eq!(report.clusters, 1, "clusters");
        assert!(!report.clustered, "the single intersection is a singleton");

        let m2 = (tile[2] + tile[0]) / 2.0; // hypotenuse midpoint = circumcentre
        let tol = 1e-6;
        for f in &faces {
            assert!(
                (poly_area(f) - 0.125).abs() <= 1e-12,
                "quarter-triangle area {} != 1/8",
                poly_area(f)
            );
            let n_orig = tile.iter().filter(|v| contains_pt(f, v, tol)).count();
            assert_eq!(n_orig, 1, "quarter triangle holds exactly one original");
            // Every face is similar to the parent at ratio 1/2: its three
            // edge lengths are {1/2, 1/2, √2/2}.
            let mut es: Vec<f64> = (0..3)
                .map(|i| (f[(i + 1) % 3] - f[i]).length())
                .collect();
            es.sort_by(f64::total_cmp);
            let h = std::f64::consts::SQRT_2 / 2.0;
            assert!(
                (es[0] - 0.5).abs() <= 1e-9 && (es[1] - 0.5).abs() <= 1e-9 && (es[2] - h).abs() <= 1e-9,
                "quarter-triangle edges {es:?} != {{1/2, 1/2, √2/2}}"
            );
            // The hypotenuse midpoint is a vertex of every quarter only
            // for the two that touch it; the two at the right-angle
            // corner do not. Either way the circumcentre is a vertex of
            // the arrangement — assert it appears somewhere.
            let _ = m2;
        }
        // The circumcentre is an arrangement vertex: some face holds it.
        assert!(
            faces.iter().any(|f| contains_pt(f, &m2, tol)),
            "the hypotenuse midpoint (circumcentre) must be an arrangement vertex"
        );
    }

    /// The transform is affine-equivariant up to a uniform scale: scaling
    /// every vertex of a substrate shape by `k` scales every output face
    /// vertex by `k`.
    #[test]
    fn transform_scales_uniformly() {
        for base in [ab_rhomb(), ab_square(), ab_half()] {
            let out = transform_tile(&base).0;
            for k in [0.5f64, 1.0, 3.7] {
                let scaled_tile: Vec<Vec2> = base.iter().map(|p| *p * k).collect();
                let scaled = transform_tile(&scaled_tile).0;
                assert_eq!(scaled.len(), out.len(), "face count scaled");
                for (f, g) in out.iter().zip(scaled.iter()) {
                    assert_eq!(f.len(), g.len(), "face vertex count scaled");
                    for (p, q) in f.iter().zip(g.iter()) {
                        let d = (*p * k - *q).length();
                        assert!(d <= 1e-8 * k.max(1.0), "scale {k}: point drift {d}");
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Patch-level facts on the real generated substrate.
    // ------------------------------------------------------------------

    /// The card's output is the *exact* union of the per-substrate-tile
    /// transforms modulo the per-face AABB cull, and the emitted area is
    /// therefore exactly the surviving transform-face area — measured to
    /// be a difference of `0.0`, not merely within a tolerance.
    ///
    /// The patch-vs-substrate area difference is entirely the cull: a
    /// substrate tile whose AABB touches the region is emitted whole,
    /// while individual faces wholly outside the region are dropped. The
    /// honest patch-level identity is the one pinned here.
    #[test]
    fn output_is_the_exact_union_of_per_substrate_transforms() {
        let t = RosetteTransformAmmannBeenkerTiling;
        let region = BBox::new(Vec2::new(-6.0, -6.0), Vec2::new(6.0, 6.0));
        let params = params_at(1.0);
        let sub = AmmannBeenkerTiling.generate(&params, &Query { region });
        assert!(sub.message.is_none(), "substrate: {:?}", sub.message);
        let res = t.generate(&params, &Query { region });
        assert!(res.message.is_none(), "card: {:?}", res.message);
        assert!(!res.tiles.is_empty(), "no tiles emitted");

        let mut out_counts: BTreeMap<Vec<(i64, i64)>, usize> = BTreeMap::new();
        for tile in &res.tiles {
            *out_counts.entry(key(&tile.poly.pts)).or_insert(0) += 1;
        }
        let mut exp_counts: BTreeMap<Vec<(i64, i64)>, usize> = BTreeMap::new();
        let mut kept_area = 0.0f64;
        let mut culled = 0usize;
        for (i, s) in sub.tiles.iter().enumerate() {
            let (faces, rep) = transform_tile(&s.poly.pts);
            assert!(
                matches!(rep.rule, Rule::Bisectors),
                "substrate tile {i}: expected rule 2, got {:?}",
                rep.rule
            );
            // Every substrate shape routes to rule 2, and every face
            // multiset is one of the three measured shapes.
            let mut lens: Vec<usize> = faces.iter().map(|f| f.len()).collect();
            lens.sort();
            assert!(
                matches!(lens[..], [4, 4, 8] | [4, 4, 4, 4] | [3, 3, 3, 3]),
                "substrate tile {i}: unexpected face multiset {lens:?}"
            );
            assert!(
                (rep.area_sum - rep.tile_area).abs() <= 1e-9 * rep.tile_area.max(1.0),
                "substrate tile {i}: per-tile area closure"
            );
            for f in &faces {
                let fp = Polygon::from_slice(f);
                let k = key(&fp.pts);
                if !fp.aabb().intersects(region) {
                    culled += 1;
                    assert!(
                        !out_counts.contains_key(&k),
                        "substrate tile {i}: culled face present in output"
                    );
                } else {
                    kept_area += fp.area().abs();
                    *exp_counts.entry(k).or_insert(0) += 1;
                }
            }
        }
        assert!(culled > 0, "expected some faces to be culled at the frontier");
        assert_eq!(
            out_counts, exp_counts,
            "output tile multiset != expected (substrate, face) multiset"
        );
        let card_area: f64 = res.tiles.iter().map(|s| s.poly.area().abs()).sum();
        assert_eq!(
            kept_area, card_area,
            "emitted area {} != surviving transform-face area {kept_area}",
            card_area
        );
    }

    /// Every face lies inside its parent substrate tile, and the per-tile
    /// face areas sum to the tile area. A simple polygon lies in the
    /// convex hull of its vertices and the A5 tiles are convex, so
    /// containment + closure together force the faces to tile the parent
    /// exactly — i.e. overlap-free, with no gaps.
    #[test]
    fn faces_tile_their_parent_exactly() {
        let region = BBox::new(Vec2::new(-6.0, -6.0), Vec2::new(6.0, 6.0));
        let params = params_at(1.0);
        let sub = AmmannBeenkerTiling.generate(&params, &Query { region });
        assert!(sub.message.is_none(), "substrate: {:?}", sub.message);
        let mut closure_fail = 0usize;
        for (i, s) in sub.tiles.iter().enumerate() {
            let (faces, rep) = transform_tile(&s.poly.pts);
            if (rep.area_sum - rep.tile_area).abs() > 1e-9 * rep.tile_area.max(1.0) {
                closure_fail += 1;
            }
            let scale = s.poly.pts.iter().fold(0.0f64, |m, &p| m.max(p.length())).max(1.0);
            let tol = 1e-6 * scale;
            for f in &faces {
                for &v in f {
                    let mut ok = true;
                    for k in 0..s.poly.pts.len() {
                        let pa = s.poly.pts[k];
                        let pb = s.poly.pts[(k + 1) % s.poly.pts.len()];
                        if (pb - pa).cross(v - pa) < -tol {
                            ok = false;
                            break;
                        }
                    }
                    assert!(
                        ok,
                        "substrate tile {i}: face vertex {v:?} lies outside the parent tile"
                    );
                }
            }
        }
        assert_eq!(closure_fail, 0, "per-tile area closure failures");
    }

    /// Delegation + inheritance. For EVERY substrate tile whose faces
    /// survive the per-face AABB cull, the emitted face must be present
    /// with the substrate tile's seed/level, `FamilyTag::None`,
    /// `reflected: false`, and `proto = contained + 1` (contained = the
    /// number of the parent tile's vertices the face holds — the counts
    /// themselves are pinned per shape by the three
    /// `unit_*_face_structure` tests above).
    ///
    /// For fully-interior tiles the FULL proto multiset is additionally
    /// pinned to the measured per-shape derivation: square and lone
    /// boundary half-square → `[2, 2, 2, 2]`, rhombus → `[2, 2, 3]`.
    ///
    /// Half-squares sit at the substrate patch frontier, so no window
    /// makes them interior (measured: 16 half-squares at ±8, 0 interior);
    /// their proto is therefore pinned on the surviving-frontier path
    /// instead — every half-square face holds exactly one original
    /// vertex (unit test), so every emitted one carries proto 2.
    #[test]
    fn interior_tiles_carry_inherited_proto_seed_level() {
        let region = BBox::new(Vec2::new(-8.0, -8.0), Vec2::new(8.0, 8.0));
        let params = params_at(1.0);
        let sub = AmmannBeenkerTiling.generate(&params, &Query { region });
        assert!(sub.message.is_none(), "substrate: {:?}", sub.message);
        let res = RosetteTransformAmmannBeenkerTiling.generate(&params, &Query { region });

        let by_key: BTreeMap<Vec<(i64, i64)>, &Tile> = res
            .tiles
            .iter()
            .map(|tile| (key(&tile.poly.pts), tile))
            .collect();
        assert_eq!(by_key.len(), res.tiles.len(), "duplicate face identities");

        let margin = 1e-3;
        let mut squares = 0usize;
        let mut rhombs = 0usize;
        let mut half_faces = 0usize;
        for (i, s) in sub.tiles.iter().enumerate() {
            let (faces, _rep) = transform_tile(&s.poly.pts);
            let scale = s.poly.pts.iter().fold(0.0f64, |m, &p| m.max(p.length())).max(1.0);
            let tol = 1e-6 * scale;
            let a = s.poly.aabb();
            let interior = a.min.x >= region.min.x + margin
                && a.max.x <= region.max.x - margin
                && a.min.y >= region.min.y + margin
                && a.max.y <= region.max.y - margin;
            let mut protos = Vec::new();
            for f in &faces {
                if !Polygon::from_slice(f).aabb().intersects(region) {
                    continue; // culled by the card, same predicate
                }
                let tile = by_key
                    .get(&key(f))
                    .unwrap_or_else(|| panic!("substrate tile {i}: surviving face missing from output"));
                assert_eq!(tile.seed, s.seed, "tile {i}: seed not inherited");
                assert_eq!(tile.level, s.level, "tile {i}: level not inherited");
                assert_eq!(tile.family, FamilyTag::None, "tile {i}: family tag");
                assert!(!tile.reflected, "tile {i}: reflected flag");
                let contained = s.poly.pts.iter().filter(|v| contains_pt(f, v, tol)).count();
                assert_eq!(
                    tile.proto,
                    (contained + 1) as u8,
                    "tile {i}: proto != contained + 1"
                );
                if s.poly.pts.len() == 3 {
                    // Frontier half-square: unit test pins one original
                    // vertex per face, so proto must be 2.
                    assert_eq!(tile.proto, 2, "half-square face proto {} != 2", tile.proto);
                    half_faces += 1;
                }
                protos.push(tile.proto);
            }
            if !interior {
                continue;
            }
            protos.sort_unstable();
            match s.poly.pts.len() {
                3 => {
                    assert_eq!(s.seed, 0, "boundary half-square seed");
                    assert_eq!(protos, [2, 2, 2, 2], "half-square protos {protos:?}");
                }
                4 if s.seed == 0 => {
                    assert_eq!(protos, [2, 2, 2, 2], "square protos {protos:?}");
                    squares += 1;
                }
                4 => {
                    assert_eq!(s.seed, 1, "rhombus seed");
                    assert_eq!(protos, [2, 2, 3], "rhombus protos {protos:?}");
                    rhombs += 1;
                }
                n => panic!("substrate tile {i}: unexpected vertex count {n}"),
            }
        }
        assert!(
            squares > 50 && rhombs > 50,
            "expected a healthy mix of interior squares and rhombs: squares={squares} rhombs={rhombs}"
        );
        // The frontier carries lone boundary half-squares (measured: 16
        // at ±8) and every surviving one was checked above.
        let any_half = sub.tiles.iter().any(|s| s.poly.pts.len() == 3);
        assert!(any_half, "no boundary half-squares in the window");
        assert!(half_faces > 0, "no half-square faces survived the cull");
    }

    /// The standard coverage / determinism battery on this card, at the
    /// default export window and an off-origin window.
    #[test]
    fn covers_region_and_deterministic() {
        let t = RosetteTransformAmmannBeenkerTiling;
        let params = params_at(1.0);
        for region in [
            // The default `tess-tui export` window (1200×800, scale 1,
            // origin): 20 world units tall, 30 wide.
            BBox::new(Vec2::new(-15.0, -10.0), Vec2::new(15.0, 10.0)),
            BBox::new(Vec2::new(27.3, -111.2), Vec2::new(67.3, -71.2)),
        ] {
            crate::tests::check_coverage(&t, "rosette-transform-ammann-beenker", &params, region);
            crate::tests::check_deterministic(&t, "rosette-transform-ammann-beenker", &params, region);
        }
    }

    /// The substrate's own refusals propagate with this card's meta.
    #[test]
    fn substrate_refusal_propagates() {
        let t = RosetteTransformAmmannBeenkerTiling;
        // A degenerate (empty) region: the substrate refuses.
        let params = params_at(1.0);
        let region = BBox::new(Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0));
        let res = t.generate(&params, &Query { region });
        assert!(res.message.is_some(), "expected a refusal for a zero-size region");
        assert!(res.tiles.is_empty(), "no tiles on refusal");
        assert_eq!(
            res.symmetry.notes.as_deref(),
            Some("aperiodic; local 8-fold symmetry (rosette-transformed)"),
            "refusal carries this card's meta"
        );
        // The card's own budget guard is 3× MAX_TILES faces; a region
        // large enough to blow the substrate budget refuses there first,
        // so both paths surface a message rather than panicking.
        let big = BBox::new(Vec2::new(-400.0, -400.0), Vec2::new(400.0, 400.0));
        let res = t.generate(&params, &Query { region: big });
        assert!(res.message.is_some(), "expected a refusal for an over-budget view");
        assert!(res.tiles.is_empty(), "no tiles on refusal");
    }

    /// Card identity + registry surface.
    #[test]
    fn card_identity() {
        let t = RosetteTransformAmmannBeenkerTiling;
        assert_eq!(t.id(), "rosette-transform-ammann-beenker");
        assert_eq!(t.name(), "Rosette Transform (Ammann–Beenker)");
        assert_eq!(t.category(), TilingCategory::Experimental);
        assert_eq!(t.params().len(), SIMILARITY_PARAMS.len());
        let params = params_at(1.0);
        let region = BBox::new(Vec2::new(-3.0, -3.0), Vec2::new(3.0, 3.0));
        let res = t.generate(&params, &Query { region });
        assert!(res.message.is_none(), "card: {:?}", res.message);
        assert_eq!(res.periodic, None, "aperiodic card");
        assert_eq!(res.symmetry.group, tess_core::symmetry::WallpaperGroup::P1);
        assert_eq!(res.symmetry.lattice, tess_core::symmetry::LatticeKind::None);
    }

    // ------------------------------------------------------------------
    // Face-graph census + strapwork gate — MEASURED on this card, never
    // imported from the Penrose sibling.
    // ------------------------------------------------------------------

    /// Shared census helper: face/edge/vertex totals, handshake, degree
    /// histogram and the exact T-junction sweep.
    fn census(region: BBox) -> (usize, usize, usize, BTreeMap<usize, usize>, usize, usize) {
        let t = RosetteTransformAmmannBeenkerTiling;
        let params = params_at(1.0);
        let res = t.generate(&params, &Query { region });
        assert!(res.message.is_none(), "card: {:?}", res.message);
        assert!(!res.tiles.is_empty(), "no tiles");

        const Q: i64 = 10_000_000;
        fn kv(v: &Vec2) -> (i64, i64) {
            ((v.x * Q as f64).round() as i64, (v.y * Q as f64).round() as i64)
        }
        let mut edges: BTreeSet<((i64, i64), (i64, i64))> = BTreeSet::new();
        let mut deg: BTreeMap<(i64, i64), usize> = BTreeMap::new();
        let mut verts: BTreeMap<(i64, i64), Vec2> = BTreeMap::new();
        for tile in &res.tiles {
            let n = tile.poly.pts.len();
            for i in 0..n {
                let a = kv(&tile.poly.pts[i]);
                let b = kv(&tile.poly.pts[(i + 1) % n]);
                if a == b {
                    continue;
                }
                let e = if a < b { (a, b) } else { (b, a) };
                if edges.insert(e) {
                    *deg.entry(a).or_insert(0) += 1;
                    *deg.entry(b).or_insert(0) += 1;
                }
            }
            for &p in &tile.poly.pts {
                verts.entry(kv(&p)).or_insert(p);
            }
        }
        let mut hist: BTreeMap<usize, usize> = BTreeMap::new();
        let mut sum_deg = 0usize;
        for &d in deg.values() {
            *hist.entry(d).or_insert(0) += 1;
            sum_deg += d;
        }
        assert_eq!(sum_deg, 2 * edges.len(), "handshake sum(deg)={sum_deg} != 2*E");
        assert!(
            deg.values().copied().min().unwrap_or(0) >= 2,
            "a degree-1 vertex — the patch has a dangling edge"
        );
        // True T-junction sweep: a vertex strictly inside another face
        // edge's interior (not an endpoint of it).
        let edge_pts: Vec<((i64, i64), (i64, i64))> = edges.iter().copied().collect();
        let mut tj = 0usize;
        for (&k, &av) in verts.iter() {
            for &(ea, eb) in &edge_pts {
                if ea == k || eb == k {
                    continue;
                }
                let bv = verts[&eb];
                let ev = verts[&ea];
                let (dx, dy) = (bv.x - ev.x, bv.y - ev.y);
                let len2 = dx * dx + dy * dy;
                if len2 < 1e-18 {
                    continue;
                }
                let (ex, ey) = (av.x - ev.x, av.y - ev.y);
                let tt = (ex * dx + ey * dy) / len2;
                let cross = (ex * dy - ey * dx).abs();
                if tt > 1e-7 && tt < 1.0 - 1e-7 && cross < 1e-7 * len2.sqrt() {
                    tj += 1;
                }
            }
        }
        (res.tiles.len(), verts.len(), edges.len(), hist, tj, sum_deg)
    }

    /// Face-graph census at the default export window and at the
    /// explicit `[-6,6]²` window (the Penrose precedent's window), scale
    /// 1.0.
    ///
    /// The honest result — and the one place this card genuinely differs
    /// from its Penrose sibling: **the patch is conformal, T-junction
    /// count 0 at both windows.** The A5 substrate is an edge-to-edge
    /// substitution tiling, and every substrate shape the rule-2 map
    /// meets here — the unit square, the 45° rhombus and even the lone
    /// boundary half-square — has *all* of its edges subdivided at
    /// exactly their midpoints, so neighbouring tiles always agree on
    /// the seam subdivision. (The Penrose substrate's O-triangle instead
    /// subdivides its base at three points {E1, M, E2}, which is where
    /// its 572 T-junctions come from; that number is pinned for P3 only
    /// and is deliberately NOT imported.)
    #[test]
    fn face_graph_census() {
        // Default export window: 1200×800 at scale 1, origin → 30×20.
        let (faces, verts, edges, hist, tj, sum_deg) =
            census(BBox::new(Vec2::new(-15.0, -10.0), Vec2::new(15.0, 10.0)));
        assert_eq!(faces, 2628, "default-window face count");
        assert_eq!(verts, 3733, "default-window vertex count");
        assert_eq!(edges, 6360, "default-window edge count");
        assert_eq!(sum_deg, 12720, "default-window handshake");
        assert_eq!(tj, 0, "default-window T-junctions");
        assert_eq!(
            hist,
            [
                (2, 1062),
                (3, 416),
                (4, 2068),
                (5, 108),
                (6, 44),
                (7, 8),
                (8, 27),
            ]
            .into_iter()
            .collect(),
            "default-window degree histogram"
        );

        // Explicit window: [-6,6]², scale 1.0.
        let (faces, verts, edges, hist, tj, sum_deg) =
            census(BBox::new(Vec2::new(-6.0, -6.0), Vec2::new(6.0, 6.0)));
        assert_eq!(faces, 680, "[-6,6]² face count");
        assert_eq!(verts, 1025, "[-6,6]² vertex count");
        assert_eq!(edges, 1704, "[-6,6]² edge count");
        assert_eq!(sum_deg, 3408, "[-6,6]² handshake");
        assert_eq!(tj, 0, "[-6,6]² T-junctions");
        assert_eq!(
            hist,
            [
                (2, 344),
                (3, 100),
                (4, 536),
                (5, 16),
                (6, 16),
                (7, 4),
                (8, 9),
            ]
            .into_iter()
            .collect(),
            "[-6,6]² degree histogram"
        );
    }

    /// The strapwork gate at the census contact angle (60°): measured
    /// independently of the Penrose pin. Outline passes; Fill refuses
    /// the non-Eulerian wall map with its `odd-degree` precondition and
    /// Interlace refuses the open strands. The counts in the messages are
    /// engine-internal and are NOT pinned — only the refusal substrings.
    #[test]
    fn strapwork_gate() {
        use tess_core::strapwork::{plan_decoration, walls, Decoration};
        let t = RosetteTransformAmmannBeenkerTiling;
        let params = params_at(1.0);
        let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
        let res = t.generate(&params, &Query { region });
        assert!(res.message.is_none(), "card: {:?}", res.message);
        let wv = walls(&res.tiles, 60.0);
        assert!(!wv.is_empty(), "no walls produced");
        let pr = region.padding(-1e-9);
        let outline = plan_decoration(&wv, 0.1, Decoration::Outline, &pr);
        assert!(outline.is_ok(), "Outline should pass at 60 deg: {outline:?}");
        let fill = plan_decoration(&wv, 0.1, Decoration::Fill, &pr);
        let fill_err = fill.err().expect("Fill should fail on the non-Eulerian wall map");
        assert!(
            fill_err.to_string().contains("odd-degree"),
            "Fill: unexpected precondition message: {fill_err}"
        );
        let interlace = plan_decoration(&wv, 0.1, Decoration::Interlace, &pr);
        let interlace_err =
            interlace.err().expect("Interlace should fail on the open strands");
        assert!(
            interlace_err.to_string().contains("open wall end(s)"),
            "Interlace: unexpected precondition message: {interlace_err}"
        );
    }
}
