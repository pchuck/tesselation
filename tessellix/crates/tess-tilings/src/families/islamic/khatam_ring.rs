//! Khatam-ring medallion composition on the truncated-square net
//! (24d instance 2) — unit-edge khatam octagon medallions (the M53
//! record hull) at the octagon sites of the 4.8.8 net, each ringed by
//! four edge-sharing medallion neighbours, the interstices filled
//! edge-to-edge by the 45°-rotated unit squares at the square sites —
//! expressed as a [`LatticeTiling`] data table.
//!
//! # The composition
//!
//! On the truncated-square (4.8.8) net with lattice constant
//! `A = 1 + √2` (square lattice `a1 = (A, 0)`, `a2 = (0, A)`):
//!
//! * **khatam octagon** (seed 0) — the unit-edge axis-aligned regular
//!   octagon (the [khatam_m53](crate::medallion::khatam_m53) record
//!   hull, translated by `(√2/2, 0)` into the substrate frame) at every
//!   octagon site `((2i+1)A/2, (2j+1)A/2)`. Its eight contacts are the
//!   edge midpoints and its figure is the `{8/2}` chord star
//!   (contact `i` → contact `i+2`), which rides the medallion layer
//!   ([`medallion_extra_walls`]), not the tile set.
//! * **interstice square** (seed 1) — the 45°-rotated unit square
//!   (vertices at `c ± √2/2` on the axes through the centre) at every
//!   square site `(iA, jA)`: the complementary fill class of the net.
//!
//! The configuration is uniquely determined by the net itself, and the
//! three ring readings all derive from it exactly:
//!
//! 1. the four axial neighbours of each medallion share a full unit
//!    edge (the axis-aligned octagon edges) — an orthogonal ring of
//!    four medallions around each;
//! 2. the `{8/2}` figure is two interlaced square rings of chords (the
//!    axial-contact square and the diagonal-contact square), each side
//!    the chord length `√(3/2 + √2)`;
//! 3. the 16 exit rays (both chord continuations at every contact)
//!    land on network contact midpoints with first-landing multiset
//!    `{√2 − 1 : 8, 1 : 8}` — the M53 path-(a) absorption certificate,
//!    re-derived on this substrate in the battery below — and the eight
//!    `t = √2 − 1` landings form a single D4 orbit (a ring of 8 points
//!    at radius² `7/4 + √2` — see the battery) around the medallion.
//!
//! Per lattice cell: 1 octagon + 1 square = 2 tiles, with areas
//! `(2 + 2√2) + 1 = 3 + 2√2 = |det(a1, a2)|` exactly over Q(√2). The
//! vertex figure is the single 4.8.8 orbit `{90, 135, 135}` (V = 4,
//! E = 6, F = 2 per cell, Euler `4 − 6 + 2 = 0`). The wallpaper group
//! is **p4m** (square lattice; the probe battery confirms rot90 at a
//! square site and the axis mirrors fix the tile set, and rejects
//! rot45, rot60 and the 15° mirror by exact sublattice incommensur-
//! ability).
//!
//! # Fill reading (24d premise check, NOT APPLICABLE)
//!
//! The 24b boundary-matched inference engine
//! ([crate::medallion::infer]) does NOT apply to this composition's
//! interstice boundaries — verdict **NOT APPLICABLE**, derived exactly
//! (no engine run needed):
//!
//! 1. **Field incommensurability (decisive).** The whole composition
//!    lives in Q(√2); the engine's exact arithmetic is ℤ[√3] (its
//!    candidate tiles have edges at multiples of 30°, world points
//!    `(P + Q√3)/2`). √2 is not representable as `p + q√3` with
//!    integers `p, q` (squaring forces `pq = 0`, then `p² = 2` or
//!    `3q² = 2` — neither has an integer solution), so the engine's
//!    field cannot consume a Q(√2) hole at any scale.
//! 2. **Record mismatch.** The engine's input contract is pinned to
//!    the M158 12-fold record tables; this composition's medallion
//!    class is the M53 8-fold octagon record.
//! 3. **Honest corner note.** The interstice (square) corners are 90°,
//!    which IS in the engine's corner alphabet `{30, 60, 90, 150}` —
//!    unlike M172 (75° corners), the corner test alone does NOT
//!    exclude; the negative verdict rests on legs 1 and 2. The
//!    interstice edge directions `{45°, 135°}` are in any case
//!    disjoint from the engine's `{0, 30, 60, 90, 120, 150}`° pencil.
//!
//! The fill reading is therefore the derived edge-to-edge fill: the
//! square class IS the interstice fill (no inferred secondary), 0
//! seams. Card 'Fill reading' section:
//! `docs/tilings/khatam-ring-4-8-8.md`.
//!
//! # Verification
//!
//! Verified exactly before porting (Python, stdlib,
//! `.scratch/24d-khatam-ring/battery.py`) over a ±3×±3 lattice patch
//! (98 tiles): Σ cell areas `= |det(a1, a2)|` exactly (doubled:
//! `(4+4√2) + 2 = 2·(3+2√2)`); 253 interior edges shared by exactly 2
//! tiles, 82 boundary edges by 1, none by more (exact integer-tuple
//! keys AND the 6-digit float keys agree); 0 T-junctions; every tile
//! corner angle exactly 90° or 135°, the 156 interior vertices all in
//! the single figure `{90, 135, 135}` (valence 3); an irrational-
//! offset fine grid (offset `√2/101` in both coordinates, spacing
//! 1/32, disk r = 2: 12878 points) covered exactly once, 0 uncovered,
//! 0 double (no grid point lies on a tile boundary — exact symbolic
//! argument); the khatam landing certificate re-derived on this
//! substrate (`{√2 − 1 : 8, 1 : 8}`, 0 fails, 335 substrate midpoints
//! at patch 3 — the M53 record values); the `{8/2}` anatomy: 8 chord-
//! chord crossings, each chord crossed exactly twice, 17 interior
//! faces (1 central octagon + 16 straps). The in-cell Rust battery
//! re-pins in the exact field: the area identity, the edge parity /
//! no-T-junction census, the single `{90, 135, 135}` vertex orbit, the
//! chord invariants (length² `3/2 + √2`, cos² = 1/2 on the emitted
//! tiles), the record identity against
//! [khatam_m53](crate::medallion::khatam_m53) (hull congruence at
//! exact tuples, `landings(3) == (8, 8, 0)`, 335 substrate
//! midpoints) and the p4m probe battery; the fine-grid and the
//! `{8/2}` crossing anatomy stay Python-battery evidence (cited
//! above).

use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// √2 as f64 (bit-exact; the crate precedent is `hankin_4_8_8.rs` —
/// `core::f64::consts::SQRT_2`, not a decimal literal).
const S2: f64 = core::f64::consts::SQRT_2;

/// An exact cell coordinate `(p + r√2, q + s√2) / 4` as a float point.
/// Every vertex of the cell is written at this common denominator, so
/// every shared vertex is emitted by bit-identical arithmetic from the
/// same integer tuple (1 and √2 are independent over ℚ, so the /4
/// representation of a point is unique).
fn p4(v: (i32, i32, i32, i32)) -> Vec2 {
    Vec2::new(
        (v.0 as f64 + v.1 as f64 * S2) / 4.0,
        (v.2 as f64 + v.3 as f64 * S2) / 4.0,
    )
}

/// Exact tuple sum (closed in the /4 lattice; test-only).
#[cfg(test)]
fn tup_add(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3)
}

/// Exact rotation by +90° about the origin: `(x, y) → (−y, x)`. Integer
/// on the /4 lattice (test-only).
#[cfg(test)]
fn tup_rot90(v: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    (-v.2, -v.3, v.0, v.1)
}

/// Exact reflection in the x-axis: `(x, y) → (x, −y)` (test-only).
#[cfg(test)]
fn tup_mirror_x(v: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    (v.0, v.1, -v.2, -v.3)
}

/// Lattice vector `i·a1 + j·a2` as a /4 tuple (test-only):
/// `(iA, jA) = ((4i + 4i√2)/4, (4j + 4j√2)/4)`.
#[cfg(test)]
fn tup_lat(i: i32, j: i32) -> (i32, i32, i32, i32) {
    (4 * i, 4 * i, 4 * j, 4 * j)
}

/// Khatam octagon cell: the unit-edge axis-aligned regular octagon
/// centred at `(A/2, A/2) = ((2+2√2)/4, (2+2√2)/4)`, CCW in the M53
/// substrate walk order (`(g, h), (−g, h), (−h, g), …` with
/// `g = 1/2`, `h = (1+√2)/2`). Vertices `(a + b√2, c + d√2)/4`:
const OCT: [(i32, i32, i32, i32); 8] = [
    (4, 2, 4, 4),  // c + (g, h)   = ((4+2√2)/4, (4+4√2)/4)
    (0, 2, 4, 4),  // c + (−g, h)
    (0, 0, 4, 2),  // c + (−h, g)
    (0, 0, 0, 2),  // c + (−h, −g)
    (0, 2, 0, 0),  // c + (−g, −h)
    (4, 2, 0, 0),  // c + (g, −h)
    (4, 4, 0, 2),  // c + (h, −g)
    (4, 4, 4, 2),  // c + (h, g)
];

/// Interstice square cell: the 45°-rotated unit square centred at the
/// origin (vertices at `c ± √2/2` on the axes — the half-diagonal of a
/// unit square is √2/2), CCW from the east vertex — the M53
/// `square45` substrate placement.
const SQ: [(i32, i32, i32, i32); 4] = [
    (0, 2, 0, 0),   // east  (√2/2, 0)
    (0, 0, 0, 2),   // north (0, √2/2)
    (0, -2, 0, 0),  // west
    (0, 0, 0, -2),  // south
];

fn poly(pts: &[(i32, i32, i32, i32)]) -> Polygon {
    let v: Vec<Vec2> = pts.iter().copied().map(p4).collect();
    Polygon::from_slice(&v)
}

/// Khatam-ring composition (4.8.8) — khatam octagon medallions at the
/// octagon sites of the truncated-square net, each ringed by four
/// edge-sharing neighbours, the interstices filled edge-to-edge by the
/// 45°-rotated unit squares (p4m, square lattice).
pub fn khatam_ring() -> LatticeTiling {
    let cells = vec![
        Cell {
            poly: poly(&OCT),
            seed: 0,
        },
        Cell {
            poly: poly(&SQ),
            seed: 1,
        },
    ];

    LatticeTiling {
        id: "khatam-ring-4-8-8",
        name: "Khatam Ring Composition (4.8.8)",
        description: "Composition-family medallion cell on the truncated-square (4.8.8) net (24d instance 2): unit-edge khatam octagon medallions (the M53 record hull, translated (sqrt2/2, 0) into the substrate frame) at the octagon sites ((2i+1)A/2, (2j+1)A/2), A = 1+sqrt(2), each ringed by four edge-sharing medallion neighbours, the interstices filled edge-to-edge by the 45-degree-rotated unit squares at the square sites (iA, jA); the {8/2} chord figure rides the medallion layer. 2 tiles per cell summing to (2+2sqrt2) + 1 = 3+2sqrt2 = |det| exactly over Q(sqrt2); single vertex orbit {90,135,135}; p4m (rot90 + mirrors accepted, rot45/rot60 rejected by exact sublattice incommensurability); the 24b hole-inference reading is NOT APPLICABLE (Q(sqrt2) vs the engine's Z[sqrt3] field — card 'Fill reading').",
        lattice: [p4((4, 4, 0, 0)), p4((0, 0, 4, 4))],
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P4m,
        lattice_kind: LatticeKind::Square,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// Medallion third-layer segments for the strapwork fusion (design doc
/// `docs/medallion-third-layer-design.md` §4/§5): the record geometry
/// of the khatam octagon medallion class, derived from the **emitted**
/// tile polygons so the similarity parameters (scale / rotation) carry
/// the layer along with the faces.
///
/// * seed 0 (khatam octagon): the `{8/2}` chords `m_j → m_{j+2}`
///   between edge midpoints — the [khatam_m53](crate::medallion::
///   khatam_m53) figure (contact angle 45°, chord length²
///   `3/2 + √2`). The interstice squares (seed 1) carry no declared
///   figure: they ARE the edge-to-edge fill of the net, so the row
///   declares no interstitial secondary.
///
/// Pure and ordered (tile order → chord order; the fused-map dedup
/// makes the final output permutation-independent, design §7 A5).
pub fn medallion_extra_walls(tiles: &[tess_core::tiling::Tile]) -> Vec<tess_core::strapwork::Wall> {
    let mut out = Vec::new();
    for t in tiles {
        let q = &t.poly.pts;
        if t.seed == 0 && q.len() == 8 {
            let m: Vec<Vec2> = (0..8)
                .map(|j| (q[j] + q[(j + 1) % 8]) * 0.5)
                .collect();
            for j in 0..8 {
                out.push(tess_core::strapwork::Wall {
                    a: m[j],
                    b: m[(j + 2) % 8],
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::medallion::khatam_m53::{self, HULL_TBL};
    use crate::medallion::{area2, cross, dot, midpoint, norm2, vsub, Qp, Zq};
    use crate::tests::{check_covers, check_det, check_rotated};
    use std::cmp::Ordering;
    use std::collections::{BTreeMap, BTreeSet};
    use tess_core::geometry::BBox;
    use tess_core::tiling::{Query, Tiling};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    // --- the same table in the exact field --------------------------------

    /// Exact lift of a /4 table tuple into Q(√2) (`Zq` discriminant 2).
    fn qe64(v: (i64, i64, i64, i64)) -> Qp {
        (
            Zq::new(v.0, v.1, 2, 4),
            Zq::new(v.2, v.3, 2, 4),
        )
    }

    fn qe(v: (i32, i32, i32, i32)) -> Qp {
        qe64((v.0 as i64, v.1 as i64, v.2 as i64, v.3 as i64))
    }

    fn oct_q() -> Vec<Qp> {
        OCT.iter().copied().map(qe).collect()
    }

    fn sq_q() -> Vec<Qp> {
        SQ.iter().copied().map(qe).collect()
    }

    /// Canonical key of an exact point (equality across the table).
    fn keyp(p: Qp) -> (i64, i64, i64, i64, i64, i64, i64, i64) {
        (p.0.a, p.0.b, p.0.d, p.0.den, p.1.a, p.1.b, p.1.d, p.1.den)
    }

    /// The lattice patch: every tile of cells translated by
    /// `i·a1 + j·a2`, `i, j ∈ [−patch, patch]`, as (seed, exact poly).
    fn patch(patch: i32) -> Vec<(u32, Vec<Qp>)> {
        let mut out = Vec::new();
        for i in -patch..=patch {
            for j in -patch..=patch {
                let lat = tup_lat(i, j);
                let mut oct: Vec<Qp> = OCT.iter().copied().map(qe).collect();
                let mut sq: Vec<Qp> = SQ.iter().copied().map(qe).collect();
                for v in oct.iter_mut() {
                    *v = (
                        v.0.add(Zq::new(lat.0 as i64, lat.1 as i64, 2, 4)),
                        v.1.add(Zq::new(lat.2 as i64, lat.3 as i64, 2, 4)),
                    );
                }
                for v in sq.iter_mut() {
                    *v = (
                        v.0.add(Zq::new(lat.0 as i64, lat.1 as i64, 2, 4)),
                        v.1.add(Zq::new(lat.2 as i64, lat.3 as i64, 2, 4)),
                    );
                }
                out.push((0, oct));
                out.push((1, sq));
            }
        }
        out
    }

    // --- the standard trio -------------------------------------------------

    #[test]
    fn khatam_ring_covers_region() {
        check_covers(
            &khatam_ring(),
            "khatam-ring-4-8-8",
            BBox::new(v2(-2.5, -2.0), v2(4.0, 3.0)),
        );
    }

    #[test]
    fn khatam_ring_rotated_scaled() {
        check_rotated(
            &khatam_ring(),
            "khatam-ring-4-8-8(rot30,scale0.7)",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn khatam_ring_deterministic() {
        check_det(
            &khatam_ring(),
            "khatam-ring-4-8-8",
            BBox::new(v2(-2.0, -2.0), v2(3.0, 3.0)),
        );
    }

    // --- area identity (exact) ----------------------------------------------

    #[test]
    fn cell_area_identity_is_exact() {
        // Doubled areas (shoelace, CCW positive): octagon 4 + 4√2,
        // square 2; the sum is 2·|det(a1, a2)| = 2·(3 + 2√2) exactly.
        let oa = area2(&oct_q());
        let sa = area2(&sq_q());
        assert!(oa.eq_x(Zq::new(4, 4, 2, 1)), "octagon area2 = 4+4√2");
        assert!(sa.eq_x(Zq::whole(2, 2)), "square area2 = 2");
        let det2 = Zq::new(3, 2, 2, 1); // |det| = A² = 3 + 2√2
        let sum = oa.add(sa);
        assert!(sum.eq_x(det2.add(det2)), "Σ cell areas = |det| exact");
        // Unit edges on both classes (value 1 in Q(√2): whole(d=2, v=1)).
        let o = oct_q();
        let e = vsub(o[1], o[0]);
        assert!(norm2(e).eq_x(Zq::whole(2, 1)), "octagon edge² = 1");
        let s = sq_q();
        let e = vsub(s[1], s[0]);
        assert!(norm2(e).eq_x(Zq::whole(2, 1)), "square edge² = 1");
    }

    // --- patch partition (exact edge parity + no T-junctions) ----------------

    #[test]
    fn patch_partition_edge_parity_and_no_t_junctions() {
        let patch = patch(3);
        assert_eq!(patch.len(), 98, "49 octagons + 49 squares");

        // Exact integer-tuple edge keys (stronger than the 6-digit
        // float keys the Python battery cross-checks): every interior
        // edge is shared by exactly 2 tiles, boundary edges by 1.
        let mut counts: BTreeSet<((i64, i64, i64, i64), (i64, i64, i64, i64))> =
            BTreeSet::new();
        let mut hist: BTreeMap<
            ((i64, i64, i64, i64), (i64, i64, i64, i64)),
            usize,
        > = BTreeMap::new();
        for (_, poly) in &patch {
            let n = poly.len();
            for i in 0..n {
                let (a, b) = (poly[i], poly[(i + 1) % n]);
                let ka = (a.0.a, a.0.b, a.1.a, a.1.b);
                let kb = (b.0.a, b.0.b, b.1.a, b.1.b);
                // The tuples are canonical (Zq::new reduces), but sort
                // defensively for the key.
                let k = if ka <= kb { (ka, kb) } else { (kb, ka) };
                counts.insert(k);
                *hist.entry(k).or_insert(0) += 1;
            }
        }
        let two = hist.values().filter(|&&v| v == 2).count();
        let one = hist.values().filter(|&&v| v == 1).count();
        let bad = hist.values().filter(|&&v| v > 2).count();
        assert_eq!(bad, 0, "no edge shared by more than 2 tiles");
        assert_eq!((two, one), (253, 82), "interior/boundary edge census");
        assert_eq!(counts.len(), 335, "distinct edges = 335");

        // No T-junctions: no tile vertex lies strictly interior to
        // another tile's edge (exact collinearity + betweenness).
        // Vertices are deduped as exact Qp values keyed by keyp — the
        // raw (a, b) fields alone do NOT identify a point (the reduced
        // denominator varies across the patch: den ∈ {1, 2, 4}).
        let mut seen: BTreeSet<(i64, i64, i64, i64, i64, i64, i64, i64)> =
            BTreeSet::new();
        let mut verts: Vec<Qp> = Vec::new();
        for (_, poly) in &patch {
            for p in poly {
                if seen.insert(keyp(*p)) {
                    verts.push(*p);
                }
            }
        }
        let mut tj = 0;
        for (_, poly) in &patch {
            let n = poly.len();
            for i in 0..n {
                let (a, b) = (poly[i], poly[(i + 1) % n]);
                for &vp in &verts {
                    if keyp(vp) == keyp(a) || keyp(vp) == keyp(b) {
                        continue;
                    }
                    let d = vsub(b, a);
                    let e = vsub(vp, a);
                    if cross(d, e).sgn() != Ordering::Equal {
                        continue;
                    }
                    // Betweenness: dot(d, e) ≥ 0 and dot(d, d−e) ≥ 0.
                    if dot(d, e).sgn() != Ordering::Less
                        && dot(d, vsub(d, e)).sgn() != Ordering::Less
                    {
                        tj += 1;
                    }
                }
            }
        }
        assert_eq!(tj, 0, "no T-junctions");
    }

    // --- vertex figures (exact) ----------------------------------------------

    #[test]
    fn vertex_figure_single_orbit_4_8_8() {
        let patch = patch(3);

        // Incident tile corners per vertex.
        let mut inc: BTreeMap<(i64, i64, i64, i64), Vec<(Qp, Qp, Qp)>> =
            BTreeMap::new();
        for (_, poly) in &patch {
            let n = poly.len();
            for i in 0..n {
                let v = poly[i];
                inc.entry((v.0.a, v.0.b, v.1.a, v.1.b))
                    .or_default()
                    .push((poly[(i + n - 1) % n], v, poly[(i + 1) % n]));
            }
        }
        assert_eq!(inc.len(), 238, "patch vertex count");

        let mut valence3 = 0;
        let mut figures: BTreeSet<Vec<u32>> = BTreeSet::new();
        for (v, corners) in &inc {
            let _ = v;
            if corners.len() != 3 {
                continue; // patch-boundary vertex: incidence incomplete
            }
            valence3 += 1;
            let mut sig = Vec::new();
            for (p, at, q) in corners {
                let u = vsub(*p, *at);
                let w = vsub(*q, *at);
                let dt = dot(u, w);
                // 90° ⟺ cos = 0; 135° ⟺ obtuse (dot < 0) with
                // 2·cos² = 1 ⟺ 2·dot² = |u|²|w|².
                if dt.sgn() == Ordering::Equal {
                    sig.push(90);
                } else {
                    assert!(
                        dt.sgn() == Ordering::Less,
                        "corner angle is acute — not 90° or 135°"
                    );
                    let lhs = Zq::whole(2, 2).mul(dt.mul(dt));
                    let rhs = norm2(u).mul(norm2(w));
                    assert!(
                        lhs.eq_x(rhs),
                        "corner angle is not 90° or 135° (cos² not 0 or 1/2)"
                    );
                    sig.push(135);
                }
            }
            sig.sort_unstable();
            figures.insert(sig);
        }
        assert_eq!(valence3, 156, "interior valence-3 vertex count");
        assert_eq!(
            figures.into_iter().collect::<Vec<_>>(),
            vec![vec![90, 135, 135]],
            "single vertex figure orbit {{90, 135, 135}}"
        );
    }

    // --- wallpaper probe (p4m) ------------------------------------------------

    /// Sorted canonical vertex key of an exact polygon (set equality).
    fn poly_key(poly: &[(i32, i32, i32, i32)]) -> Vec<(i32, i32, i32, i32)> {
        let mut v: Vec<_> = poly.to_vec();
        v.sort_unstable();
        v
    }

    #[test]
    fn wallpaper_probe_p4m_accept_and_reject() {
        // The table-level probe: a symmetry of the configuration is a
        // permutation of the (seed, site) tile set that maps each tile
        // polygon onto a tile polygon of the set. The site maps below
        // are seed-dependent (the two seeds sit in different cosets of
        // the square site lattice A·ℤ²), so each probe runs on a window
        // closed under its own map.
        let cells: [(u32, &[(i32, i32, i32, i32)]); 2] = [(0, &OCT), (1, &SQ)];

        /// Tile table over the site window [i0..=i1] × [j0..=j1].
        fn table_for(
            cells: &[(u32, &[(i32, i32, i32, i32)])],
            i0: i32,
            i1: i32,
            j0: i32,
            j1: i32,
        ) -> BTreeSet<(u32, Vec<(i32, i32, i32, i32)>)> {
            let mut table = BTreeSet::new();
            for i in i0..=i1 {
                for j in j0..=j1 {
                    for &(seed, pts) in cells {
                        let t: Vec<_> =
                            pts.iter().map(|v| tup_add(*v, tup_lat(i, j))).collect();
                        table.insert((seed, t));
                    }
                }
            }
            table
        }

        /// Probe: every tile of `seed` over the window, its image under
        /// the tuple map `op`, must be a tile of `table` (same seed,
        /// same vertex set). Returns the tile count probed.
        fn probe_count(
            cells: &[(u32, &[(i32, i32, i32, i32)])],
            table: &BTreeSet<(u32, Vec<(i32, i32, i32, i32)>)>,
            i0: i32,
            i1: i32,
            j0: i32,
            j1: i32,
            op: fn((i32, i32, i32, i32)) -> (i32, i32, i32, i32),
            seed: u32,
            what: &str,
        ) -> usize {
            let mut ok = 0;
            for i in i0..=i1 {
                for j in j0..=j1 {
                    for &(s, pts) in cells {
                        if s != seed {
                            continue;
                        }
                        let img: Vec<_> = pts
                            .iter()
                            .map(|v| op(tup_add(*v, tup_lat(i, j))))
                            .collect();
                        let found = table
                            .iter()
                            .any(|(ts, t)| *ts == s && poly_key(t) == poly_key(&img));
                        assert!(
                            found,
                            "{what}: image of tile ({s}, {i}, {j}) missing from the window"
                        );
                        ok += 1;
                    }
                }
            }
            ok
        }

        // ACCEPT rot90 about the origin (a square site), per-seed
        // windows: square sites (i, j) → (−j, i) close on any
        // symmetric window ([−3, 3]², 49 tiles); octagon sites
        // (i, j) → (−j − 1, i) (the octagon coset offset (A/2, A/2)
        // shifts the index by one under the rotation) close on
        // [−4, 3]² (64 tiles) — never on a symmetric one. Both cell
        // shapes are rot90-invariant about their own centres, so every
        // image is a tile of its window.
        let t90sq = table_for(&cells, -3, 3, -3, 3);
        assert_eq!(
            probe_count(&cells, &t90sq, -3, 3, -3, 3, tup_rot90, 1, "rot90/sq"),
            49,
            "rot90: all 49 square tiles"
        );
        let t90oc = table_for(&cells, -4, 3, -4, 3);
        assert_eq!(
            probe_count(&cells, &t90oc, -4, 3, -4, 3, tup_rot90, 0, "rot90/oct"),
            64,
            "rot90: all 64 octagon tiles"
        );

        // ACCEPT the x-axis mirror (y → −y), per-seed windows: square
        // sites (i, j) → (i, −j) close on [−2, 2]²; octagon sites
        // (i, j) → (i, −j − 1) close on [−2, 2] × [−2, 1].
        let tm = table_for(&cells, -2, 2, -2, 2);
        assert_eq!(
            probe_count(&cells, &tm, -2, 2, -2, 2, tup_mirror_x, 1, "mirror/sq"),
            25,
            "mirror: all 25 square tiles"
        );
        let to = table_for(&cells, -2, 2, -2, 1);
        assert_eq!(
            probe_count(&cells, &to, -2, 2, -2, 1, tup_mirror_x, 0, "mirror/oct"),
            20,
            "mirror: all 20 octagon tiles"
        );

        // REJECT rot60: any symmetry's linear part must preserve the
        // site-difference lattice A·ℤ² (both seeds are cosets of it),
        // and rot60·ℤ² ≠ ℤ² — impossible about ANY centre. Origin-
        // centred demonstration: the image of the square site (A, 0)
        // is (A/2, A√3/2); y/A = √3/2 is not an integer.
        let a = 1.0 + S2;
        let j_img = (std::f64::consts::FRAC_PI_3).sin(); // sin 60° = √3/2
        assert!(
            (j_img - j_img.round()).abs() > 0.1,
            "rot60: square-site image y/A = {j_img} is not an integer"
        );

        // REJECT rot45 (same lattice argument; origin-centred
        // demonstration): the image of the octagon site (A/2, A/2) is
        // (0, A/√2); the octagon-site x-coordinates are the odd
        // multiples (2i+1)A/2, whose distance from 0 is at least A/2 —
        // census over i ∈ [−6, 5]: none lands within 0.5 of the image.
        let x_img = 0.0;
        let nearest = (0..=5)
            .flat_map(|i| [-1 - i, i])
            .map(|i| (x_img - (2 * i + 1) as f64 * a / 2.0).abs())
            .fold(f64::INFINITY, f64::min);
        assert!(
            nearest > 0.5,
            "rot45: octagon-site image x = {x_img} is not an odd multiple of A/2 (nearest {nearest})"
        );

        // REJECT the 15° mirror (same lattice argument: a mirror's
        // linear part is a reflection, and Refl(15°)·ℤ² ≠ ℤ²);
        // origin-centred demonstration: the image of the square site
        // (A, 0) in the 15° line is (A cos30°, A sin30°); x/A = √3/2
        // is not an integer.
        let i_img = (std::f64::consts::FRAC_PI_6).cos(); // cos 30° = √3/2
        assert!(
            (i_img - i_img.round()).abs() > 0.1,
            "mirror-15: square-site image x/A = {i_img} is not an integer"
        );
    }

    // --- record identity against M53 (exact) ----------------------------------

    #[test]
    fn record_identity_m53_hull_and_certificate() {
        // The cell octagon IS the M53 record hull translated by
        // (√2/2, 0) into the substrate frame: HULL_TBL is (a+b√2,
        // c+d√2)/2, so double each tuple into /4 and add (0, 2, 0, 0)/4.
        let mut want: BTreeSet<(i32, i32, i32, i32)> = BTreeSet::new();
        for (a, b, c, d) in HULL_TBL {
            want.insert(tup_add(
                (2 * a as i32, 2 * b as i32, 2 * c as i32, 2 * d as i32),
                (0, 2, 0, 0),
            ));
        }
        let got: BTreeSet<(i32, i32, i32, i32)> = OCT.iter().copied().collect();
        assert_eq!(got, want, "cell octagon == M53 hull + (√2/2, 0)");

        // The {8/2} figure invariants at the substrate placement, in
        // the exact field: chord length² = 3/2 + √2 and contact angle
        // cos² = 1/2 (45°) for every chord.
        let o = oct_q();
        let m: Vec<Qp> = (0..8)
            .map(|j| midpoint(o[j], o[(j + 1) % 8]))
            .collect();
        for i in 0..8 {
            let j = (i + 2) % 8;
            let d = vsub(m[j], m[i]);
            assert!(
                norm2(d).eq_x(Zq::new(3, 2, 2, 2)),
                "chord {i}: length² = 3/2 + √2"
            );
            let e = vsub(o[(i + 1) % 8], o[i]);
            let dt = dot(d, e);
            let lhs = Zq::whole(2, 2).mul(dt.mul(dt));
            let rhs = norm2(d).mul(norm2(e));
            assert!(lhs.eq_x(rhs), "chord {i}: cos² = 1/2 (45°)");
        }

        // The M53 absorption certificate on THIS substrate: patch-3
        // landings {√2−1 : 8, 1 : 8} with 0 failures and 335 network
        // midpoints (the record values, re-derived by the record's own
        // generators — the Python battery re-derives them independently
        // from the cell table).
        let (t_sqrt, t_one, fails) = khatam_m53::landings(3);
        assert_eq!((t_sqrt, t_one, fails), (8, 8, 0), "landing certificate");
        assert_eq!(khatam_m53::substrate_mids(3).len(), 335, "network midpoints");
    }

    // --- the medallion layer shape (float, on emitted tiles) -------------------

    #[test]
    fn medallion_extra_walls_shape_on_emitted_tiles() {
        let t = khatam_ring();
        let region = BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0));
        let res = t.generate(
            &tess_core::params::ParamSet::default_for(t.params()),
            &Query { region },
        );
        assert!(res.message.is_none(), "{:?}", res.message);
        let n_oct = res.tiles.iter().filter(|x| x.seed == 0).count();
        let n_sq = res.tiles.iter().filter(|x| x.seed == 1).count();
        assert!(n_oct > 0 && n_sq > 0, "both seeds emitted");

        let walls = medallion_extra_walls(&res.tiles);
        assert_eq!(walls.len(), 8 * n_oct, "8 chords per octagon medallion");

        // Every chord joins two edge midpoints of an emitted octagon;
        // length² = 3/2 + √2 and cos²(chord, edge) = 1/2 (45°) at 1e-9.
        let target = 1.5 + S2;
        let key = |p: Vec2| ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64);
        let mut mids: BTreeMap<(i64, i64), (Vec2, Vec2)> = BTreeMap::new();
        for tile in res.tiles.iter().filter(|x| x.seed == 0) {
            let q = &tile.poly.pts;
            assert_eq!(q.len(), 8);
            for j in 0..8 {
                mids.insert(key((q[j] + q[(j + 1) % 8]) * 0.5), (q[j], q[(j + 1) % 8]));
            }
        }
        for (i, w) in walls.iter().enumerate() {
            let (ka, kb) = (key(w.a), key(w.b));
            let (ea, eb) = *mids
                .get(&ka)
                .unwrap_or_else(|| panic!("chord {i} endpoint a is not an edge midpoint"));
            let (fa, fb) = *mids
                .get(&kb)
                .unwrap_or_else(|| panic!("chord {i} endpoint b is not an edge midpoint"));
            let _ = (fa, fb);
            // 45° contact: the chord makes cos² = 1/2 with the edge
            // that carries endpoint a; length² = 3/2 + √2 exactly.
            let d = w.b - w.a;
            let len2 = d.x * d.x + d.y * d.y;
            assert!(
                (len2 - target).abs() < 1e-9,
                "chord {i}: length² = {len2} != 3/2+√2 = {target}"
            );
            let e = eb - ea;
            let dote = d.x * e.x + d.y * e.y;
            let elen2 = e.x * e.x + e.y * e.y;
            let cos2 = dote * dote / (len2 * elen2);
            assert!(
                (cos2 - 0.5).abs() < 1e-9,
                "chord {i}: cos² = {cos2} != 1/2"
            );
        }
    }
}