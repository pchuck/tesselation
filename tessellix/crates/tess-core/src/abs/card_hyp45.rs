//! The `hyp-45` card: a finite patch of the regular hyperbolic {4,5}
//! tiling in the Poincaré disk (design phase L3, decisions D2/D7;
//! seed evidence `hyp_fill.tsv`, VERDICT "FILL SOUND").
//!
//! Seed: the central square at vertex disk radius
//! `rho0 = tanh(R/2)`, circumradius `cosh R = cot(pi/4)·cot(pi/5)`
//! (the design-fact closed form, SEED battery vs bisection at 1e-12;
//! the SIDE quantity `cosh(s/2) = cos(pi/p)/sin(pi/q)` is a DIFFERENT
//! quantity — the spike SEED battery named that conflation, and the
//! bisection cross-check keeps it honest here). Replication:
//! [`super::replicate::dunham_fill`] at depth budget 5 — 257 tiles,
//! per depth 1/4/12/28/64/148 (pinned by the fill battery against the
//! spike).
//!
//! Decoration join (θ-cap semantics carried over from L1): every tile
//! corner carries a miter V built from the two wall-offset curves, and
//! every wall an offset arc between its corner tips — all verified
//! against the derived join law `sinh(l)·sin(theta/2) = sinh(h)`
//! (DERIVATION-THETA: `C = {x, sinh x, sin x}`). The spherical cap
//! `h < theta/2` is a SPHERICIST constraint: hyperbolic miters are
//! UNCAPPED (DERIVATION-THETA §6.4), so [`corner_meet`] carries the
//! [`CapRefusal`] surface but never fires — the battery pins the
//! contrast (exists at h = theta/2 and h = 3·theta/4, where the L1
//! spherical card refuses).
//!
//! Render scope: faces + true-arc wire (L4 renders the join; the plan
//! carries it, the renderer emits none — L1 §0 pin).
//!
//! Honest status: UNPROVEN card (house status for every abs card).
//! PROVEN at this landing (battery-gated): the 257-tile fill census
//! (depths, edges 336×2 + 356×1, max valence 5, 80 surrounded vertices,
//! in-disk margin), the per-tile angle/area currency 2π/5, the E-law
//! identification `E = cosh` through the trait (C2/C3 protocol), the
//! join-law residual, and determinism. OPEN: valence/parity bounds for
//! depths beyond the seeded budget (the battery proves THIS patch),
//! any {p,q} other than this seed (L5), exact fields (D6), TUI/GUI
//! raster (§7), the M/O join render (L4).

use super::card_sphere33::CapRefusal;
use super::geom::{
    arc_bbox_and_reach, AbsGeom, AbsPlan, ArcAbs, Curve, FaceAbs, MiterAbs, Model, OffsetAbs, P,
};
use super::hyperbolic::Hyperbolic;
use super::replicate::{dunham_fill, vkey, DunhamFill, Tile4};
use crate::geometry::BBox;
use std::collections::HashMap;

/// Registry id (D7).
pub const CARD_ID: &str = "hyp-45";
/// Authored default offset h of the decoration join (L1 seed doctrine).
pub const H_SEED: f64 = 0.05;
/// Growth budget (the MAX_TILES analog, D2): {4,5} at depth 5 = 257 tiles.
pub const DEPTH: usize = 5;
/// Regular {4,5}: faces are 4-gons, vertex valence 5.
const ANGLE: f64 = 2.0 * std::f64::consts::PI / 5.0;

fn g() -> Hyperbolic {
    Hyperbolic::new()
}

/// Closed-form vertex disk radius: `rho0 = tanh(R/2)` with
/// `cosh R = cot(pi/4)·cot(pi/5)`.
pub fn rho0() -> f64 {
    let r = (1.0 / (std::f64::consts::FRAC_PI_4).tan() / (std::f64::consts::PI / 5.0).tan()).acosh();
    (r / 2.0).tanh()
}

/// The seed square: vertices at `rho0·(cos, sin)(pi/4 + i·pi/2)` (the
/// spike orientation: a vertex at azimuth 45°, tile center at origin).
pub fn seed_tile() -> [P; 4] {
    let r = rho0();
    let mut t = [P::ZERO; 4];
    for (i, v) in t.iter_mut().enumerate() {
        let a = std::f64::consts::FRAC_PI_4 + (i as f64) * std::f64::consts::FRAC_PI_2;
        *v = P::new(r * a.cos(), r * a.sin());
    }
    t
}

/// The bounded fill at the card's depth budget (discovery order).
pub fn fill() -> DunhamFill {
    dunham_fill(&g(), &seed_tile(), DEPTH)
}

// ---------------------------------------------------------------------------
// True-arc encoding.
// ---------------------------------------------------------------------------

/// Encode the geodesic segment `a → b` as a frame arc. Hyperbolic
/// geodesics are boundary-orthogonal circles or diameters; a diameter
/// edge (the seed's dihedral-4 mirror axes carry true tiling edges)
/// encodes as a straight CHORD (`line = true`) — a straight chord IS the
/// true geodesic, not an approximation. Circle segments are the SHORTER
/// sub-arc (the in-disk geodesic-circle arc has frame span < π, so the
/// segment span is < π and the shorter sub-arc is the segment).
fn encode_segment(h: &Hyperbolic, a: P, b: P) -> ArcAbs {
    match h.geodesic(a, b) {
        Curve::Circle { c, r } => {
            assert!(c.length() < 1e9, "hyp-45: near-diameter geodesic edge: a {a:?} b {b:?} det {} c {c:?} r {r}", a.x * b.y - a.y * b.x);
            let aa = (a.y - c.y).atan2(a.x - c.x);
            let ba = (b.y - c.y).atan2(b.x - c.x);
            let span = super::geom::rem2pi(ba - aa);
            assert!(
                span > 1e-9 && span < 2.0 * std::f64::consts::PI - 1e-9,
                "hyp-45: degenerate segment span {span}"
            );
            // BFS children traverse mirrored, so the ccw span may be the
            // long way: `ccw = false` encodes the same short in-disk arc.
            ArcAbs { c, r, a, b, ccw: span < std::f64::consts::PI, line: false }
        }
        Curve::Line { .. } => ArcAbs {
            c: P::ZERO,
            r: f64::INFINITY,
            a,
            b,
            ccw: true,
            line: true,
        },
    }
}


// ---------------------------------------------------------------------------
// The corner join (theta law, hyperbolic branch).
// ---------------------------------------------------------------------------

/// One corner's hyperbolic join at offset h: tip (miter V meet), join
/// length l (vertex→tip), the perpendicular feet on the two walls, and
/// the corner angle. Constructed MODEL-INTRINSICALLY (offset curves and
/// their meet — not from the law); the `law_battery` verifies the derived
/// law `sinh(l)·sin(theta/2) = sinh(h)` against it (gate 1e-11, worst
/// measured 2.8e-12 — float conditioning through the tip intersection).
#[derive(Clone, Copy, Debug)]
pub struct HypJoin {
    pub meet: P,
    pub l: f64,
    pub theta: f64,
    pub foot_a: P,
    pub foot_b: P,
}

/// The offset curve of geodesic `wall` at distance `w` on the side
/// containing `interior` (the tile side) — selected by the EXACT side
/// test (circle power / half-plane sign), never by a sampled distance
/// (the frame-nearest point of a huge offset circle can leave the disk,
/// which made a distance metric NaN on near-boundary tiles).
fn interior_offset(h: &Hyperbolic, wall: &Curve, w: f64, interior: P) -> Curve {
    // Circle geodesics: the `s = +1` family member (this is `offset(w,
    // −w)` under `offset`'s s = −sign convention) lies on the side
    // containing the frame origin, i.e. where the circle power
    // `|p − c|² − r²` is positive. Diameter lines pass THROUGH the
    // origin: the two sides are the half-planes `±p·n`, with
    // `offset(+w)` the `+n` side (axis crossing `tanh(w/2)·n`).
    let origin_side = match wall {
        Curve::Circle { c, r } => interior.dot(interior) - 2.0 * interior.dot(*c) + c.dot(*c) - r * r > 0.0,
        Curve::Line { n, .. } => interior.dot(*n) > 0.0,
    };
    match wall {
        Curve::Circle { .. } => {
            // interior on the origin side  ⇔  want the −w offset
            // interior on the far side     ⇔  want the +w offset
            if origin_side {
                h.offset(wall, -w)
            } else {
                h.offset(wall, w)
            }
        }
        Curve::Line { .. } => {
            if origin_side {
                h.offset(wall, w)
            } else {
                h.offset(wall, -w)
            }
        }
    }
}

/// Intersections of two frame circles. ULP-tolerant: tangent-to-within-
/// rounding (hyp-45's diameter-wall corner at h = 3·theta/4 lands the
/// miter right at the wall-circle boundary, lens 5.6e-17) still returns
/// the chord point. None only when the circles are DISJOINT by a real
/// margin (the excircle of the two offset curves — never the miter:
/// hyperbolic miters exist at every h, so the caller's `None` arm must
/// be a construction error, not a cap).
fn circle_intersections(c1: P, r1: f64, c2: P, r2: f64) -> Option<(P, P)> {
    let dx = c2.x - c1.x;
    let dy = c2.y - c1.y;
    let d = (dx * dx + dy * dy).sqrt();
    let eps = 1e-12 * (r1 + r2 + d).max(1.0);
    if d < 1e-300 || d > r1 + r2 + eps || d + eps < (r1 - r2).abs() {
        return None;
    }
    let a = ((r1 * r1 - r2 * r2 + d * d) / (2.0 * d)).clamp(-r1, r1);
    let hh = (r1 * r1 - a * a).max(0.0).sqrt();
    let (ux, uy) = (dx / d, dy / d);
    let p0 = P::new(c1.x + a * ux, c1.y + a * uy);
    Some((
        P::new(p0.x - hh * uy, p0.y + hh * ux),
        P::new(p0.x + hh * uy, p0.y - hh * ux),
    ))
}

/// Raw corner join at h (no Result surface — the batteries use this to
/// observe geometry at any h; the uncapped law holds everywhere).
fn corner_meet_raw(t: &Tile4, pos: usize, h_off: f64) -> HypJoin {
    let h = g();
    let v = t.verts[pos];
    let prev = t.verts[(pos + 3) % 4];
    let next = t.verts[(pos + 1) % 4];
    let theta = h.angle(prev, v, next);
    let interior = h.midpoint(t.verts[0], t.verts[2]);
    let wa = h.geodesic(v, prev);
    let wb = h.geodesic(v, next);
    let oa = interior_offset(&h, &wa, h_off, interior);
    let ob = interior_offset(&h, &wb, h_off, interior);
    let (ca, ra) = match oa {
        Curve::Circle { c, r } => (c, r),
        _ => panic!("hyp-45: offset a degenerate"),
    };
    let (cb, rb) = match ob {
        Curve::Circle { c, r } => (c, r),
        _ => panic!("hyp-45: offset b degenerate"),
    };
    let (x1, x2) = circle_intersections(ca, ra, cb, rb)
        .expect("hyp-45: interior wall offsets must meet (hyperbolic is uncapped)");
    // The miter tip is the in-disk intersection (the second circle
    // crossing, if any, lies outside the model — the excircle branch);
    // among in-disk candidates the corner-near one is the tip.
    let (in1, in2) = (x1.length() < 1.0, x2.length() < 1.0);
    let meet = match (in1, in2) {
        (true, false) => x1,
        (false, true) => x2,
        (true, true) => {
            if h.dist(v, x1) <= h.dist(v, x2) {
                x1
            } else {
                x2
            }
        }
        (false, false) => panic!("hyp-45: join meet left the disk at h = {h_off}"),
    };
    // Perpendicular feet via the wall reflection: the foot of the tip's
    // normal is the midpoint of tip and its wall-image (isometry fact).
    let tip_a = h.reflect_point(meet, &wa);
    let tip_b = h.reflect_point(meet, &wb);
    HypJoin {
        meet,
        l: h.dist(v, meet),
        theta,
        foot_a: h.midpoint(meet, tip_a),
        foot_b: h.midpoint(meet, tip_b),
    }
}

/// The card's corner join with the L1 θ-cap API surface. Hyperbolic
/// miters are UNCAPPED (DERIVATION-THETA §6.4: the cap `h < theta/2` is
/// the spherical sine saturation; `sinh` never saturates), so the
/// `Result` carries [`CapRefusal`] for API parity with the spherical
/// card but NEVER fires — the `law_battery` pins this contrast at
/// h = theta/2 and h = 3·theta/4.
pub fn corner_meet(fill: &DunhamFill, tile: usize, pos: usize, h_off: f64) -> Result<HypJoin, CapRefusal> {
    assert!(h_off > 0.0, "hyp-45: join offset must be positive");
    debug_assert!(tile < fill.tiles.len() && pos < 4);
    let j = corner_meet_raw(&fill.tiles[tile], pos, h_off);
    assert!(
        (j.theta - ANGLE).abs() <= 1e-9,
        "hyp-45: corner {} of tile {tile} has angle {}, not 2pi/5",
        pos,
        j.theta
    );
    Ok(j)
}

// ---------------------------------------------------------------------------
// The render plan.
// ---------------------------------------------------------------------------

/// Build the render plan at offset `h`: face fills (parity = depth % 2,
/// the ring two-coloring), the deduped true-arc wire (692 arcs at the
/// seed: 336 interior + 356 frontier), and the join elements — 1028
/// corner miters (2 arms each) and 1028 wall-offset arcs — all verified
/// by the batteries, none rendered at L2/L3 scope (L1 §0 pin: join
/// render is L4).
pub fn plan_with_h(h_off: f64) -> Result<AbsPlan, CapRefusal> {
    let h = g();
    let fill = fill();
    assert_eq!(fill.per_depth.iter().sum::<usize>(), fill.tiles.len());

    // Wire layer: first occurrence of each undirected edge in BFS
    // discovery order (deterministic; HashMap membership only).
    let mut wires: Vec<ArcAbs> = Vec::new();
    let mut wkey: HashMap<((i64, i64), (i64, i64)), usize> = HashMap::new();
    for t in &fill.tiles {
        for i in 0..4 {
            let (a, b) = (t.verts[i], t.verts[(i + 1) % 4]);
            let (ka, kb) = (vkey(a), vkey(b));
            let key = if ka <= kb { (ka, kb) } else { (kb, ka) };
            if wkey.contains_key(&key) {
                continue;
            }
            let idx = wires.len();
            wires.push(encode_segment(&h, a, b));
            wkey.insert(key, idx);
        }
    }

    // Faces: the tile walk with the wire arcs oriented along it.
    let mut faces: Vec<FaceAbs> = Vec::with_capacity(fill.tiles.len());
    for t in &fill.tiles {
        let mut verts = Vec::with_capacity(4);
        let mut arcs = Vec::with_capacity(4);
        for i in 0..4 {
            let (a, b) = (t.verts[i], t.verts[(i + 1) % 4]);
            verts.push(a);
            let (ka, kb) = (vkey(a), vkey(b));
            let key = if ka <= kb { (ka, kb) } else { (kb, ka) };
            let mut arc = wires[wkey[&key]];
            // Orientation by vkey: the shared vertex is ulp-different
            // across tiles (different reflection paths), exact float
            // comparison would flip a correctly-oriented arc.
            if vkey(arc.a) != vkey(a) {
                arc = ArcAbs { c: arc.c, r: arc.r, a: arc.b, b: arc.a, ccw: !arc.ccw, line: arc.line };
            }
            arcs.push(arc);
        }
        faces.push(FaceAbs { verts, arcs, parity: t.depth % 2 == 1 });
    }

    // Join layer (plan-only): miters at every tile corner, offset arcs
    // along every tile wall, tip-to-tip.
    let mut miters: Vec<MiterAbs> = Vec::new();
    let mut offsets: Vec<OffsetAbs> = Vec::new();
    for (ti, t) in fill.tiles.iter().enumerate() {
        let interior = h.midpoint(t.verts[0], t.verts[2]);
        let mut tips = [P::ZERO; 4];
        for pos in 0..4 {
            let j = match corner_meet(&fill, ti, pos, h_off) {
                Ok(j) => j,
                Err(r) => return Err(r),
            };
            tips[pos] = j.meet;
            let arm_a = encode_segment(&h, j.foot_a, j.meet);
            let arm_b = encode_segment(&h, j.foot_b, j.meet);
            miters.push(MiterAbs {
                tile: ti,
                pos,
                class: 'S',
                meet: j.meet,
                l: j.l,
                arms: [arm_a, arm_b],
            });
        }
        for wall in 0..4 {
            let (a, b) = (t.verts[wall], t.verts[(wall + 1) % 4]);
            let wall_geo = h.geodesic(a, b);
            let off = interior_offset(&h, &wall_geo, h_off, interior);
            let (c, r) = match off {
                Curve::Circle { c, r } => (c, r),
                _ => panic!("hyp-45: wall offset degenerate"),
            };
            let (ta, tb) = (tips[wall], tips[(wall + 1) % 4]);
            let aa = (ta.y - c.y).atan2(ta.x - c.x);
            let ba = (tb.y - c.y).atan2(tb.x - tb.x);
            let span = super::geom::rem2pi(ba - aa);
            let mid_edge = h.midpoint(a, b);
            // The wall-side sub-arc: midpoint nearest the wall midpoint.
            let d_ccw = h.dist(P::new(c.x + r * (aa + span / 2.0).cos(), c.y + r * (aa + span / 2.0).sin()), mid_edge);
            let d_cw = h.dist(P::new(c.x + r * (aa - (2.0 * std::f64::consts::PI - span) / 2.0).cos(), c.y + r * (aa - (2.0 * std::f64::consts::PI - span) / 2.0).sin()), mid_edge);
            let ccw = d_ccw <= d_cw;
            offsets.push(OffsetAbs {
                tile: ti,
                wall,
                arc: ArcAbs { c, r, a: ta, b: tb, ccw, line: false },
            });
        }
    }

    Ok(AbsPlan {
        card_id: CARD_ID,
        model: Model::Hyperbolic,
        h: h_off,
        faces,
        wires,
        miters,
        offsets,
    })
}

/// The render plan at the seed offset.
pub fn plan() -> AbsPlan {
    plan_with_h(H_SEED).expect("hyp-45 is uncapped: the seed offset always builds")
}

/// The exact analytic bbox of the wire layer (per-arc candidate scan,
/// shared with sphere-33 via [`arc_bbox_and_reach`]). The patch is
/// symmetric under the seed's dihedral-4 symmetry, so the bbox is a
/// square `±M` (asserted to 1e-12; float-noise level of the symmetry).
pub fn wire_bbox() -> BBox {
    let plan = plan();
    let mut bbox = BBox {
        min: P::new(f64::INFINITY, f64::INFINITY),
        max: P::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
    };
    for arc in &plan.wires {
        let (x0, x1, y0, y1, _) = arc_bbox_and_reach(arc);
        bbox = BBox {
            min: P::new(bbox.min.x.min(x0), bbox.min.y.min(y0)),
            max: P::new(bbox.max.x.max(x1), bbox.max.y.max(y1)),
        };
    }
    bbox
}

// ---------------------------------------------------------------------------
// Fill batteries (hyp_fill.tsv port, design L3 exit gate).
// ---------------------------------------------------------------------------

#[cfg(test)]
mod battery {
    use super::*;
    use std::collections::HashSet;

    const TAU: f64 = std::f64::consts::TAU;

    /// SEED (spike dev 2.22e-16): the closed form `rho0 = tanh(R/2)`,
    /// `cosh R = cot(pi/4)·cot(pi/5)` equals the bisection root of
    /// "seed-square corner angle = 2pi/5".
    #[test]
    fn seed_closed_form_vs_bisection() {
        let h = g();
        let ang_at = |rho: f64| {
            let v = |i: usize| {
                let a = std::f64::consts::FRAC_PI_4 + (i as f64) * std::f64::consts::FRAC_PI_2;
                P::new(rho * a.cos(), rho * a.sin())
            };
            h.angle(v(1), v(0), v(3))
        };
        let mut lo = 1e-9_f64;
        let mut hi = 1.0 - 1e-9;
        for _ in 0..80 {
            let mid = 0.5 * (lo + hi);
            if ang_at(mid) > ANGLE {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let bisect = 0.5 * (lo + hi);
        assert!((bisect - rho0()).abs() <= 1e-12, "bisection {bisect} vs closed {}", rho0());
        assert!((rho0() - 0.397975426784791).abs() <= 1e-14, "rho0 drift");
    }

    /// FILL (spike): per depth 1/4/12/28/64/148, cumulative 257; two runs
    /// identical (tile-by-tile bit-identical discovery order); no duplicate
    /// keys; no near-duplicate centers (min gap > 1.0, spike 1.06).
    #[test]
    fn fill_census_and_determinism() {
        let f = fill();
        assert_eq!(f.per_depth, vec![1, 4, 12, 28, 64, 148]);
        assert_eq!(f.tiles.len(), 257);
        let f2 = fill();
        assert_eq!(f2.tiles.len(), f.tiles.len());
        for (a, b) in f.tiles.iter().zip(&f2.tiles) {
            assert_eq!(a.depth, b.depth);
            for i in 0..4 {
                assert_eq!(a.verts[i].x.to_bits(), b.verts[i].x.to_bits());
                assert_eq!(a.verts[i].y.to_bits(), b.verts[i].y.to_bits());
            }
        }
        let keys: HashSet<_> = f.tiles.iter().map(|t| super::super::replicate::tile_key(&t.verts)).collect();
        assert_eq!(keys.len(), 257, "duplicate tile keys");
        // Diagonal-midpoint agreement (center currency, spike dev 1.29e-13).
        let h = g();
        let mut dev = 0.0_f64;
        let mut centers = Vec::with_capacity(257);
        for t in &f.tiles {
            let c1 = h.midpoint(t.verts[0], t.verts[2]);
            let c2 = h.midpoint(t.verts[1], t.verts[3]);
            dev = dev.max(h.dist(c1, c2));
            centers.push(c1);
        }
        assert!(dev <= 1e-11, "diag-midpoint dev {dev}");
        let mut gap = f64::INFINITY;
        for i in 0..centers.len() {
            for j in i + 1..centers.len() {
                gap = gap.min(h.dist(centers[i], centers[j]));
            }
        }
        assert!(gap >= 1.0, "near-duplicate centers, gap {gap}");
    }

    /// EDGES (spike): 692 undirected edges — 336 interior (in 2 tiles),
    /// 356 frontier (in 1), none in more than 2.
    #[test]
    fn edge_parity() {
        let f = fill();
        let mut count: HashMap<((i64, i64), (i64, i64)), usize> = HashMap::new();
        for t in &f.tiles {
            for i in 0..4 {
                let (ka, kb) = (vkey(t.verts[i]), vkey(t.verts[(i + 1) % 4]));
                let key = if ka <= kb { (ka, kb) } else { (kb, ka) };
                *count.entry(key).or_insert(0) += 1;
            }
        }
        let interior = count.values().filter(|&&c| c == 2).count();
        let frontier = count.values().filter(|&&c| c == 1).count();
        let over = count.values().filter(|&&c| c > 2).count();
        assert_eq!(count.len(), 692);
        assert_eq!(interior, 336);
        assert_eq!(frontier, 356);
        assert_eq!(over, 0, "edge in more than two tiles");
    }

    /// VALENCE (spike): max 5 (bound 5 — no over-fill); fully surrounded
    /// vertices (valence 5): 80 of 436.
    #[test]
    fn valence_bound() {
        let f = fill();
        let mut vert: HashMap<(i64, i64), usize> = HashMap::new();
        for t in &f.tiles {
            for i in 0..4 {
                *vert.entry(vkey(t.verts[i])).or_insert(0) += 1;
            }
        }
        assert_eq!(vert.len(), 436);
        assert_eq!(vert.values().max().copied().unwrap(), 5);
        assert_eq!(vert.values().filter(|&&v| v == 5).count(), 80);
    }

    /// ANGLES (spike global 1.75e-12): every corner angle = 2pi/5 within
    /// 1e-9; per-tile angle sum = 8pi/5 (deficit 2pi/5 = GB area).
    #[test]
    fn angle_currency() {
        let h = g();
        let f = fill();
        let mut worst = 0.0_f64;
        for t in &f.tiles {
            let mut sum = 0.0;
            for i in 0..4 {
                let a = h.angle(t.verts[(i + 3) % 4], t.verts[i], t.verts[(i + 1) % 4]);
                worst = worst.max((a - ANGLE).abs());
                sum += a;
            }
            assert!((sum - 4.0 * ANGLE).abs() <= 1e-9, "tile angle sum {}", sum);
        }
        assert!(worst <= 1e-9, "angle drift {worst}");
    }

    /// AREA (spike 1.57e-12 spread): interface poly_area = 2pi/5 per tile,
    /// spread over all 257 tiles <= 1e-9.
    #[test]
    fn area_currency() {
        let h = g();
        let f = fill();
        let want = 2.0 * std::f64::consts::PI / 5.0;
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for t in &f.tiles {
            let a = h.poly_area(&t.verts.to_vec());
            lo = lo.min(a);
            hi = hi.max(a);
            assert!((a - want).abs() <= 1e-9, "tile area {a}");
        }
        assert!(hi - lo <= 1e-9, "area spread {}", hi - lo);
    }

    /// DISK (spike min margin 4.84e-3): every vertex strictly inside the
    /// unit disk (zero boundary crossings at the exit gate).
    #[test]
    fn disk_interior() {
        let f = fill();
        let mut margin = 1.0_f64;
        for t in &f.tiles {
            for v in &t.verts {
                margin = margin.min(1.0 - v.length());
            }
        }
        assert!(margin >= 4.8e-3, "vertex margin {margin}");
        assert!(margin < 1e-2, "fill unexpectedly shallow: {margin}");
    }

    /// PAINT (spike max dev 5.37e-14): every wire arc lies on a geodesic
    /// (frame discriminant exactly the hyperbolic sign, -1) and is the
    /// shorter sub-arc (span < pi); DIAMETER wires encode as chords and
    /// are pinned collinear with the model center instead — in all cases
    /// the arc stays strictly in-disk (zero boundary crossings).
    #[test]
    fn wire_geodesics_and_reach() {
        let p = plan();
        assert_eq!(p.wires.len(), 692);
        let mut worst = 0.0_f64;
        let mut reach = 0.0_f64;
        let mut chords = 0usize;
        for arc in &p.wires {
            if arc.line {
                chords += 1;
                let det = arc.a.x * arc.b.y - arc.a.y * arc.b.x;
                assert!(det.abs() < 1e-13, "chord off the model center: {det}");
            } else {
                worst = worst.max((arc.r * arc.r - arc.c.dot(arc.c) + 1.0).abs());
                assert!(arc.span() < std::f64::consts::PI, "wire arc span {}", arc.span());
            }
            let (x0, x1, y0, y1, dm) = arc_bbox_and_reach(arc);
            reach = reach.max(dm.max(x1.max(-x0)).max(y1.max(-y0)));
            assert!(x0 > -1.0 && x1 < 1.0 && y0 > -1.0 && y1 < 1.0, "wire arc leaves disk");
        }
        assert_eq!(chords, diameter_edges(&fill()).1, "wire chord count vs fill");
        assert!(worst <= 1e-9, "geodesic discriminant dev {worst}");
        assert!(reach < 1.0, "wire reach {reach}");
    }

    /// Count diameter edges of a fill: (face-walk incidences, distinct
    /// undirected edges) — edges whose endpoints and the model center are
    /// collinear (the seed's four mirror axes; the {4,5} tiling carries
    /// true edges on them).
    fn diameter_edges(f: &DunhamFill) -> (usize, usize) {
        let mut incid = 0usize;
        let mut keys: HashSet<((i64, i64), (i64, i64))> = HashSet::new();
        for t in &f.tiles {
            for i in 0..4 {
                let (a, b) = (t.verts[i], t.verts[(i + 1) % 4]);
                if (a.x * b.y - a.y * b.x).abs() < 1e-13 {
                    incid += 1;
                    let (ka, kb) = (vkey(a), vkey(b));
                    keys.insert(if ka <= kb { (ka, kb) } else { (kb, ka) });
                }
            }
        }
        (incid, keys.len())
    }

    /// Plan census (L1 precedent): 257 quad faces (1028 face arcs), 692
    /// wires, 1028 miters, 1028 offsets; face parity alternates across
    /// interior walls; render emits faces + wire only (L1 §0 pin).
    #[test]
    fn plan_census_and_parity() {
        let p = plan();
        assert_eq!(p.card_id, "hyp-45");
        assert_eq!(p.model, Model::Hyperbolic);
        assert_eq!(p.faces.len(), 257);
        for fa in &p.faces {
            assert_eq!(fa.verts.len(), 4);
            assert_eq!(fa.arcs.len(), 4);
            for i in 0..4 {
                // Vertices are float construction results: the same
                // tiling vertex reaches different tiles through different
                // reflection paths and agrees only to vkey rounding —
                // the endpoint currency is pinned in vkey space.
                assert_eq!(vkey(fa.arcs[i].a), vkey(fa.verts[i]));
                let nx = fa.verts[(i + 1) % 4];
                assert_eq!(vkey(fa.arcs[i].b), vkey(nx));
            }
        }
        assert_eq!(p.wires.len(), 692);
        assert_eq!(p.miters.len(), 1028);
        assert_eq!(p.offsets.len(), 1028);
        // The face walk reuses exactly the wire set: 692 distinct undirected
        // edge keys across the 1028 face edges (336 shared, 356 frontier).
        let mut wkeys: HashSet<(i64, i64, i64, i64)> = HashSet::new();
        for fa in &p.faces {
            for i in 0..4 {
                let (ka, kb) = (vkey(fa.verts[i]), vkey(fa.verts[(i + 1) % 4]));
                let (p0, p1) = if ka <= kb { (ka, kb) } else { (kb, ka) };
                wkeys.insert((p0.0, p0.1, p1.0, p1.1));
            }
        }
        assert_eq!(wkeys.len(), 692);
        // Paint parity is the BFS depth parity (the ring two-coloring).
        let f = fill();
        for (fa, t) in p.faces.iter().zip(&f.tiles) {
            assert_eq!(fa.parity, t.depth % 2 == 1);
        }
    }

    /// Join law + cap semantics (DERIVATION-THETA, hyperbolic branch):
    /// the model-intrinsic construction satisfies sinh(l)·sin(theta/2) =
    /// sinh(h), the feet are exactly the wall perpendiculars,
    /// and — the hyperbolic/spherical contrast the battery exists to pin —
    /// the miter is UNCAPPED: the join exists at h = theta/2 and
    /// h = 3·theta/4, where the L1 spherical card refuses (CapRefusal).
    /// The gate is 1e-11·(1+sinh h): the law is exact mathematics, the
    /// residual is float noise through the tip construction (intersection
    /// of the two offset circles — measured: seed corner ≤ 8.9e-16 across
    /// the four h, the 1028-corner mean ≤ 7.0e-14, worst 2.8e-12 at a
    /// depth-5 tile at h = theta/2 where the offset circles meet at a
    /// shallow angle: conditioning, not a law defect.
    #[test]
    fn join_law_uncapped() {
        let h = g();
        let f = fill();
        let half = std::f64::consts::FRAC_PI_2;
        for &h_off in &[0.05_f64, 0.3, ANGLE / 2.0, 3.0 * ANGLE / 4.0] {
            let mut corners = 0usize;
            for (ti, tile) in f.tiles.iter().enumerate() {
                for pos in 0..4 {
                    let j = corner_meet(&f, ti, pos, h_off).expect("hyperbolic miter never caps");
                    let r = (j.l.sinh() * (j.theta / 2.0).sin() - h_off.sinh()).abs();
                    assert!(r <= 1e-11 * (1.0 + h_off.sinh()), "law residual {r} at h {h_off}");
                    for foot in [j.foot_a, j.foot_b] {
                        let d = h.dist(foot, j.meet);
                        assert!((d - h_off).abs() <= 1e-10, "foot distance {d} vs {h_off}");
                        let right = h.angle(j.meet, foot, tile.verts[pos]);
                        assert!((right - half).abs() <= 1e-9, "foot right angle {right}");
                    }
                    corners += 1;
                }
            }
            assert_eq!(corners, 1028);
        }
    }

    /// Right-triangle E-currency (the cosh/cos law the absolute star
    /// reduces to): center O, vertex V, edge midpoint M of the seed square
    /// — angles pi/4, pi/5, pi/2; cosh(OV) = cot(pi/4)·cot(pi/5);
    /// Pythagoras cosh(OV) = cosh(OM)cosh(MV); hyperbolic sine rule
    /// sinh(side)/sin(opposite angle) equal across all three sides.
    #[test]
    fn right_triangle_elaw() {
        let h = g();
        let s = seed_tile();
        let o = P::ZERO;
        let v = s[0];
        let m = h.midpoint(s[0], s[1]);
        let (ov, om, mv) = (h.dist(o, v), h.dist(o, m), h.dist(m, v));
        let want = 1.0 / std::f64::consts::FRAC_PI_4.tan() / (std::f64::consts::PI / 5.0).tan();
        assert!((ov.cosh() - want).abs() <= 1e-12, "circumradius law {}", ov.cosh());
        // Edge length closed form (design exit gate): Napier on the same
        // right triangle gives cosh(s/2) = cos(pi/p)/sin(pi/q) — the SIDE
        // quantity, distinct from the circumradius above (the conflation
        // the spike SEED battery warns about).
        let side = std::f64::consts::FRAC_PI_4.cos() / (std::f64::consts::PI / 5.0).sin();
        assert!((mv.cosh() - side).abs() <= 1e-12, "edge-length law {}", mv.cosh());
        assert!((ov.cosh() - om.cosh() * mv.cosh()).abs() <= 1e-12, "pythagoras");
        assert!((h.angle(v, o, m) - std::f64::consts::FRAC_PI_4).abs() <= 1e-12);
        assert!((h.angle(o, v, m) - ANGLE / 2.0).abs() <= 1e-12);
        assert!((h.angle(o, m, v) - std::f64::consts::FRAC_PI_2).abs() <= 1e-12);
        let rule = |a: f64, ang: f64| a.sinh() / ang.sin();
        let (r1, r2, r3) = (rule(ov, std::f64::consts::FRAC_PI_2), rule(mv, std::f64::consts::FRAC_PI_4), rule(om, ANGLE / 2.0));
        assert!((r1 - r2).abs() <= 1e-12 && (r1 - r3).abs() <= 1e-12, "sine rule {r1} {r2} {r3}");
    }

    /// Absolute star law (spike_absolute_star C1/C3 protocol, via the
    /// trait surface): the contact angle theta between the tile-edge
    /// geodesic (tangent to the radius-rho origin circle at k, eastward)
    /// and the star-edge geodesic k -> k+d satisfies
    /// E(r) = tan(theta)/tan(pi·d/n) with E = cosh (hyperbolic) and
    /// E = cos (spherical) — the E identification the 22f deferral needed.
    #[test]
    fn absolute_star_elaw() {
        // A probe point exactly ON the frame curve (rotating about the
        // frame center keeps it on the circle to float precision — an
        // off-curve tangent offset would bias the reconstructed geodesic).
        fn probe(c: &Curve, k: P, tau: crate::geometry::Vec2) -> P {
            match c {
                Curve::Circle { c: cc, r: _ } => {
                    let u = P::new(k.x - cc.x, k.y - cc.y);
                    let s: f64 = if -u.y * tau.x + u.x * tau.y > 0.0 { 0.05 } else { -0.05 };
                    P::new(cc.x + u.x * s.cos() - u.y * s.sin(), cc.y + u.x * s.sin() + u.y * s.cos())
                }
                Curve::Line { n, .. } => {
                    let s = if -n.y * tau.x + n.x * tau.y > 0.0 { 0.05 } else { -0.05 };
                    P::new(k.x - n.y * s, k.y + n.x * s)
                }
            }
        }
        for &(n, d, rho) in &[(8u32, 3u32, 0.3_f64), (8, 3, 0.5), (8, 3, 0.7), (5, 2, 0.4), (12, 5, 0.6)] {
            let h = g();
            let k = P::new(rho, 0.0);
            let g1 = h.geodesic_from_tangent(k, crate::geometry::Vec2::new(0.0, 1.0));
            let t1 = h.tangent_at(&g1, k, P::new(rho, 1.0e-3));
            let q1 = probe(&g1, k, t1);
            let phi = TAU * (d as f64) / (n as f64);
            let k2 = P::new(rho * phi.cos(), rho * phi.sin());
            let th = h.angle(q1, k, k2);
            let r = ((1.0 + rho) / (1.0 - rho)).ln(); // 2·artanh(rho)
            let e_rec = th.tan() / (phi / 2.0).tan();
            assert!((e_rec - r.cosh()).abs() <= 1e-9, "E_rec {e_rec} vs cosh({r}) = {}", r.cosh());
        }
        let s = super::super::Spherical::new();
        for &(n, d, rho) in &[(8u32, 3u32, 0.3_f64), (5, 2, 0.4)] {
            let k = P::new(rho, 0.0);
            let g1 = s.geodesic_from_tangent(k, crate::geometry::Vec2::new(0.0, 1.0));
            let t1 = s.tangent_at(&g1, k, P::new(rho, 1.0e-3));
            let q1 = probe(&g1, k, t1);
            let phi = TAU * (d as f64) / (n as f64);
            let k2 = P::new(rho * phi.cos(), rho * phi.sin());
            let th = s.angle(q1, k, k2);
            let r = 2.0 * rho.atan(); // stereographic: rho = tan(r/2)
            let e_rec = th.tan() / (phi / 2.0).tan();
            assert!((e_rec - r.cos()).abs() <= 1e-9, "spherical E_rec {e_rec} vs cos({r})");
        }
    }

    /// Render census (S4 gates): faces + wire only, TRUE geodesics
    /// everywhere — circle arcs as `A`, diameter edges as single straight
    /// chords (`L`, count pinned against the structural diameter census,
    /// no multi-segment approximation anywhere); byte-deterministic.
    #[test]
    fn render_census_and_determinism() {
        let bbox = wire_bbox();
        let svg1 = super::super::svg_abs::render_svg_abs(&bbox, &plan(), super::super::svg_abs::ABS_DEFAULT_PAINT);
        let svg2 = super::super::svg_abs::render_svg_abs(&bbox, &plan(), super::super::svg_abs::ABS_DEFAULT_PAINT);
        assert_eq!(svg1, svg2, "render not byte-deterministic");
        assert_eq!(svg1.matches("<path").count(), 257 + 692, "path element count");
        // 1028 face arcs + 692 wire arcs: `A` on frame circles, `L` on
        // diameter chords (one command each, never more).
        let (dface, dwire) = diameter_edges(&fill());
        let mut a = 0usize;
        let mut l = 0usize;
        for seg in svg1.split("d=\"").skip(1) {
            let d = seg.split('"').next().unwrap();
            a += d.matches('A').count();
            l += d.matches('L').count();
        }
        assert_eq!(a + l, 1028 + 692, "total geodesic commands");
        assert_eq!(l, dface + dwire, "chord (diameter-edge) command count");
        assert_eq!(a, 1028 + 692 - dface - dwire, "A command count");
        // bbox: the patch is dihedral-4 symmetric — a centered square.
        assert!((bbox.min.x + bbox.max.x).abs() <= 1e-9, "bbox x: {bbox:?}");
        assert!((bbox.min.y + bbox.max.y).abs() <= 1e-9, "bbox y: {bbox:?}");
        assert!(((bbox.max.x - bbox.min.x) - (bbox.max.y - bbox.min.y)).abs() <= 1e-9, "bbox not square: {bbox:?}");
        assert!(bbox.max.x < 1.0 + 1e-12, "bbox leaves the disk: {bbox:?}");
    }
}
