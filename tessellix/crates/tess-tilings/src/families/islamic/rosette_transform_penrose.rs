//! Rosette transform (Penrose P3) — the SURVEY §22 residual card.
//!
//! Survey §22's open item is "Rosette-transform variants (diss. Fig.
//! 3.42b/d)". Fig. 3.42b is the rosette transform of the 5-D lattice,
//! i.e. the Penrose P3 rhombus tiling, so this card delegates substrate
//! generation to [`PenroseTiling`] and applies
//! [`rosette_transform::transform_tile`] (Kaplan's rule-2 bisector map,
//! the `n = 4` branch) to every substrate rhombus, emitting the
//! resulting faces as tiles. This is the one-card variant of the §22
//! item; Fig. 3.42d (the 4-D lattice / Ammann-Beenker) is a sibling
//! card, deliberately not bundled here (it is not shared machinery, so
//! it stays queued).
//!
//! ## Feature note
//!
//! The substrate lives in the `quasiperiodic` family; this module is in
//! the `islamic` family. Its registry tab has been `Experimental` since
//! the M254 re-home, while this module location and its `Islamic` +
//! `Quasiperiodic` family tag are unchanged. It imports
//! [`PenroseTiling`] directly (the substrate is a compile-time unit
//! struct, so there is no registry lookup to fail). This module is declared behind the `islamic`
//! feature, so the documented hygiene gate (`make check-no-features`,
//! all families off) still compiles: with every feature off this module
//! is never compiled. The islamic-only feature subset was already
//! uncompilable at the base tip (medallion/*.rs references the
//! quasiperiodic family), so this import adds no new broken build
//! configuration to the documented surface.
//!
//! ## The transformed patch — exact combinatorics (derived, probe-pinned)
//!
//! The substrate pairs Robinson triangles across their shared base: two
//! triangles emit a rhombus, a triangle unpaired at the frontier of the
//! finite 5-D ball emits the bare triangle. The bisector map acts on
//! every emitted tile; the three substrate shapes behave differently:
//!
//! ### Rhombi (4 vertices) → 3 faces {4, 4, 8}
//!
//! For a rhombus with vertices `(±a, 0), (0, ±b)` (CCW, `a > b`), the
//! four edge-midpoint bisector rays (inward normals) have exactly these
//! forward in-tile pairwise intersections:
//!
//! * adjacent pair (NE-ray × SE-ray): `X+ = ((a²−b²)/(2a), 0)`;
//!   adjacent pair (NW-ray × SW-ray): `X− = (−(a²−b²)/(2a), 0)`.
//!   Both are in-tile for all `a > b` (the long-axis tips of the
//!   central octagon and the quads).
//! * adjacent pair (NE-ray × NW-ray): `(0, (b²−a²)/(2b))` and
//!   (SW-ray × SE-ray): `(0, (a²−b²)/(2b))` — in-tile **iff**
//!   `a/b < √3`.
//! * opposite pairs are parallel (a rhombus's opposite edges carry
//!   parallel bisectors) and never meet.
//!
//! The engine (`bisector_map`) reports *all* forward in-tile
//! intersections in `TileReport.intersections` and clusters them. The
//! two substrate regimes therefore differ only in that count:
//!
//! * the unit-scale **thick** rhombus has `a/b = cot 36° ≈ 1.376 < √3`,
//!   so `intersections = 4` (`X±` and `Y±` all in-tile);
//! * the **thin** rhombus has `a/b = cot 18° ≈ 3.078 > √3`, so
//!   `intersections = 2` (`X±` only; `Y±` fall outside the tile).
//!
//! In **both** regimes the clusters are singletons
//! (`clustered = false`, `clusters == intersections`) and the emitted
//! segments are always `M_EN → X+`, `M_NW → X−`, `M_SW → X−`,
//! `M_SE → X+`: each ray is truncated at its *first* in-tile meeting
//! (the `X±` tips), because along any ray the `X` tip lies closer than
//! the `Y` point. The `Y±` points are counted in `intersections` but
//! no ray ends at them, so the face structure is identical in both
//! regimes: the arrangement (10 vertices: 4 original + 4 midpoints +
//! `X±`; 12 edges) splits the rhombus into **exactly three faces**:
//!
//! * the E-quad `[E, M_EN, X+, M_SE]` — one original vertex
//!   (the long-axis vertex `E`),
//! * the W-quad `[W, M_NW, X−, M_SW]` — one original vertex (`W`),
//! * the central octagon
//!   `[M_EN, N, M_NW, X−, M_SW, S, M_SE, X+]` — two original
//!   vertices (the short-axis pair `N, S`).
//!
//! Euler: `V − E + F = 10 − 12 + 3 = 1` (disk identity).
//!
//! ### A-triangles (36-72-72, acute) → 3 faces {4, 4, 4}
//!
//! The circumcenter lies in-tile, so the three bisector rays meet in a
//! single 3-ray cluster O (the circumcenter): `intersections = 3`,
//! `clusters = 1`, `clustered = true`. Each ray is truncated at O and
//! the arrangement splits the triangle into three quads, one per
//! original vertex: `[V_i, M(V_i, V_{i+1}), O, M(V_{i-1}, V_i)]` (M =
//! edge midpoint). For legs s and base s/φ the circumradius is
//! `R = s/(2 sin 72°)` (R/s = 0.525731, probe-verified).
//!
//! ### O-triangles (36-36-108, obtuse) → 4 faces {3, 3, 4, 4}
//!
//! The circumcenter lies outside the tile, so no ray pair meets in
//! tile: `intersections = 0`, `clusters = 0`, `clustered = false`. The
//! two leg bisectors run from the leg midpoints and exit through the
//! base at points E1/E2, cutting off two 3-gon caps at the base
//! corners; the base bisector runs up the isosceles axis (base
//! midpoint → apex) and splits the remainder into two apex quads that
//! share the axis segment. The caps' base exits are the golden-section
//! points of the base: `|A − E1| = base/φ²` (legs s, base φs ⇒
//! `s/φ`), split `s/φ : s` — derived symbolically and probe-verified.
//!
//! ### Non-conformal rhombus ↔ triangle seams (probed — recorded, not fixed)
//!
//! The substrate is not a conformal triangulation, so neither is the
//! transformed patch: a rhombus subdivides each of its edges at the
//! midpoint, while an O-triangle subdivides its base at three points
//! {E1, M, E2}. When an O-triangle's base (φs) sits across a rhombus
//! edge (s) plus an s/φ neighbor edge, with the shared vertex exactly
//! at the golden split (E1), the subdivision points disagree: a face
//! edge of one tile ends in the interior of a neighbor's edge — a
//! T-junction. Probed on [-10,10]²: 1510 T-junctions, vertex degrees
//! up to 11. This is an honest property of the rule-2 map applied to a
//! non-conformal patch (the substrate is a finite 5-D-ball pairing, so
//! unpaired boundary triangles are intrinsic), not a defect to fix
//! here. Pinned by the census battery below.
//!
//! ## Superseded plans, recorded for honesty
//!
//! Plan 1 (original) assumed 5 faces per rhombus (1 central rhomb +
//! 4 corner quads) with edge-to-edge preserved. Plan 2 refined it to
//! 3 faces per rhombus (2 vertex quads + 1 central octagon) and
//! assumed the substrate emitted rhombi only, so the whole patch was
//! conformal and T-junction-free. **Both are wrong for the shipped
//! engine, which truncates each bisector ray at its first in-tile
//! meeting and whose substrate also emits boundary Robinson
//! triangles**: the reality is 3 faces per rhombus, 3 per A-triangle,
//! 4 per O-triangle, and a non-conformal patch with T-junctions on
//! rhombus ↔ triangle seams (degrees up to 11). Pinned by the battery
//! below.
//!
//! ## Proto / seed / level
//!
//! Proto = `(contained + 1) as u8`, where `contained` is the number of
//! original substrate vertices the face contains: every rhombus vertex
//! quad and every triangle face contains exactly 1 (proto 2); the
//! central octagon contains 2 (proto 3). The +1 shift keeps protos
//! away from 0 — `legacy_metatile_class` (tess-core paint) mis-buckets
//! `(proto == 0, seed ∈ 1..=9)` as a hat-companion, and this card's
//! substrate seeds are 0/1. Seed and level are inherited from the
//! substrate tile: `seed` = substrate proto (0 thick rhombus / O-
//! triangle, 1 thin rhombus / A-triangle), `level` = substrate
//! substitution depth. Under the default Pattern color mode every face
//! of one substrate tile shares that tile's `seed`, so each substrate
//! tile is painted monochrome with its rosette bisector strokes as
//! internal borders. `family` is `FamilyTag::None` (procedural card,
//! `girih-quasiperiodic` precedent).

use tess_core::geometry::{Polygon, Vec2};
use tess_core::params::ParamSet;
use tess_core::symmetry::{LatticeKind, SymmetryMeta, WallpaperGroup};
use tess_core::tiling::{FamilyTag, Query, Tiling, Tile, TilingResult};
use tess_core::TilingCategory;

use crate::families::islamic::rosette_transform::transform_tile;
use crate::families::quasiperiodic::penrose::PenroseTiling;
use crate::lattice::{MAX_TILES, SIMILARITY_PARAMS};

/// Rosette transform (Penrose P3) — Kaplan rule-2 bisector map per
/// substrate rhombus.
pub struct RosetteTransformPenroseTiling;

impl Tiling for RosetteTransformPenroseTiling {
    fn id(&self) -> &'static str {
        "rosette-transform-penrose"
    }

    fn name(&self) -> &'static str {
        "Rosette Transform (Penrose P3)"
    }

    fn description(&self) -> &'static str {
        "Kaplan rosette transform (bisector map, rule 2) applied per substrate tile to the Penrose P3 (5-D lattice) tiling: each rhombus subdivides into two vertex quads and one central octagon, each acute (36-72-72) boundary triangle into three quads around its circumcenter, each obtuse (36-36-108) boundary triangle into two base caps and two apex quads; monochrome per substrate tile (seed 0 = thick rhombus / obtuse triangle, seed 1 = thin rhombus / acute triangle), with its rosette bisector strokes as internal borders. The substrate pairing is not conformal, so the transformed patch carries T-junctions on rhombus-triangle seams (degrees up to 11)."
    }

    fn category(&self) -> TilingCategory {
        // M254 re-home (the user's 2026-11-29 ruling): Quasiperiodic ->
        // Experimental. Family unchanged (the classify arm still claims
        // Islamic + Quasiperiodic); only the gallery tab moves.
        TilingCategory::Experimental
    }

    fn params(&self) -> &'static [tess_core::params::ParamSpec] {
        &SIMILARITY_PARAMS
    }

    // No `declared_symmetry` override: this is a quasiperiodic (aperiodic
    // patch) card, matching the `penrose` / `girih-quasiperiodic` /
    // `andritz-*` precedent. `declared_symmetry` is reserved for the 17
    // crystallographic wallpaper groups (the M76 legality table in
    // `lib.rs` does not admit `LatticeKind::None` under any group); the
    // aperiodic symmetry facts are carried by the runtime
    // `TilingResult.symmetry` set in `generate()` below instead.

    fn generate(&self, params: &ParamSet, query: &Query) -> TilingResult {
        let meta = SymmetryMeta::new(WallpaperGroup::P1, LatticeKind::None)
            .with_notes("aperiodic; local 5-fold symmetry (rosette-transformed)");
        let fail = |message: &'static str| TilingResult {
            tiles: Vec::new(),
            symmetry: meta,
            periodic: None,
            message: Some(message),
        };

        // Delegate the substrate to the Penrose P3 (5-D lattice)
        // generator. It applies its own budget and failure messages; we
        // propagate them with our own meta.
        let sub = PenroseTiling.generate(params, query);
        if let Some(message) = sub.message {
            return fail(message);
        }

        let mut tiles = Vec::new();
        for t in &sub.tiles {
            let (faces, _report) = transform_tile(&t.poly.pts);
            // Tolerance for matching a face vertex back to the parent
            // rhombus's own vertices/midpoints (scale-relative; the
            // engine snaps dust to ~1e-12 and merges arrangement points
            // at 1e-9, so 1e-6·scale is a wide safety margin).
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
                // rhombus, so each face's AABB ⊆ the rhombus AABB; cull
                // per face so every emitted tile intersects the region.
                if !poly.aabb().intersects(query.region) {
                    continue;
                }
                // Proto = contained + 1, where `contained` is the number
                // of original substrate vertices the face holds: every
                // face contains ≥ 1 (the vertex quads, the A-triangle
                // quads and the O-triangle caps each hold exactly 1; the
                // rhomb octagon holds 2). The +1 shift keeps protos off
                // 0 — `legacy_metatile_class` (tess-core paint)
                // mis-buckets (proto == 0, seed ∈ 1..=9) as a
                // hat-companion, and this card's substrate seeds are 0/1.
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

    /// A rhombus with vertices `(±a, 0), (0, ±b)` (CCW, `a > b`).
    fn rhomb(a: f64, b: f64) -> Vec<Vec2> {
        vec![
            Vec2::new(a, 0.0),
            Vec2::new(0.0, b),
            Vec2::new(-a, 0.0),
            Vec2::new(0.0, -b),
        ]
    }

    fn cot(deg: f64) -> f64 {
        let r = deg * std::f64::consts::PI / 180.0;
        r.cos() / r.sin()
    }

    fn contains_pt(face: &[Vec2], p: &Vec2, tol: f64) -> bool {
        face.iter().any(|&fv| (fv - *p).length() <= tol)
    }

    /// The per-rhombus face-structure pin: 3 faces ({4,4,8}), area
    /// closure, the `X±` geometry, and the report counts for both
    /// substrate regimes (thick `a/b < √3` → 4 intersections; thin
    /// `a/b > √3` → 2).
    #[test]
    fn unit_rhomb_face_structure() {
        for (name, a) in [("thick (a/b<√3)", cot(36.0)), ("thin (a/b>√3)", cot(18.0))] {
            let b = 1.0;
            let tile = rhomb(a, b);
            let (faces, report) = transform_tile(&tile);
            assert_eq!(report.rule, Rule::Bisectors, "{name}: rule");
            assert_eq!(report.n, 4, "{name}: n");
            assert_eq!(report.faces, 3, "{name}: face count");
            let mut lens: Vec<usize> = faces.iter().map(|f| f.len()).collect();
            lens.sort();
            assert_eq!(lens, [4, 4, 8], "{name}: face-vertex multiset");
            // Area closure: the faces exactly tile the rhomb.
            assert!(
                (report.area_sum - report.tile_area).abs() <= 1e-9 * report.tile_area,
                "{name}: area closure (area_sum {} vs tile_area {})",
                report.area_sum,
                report.tile_area
            );
            assert!(!report.clustered, "{name}: clusters merged");
            // Both regimes: the Y± points are in-tile iff a/b < √3, so
            // intersections differ by regime; clusters are singletons.
            let expect_inter = if a / b < 3.0f64.sqrt() { 4 } else { 2 };
            assert_eq!(report.intersections, expect_inter, "{name}: intersections");
            assert_eq!(report.clusters, expect_inter, "{name}: clusters");

            // X± expected location: x = ±(a²−b²)/(2a), on the long axis.
            let x = (a * a - b * b) / (2.0 * a);
            let (e, n, w, s) = (tile[0], tile[1], tile[2], tile[3]);
            let mids = [
                (e + n) / 2.0,
                (n + w) / 2.0,
                (w + s) / 2.0,
                (s + e) / 2.0,
            ];
            let tol = 1e-6 * a;

            let oct = faces
                .iter()
                .find(|f| f.len() == 8)
                .expect("the octagon face");
            // Octagon contains exactly the two short-axis originals.
            let oct_orig = [e, n, w, s]
                .iter()
                .filter(|v| contains_pt(oct, v, tol))
                .count();
            assert_eq!(oct_orig, 2, "{name}: octagon original-vertex count");
            assert!(
                contains_pt(oct, &n, tol) && contains_pt(oct, &s, tol),
                "{name}: octagon must hold the short-axis pair"
            );
            // The two tips: octagon vertices that are neither original nor
            // midpoints → exactly X±, on the long axis at ±x.
            let tips: Vec<Vec2> = oct
                .iter()
                .copied()
                .filter(|fv| {
                    ![e, n, w, s].iter().any(|&v| (*fv - v).length() <= tol)
                        && !mids.iter().any(|&m| (*fv - m).length() <= tol)
                })
                .collect();
            assert_eq!(tips.len(), 2, "{name}: tip count");
            for t in &tips {
                assert!(t.y.abs() <= 1e-9, "{name}: tip off-axis y={}", t.y);
            }
            let mut xs: Vec<f64> = tips.iter().map(|t| t.x).collect();
            xs.sort_by(f64::total_cmp);
            assert!(
                (xs[0] + x).abs() <= 1e-9 && (xs[1] - x).abs() <= 1e-9,
                "{name}: tips {:?} expected ±{}",
                xs,
                x
            );
            assert!((xs[0] + xs[1]).abs() <= 1e-9, "{name}: tips asymmetric");

            // Each quad holds exactly one original (the long-axis vertex)
            // and its tip is the matching X±.
            let quads = faces.iter().filter(|f| f.len() == 4).collect::<Vec<_>>();
            assert_eq!(quads.len(), 2, "{name}: quad count");
            for q in &quads {
                let q_orig = [e, n, w, s]
                    .iter()
                    .filter(|v| contains_pt(q, v, tol))
                    .count();
                assert_eq!(q_orig, 1, "{name}: quad original-vertex count");
                let tip = q
                    .iter()
                    .copied()
                    .find(|fv| {
                        ![e, n, w, s].iter().any(|&v| (*fv - v).length() <= tol)
                            && !mids.iter().any(|&m| (*fv - m).length() <= tol)
                    })
                    .expect("quad tip");
                assert!(tip.y.abs() <= 1e-9, "{name}: quad tip off-axis");
                assert!(
                    (tip.x - x).abs() <= 1e-9 || (tip.x + x).abs() <= 1e-9,
                    "{name}: quad tip x={} not ±{}",
                    tip.x,
                    x
                );
            }
        }
    }

    /// The transform is affine-equivariant up to a uniform scale: scaling
    /// every rhomb vertex by k scales every output face vertex by k.
    #[test]
    fn transform_scales_uniformly() {
        let a = cot(36.0);
        let b = 1.0;
        let base = transform_tile(&rhomb(a, b)).0;
        for k in [0.5f64, 1.0, 3.7] {
            let scaled = transform_tile(&rhomb(a, b).iter().map(|p| *p * k).collect::<Vec<_>>()).0;
            assert_eq!(scaled.len(), base.len(), "face count scaled");
            for (f, g) in base.iter().zip(scaled.iter()) {
                assert_eq!(f.len(), g.len(), "face vertex count scaled");
                for (p, q) in f.iter().zip(g.iter()) {
                    let d = (*p * k - *q).length();
                    assert!(
                        d <= 1e-8 * k.max(1.0),
                        "scale {k}: point drift {d}"
                    );
                }
            }
        }
    }

    /// The per-triangle face-structure pin: the substrate's boundary
    /// Robinson triangles are NOT transformed away — the engine's rule-2
    /// bisector map acts on them too. Two chiralities, two behaviors:
    ///   * A-triangle (36-72-72, acute): circumcenter in-tile → 3 faces
    ///     {4,4,4}, intersections=3, clusters=1, clustered=true, all
    ///     faces are quads [V_i, M_i, O, M_{i+1}] sharing the
    ///     circumcenter O; R = s/(2 sin 72°) for legs s.
    ///   * O-triangle (36-36-108, obtuse): circumcenter outside → 4
    ///     faces {3,3,4,4}, intersections=0, clusters=0, clustered=false,
    ///     2 base caps + 2 apex quads, caps' base exits are the
    ///     golden-section points (|A − E1| = base/φ²).
    /// Both have exact area closure.
    #[test]
    fn unit_triangle_face_structure() {
        let phi = (1.0 + 5.0f64.sqrt()) / 2.0;
        let tol = 1e-9;

        // ---- A-triangle: legs 1, base 1/phi, apex (36 deg) at (0, cos 18 deg).
        let a_tri = vec![
            Vec2::new(-0.5 / phi, 0.0),
            Vec2::new(0.0, 18.0f64.to_radians().cos()),
            Vec2::new(0.5 / phi, 0.0),
        ];
        let (faces, report) = transform_tile(&a_tri);
        assert_eq!(report.rule, Rule::Bisectors, "A: rule");
        assert_eq!(report.n, 3, "A: n");
        assert_eq!(report.faces, 3, "A: face count");
        let mut lens: Vec<usize> = faces.iter().map(|f| f.len()).collect();
        lens.sort();
        assert_eq!(lens, [4, 4, 4], "A: face-vertex multiset");
        assert!(
            (report.area_sum - report.tile_area).abs() <= tol * report.tile_area,
            "A: area closure"
        );
        assert_eq!(report.intersections, 3, "A: intersections");
        assert_eq!(report.clusters, 1, "A: clusters");
        assert!(report.clustered, "A: clustered");
        // All face vertices are in {3 originals, 3 midpoints, O}; each
        // quad holds exactly 1 original, 2 midpoints, 1 O (the shared
        // circumcenter), equidistant from all 3 originals at R = 1/(2 sin72).
        let a_mids = [
            (a_tri[0] + a_tri[1]) / 2.0,
            (a_tri[1] + a_tri[2]) / 2.0,
            (a_tri[2] + a_tri[0]) / 2.0,
        ];
        let mut a_o: Option<Vec2> = None;
        for f in &faces {
            assert_eq!(f.len(), 4, "A: face is a quad");
            let n_orig = a_tri.iter().filter(|v| contains_pt(f, v, tol)).count();
            assert_eq!(n_orig, 1, "A: quad holds exactly one original");
            let n_mids = a_mids.iter().filter(|m| contains_pt(f, m, tol)).count();
            assert_eq!(n_mids, 2, "A: quad holds exactly two midpoints");
            let o = f
                .iter()
                .copied()
                .find(|fv| {
                    !a_tri.iter().any(|&v| (*fv - v).length() <= tol)
                        && !a_mids.iter().any(|&m| (*fv - m).length() <= tol)
                })
                .expect("A: a quad vertex that is neither original nor midpoint");
            match a_o {
                Some(prev) => {
                    assert!(
                        (prev - o).length() <= 1e-7,
                        "A: circumcenter not shared across quads"
                    )
                }
                None => a_o = Some(o),
            }
        }
        let o = a_o.expect("A: no circumcenter found");
        let r_expect = 1.0 / (2.0 * 72.0f64.to_radians().sin());
        for v in &a_tri {
            let d = (*v - o).length();
            assert!(
                (d - r_expect).abs() <= 1e-7,
                "A: circumradius {d} != 1/(2 sin 72°) = {r_expect}"
            );
        }

        // ---- O-triangle: legs 1, base phi, apex (108 deg) at (0, sin 36 deg).
        let o_tri = vec![
            Vec2::new(-0.5 * phi, 0.0),
            Vec2::new(0.0, 36.0f64.to_radians().sin()),
            Vec2::new(0.5 * phi, 0.0),
        ];
        let (faces, report) = transform_tile(&o_tri);
        assert_eq!(report.rule, Rule::Bisectors, "O: rule");
        assert_eq!(report.n, 3, "O: n");
        assert_eq!(report.faces, 4, "O: face count");
        let mut lens: Vec<usize> = faces.iter().map(|f| f.len()).collect();
        lens.sort();
        assert_eq!(lens, [3, 3, 4, 4], "O: face-vertex multiset");
        assert!(
            (report.area_sum - report.tile_area).abs() <= tol * report.tile_area,
            "O: area closure"
        );
        assert_eq!(report.intersections, 0, "O: intersections");
        assert_eq!(report.clusters, 0, "O: clusters");
        assert!(!report.clustered, "O: clustered");
        let (oa, apex, oc) = (o_tri[0], o_tri[1], o_tri[2]);
        let m_base = (oa + oc) / 2.0;
        let base_len = (oc - oa).length();
        // Two 3-gon caps, each holding exactly one base original and NOT
        // the apex; two 4-gon apex quads, each holding the apex AND the
        // base midpoint M_AC (they share the axis edge [M_AC, apex]).
        let caps = faces.iter().filter(|f| f.len() == 3).collect::<Vec<_>>();
        assert_eq!(caps.len(), 2, "O: cap count");
        for cap in &caps {
            let base_origs = [oa, oc].iter().filter(|v| contains_pt(cap, v, tol)).count();
            assert_eq!(base_origs, 1, "O: cap holds exactly one base original");
            assert!(!contains_pt(cap, &apex, tol), "O: cap must not hold the apex");
        }
        let quads = faces.iter().filter(|f| f.len() == 4).collect::<Vec<_>>();
        assert_eq!(quads.len(), 2, "O: apex-quad count");
        for q in &quads {
            assert!(contains_pt(q, &apex, tol), "O: apex quad must hold the apex");
            assert!(
                contains_pt(q, &m_base, tol),
                "O: apex quad must hold the base midpoint"
            );
        }
        // Golden-section exit: for the cap at corner A, the cap's vertex
        // on the base line that is not A is E1 with |A − E1| = base/φ²
        // (derived: the leg bisector through M_AB exits the base at the
        // golden section; base split s/φ : s). Same for corner C.
        let dir = oc - oa;
        let dir_len = dir.length();
        let on_base = |p: &Vec2| {
            let w = *p - oa;
            (w.x * dir.y - w.y * dir.x).abs() <= 1e-9 * dir_len
        };
        for cap in &caps {
            let corner = if contains_pt(cap, &oa, tol) { oa } else { oc };
            let exit = cap
                .iter()
                .copied()
                .filter(|p| on_base(p) && (*p - corner).length() > tol)
                .next()
                .expect("O: cap exit on the base line");
            let d = (exit - corner).length();
            let expect = base_len / (phi * phi);
            assert!(
                (d - expect).abs() <= 1e-7,
                "O: golden-section exit |corner − E| {d} != base/φ² {expect}"
            );
        }
    }

    /// The card's output is the *exact* union of the per-substrate-tile
    /// transforms, modulo AABB-region culling: every (substrate tile,
    /// face) pair appears exactly once, never twice, and no orphan face
    /// is emitted. (Rhombs yield 3 faces, A-triangles 3, O-triangles 4 —
    /// the face count is not pinned here, only the bijection.)
    #[test]
    fn output_is_the_exact_union_of_per_substrate_transforms() {
        let t = RosetteTransformPenroseTiling;
        let mut params = ParamSet::default_for(t.params());
        params.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        let region = BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0));
        let sub = PenroseTiling.generate(&params, &Query { region });
        assert!(sub.message.is_none(), "substrate: {:?}", sub.message);
        let res = t.generate(&params, &Query { region });
        assert!(res.message.is_none(), "card: {:?}", res.message);
        assert!(!res.tiles.is_empty(), "no tiles emitted");

        // Key an output tile by its rounded vertex list. The engine's
        // faces are canonical (snapped, CCW, min-vertex first), so the
        // ordered list is a stable identity; the card and this re-derivation
        // call the same `transform_tile`, so identical inputs round
        // identically.
        fn key(face: &[Vec2]) -> Vec<(i64, i64)> {
            const Q: i64 = 1_000_000_000;
            face.iter()
                .map(|p| ((p.x * Q as f64).round() as i64, (p.y * Q as f64).round() as i64))
                .collect()
        }
        let mut out_counts: BTreeMap<Vec<(i64, i64)>, usize> = BTreeMap::new();
        for tile in &res.tiles {
            *out_counts.entry(key(&tile.poly.pts)).or_insert(0) += 1;
        }
        let mut exp_counts: BTreeMap<Vec<(i64, i64)>, usize> = BTreeMap::new();
        // Every (substrate tile, face) pair must appear exactly once,
        // unless its AABB was culled (does not intersect the region).
        for (i, s) in sub.tiles.iter().enumerate() {
            let (faces, _rep) = transform_tile(&s.poly.pts);
            assert!(
                (3..=4).contains(&faces.len()),
                "substrate tile {i}: expected 3 or 4 faces, got {}",
                faces.len()
            );
            for f in &faces {
                // Key the expected face through the SAME from_slice the card
                // uses, so the rounded vertex identity matches the emitted
                // tile exactly.
                let fp = Polygon::from_slice(f);
                let k = key(&fp.pts);
                let culled = !fp.aabb().intersects(region);
                if culled {
                    assert!(
                        !out_counts.contains_key(&k),
                        "substrate tile {i}: culled face present in output"
                    );
                } else {
                    *exp_counts.entry(k).or_insert(0) += 1;
                }
            }
        }
        // Exact multiset equality: no missing face, no orphan output tile,
        // no duplicated key.
        assert_eq!(
            out_counts, exp_counts,
            "output tile multiset != expected (substrate, face) multiset"
        );
    }

    /// Delegation + inheritance on interior rhombi: every fully-interior
    /// substrate *rhombus* yields exactly 3 faces with proto multiset
    /// {2,2,3} (vertex quads hold one original vertex, the octagon two),
    /// seeds inherited from the substrate proto (0 thick / 1 thin) and
    /// levels inherited from the substrate depth.
    #[test]
    fn interior_rhombs_carry_inherited_proto_seed_level() {
        let t = RosetteTransformPenroseTiling;
        let mut params = ParamSet::default_for(t.params());
        params.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        let region = BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0));
        let sub = PenroseTiling.generate(&params, &Query { region });
        assert!(sub.message.is_none(), "substrate: {:?}", sub.message);
        let res = t.generate(&params, &Query { region });
        assert!(res.message.is_none(), "card: {:?}", res.message);

        let margin = 1e-3;
        let interior: Vec<usize> = sub
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, s)| {
                s.poly.pts.len() == 4
                    && {
                        let a = s.poly.aabb();
                        a.min.x >= region.min.x + margin
                            && a.max.x <= region.max.x - margin
                            && a.min.y >= region.min.y + margin
                            && a.max.y <= region.max.y - margin
                    }
            })
            .map(|(i, _)| i)
            .collect();
        assert!(
            interior.len() > 50,
            "too few interior rhombs to exercise: {}",
            interior.len()
        );

        // Index output tiles by their (rounded) face identity and count
        // how many sit inside each interior rhomb.
        fn key(face: &[Vec2]) -> Vec<(i64, i64)> {
            const Q: i64 = 1_000_000_000;
            face.iter()
                .map(|p| ((p.x * Q as f64).round() as i64, (p.y * Q as f64).round() as i64))
                .collect()
        }
        let by_key: BTreeMap<Vec<(i64, i64)>, &Tile> = res
            .tiles
            .iter()
            .map(|tile| (key(&tile.poly.pts), tile))
            .collect();
        assert_eq!(by_key.len(), res.tiles.len(), "duplicate face identities");

        let mut thick_seen = 0usize;
        let mut thin_seen = 0usize;
        for i in interior {
            let s = &sub.tiles[i];
            let (faces, _rep) = transform_tile(&s.poly.pts);
            assert_eq!(faces.len(), 3, "rhomb {i}: not 3 faces");
            let mut protos = Vec::new();
            for f in &faces {
                let tile = by_key
                    .get(&key(f))
                    .unwrap_or_else(|| panic!("rhomb {i}: interior face missing from output"));
                assert_eq!(tile.seed, s.seed, "rhomb {i}: seed not inherited");
                assert_eq!(tile.level, s.level, "rhomb {i}: level not inherited");
                assert_eq!(tile.family, FamilyTag::None, "rhomb {i}: family tag");
                assert!(!tile.reflected, "rhomb {i}: reflected flag");
                protos.push(tile.proto);
            }
            let mut v = protos;
            v.sort();
            assert_eq!(v, [2, 2, 3], "rhomb {i}: proto multiset {v:?}");
            if s.seed == 0 {
                thick_seen += 1;
            } else {
                thin_seen += 1;
            }
        }
        assert!(
            thick_seen > 0 && thin_seen > 0,
            "expected both thick and thin substrate rhombs: thick={thick_seen} thin={thin_seen}"
        );
    }

    /// The standard coverage / determinism battery on this card.
    #[test]
    fn covers_region_and_deterministic() {
        let t = RosetteTransformPenroseTiling;
        let mut params = ParamSet::default_for(t.params());
        params.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        for (cx, cy, w, h) in [
            (0.0f64, 0.0, 15.0, 15.0),
            (47.3, -91.2, 20.0, 20.0),
        ] {
            let region = BBox::new(Vec2::new(cx - w, cy - h), Vec2::new(cx + w, cy + h));
            crate::tests::check_coverage(&t, "rosette-transform-penrose", &params, region);
            crate::tests::check_deterministic(&t, "rosette-transform-penrose", &params, region);
        }
    }

    /// Face-graph census on the transformed patch at a fixed small
    /// region: the patch is NOT conformal (rhombus <-> triangle seams
    /// carry T-junctions from subdivision-point disagreement), so this
    /// pins the honest census rather than asserting conformality:
    /// no degree-1 vertices, min degree >= 2, handshake sum(deg)=2*E,
    /// the exact degree histogram, and the exact T-junction count
    /// (vertex strictly in another face edge's interior) + degree-3
    /// count. Mechanism: a rhombus subdivides each edge at its midpoint,
    /// while an O-triangle subdivides its base at {E1, M, E2}; when an
    /// O-tri base (phi*s) spans a rhomb edge (s) plus an s/phi neighbor
    /// edge, with the shared vertex exactly at the golden split, the
    /// subdivision points disagree and T-junctions appear. Pinned at
    /// region [-6,6]^2, scale 1.0 (a region small enough to keep the
    /// O(V*E) T-junction sweep fast, large enough to contain both
    /// rhombi and boundary triangles in force).
    #[test]
    fn face_graph_census() {
        let t = RosetteTransformPenroseTiling;
        let mut params = ParamSet::default_for(t.params());
        params.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        let region = BBox::new(Vec2::new(-6.0, -6.0), Vec2::new(6.0, 6.0));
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
        let mut sum_deg: usize = 0;
        for &d in deg.values() {
            *hist.entry(d).or_insert(0) += 1;
            sum_deg += d;
        }
        let n1 = hist.get(&1).copied().unwrap_or(0);
        let min_deg = deg.values().copied().min().unwrap_or(0);
        let n3 = hist.get(&3).copied().unwrap_or(0);
        // True T-junction sweep: a vertex that lies strictly in the
        // interior of another face edge (not an endpoint of it).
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
        assert_eq!(n1, 0, "degree-1 vertices: {n1}");
        assert!(min_deg >= 2, "min vertex degree {min_deg} < 2");
        assert_eq!(sum_deg, 2 * edges.len(), "handshake sum(deg)={sum_deg} != 2*E={}", 2 * edges.len());
        // Pinned census ([-6,6]^2, scale 1.0).
        assert_eq!(res.tiles.len(), 1584, "card tile count");
        assert_eq!(verts.len(), 2171, "vertex count");
        assert_eq!(edges.len(), 4034, "edge count");
        let expect_hist: BTreeMap<usize, usize> = [
            (2, 419), (3, 785), (4, 643), (5, 34), (6, 153),
            (7, 14), (8, 39), (9, 50), (10, 19), (11, 15),
        ].into_iter().collect();
        assert_eq!(hist, expect_hist, "degree histogram");
        assert_eq!(tj, 572, "T-junction count");
        assert_eq!(n3, 785, "degree-3 vertex count");
        // Document the non-conformality honestly: T-junctions > 0 is an
        // expected property (rhombus <-> triangle seams), not a defect.
        assert!(tj > 0, "expected T-junctions (non-conformal patch)");
    }

    /// The strapwork gate at the census contact angle (60 deg): the
    /// transformed patch is non-Eulerian at a generic angle — the
    /// rhombus <-> triangle seams leave odd-degree vertices and open
    /// wall ends — so Fill and Interlace refuse with their documented
    /// preconditions while Outline passes. Pinned from the observed
    /// engine messages; only the message substrings are pinned (the
    /// odd-degree/open-end counts are engine-internal and vary with the
    /// engine, so they are NOT pinned).
    #[test]
    fn strapwork_gate() {
        use tess_core::strapwork::{plan_decoration, walls, Decoration};
        let t = RosetteTransformPenroseTiling;
        let mut params = ParamSet::default_for(t.params());
        params.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
        let res = t.generate(&params, &Query { region });
        assert!(res.message.is_none(), "card: {:?}", res.message);
        let wv = walls(&res.tiles, 60.0);
        assert!(!wv.is_empty(), "no walls produced");
        let pr = region.padding(-1e-9);
        let outline = plan_decoration(&wv, 0.1, Decoration::Outline, &pr);
        assert!(outline.is_ok(), "Outline should pass at 60 deg: {outline:?}");
        let fill = plan_decoration(&wv, 0.1, Decoration::Fill, &pr);
        let fill_err = fill
            .err()
            .expect("Fill should fail on the non-Eulerian wall map");
        assert!(
            fill_err.to_string().contains("odd-degree"),
            "Fill: unexpected precondition message: {fill_err}"
        );
        let interlace = plan_decoration(&wv, 0.1, Decoration::Interlace, &pr);
        let interlace_err = interlace
            .err()
            .expect("Interlace should fail on the open strands");
        assert!(
            interlace_err.to_string().contains("open wall end(s)"),
            "Interlace: unexpected precondition message: {interlace_err}"
        );
    }

}
