//! The exact-arithmetic batteries of the zellij kit (BRIEF §6, gates
//! G1–G3). Zero floats in the checked path: every assertion is exact
//! Kq16 arithmetic (cross-multiplied equality, [`Kq16::sgn`]
//! ordering); f64 appears only in G3's 1e-9 cross-checks against the
//! certified decimal references (the spike's 50-digit Decimal values,
//! rounded to 22 significant digits).
//!
//! - **G1** ([`g1_piece_invariants`]): every piece's boundary closes
//!   exactly (CCW, non-degenerate edges), every edge is in the 45°
//!   family, every edge length / radius / area is the declared exact
//!   value (per-piece census).
//! - **G2** ([`g2_region_edge_mates`]): the example region's segment
//!   census (52 unique / 12 shared / 40 boundary / 0 pathological),
//!   every shared segment traversed in opposite directions with equal
//!   edge keys (the mating contract), the boundary walk (single closed
//!   40-cycle, consistent direction, equal to the pinned b-table up to
//!   rotation), and the exact area identity 80 − 52√2.
//! - **G3** ([`g3_float_crosschecks`]): one `|fl() − ref| < 1e-9` per
//!   piece/quantity (the n16.rs battery pattern).

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::fields::K16;
use crate::medallion::monster::n16::Kq16;

use super::edges::{edge_key, mates, Orientation};
use super::pieces::{
    area, area2, length_sq, pt_sub, q2, region_boundary, region_half_width, region_pieces, saft,
    star8, all as all_pieces, Pt,
};

// ---------------------------------------------------------------------
// Exact constants (Q(√2) ⊂ K16, via the q2 embedding)
// ---------------------------------------------------------------------

/// leg² = (√2−1)² = 3 − 2√2 — the star-edge / saft-leg / cross class.
fn leg2() -> Kq16 {
    q2(6, -4)
}
/// long² = (2−√2)² = 6 − 4√2 — the skeleton / saft long-edge class.
fn long2() -> Kq16 {
    q2(12, -8)
}
/// diamond-diag² = 2s² = 12 − 8√2 — the diamond edge class.
fn diamond2() -> Kq16 {
    q2(24, -16)
}
/// DD² = 2 − √2 — the cusp / octagon circumradius squared.
fn dd2() -> Kq16 {
    q2(4, -2)
}
/// 1 (the unit star's tip radius squared).
fn one() -> Kq16 {
    q2(2, 0)
}

// ---------------------------------------------------------------------
// G1 — per-piece exact invariants
// ---------------------------------------------------------------------

fn expect_kq(label: &str, got: Kq16, want: Kq16) {
    assert!(
        got.eq_x(want),
        "{label}: exact mismatch (got ≈ {}, want ≈ {})",
        got.fl(),
        want.fl()
    );
}

fn expect_ccw(label: &str, a2: Kq16) {
    assert!(
        a2.sgn() == Ordering::Greater,
        "{label}: not CCW (signed area2 ≈ {})",
        a2.fl()
    );
}

/// The orientation census of a piece's edges, as [Deg0, Deg45, Deg90,
/// Deg135] counts.
fn orientation_census(vertices: &[Pt]) -> [usize; 4] {
    let mut c = [0usize; 4];
    let n = vertices.len();
    for i in 0..n {
        let k = edge_key(vertices[i], vertices[(i + 1) % n]);
        c[match k.orientation {
            Orientation::Deg0 => 0,
            Orientation::Deg45 => 1,
            Orientation::Deg90 => 2,
            Orientation::Deg135 => 3,
        }] += 1;
    }
    c
}

/// G1 for one piece: closure (CCW + non-degenerate), 45°-family edges,
/// the exact length² of every edge, the exact area, and any declared
/// radii (checked by the caller-supplied closure via [`g1_all`]).
fn g1_one(
    label: &str,
    vertices: &[Pt],
    edge_len2: Kq16,
    area_want: Kq16,
    census_want: [usize; 4],
) {
    expect_ccw(label, area2(vertices));
    let n = vertices.len();
    for i in 0..n {
        let p = vertices[i];
        let q = vertices[(i + 1) % n];
        let v = pt_sub(q, p);
        let l2 = length_sq(v);
        assert!(
            l2.sgn() != Ordering::Equal,
            "{label}: degenerate edge at {i}"
        );
        let k = edge_key(p, q); // panics off the 45° family
        expect_kq(&format!("{label} edge {i} length²"), k.length_sq, edge_len2);
    }
    expect_kq(&format!("{label} area"), area(vertices), area_want);
    assert_eq!(
        orientation_census(vertices),
        census_want,
        "{label}: orientation census"
    );
}

/// G1 — every kit piece, exact. Panics with a named failure on drift.
pub fn g1_piece_invariants() {
    // star8: 16 edges of leg², area 8 − 4√2, census 4×{0,45,90,135};
    // tip radius² = 1, cusp radius² = DD² = 2 − √2.
    let st = star8();
    g1_one(
        "star8",
        &st.vertices,
        leg2(),
        q2(16, -8), // 8 − 4√2
        [4, 4, 4, 4],
    );
    for (i, &(x, y)) in st.vertices.iter().enumerate() {
        let r2 = x.mul(x).add(y.mul(y));
        if i % 2 == 0 {
            expect_kq(&format!("star8 tip {i} radius²"), r2, one());
        } else {
            expect_kq(&format!("star8 cusp {i} radius²"), r2, dd2());
        }
    }

    // square: 4 edges of long², area 6 − 4√2, census {0:2, 90:2}.
    let sq = super::pieces::square();
    g1_one("square", &sq.vertices, long2(), q2(12, -8), [2, 0, 2, 0]);

    // rhombus: 4 edges of long², area 3√2 − 4, census {0:2, 45:2}.
    let rh = super::pieces::rhombus();
    g1_one("rhombus", &rh.vertices, long2(), q2(-8, 6), [2, 2, 0, 0]);

    // saft (MIXED edge classes — explicit block): CCW, area 9 − 6√2,
    // 2 long edges (canonical orientation: both Deg0) + 4 legs
    // (2×Deg45, 2×Deg135).
    let sf = saft();
    expect_kq("saft area", area(&sf.vertices), q2(18, -12));
    {
        let n = sf.vertices.len();
        let mut long = 0;
        let mut legs = [0usize; 2]; // Deg45, Deg135
        for i in 0..n {
            let k = edge_key(sf.vertices[i], sf.vertices[(i + 1) % n]);
            if k.length_sq.eq_x(long2()) {
                long += 1;
                assert_eq!(k.orientation, Orientation::Deg0, "saft canonical long edge not 0°");
            } else {
                assert!(k.length_sq.eq_x(leg2()), "saft leg length²");
                match k.orientation {
                    Orientation::Deg45 => legs[0] += 1,
                    Orientation::Deg135 => legs[1] += 1,
                    _ => panic!("saft leg off the diagonal classes"),
                }
            }
        }
        assert_eq!((long, legs), (2, [2, 2]), "saft edge census");
    }

    // octagon: 8 edges of long², area 4√2 − 4, census 2×each;
    // circumradius² = DD² at every vertex.
    let oc = super::pieces::octagon();
    g1_one("octagon", &oc.vertices, long2(), q2(-8, 8), [2, 2, 2, 2]);
    for (i, &(x, y)) in oc.vertices.iter().enumerate() {
        expect_kq(
            &format!("octagon vertex {i} circumradius²"),
            x.mul(x).add(y.mul(y)),
            dd2(),
        );
    }

    // diamond: 4 edges of diamond-diag², area 12 − 8√2, census {45:2, 135:2}.
    let dm = super::pieces::diamond();
    g1_one("diamond", &dm.vertices, diamond2(), q2(24, -16), [0, 2, 0, 2]);

    // cross (MIXED edge classes — explicit block): the 12-gon D4 Greek
    // cross. CCW, area 8√2 − 10; 4 tip edges of long² + 8 side edges
    // of leg²; orientation census 6×Deg45 + 6×Deg135; tip radius² =
    // DD² = 2 − √2 (the star cusp ring), notch radius² = leg².
    let cr = super::pieces::cross();
    assert_eq!(cr.vertices.len(), 12, "cross must be a 12-gon");
    expect_kq("cross area", area(&cr.vertices), q2(-20, 16)); // 8√2 − 10
    assert!(area2(&cr.vertices).sgn() == Ordering::Greater, "cross not CCW");
    assert_eq!(orientation_census(&cr.vertices), [0, 6, 0, 6], "cross orientation census");
    {
        let n = cr.vertices.len();
        let mut tips = 0;
        let mut sides = 0;
        for i in 0..n {
            let k = edge_key(cr.vertices[i], cr.vertices[(i + 1) % n]);
            if k.length_sq.eq_x(long2()) {
                tips += 1;
            } else {
                assert!(k.length_sq.eq_x(leg2()), "cross side length²");
                sides += 1;
            }
        }
        assert_eq!((tips, sides), (4, 8), "cross edge-class census");
    }
    for (i, &(x, y)) in cr.vertices.iter().enumerate() {
        let r2 = x.mul(x).add(y.mul(y));
        if i % 3 == 2 {
            // notch vertices (radius d = √2 − 1): radius² = leg²
            expect_kq(&format!("cross notch {i} radius²"), r2, leg2());
        } else {
            // tip vertices (on the star cusp ring): radius² = DD²
            expect_kq(&format!("cross tip {i} radius²"), r2, dd2());
        }
    }
}

// ---------------------------------------------------------------------
// G2 — region edge-mate consistency + area identity
// ---------------------------------------------------------------------

/// The canonical exact vertex key: Kq16 is gcd-reduced canonical form
/// (the n16.rs contract — equality is tuple equality after reduction,
/// cross-checked by `eq_x`), so raw tuple equality IS exact equality.
type VKey = ([i64; 4], i64, [i64; 4], i64);

fn vk(p: Pt) -> VKey {
    (p.0.n.0, p.0.den, p.1.n.0, p.1.den)
}

/// G2 — the example region: segment census, mates, boundary walk, area
/// identity. Panics with a named failure on drift.
pub fn g2_region_edge_mates() {
    let pieces = region_pieces();
    assert_eq!(pieces.len(), 9, "region must have 9 pieces");

    // Every saft placement is congruent to the canonical saft: same
    // edge-class census (2 long + 4 legs), same area.
    let sf = saft();
    for p in &pieces[1..] {
        expect_kq(&format!("{} area", p.id), area(&p.vertices), area(&sf.vertices));
        let mut long = 0;
        let mut legs = 0;
        for (a, b) in p.edges() {
            let k = edge_key(a, b);
            if k.length_sq.eq_x(long2()) {
                long += 1;
            } else {
                assert!(k.length_sq.eq_x(leg2()), "{}: leg length²", p.id);
                legs += 1;
            }
        }
        assert_eq!((long, legs), (2, 4), "{}: edge census", p.id);
    }

    // Segment census over all directed piece edges.
    let mut users: BTreeMap<(VKey, VKey), Vec<(usize, usize, VKey, VKey)>> = BTreeMap::new();
    for (pi, piece) in pieces.iter().enumerate() {
        for (ei, (p, q)) in piece.edges().iter().enumerate() {
            let a = vk(*p);
            let b = vk(*q);
            let key = if a <= b { (a, b) } else { (b, a) };
            users.entry(key).or_default().push((pi, ei, a, b));
        }
    }
    let total = users.len();
    let shared: Vec<&Vec<(usize, usize, VKey, VKey)>> = users
        .iter()
        .filter(|(_, u)| u.len() == 2)
        .map(|(_, u)| u)
        .collect();
    let bedges: Vec<(usize, usize)> = users
        .iter()
        .filter(|(_, u)| u.len() == 1)
        .map(|(_, u)| (u[0].0, u[0].1))
        .collect();
    let patho: Vec<_> = users.iter().filter(|(_, u)| u.len() >= 3).collect();
    assert_eq!(total, 52, "segment census: unique segments");
    assert_eq!(shared.len(), 12, "segment census: shared segments");
    assert_eq!(bedges.len(), 40, "segment census: boundary segments");
    assert!(patho.is_empty(), "segment census: pathological segments");

    // Shared segments: 8 star-saft + 4 saft-saft; opposite traversal;
    // equal edge keys (the mating contract); the right length classes.
    let mut star_shared = 0;
    let mut saft_shared = 0;
    for u in &shared {
        let [(pi, ei, a1, b1), (pj, ej, a2, b2)] = u.as_slice() else {
            panic!("shared segment {u:?}: user count");
        };
        // opposite directions: (a1 → b1) == (b2 → a2)
        assert!(
            (a1 == b2 && b1 == a2),
            "shared segment {u:?}: not traversed in opposite directions"
        );
        let (p1, q1) = pieces[*pi].edges()[*ei];
        let (p2, q2) = pieces[*pj].edges()[*ej];
        let k1 = edge_key(p1, q1);
        let k2 = edge_key(p2, q2);
        assert!(mates(k1, k2), "shared segment {u:?}: edge keys do not mate");
        let names = [pieces[*pi].id, pieces[*pj].id];
        if names.contains(&"star8") {
            star_shared += 1;
            expect_kq("star-saft mate length²", k1.length_sq, leg2());
        } else {
            saft_shared += 1;
            expect_kq("saft-saft mate length²", k1.length_sq, long2());
        }
    }
    assert_eq!(star_shared, 8, "star-saft mate count");
    assert_eq!(saft_shared, 4, "saft-saft mate count");

    // Boundary walk: adjacency, degree-2 census, single closed
    // 40-cycle in consistent (piece = CCW boundary) direction.
    let mut adj: BTreeMap<VKey, Vec<usize>> = BTreeMap::new();
    for (idx, &(pi, ei)) in bedges.iter().enumerate() {
        let (p, q) = pieces[pi].edges()[ei];
        adj.entry(vk(p)).or_default().push(idx);
        adj.entry(vk(q)).or_default().push(idx);
    }
    assert_eq!(adj.len(), 40, "boundary: distinct vertices");
    for (v, es) in &adj {
        assert_eq!(es.len(), 2, "boundary vertex {v:?}: degree ≠ 2");
    }

    // The walk starts by having traversed edge 0 (order[0] = 0), so
    // `prev` starts at 0: each step excludes the edge just traversed.
    let mut prev = 0;
    let mut cur = vk(pieces[bedges[0].0].edges()[bedges[0].1].1);
    let mut order: Vec<usize> = vec![0];
    let mut flips = 0;
    for _ in 0..39 {
        let nxt: Vec<usize> = adj[&cur].iter().copied().filter(|i| *i != prev).collect();
        assert_eq!(nxt.len(), 1, "boundary walk: stuck at {cur:?}");
        prev = nxt[0];
        assert_ne!(prev, 0, "boundary walk: closed early");
        order.push(prev);
        let (pi, ei) = bedges[prev];
        let (p, q) = pieces[pi].edges()[ei];
        if vk(p) == cur {
            cur = vk(q);
        } else if vk(q) == cur {
            flips += 1;
            cur = vk(p);
        } else {
            panic!("boundary walk: edge not incident to {cur:?}");
        }
    }
    assert_eq!(order.len(), 40, "boundary walk: not a single 40-cycle");
    assert_eq!(flips, 0, "boundary walk: inconsistent direction");

    // The walked boundary polygon equals the pinned b-table up to
    // rotation (both CCW), and its exact signed area is 2·(80 − 52√2).
    let pinned = region_boundary();
    let walked: Vec<VKey> = order.iter().map(|&i| {
        let (pi, ei) = bedges[i];
        vk(pieces[pi].edges()[ei].0)
    }).collect();
    let pinned_keys: Vec<VKey> = pinned.iter().map(|&p| vk(p)).collect();
    let rot = pinned_keys
        .iter()
        .position(|k| *k == walked[0])
        .expect("pinned boundary must contain the walk start");
    for i in 0..40 {
        assert_eq!(
            walked[i],
            pinned_keys[(rot + i) % 40],
            "boundary walk vs pinned b-table at {i}"
        );
    }
    // area2 (shoelace, twice the area) of the boundary polygon:
    // 2·(80 − 52√2) = 160 − 104√2 = q2(320, −208).
    let region_area2 = q2(320, -208);
    expect_kq(
        "boundary walked area²",
        area2(&walked_pts(&pieces, &bedges, &order)),
        region_area2,
    );
    expect_kq("boundary pinned area²", area2(&pinned), region_area2);

    // Area identity: Σ piece areas == boundary area == 80 − 52√2.
    let mut sum = Kq16::ZERO;
    for p in &pieces {
        sum = sum.add(p.area());
    }
    expect_kq(
        "region Σ piece areas == 80 − 52√2",
        sum,
        q2(160, -104), // (160 − 104√2)/2 = 80 − 52√2
    );

    // Bounding box: x and y extent exactly ±(4 − 3√2/2).
    let hw = region_half_width();
    let mut xmin = Kq16::ZERO;
    let mut xmax = Kq16::ZERO;
    let mut ymin = Kq16::ZERO;
    let mut ymax = Kq16::ZERO;
    let mut first = true;
    for p in &pieces {
        for &(x, y) in &p.vertices {
            if first {
                xmin = x;
                xmax = x;
                ymin = y;
                ymax = y;
                first = false;
            }
            // Exact order via the sign of the difference (Kq16 has no
            // total order; sgn(a − b) is the comparison).
            xmin = if x.sub(xmin).sgn() == Ordering::Less { x } else { xmin };
            xmax = if x.sub(xmax).sgn() == Ordering::Greater { x } else { xmax };
            ymin = if y.sub(ymin).sgn() == Ordering::Less { y } else { ymin };
            ymax = if y.sub(ymax).sgn() == Ordering::Greater { y } else { ymax };
        }
    }
    expect_kq("bbox xmin", xmin, hw.neg());
    expect_kq("bbox xmax", xmax, hw);
    expect_kq("bbox ymin", ymin, hw.neg());
    expect_kq("bbox ymax", ymax, hw);
}

/// The walked boundary polygon's vertices: the start point of each
/// walked edge, in walk order (the walk has 0 flips, so consecutive
/// edges share endpoints and this is exactly the boundary polygon's
/// CCW vertex list).
fn walked_pts(
    pieces: &[super::pieces::Piece],
    bedges: &[(usize, usize)],
    order: &[usize],
) -> Vec<Pt> {
    order
        .iter()
        .map(|&i| pieces[bedges[i].0].edges()[bedges[i].1].0)
        .collect()
}

// ---------------------------------------------------------------------
// G3 — float cross-checks (< 1e-9) against certified decimal references
// ---------------------------------------------------------------------

// Certified 50-digit Decimal references (REGION-SPIKE §7 / the port
// check), rounded to 22 significant digits.
const STAR8_AREA_F: f64 = 2.3431457505076198047932; // 8 − 4√2
const SQUARE_AREA_F: f64 = 0.3431457505076198047932; // 6 − 4√2
const RHOMBUS_AREA_F: f64 = 0.2426406871192851464051; // 3√2 − 4
const SAFT_AREA_F: f64 = 0.5147186257614297071899; // 9 − 6√2
const OCTAGON_AREA_F: f64 = 1.6568542494923801952068; // 4√2 − 4
const DIAMOND_AREA_F: f64 = 0.6862915010152396095865; // 12 − 8√2
const CROSS_AREA_F: f64 = 1.3137084989847603904135; // 8√2 − 10 (12-gon D4 cross)
const REGION_AREA_F: f64 = 6.4608947565990574623122; // 80 − 52√2
const STAR_EDGE_F: f64 = 0.4142135623730950488017; // √2 − 1
const SAFT_LONG_F: f64 = 0.5857864376269049511983; // 2 − √2
const DIAMOND_EDGE_F: f64 = 0.8284271247461900976034; // √(12 − 8√2)
const DD_F: f64 = 0.7653668647301795434569; // √(2−√2)
const BBOX_HALF_F: f64 = 1.8786796564403574267987; // 4 − 3√2/2

fn expect_f(label: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() < 1e-9,
        "{label}: float cross-check |{got} − {want}| ≥ 1e-9"
    );
}

/// G3 — float cross-checks: one `< 1e-9` per piece/quantity.
pub fn g3_float_crosschecks() {
    for p in all_pieces() {
        let want = match p.id {
            "star8" => STAR8_AREA_F,
            "square" => SQUARE_AREA_F,
            "rhombus" => RHOMBUS_AREA_F,
            "saft" => SAFT_AREA_F,
            "octagon" => OCTAGON_AREA_F,
            "diamond" => DIAMOND_AREA_F,
            "cross" => CROSS_AREA_F,
            other => panic!("G3: unknown piece {other}"),
        };
        expect_f(&format!("{} area", p.id), p.area().fl(), want);
    }

    // Region: Σ areas and the boundary.
    let pieces = region_pieces();
    let mut sum = Kq16::ZERO;
    for p in &pieces {
        sum = sum.add(p.area());
    }
    expect_f("region Σ areas", sum.fl(), REGION_AREA_F);
    expect_f(
        "boundary pinned area",
        area(&region_boundary()).fl(),
        REGION_AREA_F,
    );

    // Length classes.
    expect_f("star edge length", leg2().fl().sqrt(), STAR_EDGE_F);
    expect_f("saft long-edge length", long2().fl().sqrt(), SAFT_LONG_F);
    expect_f("diamond edge length", diamond2().fl().sqrt(), DIAMOND_EDGE_F);

    // The K16 generator itself: DD float + the exact DD² = 2 − √2.
    expect_f("K16::DD", K16::DD.float(), DD_F);
    assert_eq!(
        K16::DD.mul(K16::DD),
        K16([4, 0, -1, 0]),
        "DD² must be exactly 4 − b² = 2 − √2"
    );
    expect_f("DD² float", K16([4, 0, -1, 0]).float(), SAFT_LONG_F);

    // Bounding box half-width.
    expect_f("bbox half-width", region_half_width().fl(), BBOX_HALF_F);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn g1_star8_exact() {
        let st = star8();
        g1_one("star8", &st.vertices, leg2(), q2(16, -8), [4, 4, 4, 4]);
    }

    #[test]
    fn g1_all_pieces() {
        g1_piece_invariants();
    }

    #[test]
    fn g2_region_edge_mates_exact() {
        g2_region_edge_mates();
    }

    #[test]
    fn g3_float_crosschecks_1e9() {
        g3_float_crosschecks();
    }
}