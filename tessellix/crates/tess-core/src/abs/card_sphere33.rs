//! The sphere-33 worked card (design L1, DESIGN-ABSOLUTE-GEOMETRY.md:405-411).
//!
//! Carrier: the 24 chambers of the (2,3,3) Coxeter reflection group —
//! A = (1,1,1)/√3 (tetra vertex), B = (1,0,0) (edge midpoint),
//! C = (1,-1,1)/√3 (face center); chamber angles π/3, π/2, π/3. The
//! authored view rotation R = (1/√5)[[-1,0,2],[0,√5,0],[-2,0,-1]] carries
//! the seed chamber's incenter ι = (2,0,1)/√5 to the SOUTH pole = frame
//! origin, so the stereographic blow-up point −ι lies strictly inside the
//! antipodal tile: every one of the 36 edges renders as a finite frame
//! circle and the card fits in frame radius exactly 3+√10.
//!
//! Doctrine (D2, SEED-L1 §2): the motion tables are recomputed FROM SCRATCH
//! in exact integer arithmetic (signed permutation matrices, sorted-key
//! BFS, closure exact) — no float dedupe. The pinned literals below are
//! seed ARTIFACTS (`.scratch/abs-l1-seed/raw/l1_motion_table.txt`) used as
//! cross-checks, never as inputs to geometry.
//!
//! The canonical L1 ELEMENT STREAM ([`element_stream`]) is byte-exact with
//! the seed oracle (`oracle_l1.py`, `oracle_stream.txt` embedded below):
//! same construction, same operation order, `%.17g` round-trip floats
//! ([`fmt17`]). The render plan ([`plan`]) is the PARSED stream — parsed
//! value equality is the gate (SEED-L1 §4.4 / ODM-1).
//!
//! The decoration join follows DERIVATION-THETA.md §6.4: the miter V of a
//! corner at offset h exists iff h < θ/2 STRICTLY; at h ≥ θ/2 the card
//! refuses with a named [`CapRefusal`] (no clamp, no silent fallback).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::sync::OnceLock;

use super::geom::{AbsPlan, ArcAbs, FaceAbs, MiterAbs, Model, OffsetAbs, P};
use crate::geometry::BBox;

/// The seed offset (SEED-L1 §1): h_seed = 0.05, strictly inside every cap
/// (worst-class cap π/6, interior-exit pin 0.4405…).
pub const H_SEED: f64 = 0.05;

/// Card id (D7 registry).
pub const CARD_ID: &str = "sphere-33";

// ---------------------------------------------------------------------------
// 3D float helpers — operation order mirrors the seed scripts verbatim so
// every stream float round-trips bit-for-bit.
// ---------------------------------------------------------------------------

pub(crate) type V3 = [f64; 3];

pub(crate) fn vdot(a: &V3, b: &V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn vcross(a: &V3, b: &V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn vadd(a: &V3, b: &V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn vsub(a: &V3, b: &V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn vscale(a: &V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub(crate) fn vnorm(a: &V3) -> V3 {
    let m = vdot(a, a).sqrt();
    [a[0] / m, a[1] / m, a[2] / m]
}

/// Spherical distance (acos form, as in the seed battery).
pub(crate) fn s3_dist(a: &V3, b: &V3) -> f64 {
    vdot(a, b).clamp(-1.0, 1.0).acos()
}

/// Chord-stable angular distance (seed `dist_chord`). Consumed by the L1
/// batteries (sampling verification).
#[cfg(test)]
pub(crate) fn dist_chord(u: &V3, v: &V3) -> f64 {
    let s2 = (u[0] - v[0]) * (u[0] - v[0])
        + (u[1] - v[1]) * (u[1] - v[1])
        + (u[2] - v[2]) * (u[2] - v[2]);
    2.0 * (s2.sqrt() / 2.0).min(1.0).asin()
}

/// Angle at vertex `x` of the spherical triangle (x, y, z).
pub(crate) fn s3_angle_at(x: &V3, y: &V3, z: &V3) -> f64 {
    let t1 = vnorm(&vsub(y, &vscale(x, vdot(y, x))));
    let t2 = vnorm(&vsub(z, &vscale(x, vdot(z, x))));
    vdot(&t1, &t2).clamp(-1.0, 1.0).acos()
}

// ---------------------------------------------------------------------------
// %.17g — Python/C round-trip float formatting.
// ---------------------------------------------------------------------------

/// C/Python `%.17g`: 17 significant digits, trailing zeros stripped,
/// exponential form when the (post-rounding) decimal exponent is < -4 or
/// >= 17, exponent padded to two digits. `fmt(-0.0)` is `"0"` (the seed
/// oracle maps zero — any signed zero — through `x if x != 0 else 0.0`).
pub(crate) fn fmt17(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    let neg = x < 0.0;
    let s = format!("{:.16e}", x.abs());
    let (mant, exp) = s.split_once('e').expect("LowerExp always emits 'e'");
    let e: i32 = exp.parse().expect("LowerExp exponent");
    let digits_raw: String = mant.chars().filter(|c| *c != '.').collect();
    let digits = digits_raw.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if e < -4 || e >= 17 {
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push_str(&format!("e{}{:02}", if e < 0 { '-' } else { '+' }, e.abs()));
    } else if e >= 0 {
        let need = (e + 1) as usize;
        let ip = if digits.len() >= need {
            digits[..need].to_string()
        } else {
            format!("{}{}", digits, "0".repeat(need - digits.len()))
        };
        out.push_str(&ip);
        if digits.len() > need {
            out.push('.');
            out.push_str(&digits[need..]);
        }
    } else {
        out.push_str("0.");
        out.push_str(&"0".repeat((-e - 1) as usize));
        out.push_str(digits);
    }
    out
}

// ---------------------------------------------------------------------------
// Exact-integer group construction (BFS over signed permutation matrices).
// ---------------------------------------------------------------------------

type Mat = [[i8; 3]; 3];

fn imul(m1: &Mat, m2: &Mat) -> Mat {
    let mut out = [[0i8; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            let mut acc = 0i16;
            for k in 0..3 {
                acc += i16::from(m1[i][k]) * i16::from(m2[k][j]);
            }
            out[i][j] = acc as i8;
        }
    }
    out
}

fn idet(m: &Mat) -> i32 {
    i32::from(m[0][0]) * (i32::from(m[1][1]) * i32::from(m[2][2]) - i32::from(m[1][2]) * i32::from(m[2][1]))
        - i32::from(m[0][1])
            * (i32::from(m[1][0]) * i32::from(m[2][2]) - i32::from(m[1][2]) * i32::from(m[2][0]))
        + i32::from(m[0][2])
            * (i32::from(m[1][0]) * i32::from(m[2][1]) - i32::from(m[1][1]) * i32::from(m[2][0]))
}

/// The three wall reflections y=z, y=-z, x=z as exact integer matrices.
pub(crate) const EXACT_GEN: [Mat; 3] = [
    [[1, 0, 0], [0, 0, 1], [0, 1, 0]],
    [[1, 0, 0], [0, 0, -1], [0, -1, 0]],
    [[0, 0, 1], [0, 1, 0], [1, 0, 0]],
];

pub(crate) const IDENT: Mat = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];

/// Right-multiplication BFS over the generators, deduplicated by exact
/// integer key, returned in sorted order (matches the seed `sorted(seen)`).
pub(crate) fn bfs_int() -> Vec<Mat> {
    let mut seen: BTreeSet<Mat> = BTreeSet::new();
    seen.insert(IDENT);
    let mut frontier = vec![IDENT];
    while !frontier.is_empty() {
        let mut nxt = Vec::new();
        for m in &frontier {
            for g in &EXACT_GEN {
                let p = imul(m, g);
                if seen.insert(p) {
                    nxt.push(p);
                }
            }
        }
        frontier = nxt;
    }
    seen.into_iter().collect()
}

// ---------------------------------------------------------------------------
// Card tables.
// ---------------------------------------------------------------------------

/// 9-decimal rounded integer key (the seed's `vk(p)` / `round(p, 9)`).
/// Card vertex coordinates are ±1/√3, 0, ±1 — never near a rounding tie,
/// so `x * 1e9` rounded is exactly the seed's decimal rounding here.
pub(crate) fn vk(p: &V3) -> [i64; 3] {
    [
        (p[0] * 1e9).round() as i64,
        (p[1] * 1e9).round() as i64,
        (p[2] * 1e9).round() as i64,
    ]
}

fn s3() -> f64 {
    3.0_f64.sqrt()
}

/// Exact reconstruction from a rounded key: edge mids are ±e_i, the
/// tetra/dual vertices are sign triples over √3 — no rounding error in
/// stored data (seed `exact_vertex`).
fn exact_vertex(key: &[i64; 3]) -> V3 {
    let s = s3();
    let c = [key[0] as f64 / 1e9, key[1] as f64 / 1e9, key[2] as f64 / 1e9];
    if c.iter().map(|v| v.abs()).fold(0.0f64, f64::max) > 0.9 {
        let mut axis = 0usize;
        for i in 1..3 {
            if c[i].abs() > c[axis].abs() {
                axis = i;
            }
        }
        let sgn = c[axis].round();
        let mut out = [0.0f64; 3];
        out[axis] = sgn;
        out
    } else {
        let sgn: [f64; 3] =
            [(c[0] * s).round(), (c[1] * s).round(), (c[2] * s).round()];
        [sgn[0] / s, sgn[1] / s, sgn[2] / s]
    }
}

fn apply_r(m: &[V3; 3], x: &V3) -> V3 {
    [
        m[0][0] * x[0] + m[0][1] * x[1] + m[0][2] * x[2],
        m[1][0] * x[0] + m[1][1] * x[1] + m[1][2] * x[2],
        m[2][0] * x[0] + m[2][1] * x[1] + m[2][2] * x[2],
    ]
}

/// The authored view rotation (exact closed form): rotation about +y with
/// cos = -1/√5, sin = +2/√5, carrying ι = (2,0,1)/√5 to (0,0,-1).
pub fn view_r() -> [V3; 3] {
    let q = 5.0_f64.sqrt();
    [
        [-1.0 / q, 0.0, 2.0 / q],
        [0.0, 1.0, 0.0],
        [-2.0 / q, 0.0, -1.0 / q],
    ]
}

/// Corner-angle classes by position: 0 = A-image π/3, 1 = B-image π/2,
/// 2 = C-image π/3.
#[cfg(test)]
pub const WANT_ANG: [f64; 3] = [std::f64::consts::FRAC_PI_3, std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_3];

/// Join class names by position.
pub const CLASS_NAME: [char; 3] = ['A', 'B', 'C'];

/// The fully-built sphere-33 card: exact motion table, vertex/tile/edge
/// tables, authored (view-rotated) coordinates.
pub struct Card {
    /// 24 group elements in sorted BFS order (tables battery cross-checks
    /// the pinned motion table against these).
    #[allow(dead_code)]
    pub elems: Vec<Mat>,
    /// 14 vertices in card coords (exact 0/±1/±1·√3⁻¹; tables battery).
    #[allow(dead_code)]
    pub v: [V3; 14],
    /// 14 vertices in authored coords (VIEW_R · v).
    pub va: [V3; 14],
    /// 24 tiles as (A-image, B-image, C-image) vertex indices, BFS order.
    pub tiles: [(u32, u32, u32); 24],
    /// Determinant (+1 rotation / -1 reflection) per tile's motion.
    pub dets: [i32; 24],
    /// 36 undirected edges (a < b), sorted.
    pub edges: Vec<(u32, u32)>,
    /// The central tile (identity motion, incenter at the frame origin;
    /// SPOTS/MEET-RAY/SEED-AUTH reference).
    #[allow(dead_code)]
    pub seed_ti: usize,
    /// The antipodal tile (motion diag(-1,1,-1); contains the blow-up point;
    /// tables battery antipode census).
    #[allow(dead_code)]
    pub anti_ti: usize,
}

static CARD: OnceLock<Card> = OnceLock::new();

/// The shared card (built once, deterministic).
pub fn card() -> &'static Card {
    CARD.get_or_init(Card::build)
}

impl Card {
    fn build() -> Card {
        let s = s3();
        let a: V3 = [1.0 / s, 1.0 / s, 1.0 / s];
        let b: V3 = [1.0, 0.0, 0.0];
        let c: V3 = [1.0 / s, -1.0 / s, 1.0 / s];
        let elems = bfs_int();
        let apply = |m: &Mat, x: &V3| -> V3 {
            [
                f64::from(m[0][0]) * x[0] + f64::from(m[0][1]) * x[1] + f64::from(m[0][2]) * x[2],
                f64::from(m[1][0]) * x[0] + f64::from(m[1][1]) * x[1] + f64::from(m[1][2]) * x[2],
                f64::from(m[2][0]) * x[0] + f64::from(m[2][1]) * x[1] + f64::from(m[2][2]) * x[2],
            ]
        };
        let mut vkeys: BTreeSet<[i64; 3]> = BTreeSet::new();
        for m in &elems {
            for q in [apply(m, &a), apply(m, &b), apply(m, &c)] {
                vkeys.insert(vk(&q));
            }
        }
        let vkeys: Vec<[i64; 3]> = vkeys.into_iter().collect();
        let vidx: BTreeMap<[i64; 3], u32> =
            vkeys.iter().enumerate().map(|(i, k)| (*k, i as u32)).collect();
        let v: Vec<V3> = vkeys.iter().map(exact_vertex).collect();
        let mut tiles = [(0u32, 0u32, 0u32); 24];
        let mut dets = [0i32; 24];
        for (ti, m) in elems.iter().enumerate() {
            let ia = vidx[&vk(&apply(m, &a))];
            let ib = vidx[&vk(&apply(m, &b))];
            let ic = vidx[&vk(&apply(m, &c))];
            tiles[ti] = (ia, ib, ic);
            dets[ti] = idet(m);
        }
        let mut ecount: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        for (ia, ib, ic) in tiles {
            for e in [(ia, ib), (ib, ic), (ic, ia)] {
                *ecount.entry((e.0.min(e.1), e.0.max(e.1))).or_insert(0) += 1;
            }
        }
        let edges: Vec<(u32, u32)> = ecount.into_keys().collect();
        let r = view_r();
        let va: Vec<V3> = v.iter().map(|p| apply_r(&r, p)).collect();
        let seed_ti = elems.iter().position(|m| *m == IDENT).expect("IDENT in BFS");
        let diag: Mat = [[-1, 0, 0], [0, 1, 0], [0, 0, -1]];
        let anti_ti = elems.iter().position(|m| *m == diag).expect("DIAG in BFS");
        Card {
            elems,
            v: v.as_slice().try_into().expect("14 vertices"),
            va: va.as_slice().try_into().expect("14 vertices"),
            tiles,
            dets,
            edges,
            seed_ti,
            anti_ti,
        }
    }

    /// Authored oriented wall normals of tile `t` (interior positive):
    /// wall `w` is the edge (v_w, v_(w+1)%3) (seed `tile_walls`).
    pub(crate) fn tile_walls(&self, t: (u32, u32, u32)) -> [V3; 3] {
        let (p0, p1, p2) = (self.va[t.0 as usize], self.va[t.1 as usize], self.va[t.2 as usize]);
        let x_int = vnorm(&vadd(&vadd(&p0, &p1), &p2));
        let mut out = [[0.0; 3]; 3];
        for (w, (u, wp)) in [(0, (&p0, &p1)), (1, (&p1, &p2)), (2, (&p2, &p0))] {
            let n = vnorm(&vcross(u, wp));
            let d = vdot(&n, &x_int);
            assert!(d.abs() > 1e-3, "interior test point not strict");
            out[w] = vscale(&n, if d > 0.0 { 1.0 } else { -1.0 });
        }
        out
    }
}

// ---------------------------------------------------------------------------
// The decoration join (DERIVATION-THETA §6.4).
// ---------------------------------------------------------------------------

/// The named refusal of the θ-cap: at h ≥ θ/2 the two offset planes of a
/// corner no longer meet the sphere in a miter V (|p| ≥ 1, no real meet);
/// the card refuses instead of clamping.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CapRefusal {
    pub tile: usize,
    pub pos: usize,
    pub class: char,
    pub h: f64,
    pub cap: f64,
}

impl fmt::Display for CapRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: corner (tile {}, class {}) refuses join at h = {} — \
             h >= theta/2 = {} (the wall-offset miters cap at half the \
             corner angle, DERIVATION-THETA 6.4)",
            CARD_ID,
            self.tile,
            self.class,
            fmt17(self.h),
            fmt17(self.cap)
        )
    }
}

impl std::error::Error for CapRefusal {}

/// One corner's join data at offset h (seed `corner_meet`, plus the far
/// twin kept for the π−l corroboration).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CornerJoin {
    /// Corner vertex (authored 3D).
    #[allow(dead_code)]
    pub vertex: V3,
    /// Oriented wall normals meeting at this corner.
    #[allow(dead_code)]
    pub na: V3,
    #[allow(dead_code)]
    pub nb: V3,
    /// Opposite-wall normal (interior positive).
    #[allow(dead_code)]
    pub nopp: V3,
    /// Corner angle θ.
    #[allow(dead_code)]
    pub theta: f64,
    /// Min-norm point p of the two offset planes (|p| = 1 at the cap;
    /// consumed by the cap battery).
    #[allow(dead_code)]
    pub p: V3,
    /// w = 1 − |p|² (meet exists iff w > 0).
    pub w: f64,
    /// Near meet M (P·X branch).
    pub meet: V3,
    /// Far twin (π − l; consumed by the oracle battery's corroboration).
    #[allow(dead_code)]
    pub far: V3,
    /// Feet of the perpendiculars from the meet to walls na, nb.
    pub foot_a: V3,
    pub foot_b: V3,
    /// Corner→meet distance l.
    #[allow(dead_code)]
    pub l: f64,
}

/// Min-norm solution p of n1·X = s1, n2·X = s2 (unit normals): p = a·n1 + b·n2.
pub(crate) fn min_norm_point(n1: &V3, s1: f64, n2: &V3, s2: f64) -> V3 {
    let cco = vdot(n1, n2);
    let det = 1.0 - cco * cco;
    let aa = (s1 - s2 * cco) / det;
    let bb = (s2 - s1 * cco) / det;
    vadd(&vscale(n1, aa), &vscale(n2, bb))
}

/// Perpendicular foot of M on the great circle {n·X = 0}.
pub(crate) fn foot_on_wall(m: &V3, n: &V3) -> V3 {
    vnorm(&vsub(m, &vscale(n, vdot(n, m))))
}

/// Corner geometry of (tile, pos): vertex, the two oriented walls meeting
/// at the corner, the opposite wall and the corner angle θ.
pub(crate) fn corner_geometry(ti: usize, pos: usize) -> (V3, V3, V3, V3, f64) {
    let c = card();
    let t = c.tiles[ti];
    let verts = [c.va[t.0 as usize], c.va[t.1 as usize], c.va[t.2 as usize]];
    let walls = c.tile_walls(t);
    let p = verts[pos];
    let na = walls[(pos + 2) % 3];
    let nb = walls[pos];
    let nopp = walls[(pos + 1) % 3];
    let q = verts[(pos + 1) % 3];
    let o = verts[(pos + 2) % 3];
    let theta = s3_angle_at(&p, &q, &o);
    (p, na, nb, nopp, theta)
}

/// Raw corner join at offset h — NO cap enforcement (the tangency battery
/// uses h = θ/2 and the beyond battery h > θ/2 to observe the cap edge).
pub(crate) fn corner_meet_raw(ti: usize, pos: usize, h: f64) -> CornerJoin {
    let (vertex, na, nb, nopp, theta) = corner_geometry(ti, pos);
    let s = h.sin();
    let p = min_norm_point(&na, s, &nb, s);
    let w = 1.0 - vdot(&p, &p);
    let dh = vnorm(&vcross(&na, &nb));
    let (meet, far) = if w > 0.0 {
        let r = w.sqrt();
        let x1 = vadd(&p, &vscale(&dh, r));
        let x2 = vsub(&p, &vscale(&dh, r));
        if vdot(&vertex, &x1) > 0.0 {
            (x1, x2)
        } else {
            (x2, x1)
        }
    } else {
        (p, p)
    };
    let l = s3_dist(&vertex, &meet);
    CornerJoin {
        vertex,
        na,
        nb,
        nopp,
        theta,
        p,
        w,
        meet,
        far,
        foot_a: foot_on_wall(&meet, &na),
        foot_b: foot_on_wall(&meet, &nb),
        l,
    }
}

/// Capped corner join: refuses at h ≥ θ/2 with a named [`CapRefusal`]
/// (DERIVATION-THETA §6.4: the join exists iff h < θ/2 STRICTLY).
pub fn corner_meet(ti: usize, pos: usize, h: f64) -> Result<CornerJoin, CapRefusal> {
    let cap = corner_geometry(ti, pos).4 / 2.0;
    if h >= cap {
        return Err(CapRefusal { tile: ti, pos, class: CLASS_NAME[pos], h, cap });
    }
    let j = corner_meet_raw(ti, pos, h);
    assert!(j.w > 0.0, "h below the cap must leave a real meet (w > 0)");
    Ok(j)
}

// ---------------------------------------------------------------------------
// Frame projection and circle encodings (seed `proj3`/`gc_circle`/… verbatim).
// ---------------------------------------------------------------------------

/// Stereographic projection from the NORTH pole: X ↦ (X₀/(1−X₂), X₁/(1−X₂))
/// — south pole to the frame origin. Division (not reciprocal-multiply),
/// matching the seed oracle bit-for-bit.
pub(crate) fn proj3(x: &V3) -> P {
    P::new(x[0] / (1.0 - x[2]), x[1] / (1.0 - x[2]))
}

/// Inverse of [`proj3`] (frame → unit sphere, south view). Consumed by the
/// batteries' arc sampling.
#[cfg(test)]
pub(crate) fn lift2(pf: P) -> V3 {
    let r2 = pf.x * pf.x + pf.y * pf.y;
    [2.0 * pf.x / (1.0 + r2), 2.0 * pf.y / (1.0 + r2), (r2 - 1.0) / (1.0 + r2)]
}

/// Frame circle of the great circle {n·X = 0} (unit n, n₂ ≠ 0).
pub(crate) fn gc_circle(n: &V3) -> (P, f64) {
    assert!(n[2].abs() > 1e-9, "great circle through the frame pole");
    (P::new(-(n[0] / n[2]), -(n[1] / n[2])), 1.0 / n[2].abs())
}

/// Frame circle of the small circle {n·X = s} (unit n, n₂ ≠ s).
pub(crate) fn small_circle(n: &V3, s: f64) -> (P, f64) {
    let den = n[2] - s;
    assert!(den.abs() > 1e-9, "offset plane through the frame pole");
    (
        P::new(-(n[0] / den), -(n[1] / den)),
        (1.0 - s * s).max(0.0).sqrt() / den.abs(),
    )
}

/// ccw flag for the arc a→b on frame circle (c,r) containing the projected
/// 3D midpoint `mid` (seed `arc_pick`).
pub(crate) fn arc_pick(c: &P, r: f64, a: &P, b: &P, mid: &P) -> bool {
    let _ = r;
    let two_pi = std::f64::consts::TAU;
    let aa = (a.y - c.y).atan2(a.x - c.x);
    let ba = (b.y - c.y).atan2(b.x - c.x);
    let ma = (mid.y - c.y).atan2(mid.x - c.x);
    let span = ((ba - aa) % two_pi + two_pi) % two_pi;
    assert!(span > 1e-9 && span < two_pi - 1e-9, "degenerate arc span");
    ((ma - aa) % two_pi + two_pi) % two_pi <= span
}

// ---------------------------------------------------------------------------
// The canonical element stream.
// ---------------------------------------------------------------------------

fn build_stream(h: f64) -> Result<Vec<String>, CapRefusal> {
    let c = card();
    let s_h = h.sin();
    let mut l = Vec::with_capacity(207);
    l.push(format!(
        "# oracle_l1 stream v1; card sphere-33; authored orientation; h={}",
        fmt17(h)
    ));
    l.push(
        "# frame: stereographic, project from north pole; frame origin = south pole = central-tile incenter"
            .to_string(),
    );
    l.push(format!(
        "H card sphere-33 h {} tiles 24 vertices 14 edges 36",
        fmt17(h)
    ));
    for (ti, t) in c.tiles.iter().enumerate() {
        l.push(format!("T {} {} {} {}", ti, t.0, t.1, t.2));
    }
    // Wire: 36 edge arcs (authored frame).
    for (ei, (va, vb)) in c.edges.iter().enumerate() {
        let a3 = c.va[*va as usize];
        let b3 = c.va[*vb as usize];
        let n = vnorm(&vcross(&a3, &b3));
        let (ctr, r) = gc_circle(&n);
        let mid = vnorm(&vadd(&a3, &b3));
        let (a, b) = (proj3(&a3), proj3(&b3));
        let ccw = arc_pick(&ctr, r, &a, &b, &proj3(&mid));
        l.push(format!(
            "E {} {} {} C {} {} {} {} {} {} {} {}",
            ei,
            va,
            vb,
            fmt17(ctr.x),
            fmt17(ctr.y),
            fmt17(r),
            fmt17(a.x),
            fmt17(a.y),
            fmt17(b.x),
            fmt17(b.y),
            i32::from(ccw)
        ));
    }
    // Join: miters (per corner) + offset arcs (per tile wall).
    let mut meets: [(V3, P); 72] = [([0.0; 3], P::ZERO); 72];
    for ti in 0..24 {
        for pos in 0..3 {
            let j = corner_meet(ti, pos, h)?;
            let ma = proj3(&j.meet);
            meets[ti * 3 + pos] = (j.meet, ma);
            let mut arms = [(P::ZERO, 0.0, P::ZERO, P::ZERO, false); 2];
            for (k, f) in [j.foot_a, j.foot_b].iter().enumerate() {
                let n = vnorm(&vcross(f, &j.meet));
                let (ctr, r) = gc_circle(&n);
                let mid = vnorm(&vadd(f, &j.meet));
                let a = proj3(f);
                let ccw = arc_pick(&ctr, r, &a, &ma, &proj3(&mid));
                arms[k] = (ctr, r, a, ma, ccw);
            }
            let line = format!(
                "M {} {} {} {} {} A {} {} {} {} {} {} {} {} A {} {} {} {} {} {} {} {}",
                ti,
                pos,
                CLASS_NAME[pos],
                fmt17(ma.x),
                fmt17(ma.y),
                fmt17(arms[0].0.x),
                fmt17(arms[0].0.y),
                fmt17(arms[0].1),
                fmt17(arms[0].2.x),
                fmt17(arms[0].2.y),
                fmt17(arms[0].3.x),
                fmt17(arms[0].3.y),
                i32::from(arms[0].4),
                fmt17(arms[1].0.x),
                fmt17(arms[1].0.y),
                fmt17(arms[1].1),
                fmt17(arms[1].2.x),
                fmt17(arms[1].2.y),
                fmt17(arms[1].3.x),
                fmt17(arms[1].3.y),
                i32::from(arms[1].4),
            );
            l.push(line);
        }
        for w in 0..3 {
            let t = c.tiles[ti];
            let nw = c.tile_walls(t)[w];
            let (ctr, r) = small_circle(&nw, s_h);
            let m1 = meets[ti * 3 + w].1;
            let m2 = meets[ti * 3 + (w + 1) % 3].1;
            // 3D midpoint of the tile-side (minor) arc on the small circle.
            let c3 = vscale(&nw, s_h);
            let u1 = vsub(&meets[ti * 3 + w].0, &c3);
            let u2 = vsub(&meets[ti * 3 + (w + 1) % 3].0, &c3);
            let bis = vnorm(&vadd(&u1, &u2));
            let mid3 = vadd(&c3, &vscale(&bis, (1.0 - s_h * s_h).max(0.0).sqrt()));
            let ccw = arc_pick(&ctr, r, &m1, &m2, &proj3(&mid3));
            l.push(format!(
                "O {} {} C {} {} {} {} {} {} {} {}",
                ti,
                w,
                fmt17(ctr.x),
                fmt17(ctr.y),
                fmt17(r),
                fmt17(m1.x),
                fmt17(m1.y),
                fmt17(m2.x),
                fmt17(m2.y),
                i32::from(ccw)
            ));
        }
    }
    Ok(l)
}

/// The canonical L1 element stream at the seed offset, byte-identical to
/// the seed oracle artifact `oracle_stream.txt` (`\n`-joined, trailing
/// newline). Refuses only via an impossible-cap h (seed offset is safe).
pub fn element_stream() -> String {
    element_stream_at(H_SEED).expect("h_seed is strictly inside every cap")
}

/// The element stream at arbitrary h; Err at the θ-cap (h ≥ θ/2 anywhere).
pub fn element_stream_at(h: f64) -> Result<String, CapRefusal> {
    Ok(build_stream(h)?.join("\n") + "\n")
}

// ---------------------------------------------------------------------------
// Parsing the stream into a render plan (parsed-value equality is the gate).
// ---------------------------------------------------------------------------

fn tok_f(t: &str) -> f64 {
    t.parse().expect("stream float")
}

fn tok_u(t: &str) -> usize {
    t.parse().expect("stream integer")
}

fn parse_arc(fields: &[&str], k: usize) -> (ArcAbs, usize) {
    assert_eq!(fields[k], "A");
    let arc = ArcAbs {
        c: P::new(tok_f(fields[k + 1]), tok_f(fields[k + 2])),
        r: tok_f(fields[k + 3]),
        a: P::new(tok_f(fields[k + 4]), tok_f(fields[k + 5])),
        b: P::new(tok_f(fields[k + 6]), tok_f(fields[k + 7])),
        ccw: fields[k + 8] == "1",
    };
    (arc, k + 9)
}

/// Parse a canonical element stream into the [`AbsPlan`] the renderer
/// consumes: faces (with their three true-arc edges), wire arcs, join
/// miters and offset arcs. All geometry crosses through the TEXT — the
/// plan holds exactly the parsed values.
pub fn parse_plan(stream: &str) -> AbsPlan {
    let mut t_lines: Vec<(usize, u32, u32, u32)> = Vec::new();
    let mut wires: Vec<ArcAbs> = Vec::new();
    let mut miters: Vec<MiterAbs> = Vec::new();
    let mut offsets: Vec<OffsetAbs> = Vec::new();
    let mut h = f64::NAN;
    // Vertex frame points and wire arcs keyed by the TILING edge.
    let mut vpoint: BTreeMap<u32, P> = BTreeMap::new();
    let mut wmap: BTreeMap<(u32, u32), ArcAbs> = BTreeMap::new();

    for line in stream.lines() {
        if line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split(' ').collect();
        match f[0] {
            "H" => {
                assert_eq!(f[1], "card");
                assert_eq!(f[2], CARD_ID);
                h = tok_f(&f[4]);
            }
            "T" => t_lines.push((tok_u(f[1]), tok_u(f[2]) as u32, tok_u(f[3]) as u32, tok_u(f[4]) as u32)),
            "E" => {
                assert_eq!(f[4], "C");
                let (va, vb) = (tok_u(f[2]) as u32, tok_u(f[3]) as u32);
                let arc = ArcAbs {
                    c: P::new(tok_f(&f[5]), tok_f(&f[6])),
                    r: tok_f(&f[7]),
                    a: P::new(tok_f(&f[8]), tok_f(&f[9])),
                    b: P::new(tok_f(&f[10]), tok_f(&f[11])),
                    ccw: f[12] == "1",
                };
                // Endpoint consistency: every element carries the SAME
                // parsed bytes for a shared vertex (the arc-params check).
                match vpoint.entry(va) {
                    std::collections::btree_map::Entry::Vacant(e) => {
                        e.insert(arc.a);
                    }
                    std::collections::btree_map::Entry::Occupied(e) => {
                        assert_eq!(e.get(), &arc.a, "vertex bytes disagree");
                    }
                }
                match vpoint.entry(vb) {
                    std::collections::btree_map::Entry::Vacant(e) => {
                        e.insert(arc.b);
                    }
                    std::collections::btree_map::Entry::Occupied(e) => {
                        assert_eq!(e.get(), &arc.b, "vertex bytes disagree");
                    }
                }
                wmap.insert((va.min(vb), va.max(vb)), arc);
                wires.push(arc);
            }
            "M" => {
                let (ti, pos) = (tok_u(f[1]), tok_u(f[2]));
                let (a0, k) = parse_arc(&f, 6);
                let (a1, _) = parse_arc(&f, k);
                let meet = a0.b;
                assert_eq!(a1.b, meet, "miter arms share their meet");
                miters.push(MiterAbs {
                    tile: ti,
                    pos,
                    class: f[3].chars().next().expect("class"),
                    meet,
                    l: corner_meet_raw(ti, pos, h).l,
                    arms: [a0, a1],
                });
            }
            "O" => {
                assert_eq!(f[3], "C");
                let arc = ArcAbs {
                    c: P::new(tok_f(&f[4]), tok_f(&f[5])),
                    r: tok_f(&f[6]),
                    a: P::new(tok_f(&f[7]), tok_f(&f[8])),
                    b: P::new(tok_f(&f[9]), tok_f(&f[10])),
                    ccw: f[11] == "1",
                };
                offsets.push(OffsetAbs { tile: tok_u(f[1]), wall: tok_u(f[2]), arc });
            }
            other => panic!("unknown stream line: {other}"),
        }
    }
    // Faces: tile triangle (parsed wire endpoints) + the three bounding
    // wire arcs, oriented along the face walk and canonicalized to the
    // minor arc (all chamber edges are strictly shorter than π).
    let mut faces: Vec<FaceAbs> = Vec::with_capacity(t_lines.len());
    for (ti, ia, ib, ic) in &t_lines {
        let t = [*ia, *ib, *ic];
        let mut verts = [P::ZERO; 3];
        for i in 0..3 {
            verts[i] = vpoint[&t[i]];
        }
        let mut arcs = [const { ArcAbs { c: P::ZERO, r: 0.0, a: P::ZERO, b: P::ZERO, ccw: false } }; 3];
        for i in 0..3 {
            let (u, w) = (t[i], t[(i + 1) % 3]);
            let mut arc = *wmap.get(&(u.min(w), u.max(w))).expect("wire arc for tile edge");
            // Orient a = verts[i], b = verts[i+1].
            if !(arc.a.x == verts[i].x && arc.a.y == verts[i].y) {
                arc = ArcAbs { c: arc.c, r: arc.r, a: arc.b, b: arc.a, ccw: !arc.ccw };
            }
            assert_eq!(
                (arc.b.x, arc.b.y),
                (verts[(i + 1) % 3].x, verts[(i + 1) % 3].y),
                "face {ti} edge {i}: vertices {verts:?} arc {arc:?}"
            );
            // The encoded arc follows the geodesic segment (seed
            // arc_pick); near the blow-up vertex its frame span exceeds
            // pi, and the renderer's large-arc flag carries that.
            arcs[i] = arc;
        }
        let parity = card().dets[*ti] < 0;
        faces.push(FaceAbs { verts, arcs, parity });
    }
    AbsPlan {
        card_id: CARD_ID,
        model: Model::Spherical,
        h,
        faces,
        wires,
        miters,
        offsets,
    }
}

/// The render plan at the seed offset.
pub fn plan() -> AbsPlan {
    plan_with_h(H_SEED).expect("h_seed is strictly inside every cap")
}

/// The render plan at offset `h`; named refusal at the θ-cap (h ≥ θ/2).
pub fn plan_with_h(h: f64) -> Result<AbsPlan, CapRefusal> {
    Ok(parse_plan(&element_stream_at(h)?))
}

// ---------------------------------------------------------------------------
// Exact analytic bbox of the wire layer (seed `arc_bbox_and_reach`).
// ---------------------------------------------------------------------------

/// Exact bbox of one encoded arc plus max |p| attained on it. Candidates:
/// the endpoints, the four axis directions and the direction of the center
/// itself and its opposite (max-|p| lies on the ray through c — not an
/// axis direction in general, e.g. c = (2, ±√5)).
pub(crate) fn arc_bbox_and_reach(arc: &ArcAbs) -> (f64, f64, f64, f64, f64) {
    let two_pi = std::f64::consts::TAU;
    let aa = (arc.a.y - arc.c.y).atan2(arc.a.x - arc.c.x);
    let ba = (arc.b.y - arc.c.y).atan2(arc.b.x - arc.c.x);
    let (aa, span) = if arc.ccw {
        (aa, ((ba - aa) % two_pi + two_pi) % two_pi)
    } else {
        (ba, ((aa - ba) % two_pi + two_pi) % two_pi)
    };
    let star = arc.c.y.atan2(arc.c.x);
    let cands = [0.0, std::f64::consts::FRAC_PI_2, std::f64::consts::PI, 3.0 * std::f64::consts::FRAC_PI_2, star, star + std::f64::consts::PI];
    let mut angs = vec![aa, aa + span];
    for t in cands {
        if ((t - aa) % two_pi + two_pi) % two_pi <= span {
            angs.push(t);
        }
    }
    let pts: Vec<P> = angs
        .iter()
        .map(|t| P::new(arc.c.x + arc.r * t.cos(), arc.c.y + arc.r * t.sin()))
        .collect();
    let xs: Vec<f64> = pts.iter().map(|p| p.x).collect();
    let ys: Vec<f64> = pts.iter().map(|p| p.y).collect();
    let dmax = pts.iter().map(|p| p.length()).fold(0.0f64, f64::max);
    (
        xs.iter().cloned().fold(f64::INFINITY, f64::min),
        xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        ys.iter().cloned().fold(f64::INFINITY, f64::min),
        ys.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
        dmax,
    )
}

/// The analytic bbox of the wire layer at the seed offset: x in
/// [-(3+√10), 2+√10], y in ±(√5+√10); max frame radius exactly 3+√10
/// (attained by the antipodal tile's three walls).
pub fn wire_bbox() -> BBox {
    let stream = element_stream();
    let mut bbox = BBox {
        min: P::new(f64::INFINITY, f64::INFINITY),
        max: P::new(f64::NEG_INFINITY, f64::NEG_INFINITY),
    };
    for line in stream.lines() {
        if !line.starts_with("E ") {
            continue;
        }
        let f: Vec<&str> = line.split(' ').collect();
        let arc = ArcAbs {
            c: P::new(tok_f(&f[5]), tok_f(&f[6])),
            r: tok_f(&f[7]),
            a: P::new(tok_f(&f[8]), tok_f(&f[9])),
            b: P::new(tok_f(&f[10]), tok_f(&f[11])),
            ccw: f[12] == "1",
        };
        let (x0, x1, y0, y1, _) = arc_bbox_and_reach(&arc);
        bbox = BBox {
            min: P::new(bbox.min.x.min(x0), bbox.min.y.min(y0)),
            max: P::new(bbox.max.x.max(x1), bbox.max.y.max(y1)),
        };
    }
    bbox
}

// ---------------------------------------------------------------------------
// Pinned seed literals (cross-checks only; see the batteries).
// ---------------------------------------------------------------------------

#[rustfmt::skip]
#[allow(dead_code)]
pub(crate) mod pins {
    //! Verbatim seed artifacts (`l1_motion_table.txt`), embedded for the
    //! cross-check batteries. NEVER consumed by geometry.
    include!("pins.rs");
}

/// The pinned seed motion table (exact signed permutation matrices, sorted
/// BFS order). The tables battery re-derives it from [`EXACT_GEN`] and
/// asserts bit equality; the geometry itself consumes the derivation.
pub use pins::PIN_MOTIONS_CARD as MOTIONS_CARD;

// ---------------------------------------------------------------------------
// Battery: the tables port of `spike_l1_tables.py` (SEED-L1 §2).
// VERDICT semantics ported verbatim (seed line 718): the check count is
// TSV-rows + 25; failures count failed checks AND failed rows.
// ---------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod battery {
    use super::*;

    pub(crate) struct Bat {
        pub log: Vec<String>,
        pub fails: usize,
        pub rows: Vec<(&'static str, bool)>,
    }

    impl Bat {
        fn new() -> Bat {
            Bat { log: Vec::new(), fails: 0, rows: Vec::new() }
        }
        pub(crate) fn check(&mut self, label: &str, ok: bool, detail: String) -> bool {
            if !ok {
                self.fails += 1;
            }
            self.log.push(format!("{label} {} {detail}", if ok { "PASS" } else { "FAIL" }));
            ok
        }
        pub(crate) fn row(&mut self, part: &'static str, ok: bool) {
            self.rows.push((part, ok));
            if !ok {
                self.fails += 1;
            }
        }
    }

    const PERMS3: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ];

    /// Worst component dev under the BEST permutation matching (bijection
    /// test — the seed's `circ_dev`).
    pub(crate) fn perm_dev3(cands: &[[f64; 3]], want: &[[f64; 3]]) -> f64 {
        if cands.len() != 3 {
            return 9e9;
        }
        let mut best = f64::MAX;
        for p in PERMS3 {
            let mut d: f64 = 0.0;
            for i in 0..3 {
                for k in 0..3 {
                    d = d.max((cands[i][k] - want[p[i]][k]).abs());
                }
            }
            best = best.min(d);
        }
        best
    }

    pub(crate) fn perm_dev2(cands: &[[f64; 2]], want: &[[f64; 2]]) -> f64 {
        if cands.len() != 3 {
            return 9e9;
        }
        let mut best = f64::MAX;
        for p in PERMS3 {
            let mut d: f64 = 0.0;
            for i in 0..3 {
                for k in 0..2 {
                    d = d.max((cands[i][k] - want[p[i]][k]).abs());
                }
            }
            best = best.min(d);
        }
        best
    }

    pub(crate) fn det3(m: &[V3; 3]) -> f64 {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    }

    /// Cramer solve of W x = b (seed `solve3`, same op order).
    pub(crate) fn solve3(w: &[V3; 3], b: &V3) -> V3 {
        let d = det3(w);
        let mut x = [0.0; 3];
        for j in 0..3 {
            let mut m = *w;
            for i in 0..3 {
                m[i][j] = b[i];
            }
            x[j] = det3(&m) / d;
        }
        x
    }

    pub(crate) fn orbit_class(p: &V3) -> char {
        let s = s3();
        if p.iter().map(|c| c.abs()).fold(0.0f64, f64::max) > 0.9 {
            return 'E';
        }
        let prod = (p[0] * s).round() * (p[1] * s).round() * (p[2] * s).round();
        if prod > 0.0 {
            'T'
        } else {
            'D'
        }
    }

    /// Strict-inside hits of a sphere point among the tiles (seed
    /// `inside_tiles`, normalized-cross variant).
    pub(crate) fn inside_tiles(p: &V3) -> Vec<usize> {
        let c = card();
        let mut hits = Vec::new();
        for ti in 0..24 {
            let (ia, ib, ic) = c.tiles[ti];
            let (x, y, z) = (c.v[ia as usize], c.v[ib as usize], c.v[ic as usize]);
            let mut strict = true;
            for (e1, e2, opp) in [(&y, &z, &x), (&z, &x, &y), (&x, &y, &z)] {
                let n = vnorm(&vcross(e1, e2));
                let sp = vdot(p, &n);
                let so = vdot(opp, &n);
                if sp.abs() < 1e-12 || sp * so < 0.0 {
                    strict = false;
                    break;
                }
            }
            if strict {
                hits.push(ti);
            }
        }
        hits
    }

    fn reflect_f(n: &V3) -> [V3; 3] {
        let mut g = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                g[i][j] = (if i == j { 1.0 } else { 0.0 }) - 2.0 * n[i] * n[j];
            }
        }
        g
    }

    fn mat_key(m: &[V3; 3]) -> [i64; 9] {
        let mut k = [0i64; 9];
        for i in 0..3 {
            for j in 0..3 {
                k[i * 3 + j] = (m[i][j] * 1e7).round() as i64;
            }
        }
        k
    }

    fn matmul_f(m1: &[V3; 3], m2: &[V3; 3]) -> [V3; 3] {
        let mut out = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                out[i][j] = m1[i][0] * m2[0][j] + m1[i][1] * m2[1][j] + m1[i][2] * m2[2][j];
            }
        }
        out
    }

    fn to_f(m: &Mat) -> [V3; 3] {
        [
            [f64::from(m[0][0]), f64::from(m[0][1]), f64::from(m[0][2])],
            [f64::from(m[1][0]), f64::from(m[1][1]), f64::from(m[1][2])],
            [f64::from(m[2][0]), f64::from(m[2][1]), f64::from(m[2][2])],
        ]
    }

    fn lhuilier(x: &V3, y: &V3, z: &V3) -> f64 {
        let a = s3_dist(y, z);
        let b = s3_dist(z, x);
        let c = s3_dist(x, y);
        let s = 0.5 * (a + b + c);
        let t = (0.5 * s).tan()
            * (0.5 * (s - a)).tan()
            * (0.5 * (s - b)).tan()
            * (0.5 * (s - c)).tan();
        4.0 * t.max(0.0).sqrt().atan()
    }

    fn plane_key(n: &V3) -> [i64; 3] {
        let mut n = vnorm(n);
        for c in n {
            if c.abs() > 1e-9 {
                if c < 0.0 {
                    n = [-n[0], -n[1], -n[2]];
                }
                break;
            }
        }
        vk(&n)
    }

    /// The full tables battery. Returns (checks, fails, log); the VERDICT
    /// check count is TSV-rows + 25 (seed line 718 semantics).
    pub(crate) fn run_tables() -> (usize, usize, Vec<String>) {
        let mut b = Bat::new();
        let c = card();
        let s = s3();
        let a: V3 = [1.0 / s, 1.0 / s, 1.0 / s];
        let bb: V3 = [1.0, 0.0, 0.0];
        let cc: V3 = [1.0 / s, -1.0 / s, 1.0 / s];

        // chamber walls + float generators
        let nab = vnorm(&vcross(&a, &bb));
        let nbc = vnorm(&vcross(&bb, &cc));
        let nca = vnorm(&vcross(&cc, &a));
        let walls = [nab, nbc, nca];
        let genf: Vec<[V3; 3]> = walls.iter().map(reflect_f).collect();
        for k in 0..3 {
            let g = &genf[k];
            let ex = EXACT_GEN[k];
            let mut dev: f64 = 0.0;
            let mut sym: f64 = 0.0;
            for i in 0..3 {
                for j in 0..3 {
                    dev = dev.max((g[i][j] - f64::from(ex[i][j])).abs());
                    sym = sym.max((g[i][j] - g[j][i]).abs());
                }
            }
            let det = det3(g);
            let ok = dev < 1e-12 && sym < 1e-12 && (det + 1.0).abs() < 1e-12;
            b.check(&format!("GEN{k}"), ok, format!("dev {dev:.2e} det {det:.15}"));
            b.row("GEN", dev < 1e-12);
        }

        // group
        let elems = &c.elems;
        let eset: BTreeSet<Mat> = elems.iter().cloned().collect();
        b.check("GROUP-24", elems.len() == 24, format!("{} elements", elems.len()));
        let all_int = elems.iter().all(|m| m.iter().all(|r| r.iter().all(|x| (-1..=1).contains(x))));
        b.check("GROUP-INT", all_int, "entries in {-1,0,1}".into());
        let closed = elems.iter().all(|m| EXACT_GEN.iter().all(|g| eset.contains(&imul(m, g))));
        let closed576 = elems.iter().all(|m1| elems.iter().all(|m2| eset.contains(&imul(m1, m2))));
        b.check("GROUP-CLOS", closed && closed576, "generators + all 576 products".into());
        let orth = elems.iter().all(|m| {
            (0..3).all(|i| {
                (0..3).map(|k| i32::from(m[i][k]) * i32::from(m[i][k])).sum::<i32>() == 1
                    && ((i + 1)..3).all(|j| {
                        (0..3).map(|k| i32::from(m[i][k]) * i32::from(m[j][k])).sum::<i32>() == 0
                    })
            })
        });
        b.check("GROUP-ORTH", orth, "exact integer orthogonality".into());
        let dplus = elems.iter().filter(|m| idet(m) == 1).count();
        let dminus = elems.iter().filter(|m| idet(m) == -1).count();
        b.check("GROUP-DET", dplus == 12 && dminus == 12, format!("{dplus}/{dminus}"));
        // cross-check: pinned seed literal
        b.check(
            "GROUP-PIN",
            elems.as_slice() == pins::PIN_MOTIONS_CARD.as_slice(),
            "BFS table == embedded seed MOTIONS_CARD (bit-equal)".into(),
        );
        // float BFS cross-check (rounded 7-digit keys)
        let mut fk: BTreeSet<[i64; 9]> = BTreeSet::new();
        let mut frontier = vec![[[0.0; 3]; 3]; 1];
        frontier[0] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        fk.insert(mat_key(&frontier[0]));
        while !frontier.is_empty() {
            let mut nxt = Vec::new();
            for m in &frontier {
                for g in &genf {
                    let p = matmul_f(m, g);
                    if fk.insert(mat_key(&p)) {
                        nxt.push(p);
                    }
                }
            }
            frontier = nxt;
        }
        let int_keys: BTreeSet<[i64; 9]> = elems.iter().map(|m| mat_key(&to_f(m))).collect();
        b.check("GROUP-FLOAT", fk == int_keys && fk.len() == 24, "24 rounded keys match".into());
        b.row("GROUP", elems.len() == 24);
        b.row("GROUP", all_int);
        b.row("GROUP", closed576);
        b.row("GROUP", orth);
        b.row("GROUP", dplus == 12 && dminus == 12);
        b.row("GROUP", fk == int_keys);

        // vertices
        let apply = |m: &Mat, x: &V3| -> V3 {
            [
                f64::from(m[0][0]) * x[0] + f64::from(m[0][1]) * x[1] + f64::from(m[0][2]) * x[2],
                f64::from(m[1][0]) * x[0] + f64::from(m[1][1]) * x[1] + f64::from(m[1][2]) * x[2],
                f64::from(m[2][0]) * x[0] + f64::from(m[2][1]) * x[1] + f64::from(m[2][2]) * x[2],
            ]
        };
        let mut vkeys: BTreeSet<[i64; 3]> = BTreeSet::new();
        for m in elems {
            for q in [apply(m, &a), apply(m, &bb), apply(m, &cc)] {
                vkeys.insert(vk(&q));
            }
        }
        b.check("VERT-14", vkeys.len() == 14, format!("{} vertices", vkeys.len()));
        let mut oc = [0usize; 3];
        for p in &c.v {
            match orbit_class(p) {
                'T' => oc[0] += 1,
                'E' => oc[1] += 1,
                _ => oc[2] += 1,
            }
        }
        b.check("VERT-ORBIT", oc == [4, 6, 4], format!("T/E/D {oc:?}"));
        let unitv = c.v.iter().all(|p| (vdot(p, p) - 1.0).abs() < 1e-12);
        b.check("VERT-UNIT", unitv, "all 14 unit vectors".into());
        for p in &c.v {
            b.row("VERTEX", (vdot(p, p) - 1.0).abs() < 1e-12);
        }

        // tiles
        let tsets: BTreeSet<(u32, u32, u32)> = c.tiles.iter().map(|t| {
            let mut srt = [t.0, t.1, t.2];
            srt.sort_unstable();
            (srt[0], srt[1], srt[2])
        }).collect();
        b.check("TILE-24", c.tiles.len() == 24 && tsets.len() == 24, "24 tiles".into());
        let in14 = c.tiles.iter().all(|t| {
            t.0 < 14 && t.1 < 14 && t.2 < 14 && t.0 != t.1 && t.1 != t.2 && t.0 != t.2
        });
        b.check("TILE-IN14", in14, "3 distinct valid indices per tile".into());
        let mut worst_ang = [0.0f64; 3];
        for (ia, ib, ic) in c.tiles {
            let (x, y, z) = (c.v[ia as usize], c.v[ib as usize], c.v[ic as usize]);
            for (pos, (p1, p2, p3)) in [(&x, &y, &z), (&y, &z, &x), (&z, &x, &y)].into_iter().enumerate() {
                worst_ang[pos] = worst_ang[pos].max((s3_angle_at(p1, p2, p3) - WANT_ANG[pos]).abs());
            }
        }
        b.check("TILE-ANG", worst_ang.iter().all(|d| *d < 1e-12), format!("dev {worst_ang:?}"));
        // per-tile GB area rows
        for (ia, ib, ic) in c.tiles {
            let (x, y, z) = (c.v[ia as usize], c.v[ib as usize], c.v[ic as usize]);
            let gb = s3_angle_at(&x, &y, &z) + s3_angle_at(&y, &z, &x) + s3_angle_at(&z, &x, &y) - std::f64::consts::PI;
            b.row("TILE", (gb - std::f64::consts::FRAC_PI_6).abs() < 1e-12);
        }

        // edges
        let mut ecount: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        for (ia, ib, ic) in c.tiles {
            for e in [(ia, ib), (ib, ic), (ic, ia)] {
                *ecount.entry((e.0.min(e.1), e.0.max(e.1))).or_insert(0) += 1;
            }
        }
        b.check("EDGE-36", ecount.len() == 36, format!("{} edges", ecount.len()));
        b.check("EDGE-PARITY", ecount.values().all(|v| *v == 2), "parity 2".into());
        let mut val: [u32; 14] = [0; 14];
        for (ia, ib, ic) in c.tiles {
            val[ia as usize] += 1;
            val[ib as usize] += 1;
            val[ic as usize] += 1;
        }
        let mut vals: Vec<u32> = val.iter().cloned().filter(|v| *v > 0).collect();
        vals.sort_unstable();
        b.check("VALENCE", vals[..6] == vec![4; 6] && vals[6..] == vec![6; 8], format!("{vals:?}"));
        let euler = c.v.len() as i32 - ecount.len() as i32 + tsets.len() as i32;
        b.check("EULER", euler == 2, format!("V-E+F = {euler}"));
        // angle currency
        let mut vert_angs: [Vec<f64>; 14] = Default::default();
        for (ia, ib, ic) in c.tiles {
            let (x, y, z) = (c.v[ia as usize], c.v[ib as usize], c.v[ic as usize]);
            vert_angs[ia as usize].push(s3_angle_at(&x, &y, &z));
            vert_angs[ib as usize].push(s3_angle_at(&y, &z, &x));
            vert_angs[ic as usize].push(s3_angle_at(&z, &x, &y));
        }
        let mut worst_spread: f64 = 0.0;
        let mut worst_cur: f64 = 0.0;
        for angs in vert_angs.iter() {
            let mean = angs.iter().sum::<f64>() / angs.len() as f64;
            worst_spread = worst_spread.max(angs.iter().map(|a| (a - mean).abs()).fold(0.0, f64::max));
            worst_cur = worst_cur.max((angs.len() as f64 * mean - std::f64::consts::TAU).abs());
        }
        b.check(
            "ANG-CURR",
            worst_spread < 1e-12 && worst_cur < 1e-12,
            format!("spread {worst_spread:.2e} currency {worst_cur:.2e}"),
        );
        // mirrors
        let mirrors: BTreeSet<[i64; 3]> =
            c.edges.iter().map(|(a, e2)| plane_key(&vcross(&c.v[*a as usize], &c.v[*e2 as usize]))).collect();
        let mut per_plane: BTreeMap<[i64; 3], u32> = BTreeMap::new();
        for (a, e2) in &c.edges {
            *per_plane
                .entry(plane_key(&vcross(&c.v[*a as usize], &c.v[*e2 as usize])))
                .or_insert(0) += 1;
        }
        b.check(
            "MIRROR-6",
            mirrors.len() == 6 && per_plane.values().all(|v| *v == 6),
            format!("{} circles, 6 edges each", mirrors.len()),
        );
        // edge length classes
        let mut lens: BTreeMap<i64, u32> = BTreeMap::new();
        for (a, e2) in &c.edges {
            let l = s3_dist(&c.v[*a as usize], &c.v[*e2 as usize]);
            *lens.entry((l * 1e9).round() as i64).or_insert(0) += 1;
        }
        let k1 = (1.0_f64 / s).acos();
        let k2 = (1.0_f64 / 3.0).acos();
        let mut lvals: Vec<u32> = lens.values().cloned().collect();
        lvals.sort_unstable();
        b.check(
            "EDGE-LEN",
            lens.len() == 2 && lvals == vec![12, 24]
                && lens.contains_key(&((k1 * 1e9).round() as i64))
                && lens.contains_key(&((k2 * 1e9).round() as i64)),
            format!("classes {:?} want acos(1/sqrt3)/acos(1/3)", lvals),
        );

        // areas
        let mut worst_gb: f64 = 0.0;
        let mut worst_lh: f64 = 0.0;
        let mut area_sum = 0.0;
        for (ia, ib, ic) in c.tiles {
            let (x, y, z) = (c.v[ia as usize], c.v[ib as usize], c.v[ic as usize]);
            let gb = s3_angle_at(&x, &y, &z) + s3_angle_at(&y, &z, &x) + s3_angle_at(&z, &x, &y)
                - std::f64::consts::PI;
            worst_gb = worst_gb.max((gb - std::f64::consts::FRAC_PI_6).abs());
            worst_lh = worst_lh.max((lhuilier(&x, &y, &z) - gb).abs());
            area_sum += gb;
        }
        b.check("AREA-TILE", worst_gb < 1e-12, format!("pi/6 (dev {worst_gb:.2e})"));
        b.check(
            "AREA-SUM",
            (area_sum - 4.0 * std::f64::consts::PI).abs() < 1e-12,
            format!("sum {area_sum:.15} dev {:.2e}", (area_sum - 4.0 * std::f64::consts::PI).abs()),
        );
        b.check("AREA-LH", worst_lh < 1e-12, format!("l'Huilier dev {worst_lh:.2e}"));

        // incenter
        let v_sol = solve3(&walls, &[-1.0, -1.0, -1.0]);
        let iota = vnorm(&v_sol);
        let q5 = 5.0_f64.sqrt();
        let iota_exact: V3 = [2.0 / q5, 0.0, 1.0 / q5];
        let ddev = (iota[0] - iota_exact[0]).abs() + iota[1].abs() + (iota[2] - iota_exact[2]).abs();
        b.check("IOTA-FORM", ddev < 1e-12, format!("(2,0,1)/sqrt5 dev {ddev:.2e}"));
        let inr = 1.0 / 10.0_f64.sqrt();
        let equi = walls.iter().map(|n| (vdot(n, &iota) + inr).abs()).fold(0.0, f64::max);
        b.check("IOTA-EQUI", equi < 1e-12, format!("inradius asin(1/sqrt10) dev {equi:.2e}"));

        // view rotation
        let th = (-1.0_f64 / q5).acos();
        let (syy, cyy) = th.sin_cos();
        let r_trig: [V3; 3] = [[cyy, 0.0, syy], [0.0, 1.0, 0.0], [-syy, 0.0, cyy]];
        let rl = view_r();
        let rdev = (0..3)
            .map(|i| (0..3).map(|j| (r_trig[i][j] - rl[i][j]).abs()).fold(0.0, f64::max))
            .fold(0.0, f64::max);
        b.check("R-FORM", rdev < 1e-12, format!("trig == closed form dev {rdev:.2e}"));
        let ri = apply_r(&rl, &iota);
        let rmap = ri[0].abs() + ri[1].abs() + (ri[2] + 1.0).abs();
        b.check("R-MAP", rmap < 1e-12, format!("R*iota = (0,0,-1) dev {rmap:.2e}"));
        let rorth = (0..3)
            .map(|i| {
                (0..3)
                    .map(|j| {
                        (vdot(&rl[i], &rl[j]) - (if i == j { 1.0 } else { 0.0 })).abs()
                    })
                    .fold(0.0, f64::max)
            })
            .fold(0.0, f64::max);
        let rdet = det3(&rl);
        b.check("R-ORTH", rorth < 1e-12 && (rdet - 1.0).abs() < 1e-12, format!("dev {rorth:.2e}"));

        // authored matrices
        let auth: Vec<[V3; 3]> =
            elems.iter().map(|m| matmul_f(&rl, &to_f(m))).collect();
        let sq5 = 5.0_f64.sqrt();
        let snapset = [0.0, 1.0, -1.0, 1.0 / sq5, -1.0 / sq5, 2.0 / sq5, -2.0 / sq5];
        let mut worst_snap: f64 = 0.0;
        let mut snapped: Vec<[V3; 3]> = Vec::new();
        let mut snap_ok = true;
        for m in &auth {
            let mut sm = [[0.0; 3]; 3];
            for i in 0..3 {
                for j in 0..3 {
                    let mut best: Option<f64> = None;
                    for v in snapset {
                        if (m[i][j] - v).abs() < 1e-9 {
                            best = Some(v);
                        }
                    }
                    match best {
                        Some(v) => {
                            worst_snap = worst_snap.max((m[i][j] - v).abs());
                            sm[i][j] = v;
                        }
                        None => snap_ok = false,
                    }
                }
            }
            snapped.push(sm);
        }
        b.check("AUTH-SET", snap_ok && worst_snap < 1e-12, format!("snap dev {worst_snap:.2e}"));
        let aorth = snapped
            .iter()
            .map(|m| {
                (0..3)
                    .map(|i| {
                        (0..3)
                            .map(|j| {
                                (vdot(&m[i], &m[j]) - (if i == j { 1.0 } else { 0.0 })).abs()
                            })
                            .fold(0.0, f64::max)
                    })
                    .fold(0.0, f64::max)
            })
            .fold(0.0, f64::max);
        b.check("AUTH-ORTH", aorth < 1e-12, format!("dev {aorth:.2e}"));
        let ra = apply_r(&rl, &a);
        let rb = apply_r(&rl, &bb);
        let rc = apply_r(&rl, &cc);
        let s15 = 15.0_f64.sqrt();
        let ea: V3 = [1.0 / s15, sq5 / s15, -3.0 / s15];
        let eb: V3 = [-1.0 / sq5, 0.0, -2.0 / sq5];
        let ec: V3 = [1.0 / s15, -sq5 / s15, -3.0 / s15];
        let maxc = |u: &V3, w: &V3| {
            (0..3).map(|k| (u[k] - w[k]).abs()).fold(0.0, f64::max)
        };
        let dauth = maxc(&ra, &ea).max(maxc(&rb, &eb)).max(maxc(&rc, &ec));
        b.check("AUTH-SPOT", dauth < 1e-12, format!("seed authored verts dev {dauth:.2e}"));
        let maxz = c.va.iter().map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
        b.check("AUTH-Z", maxz < 0.99, format!("max authored z = {maxz:.9} < 1"));

        // antipodal structure
        let anti_set = {
            let negkey = |p: &V3| vk(&[-p[0], -p[1], -p[2]]);
            let allkeys: BTreeMap<[i64; 3], usize> =
                (0..14).map(|i| (vk(&c.v[i]), i)).collect();
            let mut idx: [u32; 3] = [negkey(&a), negkey(&bb), negkey(&cc)]
                .iter()
                .map(|k| *allkeys.get(k).expect("antipode present") as u32)
                .collect::<Vec<u32>>()
                .try_into()
                .expect("3");
            idx.sort_unstable();
            idx
        };
        let anti_tiles: Vec<usize> = (0..24)
            .filter(|ti| {
                let mut srt = [c.tiles[*ti].0, c.tiles[*ti].1, c.tiles[*ti].2];
                srt.sort_unstable();
                srt == anti_set
            })
            .collect();
        let diag: Mat = [[-1, 0, 0], [0, 1, 0], [0, 0, -1]];
        b.check(
            "ANTI-TILE",
            anti_tiles.len() == 1
                && c.elems[anti_tiles[0]] == diag
                && anti_tiles[0] == c.anti_ti,
            format!("antipode tile {:?} = DIAG", anti_tiles),
        );
        let h1 = inside_tiles(&iota);
        let h2 = inside_tiles(&[-iota[0], -iota[1], -iota[2]]);
        b.check(
            "POLES",
            h1 == vec![c.seed_ti] && h2.len() == 1,
            format!("incenter in tile {:?}; -incenter in {:?} ({} hits)", h1, h2, h2.len()),
        );

        // frame: per-edge circles, disc, bbox
        let mut min_u3: f64 = 1.0;
        let mut worst_disc: f64 = 0.0;
        let mut reaches: Vec<f64> = Vec::new();
        for (ea_, eb_) in &c.edges {
            let p3 = c.va[*ea_ as usize];
            let q3 = c.va[*eb_ as usize];
            let u = vnorm(&vcross(&p3, &q3));
            min_u3 = min_u3.min(u[2].abs());
            let (ctr, r) = gc_circle(&u);
            let disc = (r * r - ctr.dot(ctr) - 1.0).abs();
            worst_disc = worst_disc.max(disc);
            // TSV EDGE rows (seed: per-edge frame circle, disc dev < 1e-9).
            b.row("EDGE", disc < 1e-9);
            let pole: V3 = [0.0, 0.0, 1.0];
            let foot = vnorm(&vsub(&pole, &vscale(&u, vdot(&pole, &u))));
            let l = s3_dist(&p3, &q3);
            let delta = if s3_dist(&p3, &foot) + s3_dist(&foot, &q3) - l < 1e-9 {
                s3_dist(&pole, &foot)
            } else {
                s3_dist(&pole, &p3).min(s3_dist(&pole, &q3))
            };
            reaches.push((delta.cos() + 1.0) / delta.sin());
        }
        b.check("FRAME-U3", min_u3 > 0.31, format!("min |u.pole| = {min_u3:.9}"));
        b.check("FRAME-DISC", worst_disc < 1e-9, format!("D3 disc dev {worst_disc:.2e}"));
        let bbox_exact = 3.0 + 10.0_f64.sqrt();
        let rmax = reaches.iter().cloned().fold(0.0f64, f64::max);
        let ach: Vec<usize> = reaches
            .iter()
            .enumerate()
            .filter(|(_, x)| **x > rmax - 1e-9)
            .map(|(i, _)| i)
            .collect();
        b.check(
            "BBOX",
            (rmax - bbox_exact).abs() < 5e-9 && ach.len() == 3,
            format!("max radius {rmax:.12} dev {:.2e} by {} arcs", (rmax - bbox_exact).abs(), ach.len()),
        );
        let at = c.tiles[c.anti_ti];
        let anti_edges: BTreeSet<(u32, u32)> = [(at.0, at.1), (at.1, at.2), (at.2, at.0)]
            .into_iter()
            .map(|(a2, b2)| (a2.min(b2), a2.max(b2)))
            .collect();
        b.check("BBOX-WHO", ach.iter().all(|i| anti_edges.contains(&c.edges[*i])), "bbox drivers = antipodal walls".into());
        b.row("INV", (area_sum - 4.0 * std::f64::consts::PI).abs() < 1e-12);
        b.row("INV", euler == 2);
        b.row("INV", ecount.values().all(|v| *v == 2));
        b.row("INV", worst_spread.max(worst_cur) < 1e-12);
        b.row("VIEW", rdev.max(rorth) < 1e-12);
        b.row("VIEW", worst_snap < 1e-12);
        b.row("VIEW", (rmax - bbox_exact).abs() < 5e-9);

        // central tile hand-checks
        let st = c.tiles[c.seed_ti];
        let mut walls_auth: [[f64; 3]; 3] = [[0.0; 3]; 3];
        for (w, (e1, e2)) in [
            (0usize, (st.1, st.2)),
            (1, (st.2, st.0)),
            (2, (st.0, st.1)),
        ] {
            let u = vnorm(&vcross(&c.va[e1 as usize], &c.va[e2 as usize]));
            walls_auth[w] = [-(u[0] / u[2]), -(u[1] / u[2]), 1.0 / u[2].abs()];
        }
        let want_walls = [
            [2.0, -sq5, 10.0_f64.sqrt()],
            [2.0, sq5, 10.0_f64.sqrt()],
            [-3.0, 0.0, 10.0_f64.sqrt()],
        ];
        let wd = perm_dev3(&walls_auth, &want_walls);
        b.check("WALL-CIRC", wd < 1e-12, format!("walls sqrt10 circles dev {wd:.2e}"));
        let kf = (15.0_f64.sqrt() - 3.0) / 6.0;
        let want_v = [[kf, sq5 * kf], [2.0 - sq5, 0.0], [kf, -sq5 * kf]];
        let got_v: Vec<[f64; 2]> = [st.0, st.1, st.2]
            .iter()
            .map(|i| {
                let p = proj3(&c.va[*i as usize]);
                [p.x, p.y]
            })
            .collect();
        let vd = perm_dev2(&got_v, &want_v);
        b.check("CENT-VERT", vd < 1e-12, format!("k={kf:.9} dev {vd:.2e}"));
        let origin_in = walls_auth
            .iter()
            .all(|c2| (c2[0] * c2[0] + c2[1] * c2[1]).sqrt() < c2[2] - 1e-12);
        b.check("CENT-ORG", origin_in, "origin inside all three wall discs".into());

        // coverage census (seed N = 4096, Fibonacci samples)
        let n = 4096usize;
        let phi = (1.0 + sq5) / 2.0;
        let mut interior_multi = 0;
        let mut uncovered = 0;
        for i in 0..n {
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
            let r = (1.0 - z * z).max(0.0).sqrt();
            let az = std::f64::consts::TAU * i as f64 / (phi * phi);
            let p: V3 = [r * az.cos(), r * az.sin(), z];
            let mut hits = 0;
            let mut on_edge = false;
            for (ia, ib, ic) in c.tiles {
                let (x, y, zt) = (c.v[ia as usize], c.v[ib as usize], c.v[ic as usize]);
                let mut inside = true;
                for (e1, e2, opp) in [(&y, &zt, &x), (&zt, &x, &y), (&x, &y, &zt)] {
                    let nn = vcross(e1, e2);
                    let sp = vdot(&p, &nn);
                    let so = vdot(opp, &nn);
                    if sp.abs() < 1e-12 {
                        on_edge = true;
                    } else if sp * so < 0.0 {
                        inside = false;
                        break;
                    }
                }
                if inside {
                    hits += 1;
                }
            }
            if hits == 0 {
                uncovered += 1;
            } else if hits > 1 && !on_edge {
                interior_multi += 1;
            }
        }
        b.check(
            "COVER",
            uncovered == 0 && interior_multi == 0,
            format!("{n} samples uncovered {uncovered} multi-hit {interior_multi}"),
        );
        b.row("COVER", uncovered == 0 && interior_multi == 0);

        // VERDICT count: TSV rows + 25 (seed line 718 semantics)
        (b.rows.len() + 25, b.fails, b.log)
    }

    #[test]
    fn tables_verdict_116_0() {
        let (checks, fails, log) = run_tables();
        assert_eq!(fails, 0, "tables battery failures:\n{}", log.join("\n"));
        assert_eq!(checks, 116, "pinned VERDICT count (91 TSV rows + 25):\n{}", log.join("\n"));
    }
}

// ---------------------------------------------------------------------------
// Battery: the decoration-join port of `spike_l1_join.py` (SEED-L1 §3).
// VERDICT: 9 checks (CLASS-A/B/C, TAN-EXACT, TAN-FRAME, BEYOND-NOMEET, FIT,
// FRAME, INSIDE), 0 failures; 24 tiles x 3 corners x 3 configs all-PASS.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod join_battery {
    use super::*;
    use std::collections::BTreeSet;

    fn hyp2(p: P, q: P) -> f64 {
        (p.x - q.x).hypot(p.y - q.y)
    }

    /// Seed `spike_seam._circ_circ`: circle-circle meets with the self-twin
    /// dedupe (`h < 1e-12` collapses to one point) and the `-1e-9` h2 band.
    fn circ_circ(c1: P, r1: f64, c2: P, r2: f64) -> Vec<P> {
        let (dx, dy) = (c2.x - c1.x, c2.y - c1.y);
        let d = dx.hypot(dy);
        if d < 1e-14 {
            return vec![];
        }
        let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
        let mut h2 = r1 * r1 - a * a;
        if h2 < 0.0 {
            if h2 > -1e-9 {
                h2 = 0.0;
            } else {
                return vec![];
            }
        }
        let h = h2.sqrt();
        let mx = c1.x + a * dx / d;
        let my = c1.y + a * dy / d;
        let mut pts = vec![
            P::new(mx + h * dy / d, my - h * dx / d),
            P::new(mx - h * dy / d, my + h * dx / d),
        ];
        if h < 1e-12 {
            pts.truncate(1);
        }
        pts
    }

    /// Seed `SphGeom.geodesic` (s = −1) two-point frame construction.
    fn sph_geodesic(a: P, b: P) -> P {
        let det = a.x * b.y - a.y * b.x;
        assert!(det.abs() >= 1e-13, "degenerate geodesic");
        let b1 = (a.x * a.x + a.y * a.y - 1.0) / 2.0;
        let b2 = (b.x * b.x + b.y * b.y - 1.0) / 2.0;
        P::new((b1 * b.y - a.y * b2) / det, (a.x * b2 - b1 * b.x) / det)
    }

    /// Seed `SphGeom.offset_samples` / `_gc_basis` (spherical): 72 samples of
    /// `O(t) = cos w·U(t) + sin w·n` on the great-circle basis anchored at
    /// the frame point `a` of the great circle with frame center `c`.
    fn offset_samples(a_frame: P, c: P, w: f64) -> Vec<P> {
        let m = (c.x * c.x + c.y * c.y + 1.0).sqrt();
        let n: V3 = [-c.x / m, -c.y / m, 1.0 / m];
        let la = lift2(a_frame);
        let dt = vdot(&la, &n);
        let a3 = vnorm(&vsub(&la, &vscale(&n, dt)));
        let b3 = vcross(&n, &a3);
        (0..72)
            .map(|i| {
                let t = std::f64::consts::TAU * (i as f64) / 72.0;
                let u: V3 = [
                    t.cos() * a3[0] + t.sin() * b3[0],
                    t.cos() * a3[1] + t.sin() * b3[1],
                    t.cos() * a3[2] + t.sin() * b3[2],
                ];
                let o: V3 = [
                    w.cos() * u[0] + w.sin() * n[0],
                    w.cos() * u[1] + w.sin() * n[1],
                    w.cos() * u[2] + w.sin() * n[2],
                ];
                proj3(&o)
            })
            .collect()
    }

    /// Seed `S.circle_fit`: circle through pts[0], pts[mid], pts[-1];
    /// returns (center, radius, max residual over all pts).
    fn circle_fit(pts: &[P]) -> (P, f64, f64) {
        let (p1, p2, p3) = (pts[0], pts[pts.len() / 2], pts[pts.len() - 1]);
        let d = 2.0 * (p1.x * (p2.y - p3.y) + p2.x * (p3.y - p1.y) + p3.x * (p1.y - p2.y));
        assert!(d.abs() >= 1e-14, "circle_fit: cocircular/degenerate samples");
        let s1 = p1.x * p1.x + p1.y * p1.y;
        let s2 = p2.x * p2.x + p2.y * p2.y;
        let s3 = p3.x * p3.x + p3.y * p3.y;
        let ux = (s1 * (p2.y - p3.y) + s2 * (p3.y - p1.y) + s3 * (p1.y - p2.y)) / d;
        let uy = (s1 * (p3.x - p2.x) + s2 * (p1.x - p3.x) + s3 * (p2.x - p1.x)) / d;
        let cen = P::new(ux, uy);
        let r = hyp2(p1, cen);
        let res = pts
            .iter()
            .map(|p| (hyp2(*p, cen) - r).abs())
            .fold(0.0f64, f64::max);
        (cen, r, res)
    }

    struct J {
        checks: usize,
        fails: usize,
        log: Vec<String>,
    }

    impl J {
        fn check(&mut self, label: &str, ok: bool, detail: String) {
            self.checks += 1;
            if !ok {
                self.fails += 1;
            }
            self.log
                .push(format!("{label} {} {detail}", if ok { "PASS" } else { "FAIL" }));
        }
    }

    /// Corner frame at (ti, pos): authored vertices, the raw wall normals
    /// `n_i` and the interior-oriented ones `N_i` (seed `spike_l1_join.py`
    /// lines 240-256: `sg = 1 if N.X_int > 0`).
    struct CornerFrame {
        p: V3,
        q: V3,
        o: V3,
        raw1: V3,
        raw2: V3,
        n1: V3,
        n2: V3,
        n3: V3,
        theta: f64,
    }

    fn corner_frame(ti: usize, pos: usize) -> CornerFrame {
        let c = card();
        let t = c.tiles[ti];
        // Seed convention (spike_l1_join): the 3D construction runs in CARD
        // coords (exact vertex bits); the frame path applies the view
        // rotation R when projecting.  Computing in authored coords instead
        // perturbs the ill-conditioned tangency intersection by ~1e-6.
        let verts = [c.v[t.0 as usize], c.v[t.1 as usize], c.v[t.2 as usize]];
        let x_int = vnorm(&vadd(&vadd(&verts[0], &verts[1]), &verts[2]));
        let (p, q, o) = (verts[pos], verts[(pos + 1) % 3], verts[(pos + 2) % 3]);
        let raw1 = vnorm(&vcross(&p, &q));
        let raw2 = vnorm(&vcross(&p, &o));
        let raw3 = vnorm(&vcross(&q, &o));
        let orient = |n: &V3| -> V3 {
            let d = vdot(n, &x_int);
            assert!(d.abs() > 1e-3, "interior test point not strict");
            if d < 0.0 {
                vscale(n, -1.0)
            } else {
                *n
            }
        };
        let theta = s3_angle_at(&p, &q, &o);
        assert!((theta - WANT_ANG[pos]).abs() < 1e-12);
        CornerFrame {
            p,
            q,
            o,
            raw1,
            raw2,
            n1: orient(&raw1),
            n2: orient(&raw2),
            n3: orient(&raw3),
            theta,
        }
    }

    /// `h_exit` at a corner (seed lines 263-273): the bisector crosses the
    /// opposite wall at `tan(l_exit) = -(N3.P)/(N3.bhat)`, and
    /// `h_exit = asin(sin(l_exit) * sin(theta/2))`.
    fn h_exit_from(cf: &CornerFrame) -> f64 {
        let th2 = cf.theta / 2.0;
        let sinth2 = th2.sin();
        let p_tan = min_norm_point(&cf.n1, sinth2, &cf.n2, sinth2);
        let a3 = vdot(&cf.n3, &cf.p);
        let b3 = vdot(&cf.n3, &p_tan);
        assert!(a3 > 0.0 && b3 < 0.0, "bisector exit structure broken");
        let l_exit = (-a3 / b3).atan();
        let h_exit = (l_exit.sin() * sinth2).asin();
        assert!(h_exit > 0.0 && h_exit < th2);
        h_exit
    }

    /// The join port of `spike_l1_join.py`: 216 config rows (24 tiles x 3
    /// corner classes x IN/TAN/BEYOND) + 3 class summaries, aggregated into
    /// 9 named checks. Returns `(checks, fails, log)`; pinned 9 / 0.
    pub(crate) fn run_join() -> (usize, usize, Vec<String>) {
        let mut b = J {
            checks: 0,
            fails: 0,
            log: Vec::new(),
        };
        let mut rows = 0usize;
        let rmat = view_r();
        // Seed `worst` trackers (IN config).
        let mut w_pred: f64 = 0.0;
        let mut w_law: f64 = 0.0;
        let mut w_lclos: f64 = 0.0;
        let mut w_perp: f64 = 0.0;
        let mut w_bis: f64 = 0.0;
        let mut w_far: f64 = 0.0;
        let mut w_frame: f64 = 0.0;
        let mut w_fit: f64 = 0.0;
        let mut w_inside = f64::INFINITY;
        // Seed `tan_seen` aggregates.
        let mut tan_exact = true;
        let mut tan_l: f64 = 0.0;
        let mut tan_law: f64 = 0.0;
        let mut tan_perp: f64 = 0.0;
        let mut tan_frame_n: BTreeSet<usize> = BTreeSet::new();
        let mut tan_frame_dev: f64 = 0.0;
        let mut tan_fit: f64 = 0.0;
        let mut beyond_ok = true;
        let mut he_by_class: [Vec<f64>; 3] = Default::default();
        let mut l_by_class: [Vec<f64>; 3] = Default::default();

        for ti in 0..24 {
            for pos in 0..3 {
                let cf = corner_frame(ti, pos);
                let (p, q, o) = (cf.p, cf.q, cf.o);
                let (n1, n2) = (cf.raw1, cf.raw2);
                let (n1w, n2w, n3w) = (cf.n1, cf.n2, cf.n3);
                let th2 = cf.theta / 2.0;
                let sinth2 = th2.sin();
                he_by_class[pos].push(h_exit_from(&cf));

                let configs: [(&str, f64); 3] = [
                    ("IN", H_SEED),
                    ("TAN", th2),
                    ("BEYOND", if pos != 1 { 0.6 } else { 0.9 }),
                ];
                for (cfg, h) in configs {
                    let s = h.sin();
                    let pp = min_norm_point(&n1w, s, &n2w, s);
                    let pn = vdot(&pp, &pp).sqrt();
                    let ppred = s / sinth2;
                    let w = 1.0 - vdot(&pp, &pp);
                    let dh = vnorm(&vcross(&n1, &n2));
                    rows += 1;
                    let mut st = "PASS";
                    match cfg {
                        "IN" => {
                            assert!(w > 1e-6, "IN config must have a real meet");
                            let r = w.sqrt();
                            let xp = vadd(&pp, &vscale(&dh, r));
                            let xm = vsub(&pp, &vscale(&dh, r));
                            let (near, far) =
                                if vdot(&p, &xp) > 0.0 { (xp, xm) } else { (xm, xp) };

                            let d_pred = (pn - ppred).abs();
                            let l = s3_dist(&p, &near);
                            let d_law = (l.sin() * sinth2 - s).abs();
                            let lpred = ppred.asin();
                            let d_lclos = (l - lpred).abs();

                            let mut d_perp: f64 = 0.0;
                            let mut d_bis: f64 = 0.0;
                            for nw in [&n1w, &n2w] {
                                let ft = foot_on_wall(&near, nw);
                                d_perp = d_perp
                                    .max(vdot(nw, &ft).abs())
                                    .max((s3_dist(&near, &ft) - h).abs());
                                let tw = vnorm(&vsub(&p, &vscale(&ft, vdot(&p, &ft))));
                                let ta = vnorm(&vsub(&near, &vscale(&ft, vdot(&near, &ft))));
                                d_perp = d_perp.max(vdot(&tw, &ta).abs());
                                d_bis = d_bis.max((s3_angle_at(&p, &ft, &near) - th2).abs());
                            }
                            let ins_min = [&n1w, &n2w, &n3w]
                                .iter()
                                .map(|nw| vdot(nw, &near))
                                .fold(f64::INFINITY, f64::min);

                            let d_far = (s3_dist(&p, &far) - (std::f64::consts::PI - l)).abs();
                            let rr = (l / 2.0).tan()
                                * ((std::f64::consts::PI - l) / 2.0).tan();
                            let d_rr = (rr - 1.0).abs();
                            let far_out3 = vdot(&n3w, &far);

                            // Frame cross-check, authored orientation: the
                            // two offset frame circles must meet in exactly
                            // the projections of the 3D meets.
                            let n1a = apply_r(&rmat, &n1w);
                            let n2a = apply_r(&rmat, &n2w);
                            let (c1, r1) = small_circle(&n1a, s);
                            let (c2, r2) = small_circle(&n2a, s);
                            let fmeets = circ_circ(c1, r1, c2, r2);
                            assert_eq!(fmeets.len(), 2, "frame IN meets != 2");
                            let am = [
                                proj3(&apply_r(&rmat, &near)),
                                proj3(&apply_r(&rmat, &far)),
                            ];
                            let mut d_frame: f64 = 0.0;
                            for fq in &fmeets {
                                let dmin = am
                                    .iter()
                                    .map(|u| (fq.x - u.x).hypot(fq.y - u.y))
                                    .fold(f64::INFINITY, f64::min);
                                d_frame = d_frame.max(dmin);
                            }
                            // offset_samples + circle_fit corroboration on
                            // both walls (side picked at samples 0/18/36/54).
                            let mut d_fit: f64 = 0.0;
                            for (nn, ea, eb, cc, rr_) in
                                [(&n1w, p, q, c1, r1), (&n2w, p, o, c2, r2)]
                            {
                                let na = apply_r(&rmat, nn);
                                let ga = proj3(&apply_r(&rmat, &ea));
                                let gb = proj3(&apply_r(&rmat, &eb));
                                let gc = sph_geodesic(ga, gb);
                                let mut picked: Option<Vec<P>> = None;
                                for wt in [h, -h] {
                                    let pf = offset_samples(ga, gc, wt);
                                    let ok = [0usize, 18, 36, 54].iter().all(|&j| {
                                        (vdot(&na, &lift2(pf[j])) - s).abs() < 1e-9
                                    });
                                    if ok {
                                        picked = Some(pf);
                                        break;
                                    }
                                }
                                let picked = picked.expect("no offset side matched");
                                let (cen, rf, res) = circle_fit(&picked);
                                d_fit = d_fit
                                    .max((cen.x - cc.x).hypot(cen.y - cc.y))
                                    .max((rf - rr_).abs())
                                    .max(res);
                            }

                            let ok = d_pred < 1e-12
                                && d_law < 1e-12
                                && d_lclos < 1e-12
                                && d_perp < 1e-12
                                && d_bis < 1e-12
                                && ins_min > 0.0
                                && d_far < 1e-12
                                && d_rr < 1e-12
                                && far_out3 < -1e-6
                                && l < std::f64::consts::FRAC_PI_2 - 1e-6
                                && d_frame < 1e-9
                                && d_fit < 1e-9;
                            w_pred = w_pred.max(d_pred);
                            w_law = w_law.max(d_law);
                            w_lclos = w_lclos.max(d_lclos);
                            w_perp = w_perp.max(d_perp);
                            w_bis = w_bis.max(d_bis);
                            w_far = w_far.max(d_far.max(d_rr));
                            w_frame = w_frame.max(d_frame);
                            w_fit = w_fit.max(d_fit);
                            w_inside = w_inside.min(ins_min);
                            l_by_class[pos].push(l);
                            if !ok {
                                st = "FAIL";
                                b.fails += 1;
                                b.log.push(format!(
                                    "JOIN FAIL ti{ti} {} IN: pred {d_pred:.3e} law {d_law:.3e} \
                                     lclos {d_lclos:.3e} perp {d_perp:.3e} bis {d_bis:.3e} \
                                     ins {ins_min:.3e} far {d_far:.3e} rr {d_rr:.3e} \
                                     out3 {far_out3:.3e} l {l:.6} frame {d_frame:.3e} \
                                     fit {d_fit:.3e}",
                                    CLASS_NAME[pos]
                                ));
                            }
                        }
                        "TAN" => {
                            let exact_ratio = s == sinth2; // same double
                            tan_exact &= exact_ratio && ppred == 1.0;
                            let tan_meet = pp;
                            let l = s3_dist(&p, &tan_meet);
                            let d_law = (l.sin() * sinth2 - s).abs();
                            let d_lpi2 = (l - std::f64::consts::FRAC_PI_2).abs();
                            let mut d_perp: f64 = 0.0;
                            for nw in [&n1w, &n2w] {
                                let ft = foot_on_wall(&tan_meet, nw);
                                d_perp = d_perp
                                    .max(vdot(nw, &ft).abs())
                                    .max((s3_dist(&tan_meet, &ft) - h).abs());
                            }
                            tan_l = tan_l.max(d_lpi2);
                            tan_law = tan_law.max(d_law);
                            tan_perp = tan_perp.max(d_perp);
                            let _out3 = vdot(&n3w, &tan_meet); // expected < 0
                            let n1a = apply_r(&rmat, &n1w);
                            let n2a = apply_r(&rmat, &n2w);
                            let (c1, r1) = small_circle(&n1a, s);
                            let (c2, r2) = small_circle(&n2a, s);
                            let fmeets = circ_circ(c1, r1, c2, r2);
                            tan_frame_n.insert(fmeets.len());
                            let amf = proj3(&apply_r(&rmat, &tan_meet));
                            let d_frame = if fmeets.is_empty() {
                                f64::NAN
                            } else {
                                fmeets
                                    .iter()
                                    .map(|fq| (fq.x - amf.x).hypot(fq.y - amf.y))
                                    .fold(f64::INFINITY, f64::min)
                            };
                            tan_frame_dev = tan_frame_dev
                                .max(if fmeets.is_empty() { 0.0 } else { d_frame });
                            let mut d_fit: f64 = 0.0;
                            for (nn, ea, eb, cc, rr_) in
                                [(&n1w, p, q, c1, r1), (&n2w, p, o, c2, r2)]
                            {
                                let na = apply_r(&rmat, nn);
                                let ga = proj3(&apply_r(&rmat, &ea));
                                let gb = proj3(&apply_r(&rmat, &eb));
                                let gc = sph_geodesic(ga, gb);
                                let mut picked: Option<Vec<P>> = None;
                                for wt in [h, -h] {
                                    let pf = offset_samples(ga, gc, wt);
                                    let ok = [0usize, 18, 36, 54].iter().all(|&j| {
                                        (vdot(&na, &lift2(pf[j])) - s).abs() < 1e-9
                                    });
                                    if ok {
                                        picked = Some(pf);
                                        break;
                                    }
                                }
                                let picked = picked.expect("no offset side matched");
                                let (cen, rf, res) = circle_fit(&picked);
                                d_fit = d_fit
                                    .max((cen.x - cc.x).hypot(cen.y - cc.y))
                                    .max((rf - rr_).abs())
                                    .max(res);
                            }
                            tan_fit = tan_fit.max(d_fit);
                            let ok = exact_ratio
                                && w.abs() < 1e-12
                                && d_lpi2 < 1e-12
                                && d_law < 1e-12
                                && d_perp < 1e-12
                                && d_fit < 1e-9
                                && !fmeets.is_empty()
                                && (fmeets.is_empty() || d_frame < 1e-6);
                            if !ok {
                                st = "FAIL";
                                b.fails += 1;
                                b.log.push(format!(
                                    "JOIN FAIL ti{ti} {} TAN: exact {exact_ratio} w {w:.3e} \
                                     lpi2 {d_lpi2:.3e} law {d_law:.3e} perp {d_perp:.3e} \
                                     fit {d_fit:.3e} nframe {}",
                                    CLASS_NAME[pos],
                                    fmeets.len()
                                ));
                            }
                        }
                        _ => {
                            // BEYOND: no 3D meet (|p| > 1) and no frame meet.
                            let global_ok = w < -1e-9;
                            let n1a = apply_r(&rmat, &n1w);
                            let n2a = apply_r(&rmat, &n2w);
                            let (c1, r1) = small_circle(&n1a, s);
                            let (c2, r2) = small_circle(&n2a, s);
                            let fmeets = circ_circ(c1, r1, c2, r2);
                            let ok = global_ok && fmeets.is_empty();
                            beyond_ok &= ok;
                            if !ok {
                                st = "FAIL";
                                b.fails += 1;
                                b.log.push(format!(
                                    "JOIN FAIL ti{ti} {} BEYOND: w {w:.3e} nframe {}",
                                    CLASS_NAME[pos],
                                    fmeets.len()
                                ));
                            }
                        }
                    }
                    if st == "PASS" {
                        b.log.push(format!("JOIN ti{ti} {} {cfg} PASS", CLASS_NAME[pos]));
                    }
                }
            }
        }

        // Class summaries + theta-battery corroboration (READ-only pins: the
        // REF doubles are spike_l1_join REF; the l-log doubles are extracted
        // from ../../abs-theta/raw/run.log, h=0.050 spherical section, near
        // tips; twins observed True in that section for both tags).
        let ref_pin = [
            0.100_125_549_908_263_f64,
            0.070_740_203_668_124,
            0.100_125_549_908_263,
        ];
        let llog_pin = [
            0.100_125_549_908_263_f64,
            0.070_740_203_668_12,
            0.100_125_549_908_263,
        ];
        let twin = [true, true, true];
        for pos in 0..3 {
            let th = WANT_ANG[pos];
            let lpred = (H_SEED.sin() / (th / 2.0).sin()).asin();
            let spread = l_by_class[pos]
                .iter()
                .map(|v| (v - lpred).abs())
                .fold(0.0f64, f64::max);
            let d_ref = (lpred - ref_pin[pos]).abs();
            let d_log = (lpred - llog_pin[pos]).abs();
            let he_min = he_by_class[pos]
                .iter()
                .copied()
                .fold(f64::INFINITY, f64::min);
            let he_max = he_by_class[pos]
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max);
            let ok = spread < 1e-12
                && d_ref < 1e-9
                && d_log < 1e-9
                && twin[pos]
                && he_min < th / 2.0
                && he_max > H_SEED * 3.0;
            b.check(
                &format!("CLASS-{}", CLASS_NAME[pos]),
                ok,
                format!(
                    "theta={:.15} l={:.15} (spread {spread:.2e}) theta-battery l={:.15} \
                     (dev {d_ref:.2e}, log dev {d_log:.2e}, twin pi-l seen: {}) \
                     h_exit in [{he_min:.6},{he_max:.6}] < cap {:.6}",
                    th, lpred, ref_pin[pos], twin[pos], th / 2.0
                ),
            );
            rows += 1;
        }

        b.check(
            "TAN-EXACT",
            tan_exact && tan_l < 1e-12 && tan_law < 1e-12 && tan_perp < 1e-12,
            format!(
                "sin(h)==sin(theta/2) as doubles -> ratio exactly 1.0, |p|=1, single \
                 self-twin at l=pi/2 (dev {:.2e})",
                tan_l.max(tan_law)
            ),
        );
        b.check(
            "TAN-FRAME",
            !tan_frame_n.is_empty() && tan_frame_n.contains(&1) && tan_frame_dev < 1e-6,
            format!(
                "frame circ_circ at tangency returned counts {:?} (self-twin dedupe), \
                 position dev {:.2e} (3D result is primary)",
                tan_frame_n, tan_frame_dev
            ),
        );
        b.check(
            "BEYOND-NOMEET",
            beyond_ok,
            "h past the cap: no 3D meet (|p|>1) and frame circ_circ returns [] \
             for all 72 beyond-config corners"
                .to_string(),
        );
        b.check(
            "FIT",
            w_fit < 1e-9,
            format!(
                "closed-form offset frame circles vs offset_samples+circle_fit (max dev {w_fit:.2e})"
            ),
        );
        b.check(
            "FRAME",
            w_frame < 1e-9,
            format!("frame meets vs projected 3D meets at IN (max dev {w_frame:.2e})"),
        );
        b.check(
            "INSIDE",
            w_inside > 0.0,
            format!("every IN meet strictly inside its tile (min margin {w_inside:.6})"),
        );
        assert_eq!(rows, 219, "seed TSV row count: 216 config rows + 3 summaries");
        let _ = (w_pred, w_law, w_lclos, w_perp, w_bis, w_far, tan_fit);
        (b.checks, b.fails, b.log)
    }

    #[test]
    fn join_verdict_9_0() {
        let (checks, fails, log) = run_join();
        assert_eq!(fails, 0, "join battery failures:\n{}", log.join("\n"));
        assert_eq!(checks, 9, "pinned join check count (CLASS-A/B/C + TAN-EXACT + \
            TAN-FRAME + BEYOND-NOMEET + FIT + FRAME + INSIDE)");
    }

    #[test]
    fn cap_refusal_exactly_at_half_theta() {
        // DERIVATION-THETA 6.4: the join exists iff h < theta/2 STRICTLY.
        // At h = theta/2 the card refuses by name, and the raw construction
        // there is the tangency: |p| = 1, w = 0.
        for pos in 0..3 {
            let (_, _, _, _, theta) = corner_geometry(0, pos);
            let cap = theta / 2.0;
            let e = corner_meet(0, pos, cap).expect_err("h == theta/2 must refuse");
            assert_eq!(e.class, CLASS_NAME[pos]);
            assert_eq!(e.tile, 0);
            assert_eq!(e.pos, pos);
            assert!((e.cap - cap).abs() < 1e-15);
            let r = corner_meet_raw(0, pos, cap);
            assert!(
                (vdot(&r.p, &r.p).sqrt() - 1.0).abs() < 1e-12,
                "pos {pos}: |p| must be 1 at the cap, got {}",
                vdot(&r.p, &r.p).sqrt()
            );
            assert!(r.w.abs() < 1e-12);
            // Strictly below the cap: accepted with a real meet.
            let ok = corner_meet(0, pos, cap - 1e-3).expect("below cap must be accepted");
            assert!(ok.w > 0.0);
        }
    }

    #[test]
    fn per_class_caps_and_plan_refusal() {
        // Per-class caps: pi/6 (A, C) and pi/4 (B). h = 0.6 exceeds pi/6.
        let e = plan_with_h(0.6).expect_err("h=0.6 exceeds the pi/6 (A/C) cap");
        assert!(e.h > e.cap, "refusal must name a cap below 0.6");
        assert!(matches!(e.class, 'A' | 'C'));
        let msg = e.to_string();
        assert!(msg.contains("sphere-33") && msg.contains("theta/2"), "{msg}");
        assert!(element_stream_at(0.6).is_err());
        // Exactly at a real A-corner cap (≈ pi/6, the card's own theta/2):
        // refused; 1e-6 below it: builds.
        let cap0 = corner_geometry(0, 0).4 / 2.0;
        assert!(element_stream_at(cap0).is_err());
        assert!(element_stream_at(cap0 - 1e-6).is_ok());
    }

    #[test]
    fn h_exit_class_pins() {
        // Seed run_join CLASS lines: h_exit constant per class across the 24
        // tiles — A/C 0.4405106630047, B = pi/6 — each strictly below cap.
        let pin = [
            0.440_510_663_004_7_f64,
            std::f64::consts::FRAC_PI_6,
            0.440_510_663_004_7,
        ];
        for pos in 0..3 {
            for ti in 0..24 {
                let he = h_exit_from(&corner_frame(ti, pos));
                assert!(
                    (he - pin[pos]).abs() < 1e-12,
                    "tile {ti} pos {pos}: h_exit {he} vs pinned {}",
                    pin[pos]
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Battery: the stream-oracle port of `oracle_l1.py` (SEED-L1 §4).
// VERDICT: 13 checks, 0 failures. The battery consumes ONLY the stream text
// (parsed floats) plus recomputed 3D geometry — the ODM-1 contract: parsed
// values are the ground truth the renderer will draw.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod oracle_battery {
    use super::battery::{perm_dev2, perm_dev3};
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    /// Seed artifact: `oracle_stream.txt` embedded verbatim.
    const ARTIFACT: &str = include_str!("oracle_stream.txt");

    fn r7(x: f64) -> i64 {
        (x * 1e7).round() as i64
    }
    fn r9(x: f64) -> i64 {
        (x * 1e9).round() as i64
    }
    fn key7(p: P) -> (i64, i64) {
        (r7(p.x), r7(p.y))
    }

    struct TLine {
        ti: usize,
        v: (u32, u32, u32),
    }
    struct ELine {
        va: u32,
        vb: u32,
        arc: ArcAbs,
    }
    struct MLine {
        ti: usize,
        pos: usize,
        meet: P,
        arms: [ArcAbs; 2],
    }
    struct OLine {
        ti: usize,
        w: usize,
        arc: ArcAbs,
    }
    struct Parsed {
        h: Vec<String>,
        t: Vec<TLine>,
        e: Vec<ELine>,
        m: Vec<MLine>,
        o: Vec<OLine>,
    }

    fn parse_stream(text: &str) -> Parsed {
        let mut p = Parsed { h: Vec::new(), t: Vec::new(), e: Vec::new(), m: Vec::new(), o: Vec::new() };
        for ln in text.lines() {
            if ln.starts_with('#') {
                continue;
            }
            let f: Vec<&str> = ln.split_whitespace().collect();
            match f[0] {
                "H" => p.h.push(ln.to_string()),
                "T" => p.t.push(TLine {
                    ti: tok_u(f[1]),
                    v: (tok_u(f[2]) as u32, tok_u(f[3]) as u32, tok_u(f[4]) as u32),
                }),
                "E" => {
                    assert_eq!(f[4], "C");
                    p.e.push(ELine {
                        va: tok_u(f[2]) as u32,
                        vb: tok_u(f[3]) as u32,
                        arc: ArcAbs {
                            c: P::new(tok_f(f[5]), tok_f(f[6])),
                            r: tok_f(f[7]),
                            a: P::new(tok_f(f[8]), tok_f(f[9])),
                            b: P::new(tok_f(f[10]), tok_f(f[11])),
                            ccw: f[12] == "1",
                        },
                    });
                }
                "M" => {
                    assert!(
                        f[3] == "A" || f[3] == "B" || f[3] == "C",
                        "M class field: {ln}"
                    );
                    let (a0, k) = parse_arc(&f, 6);
                    let (a1, _) = parse_arc(&f, k);
                    p.m.push(MLine {
                        ti: tok_u(f[1]),
                        pos: tok_u(f[2]),
                        meet: P::new(tok_f(f[4]), tok_f(f[5])),
                        arms: [a0, a1],
                    });
                }
                "O" => {
                    assert_eq!(f[3], "C");
                    p.o.push(OLine {
                        ti: tok_u(f[1]),
                        w: tok_u(f[2]),
                        arc: ArcAbs {
                            c: P::new(tok_f(f[4]), tok_f(f[5])),
                            r: tok_f(f[6]),
                            a: P::new(tok_f(f[7]), tok_f(f[8])),
                            b: P::new(tok_f(f[9]), tok_f(f[10])),
                            ccw: f[11] == "1",
                        },
                    });
                }
                _ => panic!("unknown stream line: {ln}"),
            }
        }
        p
    }

    /// Seed `arc_point`: lift of the frame-angular point at fraction `frac`
    /// along the encoded arc (signed frame span, NOT the 3D midpoint).
    fn arc_point(c: &P, r: f64, a: &P, b: &P, ccw: bool, frac: f64) -> V3 {
        let two_pi = std::f64::consts::TAU;
        let aa = (a.y - c.y).atan2(a.x - c.x);
        let ba = (b.y - c.y).atan2(b.x - c.x);
        let span = if ccw {
            (ba - aa).rem_euclid(two_pi)
        } else {
            -((aa - ba).rem_euclid(two_pi))
        };
        let m = aa + span * frac;
        lift2(P::new(c.x + r * m.cos(), c.y + r * m.sin()))
    }

    /// max |u + v| componentwise (antipodality dev, seed `max(abs(a+c))`).
    fn neg_dev3(u: &V3, v: &V3) -> f64 {
        (0..3).map(|k| (u[k] + v[k]).abs()).fold(0.0f64, f64::max)
    }

    pub(crate) fn run_oracle() -> (usize, usize, Vec<String>) {
        let mut checks = 0usize;
        let mut fails = 0usize;
        let mut log: Vec<String> = Vec::new();
        macro_rules! check {
            ($label:expr, $ok:expr, $detail:expr) => {{
                checks += 1;
                let ok: bool = $ok;
                if !ok {
                    fails += 1;
                }
                log.push(format!(
                    "{} {} {}",
                    $label,
                    if ok { "PASS" } else { "FAIL" },
                    $detail
                ));
            }};
        }
        let c = card();
        let h = H_SEED;
        let s_h = h.sin();

        // ---- DET-INTERNAL: two in-process builds byte-identical, and the
        // embedded seed artifact matches byte-for-byte.
        let text = element_stream();
        let text2 = element_stream();
        check!(
            "DET-INTERNAL",
            text == text2 && text == ARTIFACT,
            format!(
                "stream built twice in-process byte-identical ({} lines), \
                 seed artifact match {}",
                text.lines().count(),
                text == ARTIFACT
            )
        );
        let ps = parse_stream(&text);

        // ---- COUNTS ------------------------------------------------------
        let (n_t, n_e, n_m, n_o) = (ps.t.len(), ps.e.len(), ps.m.len(), ps.o.len());
        let mut meet_keys: BTreeMap<(i64, i64), usize> = BTreeMap::new();
        let mut foot_arms: BTreeMap<(i64, i64), Vec<(usize, P, P)>> = BTreeMap::new();
        let mut arms_total = 0usize;
        let mut arm_end_ok = true;
        for ml in &ps.m {
            let mk = key7(ml.meet);
            *meet_keys.entry(mk).or_insert(0) += 2;
            for arc in &ml.arms {
                arms_total += 1;
                foot_arms
                    .entry(key7(arc.a))
                    .or_default()
                    .push((ml.ti, arc.a, arc.b));
                if key7(arc.b) != mk {
                    arm_end_ok = false;
                }
            }
        }
        for ol in &ps.o {
            for pt in [ol.arc.a, ol.arc.b] {
                *meet_keys.entry(key7(pt)).or_insert(0) += 1;
            }
        }
        let arcn = n_e + arms_total + n_o;
        let hline: Vec<&str> = ps.h.first().map(|s| s.split_whitespace().collect()).unwrap_or_default();
        let header_ok = hline.len() >= 11
            && hline[1] == "card"
            && hline[2] == "sphere-33"
            && hline[4] == fmt17(h)
            && hline[6] == "24"
            && hline[8] == "14"
            && hline[10] == "36";
        let cnt_ok = n_t == 24
            && n_e == 36
            && n_m == 72
            && n_o == 72
            && arcn == 252
            && arms_total == 144
            && arm_end_ok
            && meet_keys.len() == 72
            && meet_keys.values().all(|v| *v == 4)
            && foot_arms.len() == 72
            && foot_arms.values().all(|v| v.len() == 2)
            && header_ok;
        check!(
            "COUNTS",
            cnt_ok,
            format!(
                "tiles {n_t} edges {n_e} miter {n_m} offset {n_o} arcs {arcn} \
                 (all circles; frame lines 0) meets {} x4 feet {} x2-arms header-ok {header_ok}",
                meet_keys.len(),
                foot_arms.len()
            )
        );

        // ---- REFLECT: paired arms through each foot are wall reflections.
        let mut refl_ok = foot_arms.len() == 72;
        let mut refl_dev: f64 = 0.0;
        for lst in foot_arms.values() {
            if lst.len() != 2 || lst[0].0 == lst[1].0 {
                refl_ok = false;
                continue;
            }
            let f3 = lift2(lst[0].1);
            let m1 = lift2(lst[0].2);
            let m2 = lift2(lst[1].2);
            let d12 = s3_dist(&m1, &m2);
            refl_dev = refl_dev
                .max((d12 - 2.0 * h).abs())
                .max((s3_dist(&m1, &f3) - h).abs())
                .max((s3_dist(&m2, &f3) - h).abs())
                .max((s3_dist(&m1, &f3) + s3_dist(&f3, &m2) - d12).abs());
        }
        refl_ok = refl_ok && refl_dev < 1e-9;
        check!(
            "REFLECT",
            refl_ok,
            format!(
                "all 72 feet join 2 arms from the 2 tiles sharing that wall; paired \
                 meets are wall-reflections: |M1-M2| = 2h, foot midway (max dev {refl_dev:.2e})"
            )
        );

        // ---- TOPOLOGY -----------------------------------------------------
        let verts_used: BTreeSet<u32> = ps.t.iter().flat_map(|t| [t.v.0, t.v.1, t.v.2]).collect();
        let mut edge_count: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        let mut val: BTreeMap<u32, usize> = BTreeMap::new();
        for t in &ps.t {
            for e in [(t.v.0, t.v.1), (t.v.1, t.v.2), (t.v.2, t.v.0)] {
                *edge_count.entry((e.0.min(e.1), e.0.max(e.1))).or_insert(0) += 1;
            }
            for i in [t.v.0, t.v.1, t.v.2] {
                *val.entry(i).or_insert(0) += 1;
            }
        }
        let stream_edges: BTreeSet<(u32, u32)> = ps
            .e
            .iter()
            .map(|el| (el.va.min(el.vb), el.va.max(el.vb)))
            .collect();
        let mut vals: Vec<usize> = val.values().copied().collect();
        vals.sort_unstable();
        let parity2 = edge_count.values().all(|v| *v == 2);
        let valences_ok =
            vals.len() == 14 && vals[..6] == [4; 6] && vals[6..] == [6; 8];
        let euler = verts_used.len() as isize - edge_count.len() as isize + ps.t.len() as isize;
        check!(
            "TOPOLOGY",
            verts_used.len() == 14
                && edge_count.len() == 36
                && parity2
                && stream_edges == edge_count.keys().copied().collect::<BTreeSet<_>>()
                && valences_ok
                && euler == 2,
            format!(
                "verts {} edges {} parity-2 {parity2} stream-edges-match true \
                 valences 6x4+8x6 {} Euler {euler}",
                verts_used.len(),
                edge_count.len(),
                valences_ok
            )
        );

        // ---- AREA: Gauss-Bonnet on authored vertices (per-tile pi/6, 4pi).
        let mut worst_area: f64 = 0.0;
        let mut sum_area: f64 = 0.0;
        for t in &ps.t {
            let (a, b, cc) = (c.va[t.v.0 as usize], c.va[t.v.1 as usize], c.va[t.v.2 as usize]);
            let gb = s3_angle_at(&a, &b, &cc)
                + s3_angle_at(&b, &cc, &a)
                + s3_angle_at(&cc, &a, &b)
                - std::f64::consts::PI;
            worst_area = worst_area.max((gb - std::f64::consts::FRAC_PI_6).abs());
            sum_area += gb;
        }
        check!(
            "AREA",
            worst_area < 1e-9 && (sum_area - 4.0 * std::f64::consts::PI).abs() < 1e-9,
            format!(
                "per-tile pi/6 (max dev {worst_area:.2e}), sum {sum_area:.15} vs 4pi \
                 (dev {:.2e})",
                (sum_area - 4.0 * std::f64::consts::PI).abs()
            )
        );

        // ---- WIRE-CIRC: geodesic-circle discriminant r^2 - |c|^2 = 1.
        let mut worst_disc: f64 = 0.0;
        let (mut rmin, mut rmax, mut cmin, mut cmax) = (f64::MAX, 0.0f64, f64::MAX, 0.0f64);
        for el in &ps.e {
            let (cx, cy, rr) = (el.arc.c.x, el.arc.c.y, el.arc.r);
            worst_disc = worst_disc.max((rr * rr - cx * cx - cy * cy - 1.0).abs());
            rmin = rmin.min(rr);
            rmax = rmax.max(rr);
            let cc = cx.hypot(cy);
            cmin = cmin.min(cc);
            cmax = cmax.max(cc);
        }
        check!(
            "WIRE-CIRC",
            worst_disc < 1e-9,
            format!(
                "all 36 edge circles: disc r^2-|c|^2=1 (max dev {worst_disc:.2e}) — \
                 the geodesic invariant (D3); frame radii in [{rmin:.6}, {rmax:.6}], \
                 |c| in [{cmin:.6}, {cmax:.6}]"
            )
        );

        // ---- EDGE-CIRC: arcs grouped by circle, antipodal pairing complete.
        let mut circ_groups: BTreeMap<(i64, i64, i64), Vec<(u32, u32)>> = BTreeMap::new();
        for el in &ps.e {
            let k = (r9(el.arc.c.x), r9(el.arc.c.y), r9(el.arc.r));
            circ_groups.entry(k).or_default().push((el.va, el.vb));
        }
        let mut pair_ok = true;
        let mut sizes: Vec<usize> = Vec::new();
        for grp in circ_groups.values() {
            let mut used = vec![false; grp.len()];
            let mut pairs = 0usize;
            for i in 0..grp.len() {
                if used[i] {
                    continue;
                }
                let (a, b) = grp[i];
                let mut found = false;
                for j in (i + 1)..grp.len() {
                    if used[j] {
                        continue;
                    }
                    let (cc2, d) = grp[j];
                    let straight = neg_dev3(&c.va[a as usize], &c.va[cc2 as usize]) < 1e-9
                        && neg_dev3(&c.va[b as usize], &c.va[d as usize]) < 1e-9;
                    let crossed = neg_dev3(&c.va[a as usize], &c.va[d as usize]) < 1e-9
                        && neg_dev3(&c.va[b as usize], &c.va[cc2 as usize]) < 1e-9;
                    if straight || crossed {
                        used[i] = true;
                        used[j] = true;
                        pairs += 1;
                        found = true;
                        break;
                    }
                }
                if !found {
                    pair_ok = false;
                }
            }
            if pairs * 2 != grp.len() {
                pair_ok = false;
            }
            sizes.push(grp.len());
        }
        sizes.sort_unstable();
        check!(
            "EDGE-CIRC",
            pair_ok,
            format!(
                "36 edge arcs on {} distinct great circles (arcs per circle: {sizes:?}), \
                 every circle's arcs fully paired antipodally (v,w) with (-v,-w)",
                circ_groups.len()
            )
        );

        // ---- WIRE-BBOX: arc-exact bbox + max-reach census (3 arcs at 3+sqrt10).
        let sq10 = 10.0_f64.sqrt();
        let (mut xmin, mut xmax, mut ymin, mut ymax) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        let mut dmax_all: f64 = 0.0;
        let mut reach3 = 0usize;
        for el in &ps.e {
            let (x0, x1, y0, y1, dm) = arc_bbox_and_reach(&el.arc);
            xmin = xmin.min(x0);
            xmax = xmax.max(x1);
            ymin = ymin.min(y0);
            ymax = ymax.max(y1);
            dmax_all = dmax_all.max(dm);
            if (dm - (3.0 + sq10)).abs() < 1e-9 {
                reach3 += 1;
            }
        }
        let bbox_ok = (xmin + (3.0 + sq10)).abs() < 1e-9
            && (xmax - (2.0 + sq10)).abs() < 1e-9
            && (ymax - (5.0_f64.sqrt() + sq10)).abs() < 1e-9
            && (ymin + (5.0_f64.sqrt() + sq10)).abs() < 1e-9
            && (dmax_all - (3.0 + sq10)).abs() < 1e-9
            && reach3 == 3;
        check!(
            "WIRE-BBOX",
            bbox_ok,
            format!(
                "arc-exact bbox x [{xmin:.12}, {xmax:.12}] y [{ymin:.12}, {ymax:.12}]; \
                 max |p| {dmax_all:.12} = 3+sqrt10 attained by {reach3} arcs"
            )
        );

        // ---- JOIN-INV: parsed stream vs recomputed 3D (sampling verified).
        const FR9: [f64; 9] = [0.0, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0];
        const FR5: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
        let mut w_perp: f64 = 0.0;
        let mut w_law: f64 = 0.0;
        let mut w_bis: f64 = 0.0;
        let mut w_arm: f64 = 0.0;
        let mut w_armp: f64 = 0.0;
        let mut w_l: f64 = 0.0;
        let mut w_far: f64 = 0.0;
        let mut w_par: f64 = 0.0;
        let mut w_sege: f64 = 0.0;
        let mut w_segm: f64 = 0.0;
        let mut w_off: f64 = 0.0;
        let mut w_ins = f64::INFINITY;
        let mut min_n3_edge: f64 = f64::INFINITY;
        let mut min_n3_arm: f64 = f64::INFINITY;
        let mut off_den: f64 = f64::INFINITY;
        let mut rt_ok = true; // all meet/foot/offset round-trips bit-exact
        let mut strict_inside = true;

        for el in &ps.e {
            let (a3, b3) = (c.va[el.va as usize], c.va[el.vb as usize]);
            let n = vnorm(&vcross(&a3, &b3));
            min_n3_edge = min_n3_edge.min(n[2].abs());
            let (ec, er) = gc_circle(&n);
            let pa = proj3(&a3);
            let pb = proj3(&b3);
            w_par = w_par
                .max((ec.x - el.arc.c.x).abs())
                .max((ec.y - el.arc.c.y).abs())
                .max((er - el.arc.r).abs())
                .max((pa.x - el.arc.a.x).abs())
                .max((pa.y - el.arc.a.y).abs())
                .max((pb.x - el.arc.b.x).abs())
                .max((pb.y - el.arc.b.y).abs());
            let l_ab = dist_chord(&a3, &b3);
            for frac in FR9 {
                let x = arc_point(&el.arc.c, el.arc.r, &el.arc.a, &el.arc.b, el.arc.ccw, frac);
                w_sege = w_sege
                    .max(vdot(&n, &x).abs())
                    .max((dist_chord(&a3, &x) + dist_chord(&x, &b3) - l_ab).abs());
            }
        }

        for ml in &ps.m {
            let cj = corner_meet(ml.ti, ml.pos, h).expect("h_seed is inside every cap");
            let pm = proj3(&cj.meet);
            if (pm.x, pm.y) != (ml.meet.x, ml.meet.y) {
                rt_ok = false;
            }
            let th2 = cj.theta / 2.0;
            w_law = w_law.max((cj.l.sin() * th2.sin() - s_h).abs());
            let lpred = (s_h / th2.sin()).asin();
            w_l = w_l.max((cj.l - lpred).abs());
            // far twin corroboration: the second intersection sits at pi - l.
            w_far = w_far.max((s3_dist(&cj.vertex, &cj.far) - (std::f64::consts::PI - cj.l)).abs());
            let ins = [vdot(&cj.na, &cj.meet), vdot(&cj.nb, &cj.meet), vdot(&cj.nopp, &cj.meet)];
            if ins.into_iter().fold(f64::INFINITY, f64::min) <= 0.0 {
                strict_inside = false;
            }
            for (arc, foot, nrm) in [
                (&ml.arms[0], cj.foot_a, cj.na),
                (&ml.arms[1], cj.foot_b, cj.nb),
            ] {
                let pf = proj3(&foot);
                if (pf.x, pf.y) != (arc.a.x, arc.a.y) {
                    rt_ok = false;
                }
                // meet at distance h from the wall; foot exactly on the wall.
                w_perp = w_perp
                    .max((vdot(&nrm, &cj.meet).abs().min(1.0).asin() - h).abs())
                    .max(vdot(&nrm, &foot).abs());
                w_arm = w_arm.max((s3_dist(&foot, &cj.meet) - h).abs());
                // arm direction perpendicular to the wall direction at the foot.
                let tw = vnorm(&vsub(&cj.vertex, &vscale(&foot, vdot(&cj.vertex, &foot))));
                let ta = vnorm(&vsub(&cj.meet, &vscale(&foot, vdot(&cj.meet, &foot))));
                w_armp = w_armp.max(vdot(&tw, &ta).abs());
                w_bis = w_bis.max((s3_angle_at(&cj.vertex, &foot, &cj.meet) - th2).abs());
                let n_arm = vnorm(&vcross(&foot, &cj.meet));
                min_n3_arm = min_n3_arm.min(n_arm[2].abs());
                let (ec, er) = gc_circle(&n_arm);
                w_par = w_par
                    .max((ec.x - arc.c.x).abs())
                    .max((ec.y - arc.c.y).abs())
                    .max((er - arc.r).abs());
                for frac in FR9 {
                    let x = arc_point(&arc.c, arc.r, &arc.a, &arc.b, arc.ccw, frac);
                    w_segm = w_segm
                        .max(vdot(&n_arm, &x).abs())
                        .max((dist_chord(&foot, &x) + dist_chord(&x, &cj.meet) - h).abs());
                }
            }
        }

        for ol in &ps.o {
            let t = c.tiles[ol.ti];
            let walls = c.tile_walls(t);
            let nw = walls[ol.w];
            off_den = off_den.min((nw[2] - s_h).abs());
            let (ec, er) = small_circle(&nw, s_h);
            w_par = w_par
                .max((ec.x - ol.arc.c.x).abs())
                .max((ec.y - ol.arc.c.y).abs())
                .max((er - ol.arc.r).abs());
            for frac in FR5 {
                let x = arc_point(&ol.arc.c, ol.arc.r, &ol.arc.a, &ol.arc.b, ol.arc.ccw, frac);
                w_off = w_off.max((vdot(&nw, &x) - s_h).abs());
                for n in walls {
                    w_ins = w_ins.min(vdot(&n, &x));
                }
            }
            // endpoints are the adjacent corners' meets: a = meet(w), b = meet((w+1)%3).
            for (pt, pos) in [(ol.arc.a, ol.w), (ol.arc.b, (ol.w + 1) % 3)] {
                let cj = corner_meet(ol.ti, pos, h).expect("h_seed is inside every cap");
                let pm = proj3(&cj.meet);
                if (pm.x, pm.y) != (pt.x, pt.y) {
                    rt_ok = false;
                }
            }
        }

        let join_ok = rt_ok
            && strict_inside
            && w_perp < 1e-9
            && w_law < 1e-9
            && w_bis < 1e-9
            && w_arm < 1e-9
            && w_armp < 1e-12
            && w_l < 1e-9
            && w_far < 1e-9
            && w_par < 1e-9
            && w_sege < 1e-9
            && w_segm < 1e-9
            && w_off < 1e-9
            && w_ins > 1e-6;
        check!(
            "JOIN-INV",
            join_ok,
            format!(
                "round-trips exact {rt_ok}; perp {w_perp:.2e} law {w_law:.2e} bisect \
                 {w_bis:.2e} arm-len {w_arm:.2e} arm-perp {w_armp:.2e} l-closed {w_l:.2e} \
                 far-pi-l {w_far:.2e} \
                 params {w_par:.2e} edge-samples {w_sege:.2e} arm-samples {w_segm:.2e} \
                 offset {w_off:.2e} inside-min {w_ins:.6}"
            )
        );

        // ---- NO-LINES: no encoded great circle through a frame pole, no
        // offset plane through the projection pole.
        let nl_min = min_n3_edge.min(min_n3_arm);
        check!(
            "NO-LINES",
            nl_min > 1e-6 && off_den > 1e-6,
            format!(
                "min |n3| over 36 edge + 144 arm great circles = {nl_min:.6}; \
                 min |N3-sin h| over 72 offset planes = {off_den:.6} — \
                 interior-pole orientation, no Lines"
            )
        );

        // ---- SPOTS: central tile closed forms, permutation-matched.
        let kf = (15.0_f64.sqrt() - 3.0) / 6.0;
        let sq5 = 5.0_f64.sqrt();
        let want_t = c.tiles[c.seed_ti];
        let seed_t = ps
            .t
            .iter()
            .find(|t| t.v == want_t)
            .expect("seed tile in stream");
        let seed_ti = seed_t.ti;
        let got_v: Vec<[f64; 2]> = [seed_t.v.0, seed_t.v.1, seed_t.v.2]
            .iter()
            .map(|i| {
                let p = proj3(&c.va[*i as usize]);
                [p.x, p.y]
            })
            .collect();
        let want_v = [[kf, sq5 * kf], [2.0 - sq5, 0.0], [kf, -sq5 * kf]];
        let vd = perm_dev2(&got_v, &want_v);
        let tset: BTreeSet<u32> = [seed_t.v.0, seed_t.v.1, seed_t.v.2].into_iter().collect();
        let got_walls: Vec<[f64; 3]> = ps
            .e
            .iter()
            .filter(|el| tset.contains(&el.va) && tset.contains(&el.vb))
            .map(|el| [el.arc.c.x, el.arc.c.y, el.arc.r])
            .collect();
        let want_walls = [[2.0, -sq5, sq10], [2.0, sq5, sq10], [-3.0, 0.0, sq10]];
        let wd = perm_dev3(&got_walls, &want_walls);
        let org_in = got_walls
            .iter()
            .all(|w| w[0].hypot(w[1]) < w[2] - 1e-9);
        check!(
            "SPOTS",
            vd < 1e-9 && wd < 1e-9 && org_in && got_walls.len() == 3,
            format!(
                "central tile (T {seed_ti}): vertices (k,sqrt5 k),(2-sqrt5,0),(k,-sqrt5 k) \
                 dev {vd:.2e}; walls (2,-sqrt5),(2,sqrt5),(-3,0) r=sqrt10 dev {wd:.2e}; \
                 origin inside all 3 discs: {org_in}"
            )
        );

        // ---- MEET-RAY: central meets on the vertex frame ray.
        let mut ray_dev: f64 = 0.0;
        for pos in 0..3 {
            let v = c.va[[seed_t.v.0, seed_t.v.1, seed_t.v.2][pos] as usize];
            let cj = corner_meet(seed_ti, pos, h).expect("h_seed is inside every cap");
            let psi_v = (-v[2]).clamp(-1.0, 1.0).acos();
            let psi_m = (-cj.meet[2]).clamp(-1.0, 1.0).acos();
            let pv = proj3(&v);
            let pm = proj3(&cj.meet);
            ray_dev = ray_dev
                .max((psi_m - (psi_v - cj.l)).abs())
                .max((pm.y.atan2(pm.x) - pv.y.atan2(pv.x)).abs())
                .max((pm.x.hypot(pm.y) - (psi_m / 2.0).tan()).abs());
        }
        check!(
            "MEET-RAY",
            ray_dev < 1e-9,
            format!(
                "central meets on the vertex frame ray at colatitude psi_v - l \
                 (radius tan((psi_v-l)/2)): max dev {ray_dev:.2e}"
            )
        );

        // ---- SEED-AUTH: central tile authored 3D vertices.
        let got3: Vec<[f64; 3]> = [seed_t.v.0, seed_t.v.1, seed_t.v.2]
            .iter()
            .map(|i| c.va[*i as usize])
            .collect();
        let s15 = 15.0_f64.sqrt();
        let want3 = [
            [1.0 / s15, sq5 / s15, -3.0 / s15],
            [-1.0 / sq5, 0.0, -2.0 / sq5],
            [1.0 / s15, -sq5 / s15, -3.0 / s15],
        ];
        let d3 = perm_dev3(&got3, &want3);
        check!(
            "SEED-AUTH",
            d3 < 1e-12,
            format!(
                "central tile authored 3D vertices (1,sqrt5,-3)/sqrt15, (-1,0,-2)/sqrt5, \
                 (1,-sqrt5,-3)/sqrt15 (permutation-matched, dev {d3:.2e})"
            )
        );

        (checks, fails, log)
    }

    #[test]
    fn oracle_verdict_13_0() {
        let (checks, fails, log) = run_oracle();
        assert_eq!(fails, 0, "oracle battery failures:\n{}", log.join("\n"));
        assert_eq!(checks, 13, "pinned oracle check count (13 checks)");
    }
}
