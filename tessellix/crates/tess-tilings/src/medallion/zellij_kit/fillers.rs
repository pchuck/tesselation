//! The VCVC filler library of Kaplan's Generative Zellij: four derived
//! filler piece classes + the VCVC:0 assembly table + the exact
//! F-batteries.
//!
//! **Honest origin (verbatim, the kit module doc's class statement):**
//! the 8-point/45° skeleton family is source-anchored (Kaplan 2022,
//! Castéra 2010); the filler shapes below are taken from Kaplan's
//! published GenerativeZellij filler library (the companion to
//! *"Generative Zellij"*, Bridges 2022, bridges2022-285), key `VCVC`,
//! cluster 0 — a float-vertex patch table. The exact Q(√2) vertices
//! here are **derived, not transcribed**: every published vertex was
//! snapped to the exact 45°-family Q(√2) lattice (merge tolerance
//! swept over {0.008, 0.012, 0.020}·lmin with lmin = 17.074 the
//! published minimum edge length; the snapped table is stable across
//! the whole sweep, max per-piece deviation 0.0096·lmin). Never
//! claimed: that Kaplan published exact vertex coordinates for these
//! fillers (he does not — the library is floats), or that the filler
//! proportions are Castéra's inventory.
//!
//! ## The four filler classes (canonical instances)
//!
//! - [`hex_long_unit`] — hexagon: 2 long edges (2−√2) + 4 unit edges
//!   (1); angles [135°, 135°, 135°, 90°, 135°, 90°]; area 2√2 − 1.
//! - [`hex_sq2_unit`] — hexagon: 2 √2-edges + 4 unit edges; angles
//!   [135°, 90°, 135°, 135°, 90°, 135°]; area 3.
//! - [`kite_leg_unit`] — kite: 2 unit edges + 2 leg edges (√2−1, the
//!   star-edge class); angles [45°, 90°, 135°, 90°]; area √2 − 1.
//! - [`dart_long_sq2`] — dart: 2 long edges (2−√2) + 2 √2-edges;
//!   angles [45°, 225°, 45°, 45°] (one reflex); area 2 − √2.
//!
//! The length classes are the kit's own: **leg** = √2−1 (length² =
//! 3 − 2√2, the star-edge/saft-leg class), **long** = 2−√2 (length² =
//! 6 − 4√2, the saft-long class), plus the two new classes this
//! module declares: **unit** (length² = 1) and **√2** (length² = 2).
//!
//! ## VCVC:0 — [`vcvc0_pieces`]
//!
//! The published cluster 0 of key `VCVC`, in published si order: 4
//! unit 8-point stars (pure translations of the kit star8 — cyclic
//! offset 15, rotation 0°), 2 hexagon(long+unit), 4 hexagon(√2+unit),
//! 8 kites (all eight 45°-orientations), 2 darts (long+√2) — 20
//! pieces, V = 81, E = 100 unique segments (40 shared + 60 boundary),
//! 21 interior vertices each with an exact 360° angle sum, a single
//! CCW 60-segment boundary cycle, exact area 38 − 6√2. The F-batteries
//! re-derive every invariant independently (exact Kq16 arithmetic;
//! floats only in F3's 1e-9 cross-checks, honestly labeled).
//!
//! The rendered evaluation surface of this table is the
//! [`zellij-vcvc-filler-patch`](crate::families::islamic::zellij_vcvc_filler_patch)
//! finite-patch card; this module stays data + tests (the kit's rule:
//! no `Tiling`, no registry entry of its own).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use crate::medallion::monster::n16::Kq16;

use super::edges::{edge_key, mates, Orientation};
use super::pieces::{area, area2, pt_sub, q2, star8, Origin, Piece, Pt};

// ---------------------------------------------------------------------
// Exact length-class constants (Q(√2) ⊂ K16, via the q2 embedding)
// ---------------------------------------------------------------------

/// unit² = 1 — the unit edge class (new in this module).
fn unit2() -> Kq16 {
    q2(2, 0)
}
/// (√2)² = 2 — the √2 edge class (new in this module).
fn sq2sq() -> Kq16 {
    q2(4, 0)
}
/// leg² = (√2−1)² = 3 − 2√2 — the kit star-edge / saft-leg class.
fn leg2() -> Kq16 {
    q2(6, -4)
}
/// long² = (2−√2)² = 6 − 4√2 — the kit saft-long / skeleton class.
fn long2() -> Kq16 {
    q2(12, -8)
}

/// The length-class index of an exact length²: [unit, √2, leg, long].
fn class_idx(l2: Kq16) -> usize {
    if l2.eq_x(unit2()) {
        0
    } else if l2.eq_x(sq2sq()) {
        1
    } else if l2.eq_x(leg2()) {
        2
    } else if l2.eq_x(long2()) {
        3
    } else {
        panic!("class_idx: edge length² is not a declared class (≈ {})", l2.fl());
    }
}

/// The class name of a placement id ("kite-leg-unit-3" →
/// "kite-leg-unit").
fn class_of(id: &str) -> &str {
    id.rsplit_once('-').map(|(c, _)| c).unwrap_or(id)
}

// ---------------------------------------------------------------------
// The four derived filler piece classes (canonical instances)
// ---------------------------------------------------------------------

const FILLER_PROVENANCE: &str =
    "GenerativeZellij VCVC:0 filler class (Kaplan, Generative Zellij, Bridges 2022); \
     exact Q(sqrt2) vertices derived by 45-degree lattice snap of the published \
     float table — not transcribed";

const STAR_PLACEMENT_PROVENANCE: &str =
    "kit star8 shape (two overlapping squares, Kaplan 2022 / Castéra 2010); \
     placement translated to its published VCVC:0 slot (float table, \
     lattice-snapped) — shape exact";

/// Hexagon filler (long + unit): 2 long edges (2−√2) + 4 unit edges;
/// angles [3,3,3,2,3,2] in 45°-units; area 2√2 − 1. Canonical
/// instance = VCVC:0 placement si02.
pub fn hex_long_unit() -> Piece {
    Piece {
        id: "hex-long-unit",
        name: "hexagon filler (long + unit)",
        origin: Origin::Derived,
        provenance: FILLER_PROVENANCE,
        vertices: vec![
            (q2(0, 2), q2(-2, 0)),
            (q2(0, 2), q2(2, -2)),
            (q2(2, 0), q2(0, 0)),
            (q2(0, 0), q2(0, 0)),
            (q2(0, 0), q2(-2, 0)),
            (q2(0, 1), q2(-2, -1)),
        ],
    }
}

/// Hexagon filler (√2 + unit): 2 √2-edges + 4 unit edges; angles
/// [3,2,3,3,2,3] in 45°-units; area 3. Canonical instance = VCVC:0
/// placement si04.
pub fn hex_sq2_unit() -> Piece {
    Piece {
        id: "hex-sq2-unit",
        name: "hexagon filler (sqrt2 + unit)",
        origin: Origin::Derived,
        provenance: FILLER_PROVENANCE,
        vertices: vec![
            (q2(2, 2), q2(0, 0)),
            (q2(2, 3), q2(0, 1)),
            (q2(2, 2), q2(0, 2)),
            (q2(2, 0), q2(0, 2)),
            (q2(2, -1), q2(0, 1)),
            (q2(2, 0), q2(0, 0)),
        ],
    }
}

/// Kite filler (unit + leg): 2 unit edges + 2 leg edges (√2−1, the
/// star-edge class); angles [1,2,3,2] in 45°-units; area √2 − 1.
/// Canonical instance = VCVC:0 placement si10.
pub fn kite_leg_unit() -> Piece {
    Piece {
        id: "kite-leg-unit",
        name: "kite filler (unit + leg)",
        origin: Origin::Derived,
        provenance: FILLER_PROVENANCE,
        vertices: vec![
            (q2(2, 0), q2(0, 0)),
            (q2(2, -1), q2(0, 1)),
            (q2(0, 0), q2(-2, 2)),
            (q2(0, 0), q2(0, 0)),
        ],
    }
}

/// Dart filler (long + √2): 2 long edges (2−√2) + 2 √2-edges; angles
/// [1,5,1,1] in 45°-units (one reflex 225°); area 2 − √2. Canonical
/// instance = VCVC:0 placement si18.
pub fn dart_long_sq2() -> Piece {
    Piece {
        id: "dart-long-sq2",
        name: "dart filler (long + sqrt2)",
        origin: Origin::Derived,
        provenance: FILLER_PROVENANCE,
        vertices: vec![
            (q2(-2, 0), q2(-4, 0)),
            (q2(0, -2), q2(-6, 2)),
            (q2(0, -2), q2(-2, 0)),
            (q2(-2, -2), q2(-4, 0)),
        ],
    }
}

/// The VCVC:0 assembly: the 20 placed pieces of Kaplan's published
/// GenerativeZellij filler key `VCVC`, cluster 0, in published si
/// order (si00..si19) — the exact table the card emits.
pub fn vcvc0_pieces() -> Vec<Piece> {
    fn star(id: &'static str, vertices: Vec<Pt>) -> Piece {
        Piece {
            id,
            name: "8-point star placement",
            origin: Origin::SourceAnchored,
            provenance: STAR_PLACEMENT_PROVENANCE,
            vertices,
        }
    }
    fn filler(
        id: &'static str,
        name: &'static str,
        vertices: Vec<Pt>,
    ) -> Piece {
        Piece {
            id,
            name,
            origin: Origin::Derived,
            provenance: FILLER_PROVENANCE,
            vertices,
        }
    }
    vec![
        // si00 star8
        star("star8-0", vec![
            (q2(0, 0), q2(-2, 2)),
            (q2(2, -1), q2(0, 1)),
            (q2(0, 0), q2(2, 0)),
            (q2(0, 0), q2(0, 2)),
            (q2(2, -2), q2(0, 2)),
            (q2(0, -1), q2(2, 1)),
            (q2(-2, 0), q2(0, 2)),
            (q2(0, -2), q2(0, 2)),
            (q2(0, -2), q2(2, 0)),
            (q2(-2, -1), q2(0, 1)),
            (q2(0, -2), q2(-2, 2)),
            (q2(0, -2), q2(0, 0)),
            (q2(-2, 0), q2(0, 0)),
            (q2(0, -1), q2(-2, 1)),
            (q2(2, -2), q2(0, 0)),
            (q2(0, 0), q2(0, 0)),
        ]),
        // si01 star8
        star("star8-1", vec![
            (q2(4, 4), q2(-2, 2)),
            (q2(6, 3), q2(0, 1)),
            (q2(4, 4), q2(2, 0)),
            (q2(4, 4), q2(0, 2)),
            (q2(6, 2), q2(0, 2)),
            (q2(4, 3), q2(2, 1)),
            (q2(2, 4), q2(0, 2)),
            (q2(4, 2), q2(0, 2)),
            (q2(4, 2), q2(2, 0)),
            (q2(2, 3), q2(0, 1)),
            (q2(4, 2), q2(-2, 2)),
            (q2(4, 2), q2(0, 0)),
            (q2(2, 4), q2(0, 0)),
            (q2(4, 3), q2(-2, 1)),
            (q2(6, 2), q2(0, 0)),
            (q2(4, 4), q2(0, 0)),
        ]),
        // si02 hex-long-unit (canonical)
        filler("hex-long-unit-0", "hexagon filler (long + unit) placement", vec![
            (q2(0, 2), q2(-2, 0)),
            (q2(0, 2), q2(2, -2)),
            (q2(2, 0), q2(0, 0)),
            (q2(0, 0), q2(0, 0)),
            (q2(0, 0), q2(-2, 0)),
            (q2(0, 1), q2(-2, -1)),
        ]),
        // si03 hex-long-unit
        filler("hex-long-unit-1", "hexagon filler (long + unit) placement", vec![
            (q2(0, -2), q2(-2, 0)),
            (q2(0, -2), q2(-6, 2)),
            (q2(-2, 0), q2(-4, 0)),
            (q2(0, 0), q2(-4, 0)),
            (q2(0, 0), q2(-2, 0)),
            (q2(0, -1), q2(-2, 1)),
        ]),
        // si04 hex-sq2-unit (canonical)
        filler("hex-sq2-unit-0", "hexagon filler (sqrt2 + unit) placement", vec![
            (q2(2, 2), q2(0, 0)),
            (q2(2, 3), q2(0, 1)),
            (q2(2, 2), q2(0, 2)),
            (q2(2, 0), q2(0, 2)),
            (q2(2, -1), q2(0, 1)),
            (q2(2, 0), q2(0, 0)),
        ]),
        // si05 star8
        star("star8-2", vec![
            (q2(-4, -2), q2(-6, 0)),
            (q2(-2, -3), q2(-4, -1)),
            (q2(-4, -2), q2(-2, -2)),
            (q2(-4, -2), q2(-4, 0)),
            (q2(-2, -4), q2(-4, 0)),
            (q2(-4, -3), q2(-2, -1)),
            (q2(-6, -2), q2(-4, 0)),
            (q2(-4, -4), q2(-4, 0)),
            (q2(-4, -4), q2(-2, -2)),
            (q2(-6, -3), q2(-4, -1)),
            (q2(-4, -4), q2(-6, 0)),
            (q2(-4, -4), q2(-4, -2)),
            (q2(-6, -2), q2(-4, -2)),
            (q2(-4, -3), q2(-6, -1)),
            (q2(-2, -4), q2(-4, -2)),
            (q2(-4, -2), q2(-4, -2)),
        ]),
        // si06 star8
        star("star8-3", vec![
            (q2(0, 2), q2(-6, 0)),
            (q2(2, 1), q2(-4, -1)),
            (q2(0, 2), q2(-2, -2)),
            (q2(0, 2), q2(-4, 0)),
            (q2(2, 0), q2(-4, 0)),
            (q2(0, 1), q2(-2, -1)),
            (q2(-2, 2), q2(-4, 0)),
            (q2(0, 0), q2(-4, 0)),
            (q2(0, 0), q2(-2, -2)),
            (q2(-2, 1), q2(-4, -1)),
            (q2(0, 0), q2(-6, 0)),
            (q2(0, 0), q2(-4, -2)),
            (q2(-2, 2), q2(-4, -2)),
            (q2(0, 1), q2(-6, -1)),
            (q2(2, 0), q2(-4, -2)),
            (q2(0, 2), q2(-4, -2)),
        ]),
        // si07 hex-sq2-unit
        filler("hex-sq2-unit-1", "hexagon filler (sqrt2 + unit) placement", vec![
            (q2(-2, 0), q2(-4, -2)),
            (q2(-2, 1), q2(-4, -1)),
            (q2(-2, 0), q2(-4, 0)),
            (q2(-2, -2), q2(-4, 0)),
            (q2(-2, -3), q2(-4, -1)),
            (q2(-2, -2), q2(-4, -2)),
        ]),
        // si08 hex-sq2-unit
        filler("hex-sq2-unit-2", "hexagon filler (sqrt2 + unit) placement", vec![
            (q2(0, -2), q2(-2, 0)),
            (q2(0, -2), q2(0, 0)),
            (q2(-2, -2), q2(0, 0)),
            (q2(-4, -2), q2(-2, 0)),
            (q2(-4, -2), q2(-4, 0)),
            (q2(-2, -2), q2(-4, 0)),
        ]),
        // si09 hex-sq2-unit
        filler("hex-sq2-unit-3", "hexagon filler (sqrt2 + unit) placement", vec![
            (q2(4, 2), q2(-2, 0)),
            (q2(4, 2), q2(0, 0)),
            (q2(2, 2), q2(0, 0)),
            (q2(0, 2), q2(-2, 0)),
            (q2(0, 2), q2(-4, 0)),
            (q2(2, 2), q2(-4, 0)),
        ]),
        // si10 kite-leg-unit (canonical)
        filler("kite-leg-unit-0", "kite filler (unit + leg) placement", vec![
            (q2(2, 0), q2(0, 0)),
            (q2(2, -1), q2(0, 1)),
            (q2(0, 0), q2(-2, 2)),
            (q2(0, 0), q2(0, 0)),
        ]),
        // si11 kite-leg-unit
        filler("kite-leg-unit-1", "kite filler (unit + leg) placement", vec![
            (q2(-2, -2), q2(-4, 0)),
            (q2(-4, -2), q2(-4, 0)),
            (q2(-4, -2), q2(-2, -2)),
            (q2(-2, -3), q2(-4, -1)),
        ]),
        // si12 kite-leg-unit
        filler("kite-leg-unit-2", "kite filler (unit + leg) placement", vec![
            (q2(2, 2), q2(0, 0)),
            (q2(4, 2), q2(0, 0)),
            (q2(4, 2), q2(-2, 2)),
            (q2(2, 3), q2(0, 1)),
        ]),
        // si13 kite-leg-unit
        filler("kite-leg-unit-3", "kite filler (unit + leg) placement", vec![
            (q2(-2, 0), q2(-4, 0)),
            (q2(-2, 1), q2(-4, -1)),
            (q2(0, 0), q2(-2, -2)),
            (q2(0, 0), q2(-4, 0)),
        ]),
        // si14 kite-leg-unit
        filler("kite-leg-unit-4", "kite filler (unit + leg) placement", vec![
            (q2(0, -2), q2(-2, 0)),
            (q2(0, -1), q2(-2, 1)),
            (q2(-2, 0), q2(0, 0)),
            (q2(0, -2), q2(0, 0)),
        ]),
        // si15 kite-leg-unit
        filler("kite-leg-unit-5", "kite filler (unit + leg) placement", vec![
            (q2(0, 0), q2(-2, 0)),
            (q2(0, 0), q2(0, 0)),
            (q2(2, -2), q2(0, 0)),
            (q2(0, -1), q2(-2, 1)),
        ]),
        // si16 kite-leg-unit
        filler("kite-leg-unit-6", "kite filler (unit + leg) placement", vec![
            (q2(0, 2), q2(-2, 0)),
            (q2(0, 1), q2(-2, -1)),
            (q2(2, 0), q2(-4, 0)),
            (q2(0, 2), q2(-4, 0)),
        ]),
        // si17 kite-leg-unit
        filler("kite-leg-unit-7", "kite filler (unit + leg) placement", vec![
            (q2(0, 0), q2(-2, 0)),
            (q2(0, 0), q2(-4, 0)),
            (q2(-2, 2), q2(-4, 0)),
            (q2(0, 1), q2(-2, -1)),
        ]),
        // si18 dart-long-sq2 (canonical)
        filler("dart-long-sq2-0", "dart filler (long + sqrt2) placement", vec![
            (q2(-2, 0), q2(-4, 0)),
            (q2(0, -2), q2(-6, 2)),
            (q2(0, -2), q2(-2, 0)),
            (q2(-2, -2), q2(-4, 0)),
        ]),
        // si19 dart-long-sq2
        filler("dart-long-sq2-1", "dart filler (long + sqrt2) placement", vec![
            (q2(2, 0), q2(0, 0)),
            (q2(0, 2), q2(2, -2)),
            (q2(0, 2), q2(-2, 0)),
            (q2(2, 2), q2(0, 0)),
        ]),
    ]
}

// ---------------------------------------------------------------------
// Exact-arithmetic helpers (zero floats in the checked path)
// ---------------------------------------------------------------------

/// The canonical exact vertex key: Kq16 is gcd-reduced canonical form
/// (the n16.rs contract), so raw tuple equality IS exact equality
/// (the batteries.rs VKey pattern).
type VKey = ([i64; 4], i64, [i64; 4], i64);

fn vk(p: Pt) -> VKey {
    (p.0.n.0, p.0.den, p.1.n.0, p.1.den)
}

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
/// Deg135] counts (the batteries.rs pattern).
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

/// The exact length-class census of a piece's edges, as
/// [unit, √2, leg, long] counts.
fn length_census(vertices: &[Pt]) -> [usize; 4] {
    let mut c = [0usize; 4];
    let n = vertices.len();
    for i in 0..n {
        let k = edge_key(vertices[i], vertices[(i + 1) % n]);
        c[class_idx(k.length_sq)] += 1;
    }
    c
}

/// The exact edge-direction index (0..7, multiples of 45°, CCW from
/// +x) of a Q(√2) vector in the 45° family — exact sign tests only.
fn dir_index(d: (Kq16, Kq16)) -> i32 {
    let (dx, dy) = d;
    let zx = dx.eq_x(Kq16::ZERO);
    let zy = dy.eq_x(Kq16::ZERO);
    if zy {
        assert!(!zx, "dir_index: zero edge");
        return if dx.sgn() == Ordering::Greater { 0 } else { 4 };
    }
    if zx {
        return if dy.sgn() == Ordering::Greater { 2 } else { 6 };
    }
    // diagonal: the 45° family requires |dx| == |dy| exactly
    assert!(
        dx.mul(dx).eq_x(dy.mul(dy)),
        "dir_index: edge not in the 45° family"
    );
    match (dx.sgn(), dy.sgn()) {
        (Ordering::Greater, Ordering::Greater) => 1,
        (Ordering::Less, Ordering::Greater) => 3,
        (Ordering::Less, Ordering::Less) => 5,
        (Ordering::Greater, Ordering::Less) => 7,
        _ => panic!("dir_index: zero component"),
    }
}

/// The exact interior angle at vertex `i` of a CCW piece, in 45°-units
/// (1..=7; 0 = cusp and 8 = full are excluded by the geometry — the
/// cusp case panics). Computed from exact edge-direction indices; no
/// floats anywhere in the checked path.
fn interior_angle_units(vertices: &[Pt], i: usize) -> i32 {
    let n = vertices.len();
    let d_in = pt_sub(vertices[i], vertices[(i + n - 1) % n]);
    let d_out = pt_sub(vertices[(i + 1) % n], vertices[i]);
    let mut t = (dir_index(d_out) - dir_index(d_in)).rem_euclid(8);
    if t > 4 {
        t -= 8;
    }
    assert_ne!(t, 4, "interior_angle: cusp/reversal corner");
    4 - t
}

/// Exact rotation by k·45° about the origin, in Q(√2) ⊂ K16
/// (h = √2/2 = q2(0,1)):
/// k=1: (h(x−y), h(x+y)); k=3: (h(−x−y), h(x−y)); k=5: (h(−x+y),
/// h(−x−y)); k=7: (h(x+y), h(y−x)); the axis cases are exact.
fn rot_k(k: u8, p: Pt) -> Pt {
    let (x, y) = p;
    let h = q2(0, 1);
    match k {
        0 => (x, y),
        1 => (h.mul(x.sub(y)), h.mul(x.add(y))),
        2 => (y.neg(), x),
        3 => (h.mul(x.add(y).neg()), h.mul(x.sub(y))),
        4 => (x.neg(), y.neg()),
        5 => (h.mul(y.sub(x)), h.mul(x.add(y).neg())),
        6 => (y, x.neg()),
        7 => (h.mul(x.add(y)), h.mul(y.sub(x))),
        _ => panic!("rot_k: k must be 0..7"),
    }
}

/// Does the pinned rigid congruence hold exactly: P[i] == R_k(C[(i+j)
/// % n]) + t for the translation t determined by vertex 0? (Every
/// orientation-preserving rigid motion of the 45° family is a
/// rotation about the origin composed with a translation.)
fn congruence_holds(p: &[Pt], c: &[Pt], k: u8, j: usize) -> bool {
    let n = c.len();
    if p.len() != n || j >= n {
        return false;
    }
    let rc: Vec<Pt> = c.iter().map(|&q| rot_k(k, q)).collect();
    let t = (p[0].0.sub(rc[j].0), p[0].1.sub(rc[j].1));
    (0..n).all(|i| {
        let r = rc[(i + j) % n];
        p[i].0.eq_x(r.0.add(t.0)) && p[i].1.eq_x(r.1.add(t.1))
    })
}

/// Per-vertex exact angle-sum census: (angle-sum map in 45°-units,
/// piece-incidence map).
fn angle_census(pieces: &[Piece]) -> (BTreeMap<VKey, i32>, BTreeMap<VKey, BTreeSet<usize>>) {
    let mut sums: BTreeMap<VKey, i32> = BTreeMap::new();
    let mut inc: BTreeMap<VKey, BTreeSet<usize>> = BTreeMap::new();
    for (pi, p) in pieces.iter().enumerate() {
        let n = p.vertices.len();
        for i in 0..n {
            let v = vk(p.vertices[i]);
            *sums.entry(v).or_default() += interior_angle_units(&p.vertices, i);
            inc.entry(v).or_default().insert(pi);
        }
    }
    (sums, inc)
}

// ---------------------------------------------------------------------
// F1 — per-class exact invariants
// ---------------------------------------------------------------------

/// F1 for one mixed-edge-class piece: CCW, exact area, orientation
/// census, length-class census, and the exact 45°-unit angle list
/// (canonical vertex order).
fn f1_one(
    label: &str,
    vertices: &[Pt],
    area_want: Kq16,
    orient_want: [usize; 4],
    len_want: [usize; 4],
    angles_want: &[i32],
) {
    expect_ccw(label, area2(vertices));
    expect_kq(&format!("{label} area"), area(vertices), area_want);
    assert_eq!(
        orientation_census(vertices),
        orient_want,
        "{label}: orientation census"
    );
    assert_eq!(length_census(vertices), len_want, "{label}: length-class census");
    let angles: Vec<i32> = (0..vertices.len())
        .map(|i| interior_angle_units(vertices, i))
        .collect();
    assert_eq!(angles, angles_want, "{label}: angles45");
    // The angle sum must be (nv − 2)·180° = (nv − 2)·4 units.
    assert_eq!(
        angles.iter().sum::<i32>(),
        (vertices.len() as i32 - 2) * 4,
        "{label}: angle sum vs polygon identity"
    );
}

/// F1 — the four filler classes, exact. (The kit star8 itself is
/// pinned by the kit's G1 battery; the star8 placements are pinned by
/// F2's translation congruences.) Panics with a named failure on
/// drift.
pub fn f1_filler_piece_invariants() {
    // hexagon (long + unit): 2 long + 4 unit; area 2√2 − 1;
    // census [1,1,2,2]; angles [3,3,3,2,3,2].
    f1_one(
        "hex-long-unit",
        &hex_long_unit().vertices,
        q2(-2, 4),    // 2√2 − 1
        [1, 1, 2, 2],
        [4, 0, 0, 2], // [unit, √2, leg, long]
        &[3, 3, 3, 2, 3, 2],
    );

    // hexagon (√2 + unit): 2 √2 + 4 unit; area 3; census [2,2,0,2];
    // angles [3,2,3,3,2,3].
    f1_one(
        "hex-sq2-unit",
        &hex_sq2_unit().vertices,
        q2(6, 0), // 3
        [2, 2, 0, 2],
        [4, 2, 0, 0],
        &[3, 2, 3, 3, 2, 3],
    );

    // kite (unit + leg): 2 unit + 2 leg; area √2 − 1; census
    // [1,1,1,1]; angles [1,2,3,2].
    f1_one(
        "kite-leg-unit",
        &kite_leg_unit().vertices,
        q2(-2, 2), // √2 − 1
        [1, 1, 1, 1],
        [2, 0, 2, 0],
        &[1, 2, 3, 2],
    );

    // dart (long + √2): 2 long + 2 √2; area 2 − √2; census
    // [1,1,1,1]; angles [1,5,1,1] (one reflex 225°).
    f1_one(
        "dart-long-sq2",
        &dart_long_sq2().vertices,
        q2(4, -2), // 2 − √2
        [1, 1, 1, 1],
        [0, 2, 0, 2],
        &[1, 5, 1, 1],
    );
}

// ---------------------------------------------------------------------
// F2 — the VCVC:0 region: congruences, segment census, mates, boundary
// walk, angle sums, area identity, bbox
// ---------------------------------------------------------------------

/// The pinned per-placement rigid congruences (k, j) — rotation index
/// k (k·45° about the origin) + cyclic vertex offset j — verified
/// exactly by [`congruence_holds`]. The four star8 placements are pure
/// translations of the kit star8 (k = 0, cyclic offset 15); the eight
/// kites realize all eight 45°-orientations (k = 0..7).
const VCVC0_CONGRUENCES: [(u8, usize); 20] = [
    (0, 15), (0, 15),                                   // si00, si01: star8
    (0, 0), (4, 0),                                     // si02, si03: hex-long-unit
    (0, 0),                                             // si04: hex-sq2-unit (canonical)
    (0, 15), (0, 15),                                   // si05, si06: star8
    (0, 0), (1, 0), (1, 0),                             // si07..si09: hex-sq2-unit
    (0, 0), (1, 0), (5, 0), (4, 0), (6, 0), (7, 0), (2, 0), (3, 0), // si10..si17: kites
    (0, 0), (4, 0),                                     // si18, si19: darts
];

/// F2 — the VCVC:0 region: every invariant exact. Panics with a named
/// failure on drift.
pub fn f2_vcvc0_region() {
    let pieces = vcvc0_pieces();
    assert_eq!(pieces.len(), 20, "VCVC:0 must have 20 pieces");

    // --- per-placement class facts + pinned rigid congruences ---
    let canon_star = star8();
    let canon_hlu = hex_long_unit();
    let canon_hsu = hex_sq2_unit();
    let canon_kite = kite_leg_unit();
    let canon_dart = dart_long_sq2();
    for (si, p) in pieces.iter().enumerate() {
        let canon = match si {
            0 | 1 | 5 | 6 => &canon_star,
            2 | 3 => &canon_hlu,
            4 | 7 | 8 | 9 => &canon_hsu,
            10..=17 => &canon_kite,
            _ => &canon_dart,
        };
        let (k, j) = VCVC0_CONGRUENCES[si];
        assert!(
            congruence_holds(&p.vertices, &canon.vertices, k, j),
            "si{si:02} ({}): pinned rigid congruence (k={k}, j={j}) fails",
            p.id
        );
        // The class facts follow from the congruence, but pin them
        // directly too (the g2 saft-loop pattern): exact area + the
        // class length census.
        let want_area = match si {
            0 | 1 | 5 | 6 => q2(16, -8), // star8: 8 − 4√2
            2 | 3 => q2(-2, 4),          // 2√2 − 1
            4 | 7 | 8 | 9 => q2(6, 0),   // 3
            10..=17 => q2(-2, 2),        // kite: √2 − 1
            _ => q2(4, -2),              // dart: 2 − √2
        };
        expect_kq(&format!("{} area", p.id), area(&p.vertices), want_area);
        let want_len = match si {
            0 | 1 | 5 | 6 => [0, 0, 16, 0], // star8: 16 legs
            2 | 3 => [4, 0, 0, 2],
            4 | 7 | 8 | 9 => [4, 2, 0, 0],
            10..=17 => [2, 0, 2, 0],
            _ => [0, 2, 0, 2],
        };
        assert_eq!(
            length_census(&p.vertices),
            want_len,
            "{}: length-class census",
            p.id
        );
    }
    // The kite octet realizes all eight orientations (the record).
    let kite_rs: BTreeSet<u8> = (10..=17).map(|si| VCVC0_CONGRUENCES[si].0).collect();
    assert_eq!(kite_rs, BTreeSet::from([0, 1, 2, 3, 4, 5, 6, 7]), "kite orientations");

    // --- segment census over all directed piece edges ---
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
    assert_eq!(total, 100, "segment census: unique segments");
    assert_eq!(shared.len(), 40, "segment census: shared segments");
    assert_eq!(bedges.len(), 60, "segment census: boundary segments");
    assert!(patho.is_empty(), "segment census: pathological segments");

    // Shared segments: opposite traversal + mating edge keys (the
    // contract) + the pinned pair and length-class censuses.
    let mut pair_census: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    let mut shared_len = [0usize; 4];
    for u in &shared {
        assert_eq!(u.len(), 2, "shared segment {u:?}: user count");
        let (pi, ei, a1, b1) = u[0];
        let (pj, ej, a2, b2) = u[1];
        assert!(
            a1 == b2 && b1 == a2,
            "shared segment {u:?}: not traversed in opposite directions"
        );
        let (p1, q1) = pieces[pi].edges()[ei];
        let (p2, q2v) = pieces[pj].edges()[ej];
        let k1 = edge_key(p1, q1);
        let k2 = edge_key(p2, q2v);
        assert!(mates(k1, k2), "shared segment {u:?}: edge keys do not mate");
        let ci = class_of(pieces[pi].id);
        let cj = class_of(pieces[pj].id);
        let key = if ci <= cj { (ci, cj) } else { (cj, ci) };
        *pair_census.entry(key).or_default() += 1;
        shared_len[class_idx(k1.length_sq)] += 1;
    }
    assert_eq!(
        pair_census,
        BTreeMap::from([
            (("dart-long-sq2", "hex-long-unit"), 4),
            (("dart-long-sq2", "hex-sq2-unit"), 4),
            (("hex-long-unit", "kite-leg-unit"), 8),
            (("hex-sq2-unit", "kite-leg-unit"), 8),
            (("kite-leg-unit", "star8"), 16),
        ]),
        "shared pair census"
    );
    assert_eq!(shared_len, [16, 4, 16, 4], "shared length-class census");

    // Boundary length-class census.
    let mut bnd_len = [0usize; 4];
    for &(pi, ei) in &bedges {
        let (p, q) = pieces[pi].edges()[ei];
        let k = edge_key(p, q);
        bnd_len[class_idx(k.length_sq)] += 1;
    }
    assert_eq!(bnd_len, [8, 4, 48, 0], "boundary length-class census");

    // --- boundary walk: degree 2, single closed 60-cycle, 0 flips ---
    let mut adj: BTreeMap<VKey, Vec<usize>> = BTreeMap::new();
    for (idx, &(pi, ei)) in bedges.iter().enumerate() {
        let (p, q) = pieces[pi].edges()[ei];
        adj.entry(vk(p)).or_default().push(idx);
        adj.entry(vk(q)).or_default().push(idx);
    }
    assert_eq!(adj.len(), 60, "boundary: distinct vertices");
    for (v, es) in &adj {
        assert_eq!(es.len(), 2, "boundary vertex {v:?}: degree ≠ 2");
    }
    let mut prev = 0;
    let mut cur = vk(pieces[bedges[0].0].edges()[bedges[0].1].1);
    let mut order: Vec<usize> = vec![0];
    let mut flips = 0;
    for _ in 0..59 {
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
    assert_eq!(order.len(), 60, "boundary walk: not a single 60-cycle");
    assert_eq!(flips, 0, "boundary walk: inconsistent direction");

    // The walked boundary polygon's exact signed area2 is
    // 2·(38 − 6√2) = 76 − 12√2 = q2(152, −24).
    let walked: Vec<Pt> = order
        .iter()
        .map(|&i| pieces[bedges[i].0].edges()[bedges[i].1].0)
        .collect();
    expect_kq("boundary walked area²", area2(&walked), q2(152, -24));

    // --- area identity: Σ piece areas == 38 − 6√2 ---
    let mut sum = Kq16::ZERO;
    for p in &pieces {
        sum = sum.add(p.area());
    }
    expect_kq("region Σ piece areas == 38 − 6√2", sum, q2(76, -12));

    // --- vertex + angle census (exact integer angle sums) ---
    let (sums, inc) = angle_census(&pieces);
    assert_eq!(sums.len(), 81, "vertex census: distinct vertices");
    let mut hist: BTreeMap<i32, usize> = BTreeMap::new();
    for s in sums.values() {
        *hist.entry(*s).or_default() += 1;
    }
    assert_eq!(
        hist,
        BTreeMap::from([(2, 20), (3, 8), (5, 24), (6, 8), (8, 21)]),
        "angle-sum histogram (45°-units)"
    );
    // The interior vertices are exactly the 21 with a 360° (= 8-unit)
    // angle sum; the complement is exactly the 60-vertex boundary
    // walk.
    let boundary: BTreeSet<VKey> = order.iter().map(|&i| vk(pieces[bedges[i].0].edges()[bedges[i].1].0)).collect();
    assert_eq!(boundary.len(), 60, "boundary walk: distinct vertices");
    let interior: Vec<VKey> = sums.keys().filter(|v| !boundary.contains(v)).copied().collect();
    assert_eq!(interior.len(), 21, "interior vertex count");
    for v in &interior {
        assert_eq!(sums[v], 8, "interior vertex {v:?}: angle sum ≠ 360°");
    }
    // Boundary incidence: 52 vertices carry one piece angle, 8 carry
    // three (the pinch points of the rim).
    let mut binc: BTreeMap<usize, usize> = BTreeMap::new();
    for v in &boundary {
        *binc.entry(inc[v].len()).or_default() += 1;
    }
    assert_eq!(binc, BTreeMap::from([(1, 52), (3, 8)]), "boundary incidence census");

    // --- bounding box (exact via sgn) ---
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
            xmin = if x.sub(xmin).sgn() == Ordering::Less { x } else { xmin };
            xmax = if x.sub(xmax).sgn() == Ordering::Greater { x } else { xmax };
            ymin = if y.sub(ymin).sgn() == Ordering::Less { y } else { ymin };
            ymax = if y.sub(ymax).sgn() == Ordering::Greater { y } else { ymax };
        }
    }
    expect_kq("bbox xmin", xmin, q2(-6, -3));
    expect_kq("bbox xmax", xmax, q2(6, 3));
    expect_kq("bbox ymin", ymin, q2(-6, -1));
    expect_kq("bbox ymax", ymax, q2(2, 1));
}

// ---------------------------------------------------------------------
// F3 — float cross-checks (< 1e-9) against certified decimal references
// ---------------------------------------------------------------------

// Certified 50-digit Decimal references (the extract_vcvc.py Decimal
// battery), rounded to 22 significant digits (the batteries.rs
// convention).
const HEXLU_AREA_F: f64 = 1.8284271247461900976034;   // 2√2 − 1
const HEXSU_AREA_F: f64 = 3.0;
const KITE_AREA_F: f64 = 0.4142135623730950488017;    // √2 − 1
const DART_AREA_F: f64 = 0.5857864376269049511983;    // 2 − √2
const REGION_AREA_F: f64 = 29.5147186257614297071899; // 38 − 6√2
const UNIT_LEN_F: f64 = 1.0;
const SQ2_LEN_F: f64 = 1.4142135623730950488017;      // √2
const LEG_LEN_F: f64 = 0.4142135623730950488017;      // √2 − 1
const LONG_LEN_F: f64 = 0.5857864376269049511983;     // 2 − √2
const BBOX_X_F: f64 = 5.1213203435596425732025;       // (6 + 3√2)/2
const BBOX_YMIN_F: f64 = -3.7071067811865475244008;   // −(6 + √2)/2
const BBOX_YMAX_F: f64 = 1.7071067811865475244008;    // (2 + √2)/2

fn expect_f(label: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() < 1e-9,
        "{label}: float cross-check |{got} − {want}| ≥ 1e-9"
    );
}

/// F3 — float cross-checks: one `< 1e-9` per class/quantity against
/// the certified decimals, plus the interior-vertex 360° check as a
/// FLOAT cross-check (honestly labeled: the exact content is F2's
/// integer angle-sum battery — this is the independent emission-side
/// confirmation, the n16.rs battery pattern).
pub fn f3_float_crosschecks() {
    expect_f("hex-long-unit area", hex_long_unit().area().fl(), HEXLU_AREA_F);
    expect_f("hex-sq2-unit area", hex_sq2_unit().area().fl(), HEXSU_AREA_F);
    expect_f("kite-leg-unit area", kite_leg_unit().area().fl(), KITE_AREA_F);
    expect_f("dart-long-sq2 area", dart_long_sq2().area().fl(), DART_AREA_F);

    let pieces = vcvc0_pieces();
    let mut sum = Kq16::ZERO;
    for p in &pieces {
        sum = sum.add(p.area());
    }
    expect_f("region Σ areas", sum.fl(), REGION_AREA_F);

    // Length classes.
    expect_f("unit length", unit2().fl().sqrt(), UNIT_LEN_F);
    expect_f("sqrt2 length", sq2sq().fl().sqrt(), SQ2_LEN_F);
    expect_f("leg length", leg2().fl().sqrt(), LEG_LEN_F);
    expect_f("long length", long2().fl().sqrt(), LONG_LEN_F);

    // Bounding box.
    expect_f("bbox xmax", q2(6, 3).fl(), BBOX_X_F);
    expect_f("bbox xmin", q2(-6, -3).fl(), -BBOX_X_F);
    expect_f("bbox ymax", q2(2, 1).fl(), BBOX_YMAX_F);
    expect_f("bbox ymin", q2(-6, -1).fl(), BBOX_YMIN_F);

    // Interior-vertex 360° float cross-check (21 vertices; the exact
    // content is F2's integer census).
    let (sums, _) = angle_census(&pieces);
    let interior: Vec<VKey> = sums.iter().filter(|(_, s)| **s == 8).map(|(v, _)| *v).collect();
    assert_eq!(interior.len(), 21, "interior vertex count");
    let two_pi = 2.0 * std::f64::consts::PI;
    for vkey in &interior {
        let mut total = 0.0;
        for p in &pieces {
            let fv = p.fl_vertices();
            let n = fv.len();
            for i in 0..n {
                if vk(p.vertices[i]) != *vkey {
                    continue;
                }
                let u = fv[(i + n - 1) % n];
                let v = fv[i];
                let w = fv[(i + 1) % n];
                let th_in = (v.1 - u.1).atan2(v.0 - u.0);
                let th_out = (w.1 - v.1).atan2(w.0 - v.0);
                let turn = (th_out - th_in + std::f64::consts::PI).rem_euclid(two_pi)
                    - std::f64::consts::PI;
                total += std::f64::consts::PI - turn;
            }
        }
        assert!(
            (total - two_pi).abs() < 1e-9,
            "interior vertex {vkey:?}: float angle sum {total} vs 2π"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f1_filler_piece_invariants_exact() {
        f1_filler_piece_invariants();
    }

    #[test]
    fn f2_vcvc0_region_exact() {
        f2_vcvc0_region();
    }

    #[test]
    fn f3_float_crosschecks_1e9() {
        f3_float_crosschecks();
    }

    #[test]
    fn vcvc0_table_shape() {
        let pieces = vcvc0_pieces();
        assert_eq!(pieces.len(), 20, "VCVC:0 has 20 pieces");
        let mut stars = 0;
        let mut hlu = 0;
        let mut hsu = 0;
        let mut kites = 0;
        let mut darts = 0;
        for p in &pieces {
            match class_of(p.id) {
                "star8" => {
                    stars += 1;
                    assert_eq!(p.vertices.len(), 16);
                    assert_eq!(p.origin, Origin::SourceAnchored);
                }
                "hex-long-unit" => {
                    hlu += 1;
                    assert_eq!(p.vertices.len(), 6);
                    assert_eq!(p.origin, Origin::Derived);
                }
                "hex-sq2-unit" => {
                    hsu += 1;
                    assert_eq!(p.vertices.len(), 6);
                    assert_eq!(p.origin, Origin::Derived);
                }
                "kite-leg-unit" => {
                    kites += 1;
                    assert_eq!(p.vertices.len(), 4);
                    assert_eq!(p.origin, Origin::Derived);
                }
                "dart-long-sq2" => {
                    darts += 1;
                    assert_eq!(p.vertices.len(), 4);
                    assert_eq!(p.origin, Origin::Derived);
                }
                other => panic!("vcvc0_pieces: unknown class {other}"),
            }
        }
        assert_eq!((stars, hlu, hsu, kites, darts), (4, 2, 4, 8, 2), "class counts");
        // Unique ids (the registry-style slug contract).
        let mut ids: Vec<&str> = pieces.iter().map(|p| p.id).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "placement ids must be unique");
    }
}