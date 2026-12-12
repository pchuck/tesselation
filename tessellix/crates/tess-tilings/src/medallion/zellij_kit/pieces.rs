//! The exact-polygon piece records of the 8-point/45° zellij kit.
//!
//! Every piece is specified exactly in Q(√2) ⊂ K16, carried as [`Kq16`]
//! (gcd-reduced numerator/denominator) pairs — the n16.rs denominator-
//! wrapper pattern. Floats appear only at the emission boundary
//! ([`Piece::fl_vertices`]) and in the 1e-9 cross-check batteries.
//!
//! Vertex tables: the star8 + 8 saft placements and the 40-vertex
//! boundary are pinned verbatim from the REGION-SPIKE exact Q(√2) tables
//! (`.scratch/22ha-moroccan/REGION-SPIKE.md` §3/§6, stdlib-verified);
//! the kit pieces per the dispatch brief §3.2. The batteries re-derive
//! every invariant independently (closure, orientation classes, radii,
//! edge classes, areas, segment census, area identity).
//!
//! Provenance classes (see the module doc): **source-anchored** pieces
//! carry their Kaplan/Castéra anchor; **derived** pieces (saft
//! proportions, diamond, cross, cusp radius) are flagged as derived —
//! never claimed as transcriptions.

use crate::medallion::monster::n16::Kq16;

/// An exact point in Q(√2) ⊂ K16: two gcd-reduced [`Kq16`] elements.
pub type Pt = (Kq16, Kq16);

/// Embeds the Q(√2) element (an/2) + (bn/2)·√2 into K16 and carries it
/// as a [`Kq16`] at denominator 2 (gcd-reduced by the constructor, so
/// integral results canonicalize to den 1).
///
/// The Q(√2) ⊂ K16 embedding is a + b√2 ↦ (a − 2b, 0, b, 0) (the
/// REGION-SPIKE §4 field pin: a − 2b + b·b², using b² = 2 + √2); with
/// a = an/2, b = bn/2 the K16 tuple is ((an − 2·bn)/2, 0, bn/2, 0).
/// Every vertex coordinate of the kit is a half-integral Q(√2) element,
/// so denominator 2 covers the whole library.
#[inline]
pub fn q2(an: i64, bn: i64) -> Kq16 {
    Kq16::new([an - 2 * bn, 0, bn, 0], 2)
}

/// The kit's declared unit: s = 2 − √2 (the saft long edge; the
/// skeleton square's side; the regular octagon's edge). Exact in-field.
#[inline]
pub fn s_unit() -> Kq16 {
    q2(4, -2)
}

/// The provenance class of a piece (BRIEF §3.2 / §5.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The piece (or its shape class + the 45° norm) is documented in
    /// Kaplan 2022 / Castéra 2010. The exact proportions of anything
    /// the sources do not publish are still derived — see `provenance`.
    SourceAnchored,
    /// Derived here: exact, but not a transcription of a published
    /// piece (saft proportions, diamond, cross, cusp radius).
    Derived,
}

/// One exact polygon piece of the kit.
#[derive(Clone, Debug)]
pub struct Piece {
    /// The stable id (registry-style slug).
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Provenance class (source-anchored vs derived).
    pub origin: Origin,
    /// One-line provenance note (the module-doc class, verbatim where
    /// the honest-origin statement applies).
    pub provenance: &'static str,
    /// CCW vertices, exact in Q(√2) ⊂ K16.
    pub vertices: Vec<Pt>,
}

impl Piece {
    /// The exact signed twice-area (shoelace, Kq16 arithmetic); > 0
    /// iff the vertex order is CCW.
    pub fn area2(&self) -> Kq16 {
        area2(&self.vertices)
    }

    /// The exact area (signed; CCW pieces are positive).
    pub fn area(&self) -> Kq16 {
        area2(&self.vertices).scale_half()
    }

    /// The directed edges (p → q) in vertex order.
    pub fn edges(&self) -> Vec<(Pt, Pt)> {
        let n = self.vertices.len();
        (0..n).map(|i| (self.vertices[i], self.vertices[(i + 1) % n])).collect()
    }

    /// The float emission boundary — cross-check/render use only.
    pub fn fl_vertices(&self) -> Vec<(f64, f64)> {
        self.vertices.iter().map(|&(x, y)| (x.fl(), y.fl())).collect()
    }
}

// ---------------------------------------------------------------------
// Exact Q(√2) ⊂ K16 helpers (zero floats in the checked path)
// ---------------------------------------------------------------------

/// Pointwise difference.
#[inline]
pub fn pt_sub(a: Pt, b: Pt) -> (Kq16, Kq16) {
    (a.0.sub(b.0), a.1.sub(b.1))
}

/// The exact signed twice-area of a vertex list (shoelace).
pub fn area2(vertices: &[Pt]) -> Kq16 {
    let n = vertices.len();
    let mut s = Kq16::ZERO;
    for i in 0..n {
        let (x1, y1) = vertices[i];
        let (x2, y2) = vertices[(i + 1) % n];
        s = s.add(x1.mul(y2).sub(x2.mul(y1)));
    }
    s
}

/// The exact area (half the signed twice-area).
pub fn area(vertices: &[Pt]) -> Kq16 {
    area2(vertices).scale_half()
}

/// The exact squared length of a vector.
#[inline]
pub fn length_sq(v: (Kq16, Kq16)) -> Kq16 {
    v.0.mul(v.0).add(v.1.mul(v.1))
}

/// Exact half of a [`Kq16`] (denominator 2, gcd-reduced).
pub trait ScaleHalf {
    fn scale_half(self) -> Kq16;
}
impl ScaleHalf for Kq16 {
    #[inline]
    fn scale_half(self) -> Kq16 {
        Kq16::new(self.n.0, self.den * 2)
    }
}

// ---------------------------------------------------------------------
// The seven kit pieces (BRIEF §3.2)
// ---------------------------------------------------------------------

/// **star8** (source-anchored): the 8-point star = union of two squares
/// rotated 45° (Kaplan 2022, Castéra 2010). 16-gon boundary: 8 tips at
/// k·45°, circumradius R = 1; 8 cusps at k·45° + 22.5°, cusp radius
/// √(2−√2)·R = DD (derived: two-square line-intersection arithmetic).
/// Every edge has length √2 − 1 (length² = 3 − 2√2); at R = 1 the cusp
/// coordinates collapse into Q(√2) (e.g. cusp_0 = (√2/2, 1 − √2/2)),
/// keeping the whole region in Q(√2) — the radius itself is the K16
/// element DD (degree 4; pinned in the batteries via radius² = 2 − √2).
/// Vertices: REGION-SPIKE §3 (CCW: tip_0 → cusp_0 → tip_1 → …).
pub fn star8() -> Piece {
    Piece {
        id: "star8",
        name: "8-point star (R = 1)",
        origin: Origin::SourceAnchored,
        provenance: "two overlapping squares, 45°-constrained edges (Kaplan 2022, Castéra 2010); cusp radius √(2−√2) derived by line-intersection arithmetic",
        vertices: vec![
            (q2(2, 0), q2(0, 0)),      // v0 tip 0°
            (q2(0, 1), q2(2, -1)),     // v1 cusp 22.5°
            (q2(0, 1), q2(0, 1)),      // v2
            (q2(2, -1), q2(0, 1)),     // v3
            (q2(0, 0), q2(2, 0)),      // v4 tip 90°
            (q2(-2, 1), q2(0, 1)),     // v5
            (q2(0, -1), q2(0, 1)),     // v6
            (q2(0, -1), q2(2, -1)),    // v7
            (q2(-2, 0), q2(0, 0)),     // v8 tip 180°
            (q2(0, -1), q2(-2, 1)),    // v9
            (q2(0, -1), q2(0, -1)),    // v10
            (q2(-2, 1), q2(0, -1)),    // v11
            (q2(0, 0), q2(-2, 0)),     // v12 tip 270°
            (q2(2, -1), q2(0, -1)),    // v13
            (q2(0, 1), q2(0, -1)),     // v14
            (q2(0, 1), q2(-2, 1)),     // v15
        ],
    }
}

/// **square** (source-anchored skeleton polygon): axis-aligned, side s =
/// 2 − √2 (the kit's declared unit = the saft long edge). Edges at
/// multiples of 45° (here 0°/90°). Kaplan 2022 / Castéra 2010 skeleton
/// polygon; the side length is pinned at construction as the kit unit.
pub fn square() -> Piece {
    let s = s_unit();
    Piece {
        id: "square",
        name: "skeleton square (side s = 2−√2)",
        origin: Origin::SourceAnchored,
        provenance: "skeleton polygon, 45° edge norm (Kaplan 2022, Castéra 2010); side = the kit's declared unit s = 2−√2",
        vertices: vec![
            (Kq16::ZERO, Kq16::ZERO),
            (s, Kq16::ZERO),
            (s, s),
            (Kq16::ZERO, s),
        ],
    }
}

/// **rhombus** (source-anchored skeleton polygon): the 45° rhombus —
/// side s, opposite angles 45°/135°. Vertices (0,0), (s, 0),
/// (s + s/√2, s/√2), (s/√2, s/√2) with s/√2 = √2 − 1 (BRIEF §3.2) —
/// all in Q(√2). Kaplan 2022 skeleton polygon (the canonical 45°-family
/// piece).
pub fn rhombus() -> Piece {
    let s = s_unit();
    let d = q2(-2, 2); // √2 − 1 = s/√2
    Piece {
        id: "rhombus",
        name: "45° rhombus (side s)",
        origin: Origin::SourceAnchored,
        provenance: "45° rhombus skeleton polygon (Kaplan 2022); vertices per BRIEF §3.2, s/√2 = √2−1 exact in Q(√2)",
        vertices: vec![
            (Kq16::ZERO, Kq16::ZERO),
            (s, Kq16::ZERO),
            (q2(2, 0), d),
            (d, d),
        ],
    }
}

/// **saft** (DERIVED proportions — FLAGGED): the hexagon shape class "a
/// square combined with two isosceles triangles" (Castéra 2010). The
/// proportions are UNDOCUMENTED in the open sources — pinned here as a
/// derived choice: long edge s = 2 − √2, wing height h = s/2 = 1 − √2/2.
/// Canonical CCW hexagon (0,0) → (s,0) → (s+h, s/2) → (s,s) → (0,s) →
/// (−h, s/2). Edge classes: 2 long edges (length s, length² 6 − 4√2) +
/// 4 diagonal legs (length √2 − 1, length² 3 − 2√2 — matching every
/// star edge). Do NOT claim source-exact heights.
pub fn saft() -> Piece {
    let s = s_unit();
    let h = s.scale_half(); // s/2 = 1 − √2/2
    Piece {
        id: "saft",
        name: "saft hexagon (s = 2−√2, h = s/2 — derived proportions)",
        origin: Origin::Derived,
        provenance: "shape class documented (Castéra 2010: square + two isosceles triangles); proportions UNDOCUMENTED — s = 2−√2, h = s/2 pinned here as a derived choice",
        vertices: vec![
            (Kq16::ZERO, Kq16::ZERO),
            (s, Kq16::ZERO),
            (q2(6, -3), h), // s + h = 3 − 3√2/2
            (s, s),
            (Kq16::ZERO, s),
            (h.neg(), h), // −h = −1 + √2/2
        ],
    }
}

/// **octagon** (source-anchored skeleton polygon): the regular 8-gon of
/// edge s. Circumradius = s/(2·sin 22.5°) = s/DD = DD (exact: DD² =
/// 2 − √2 = s, so s/DD = DD — the denominator wrapper carries the
/// division implicitly). Vertices at angles k·45° + 22.5°, radius DD;
/// at this radius the coordinates collapse into Q(√2) (DD·cos 22.5° =
/// DD·b/2 = √2/2 via DD·b = b⁴ − 3b² = b² − 2 = √2). Kaplan 2022 /
/// Castéra 2010: the regular-octagon-in-8-pt geometry is the canonical
/// 45°-family skeleton polygon.
pub fn octagon() -> Piece {
    Piece {
        id: "octagon",
        name: "regular octagon (edge s = 2−√2)",
        origin: Origin::SourceAnchored,
        provenance: "regular 8-gon skeleton polygon (Kaplan 2022, Castéra 2010); circumradius s/DD = DD exact in K16 (DD² = s)",
        vertices: vec![
            (q2(0, 1), q2(2, -1)),   // 22.5°
            (q2(2, -1), q2(0, 1)),   // 67.5°
            (q2(-2, 1), q2(0, 1)),   // 112.5°
            (q2(0, -1), q2(2, -1)),  // 157.5°
            (q2(0, -1), q2(-2, 1)),  // 202.5°
            (q2(-2, 1), q2(0, -1)),  // 247.5°
            (q2(2, -1), q2(0, -1)),  // 292.5°
            (q2(0, 1), q2(-2, 1)),   // 337.5°
        ],
    }
}

/// **diamond** (DERIVED fill piece): the 4-gon (0, ±s), (±s, 0) —
/// vertices at 90° offsets, sides at 45°, all in Q(√2) (BRIEF §3.2).
/// Exact side² = 2s² = 12 − 8√2. Label as derived, not source-anchored.
pub fn diamond() -> Piece {
    let s = s_unit();
    Piece {
        id: "diamond",
        name: "diamond fill piece (vertices (0,±s), (±s,0))",
        origin: Origin::Derived,
        provenance: "derived fill piece (BRIEF §3.2): exact in Q(√2), sides at 45°",
        vertices: vec![
            (s, Kq16::ZERO),
            (Kq16::ZERO, s),
            (s.neg(), Kq16::ZERO),
            (Kq16::ZERO, s.neg()),
        ],
    }
}

/// **cross** (DERIVED fill piece): the D4 Greek cross — 4 arms along
/// the diagonals (45°/135°/225°/315°), 12-gon, exact in Q(√2).
///
/// **DEVIATION (named, see REPORT):** the dispatch brief sketches the
/// cross as an *8-gon* "plus/cross with 45° diagonal edges (4 arms)".
/// No 8-gon satisfies that sketch: an 8-vertex star with tips on the
/// axes and notches on the diagonals forces both edges at each notch
/// into the 45° family ⟹ the notch lies on the chord between adjacent
/// tips ⟹ the polygon IS the square (degenerate, no arms — the earlier
/// pin outer s / inner √2−1 had exactly this defect: 2·(1−√2/2) =
/// 2−√2 = s puts the "inner" vertices on the chords); a stubby D4
/// plus needs flat-tipped arms ⟹ 12 vertices. The minimal honest
/// object is therefore the 12-gon D4 Greek cross pinned here.
///
/// Construction: u = 1 − √2/2, v = √2/2, d = v − u = √2 − 1; tips at
/// (±u, ±v) and (±v, ±u), notches on the axes at radius d. Every tip
/// vertex has radius² = u² + v² = 2 − √2 = DD² — the cross tips land
/// exactly on the star8 cusp ring (angles k·45° + 22.5°, radius DD).
/// Edge census: 4 tip edges of the long class (length 2 − √2, length²
/// = 6 − 4√2 — mates with the saft long edges) + 8 side edges of the
/// leg class (length √2 − 1, length² = 3 − 2√2 — mates with every
/// star8 edge and saft leg); orientation census 6×45° + 6×135° (all
/// edges diagonal). Exact area 8√2 − 10. Label as derived.
pub fn cross() -> Piece {
    let u = q2(2, -1); // 1 − √2/2
    let v = q2(0, 1); // √2/2
    let d = q2(-2, 2); // √2 − 1
    let nd = q2(2, -2); // 1 − √2 = −d
    Piece {
        id: "cross",
        name: "cross fill piece (D4 Greek cross, 12-gon)",
        origin: Origin::Derived,
        provenance: "derived fill piece: D4 Greek cross, arms along the diagonals; tips on the star cusp ring (radius DD); tip edges long class, side edges leg class; exact in Q(√2). BRIEF sketched an 8-gon — degenerate for a D4 plus with 45° edges (named deviation, see REPORT)",
        vertices: vec![
            (v, u),          // 0: 45° arm tip (22.5° ring point)
            (u, v),          // 1: 45° arm tip (67.5° ring point)
            (Kq16::ZERO, d), // 2: notch +y (radius d)
            (u.neg(), v),    // 3: 135° arm tip
            (v.neg(), u),    // 4: 135° arm tip
            (nd, Kq16::ZERO), // 5: notch −x
            (v.neg(), u.neg()), // 6: 225° arm tip
            (u.neg(), v.neg()), // 7: 225° arm tip
            (Kq16::ZERO, nd), // 8: notch −y
            (u, v.neg()),    // 9: 315° arm tip
            (v, u.neg()),    // 10: 315° arm tip
            (d, Kq16::ZERO), // 11: notch +x
        ],
    }
}

/// All seven kit pieces, in declaration order.
pub fn all() -> Vec<Piece> {
    vec![star8(), square(), rhombus(), saft(), octagon(), diamond(), cross()]
}

// ---------------------------------------------------------------------
// The example region — star8 + 8 saft placements (REGION-SPIKE §3)
// ---------------------------------------------------------------------

/// The 8 saft placements of the example region: the canonical saft
/// transformed by the region's D4 placement pattern (2 safts per each
/// of the 4 cardinal-axis star tips; rotations 180°/270°/270°/0°/0°/
/// 90°/90°/180° per REGION-SPIKE §3). Exact Q(√2) vertices, CCW,
/// transcribed verbatim from the spike tables.
fn saft_placements() -> [Vec<Pt>; 8] {
    [
        // saft0 (rot 180°, t = (3−√2, 2−√2)) — above the +x tip pair.
        vec![
            (q2(6, -2), q2(4, -2)),
            (q2(2, 0), q2(4, -2)),
            (q2(0, 1), q2(2, -1)),
            (q2(2, 0), Kq16::ZERO),
            (q2(6, -2), Kq16::ZERO),
            (q2(8, -3), q2(2, -1)),
        ],
        // saft1 (rot 270°, t = (0, 3−√2)) — right of the +y tip pair.
        vec![
            (Kq16::ZERO, q2(6, -2)),
            (Kq16::ZERO, q2(2, 0)),
            (q2(2, -1), q2(0, 1)),
            (q2(4, -2), q2(2, 0)),
            (q2(4, -2), q2(6, -2)),
            (q2(2, -1), q2(8, -3)),
        ],
        // saft2 (rot 270°, t = (−2+√2, 3−√2)) — left of the +y tip pair.
        vec![
            (q2(-4, 2), q2(6, -2)),
            (q2(-4, 2), q2(2, 0)),
            (q2(-2, 1), q2(0, 1)),
            (Kq16::ZERO, q2(2, 0)),
            (Kq16::ZERO, q2(6, -2)),
            (q2(-2, 1), q2(8, -3)),
        ],
        // saft3 (rot 0°, t = (−3+√2, 0)) — above the −x tip pair.
        vec![
            (q2(-6, 2), Kq16::ZERO),
            (q2(-2, 0), Kq16::ZERO),
            (q2(0, -1), q2(2, -1)),
            (q2(-2, 0), q2(4, -2)),
            (q2(-6, 2), q2(4, -2)),
            (q2(-8, 3), q2(2, -1)),
        ],
        // saft4 (rot 0°, t = (−3+√2, −2+√2)) — below the −x tip pair.
        vec![
            (q2(-6, 2), q2(-4, 2)),
            (q2(-2, 0), q2(-4, 2)),
            (q2(0, -1), q2(-2, 1)),
            (q2(-2, 0), Kq16::ZERO),
            (q2(-6, 2), Kq16::ZERO),
            (q2(-8, 3), q2(-2, 1)),
        ],
        // saft5 (rot 90°, t = (0, −3+√2)) — left of the −y tip pair.
        vec![
            (Kq16::ZERO, q2(-6, 2)),
            (Kq16::ZERO, q2(-2, 0)),
            (q2(-2, 1), q2(0, -1)),
            (q2(-4, 2), q2(-2, 0)),
            (q2(-4, 2), q2(-6, 2)),
            (q2(-2, 1), q2(-8, 3)),
        ],
        // saft6 (rot 90°, t = (2−√2, −3+√2)) — right of the −y tip pair.
        vec![
            (q2(4, -2), q2(-6, 2)),
            (q2(4, -2), q2(-2, 0)),
            (q2(2, -1), q2(0, -1)),
            (Kq16::ZERO, q2(-2, 0)),
            (Kq16::ZERO, q2(-6, 2)),
            (q2(2, -1), q2(-8, 3)),
        ],
        // saft7 (rot 180°, t = (3−√2, 0)) — below the +x tip pair.
        vec![
            (q2(6, -2), Kq16::ZERO),
            (q2(2, 0), Kq16::ZERO),
            (q2(0, 1), q2(-2, 1)),
            (q2(2, 0), q2(-4, 2)),
            (q2(6, -2), q2(-4, 2)),
            (q2(8, -3), q2(-2, 1)),
        ],
    ]
}

/// The example region's 9 pieces: the unit star8 + the 8 saft
/// placements (ids `star8`, `saft0`..`saft7`). This is exactly the tile
/// set the `zellij-star8-saft-patch` card emits.
pub fn region_pieces() -> Vec<Piece> {
    let mut v = vec![star8()];
    for (i, pts) in saft_placements().into_iter().enumerate() {
        v.push(Piece {
            id: match i {
                0 => "saft0",
                1 => "saft1",
                2 => "saft2",
                3 => "saft3",
                4 => "saft4",
                5 => "saft5",
                6 => "saft6",
                _ => "saft7",
            },
            name: "saft placement",
            origin: Origin::Derived,
            provenance: "saft proportions undocumented — derived pin (see `saft()`)",
            vertices: pts,
        });
    }
    v
}

/// The region boundary: the 40 vertices b0..b39 of the closed CCW
/// 40-edge boundary polygon, pinned verbatim from REGION-SPIKE §6. The
/// batteries re-derive it independently (segment census + cycle walk)
/// and pin it equal to this table.
pub fn region_boundary() -> Vec<Pt> {
    vec![
        (q2(-2, 0), q2(-4, 2)),  // b0
        (q2(0, -1), q2(-2, 1)),  // b1
        (q2(0, -1), q2(0, -1)),  // b2
        (q2(-2, 1), q2(0, -1)),  // b3
        (q2(-4, 2), q2(-2, 0)),  // b4
        (q2(-4, 2), q2(-6, 2)),  // b5
        (q2(-2, 1), q2(-8, 3)),  // b6
        (Kq16::ZERO, q2(-6, 2)), // b7
        (q2(2, -1), q2(-8, 3)),  // b8
        (q2(4, -2), q2(-6, 2)),  // b9
        (q2(4, -2), q2(-2, 0)),  // b10
        (q2(2, -1), q2(0, -1)),  // b11
        (q2(0, 1), q2(0, -1)),   // b12
        (q2(0, 1), q2(-2, 1)),   // b13
        (q2(2, 0), q2(-4, 2)),   // b14
        (q2(6, -2), q2(-4, 2)),  // b15
        (q2(8, -3), q2(-2, 1)),  // b16
        (q2(6, -2), Kq16::ZERO), // b17
        (q2(8, -3), q2(2, -1)),  // b18
        (q2(6, -2), q2(4, -2)),  // b19
        (q2(2, 0), q2(4, -2)),   // b20
        (q2(0, 1), q2(2, -1)),   // b21
        (q2(0, 1), q2(0, 1)),    // b22
        (q2(2, -1), q2(0, 1)),   // b23
        (q2(4, -2), q2(2, 0)),   // b24
        (q2(4, -2), q2(6, -2)),  // b25
        (q2(2, -1), q2(8, -3)),  // b26
        (Kq16::ZERO, q2(6, -2)), // b27
        (q2(-2, 1), q2(8, -3)),  // b28
        (q2(-4, 2), q2(6, -2)),  // b29
        (q2(-4, 2), q2(2, 0)),   // b30
        (q2(-2, 1), q2(0, 1)),   // b31
        (q2(0, -1), q2(0, 1)),   // b32
        (q2(0, -1), q2(2, -1)),  // b33
        (q2(-2, 0), q2(4, -2)),  // b34
        (q2(-6, 2), q2(4, -2)),  // b35
        (q2(-8, 3), q2(2, -1)),  // b36
        (q2(-6, 2), Kq16::ZERO), // b37
        (q2(-8, 3), q2(-2, 1)),  // b38
        (q2(-6, 2), q2(-4, 2)),  // b39
    ]
}

/// The exact half-width of the region bounding box: 4 − (3/2)√2 (the
/// leftmost/rightmost x — and, by the region's symmetry, y — extent).
#[inline]
pub fn region_half_width() -> Kq16 {
    q2(8, -3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q2_embedding_matches_k16_floats() {
        // q2(an, bn) == (an/2) + (bn/2)√2 as a float (emission-boundary
        // cross-check; the exact path is the Kq16 arithmetic itself).
        let cases = [
            (q2(2, 0), 1.0),
            (q2(0, 0), 0.0),
            (q2(-2, 0), -1.0),
            (q2(0, 1), std::f64::consts::SQRT_2 / 2.0),
            (q2(2, -1), 1.0 - std::f64::consts::SQRT_2 / 2.0),
            (q2(4, -2), 2.0 - std::f64::consts::SQRT_2),
            (q2(6, -2), 3.0 - std::f64::consts::SQRT_2),
            (q2(6, -3), 3.0 - 1.5 * std::f64::consts::SQRT_2),
            (q2(8, -3), 4.0 - 1.5 * std::f64::consts::SQRT_2),
            (q2(-2, 1), -1.0 + std::f64::consts::SQRT_2 / 2.0),
            (q2(-4, 2), -2.0 + std::f64::consts::SQRT_2),
            (q2(-6, 2), -3.0 + std::f64::consts::SQRT_2),
            (q2(-8, 3), -4.0 + 1.5 * std::f64::consts::SQRT_2),
            (q2(-2, 2), std::f64::consts::SQRT_2 - 1.0),
        ];
        for (x, want) in cases {
            assert!((x.fl() - want).abs() < 1e-12, "q2 float mismatch: {} vs {want}", x.fl());
        }
    }

    #[test]
    fn pieces_are_ccw_and_closed() {
        for p in all() {
            assert!(p.area2().sgn() == std::cmp::Ordering::Greater, "{}: not CCW", p.id);
            assert!(p.vertices.len() >= 4, "{}: degenerate", p.id);
        }
    }
}