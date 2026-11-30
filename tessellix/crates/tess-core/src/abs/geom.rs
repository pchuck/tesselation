//! The absolute-geometry substrate: the `AbsGeom` metric surface and its
//! currency types (design DESIGN-ABSOLUTE-GEOMETRY.md S1, D1/D3).
//!
//! Frames are conformal (stereographic sphere / Poincaré disk) so the frame
//! angle equals the model angle (D3); the Euclid impl is frame-degenerate
//! ("the plane is its own conformal frame") and mirrors the engine's own
//! straight-line arithmetic bit for bit (D9 ORACLE).

use crate::geometry::Vec2;

/// Frame coordinates: disk plane / stereographic plane (S1).
pub type P = Vec2;

/// Which absolute geometry a card lives in (D1: three models, enum
/// dispatch, D8).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Model {
    /// Euclid — the engine's own geometry, the ORACLE model of the trait.
    Euclid,
    /// Spherical — stereographic frame, project from the north pole.
    Spherical,
    /// Hyperbolic — Poincaré disk frame.
    Hyperbolic,
}

impl Model {
    /// The conformal discriminant sign `s` of the model's frame: every
    /// geodesic curve in the frame satisfies `r² − |c|² = −s` (D3). The
    /// Euclid frame has no circle currency for geodesics (`s = 0`, lines).
    pub fn discriminant_sign(self) -> f64 {
        match self {
            Model::Euclid => 0.0,
            Model::Spherical => -1.0,
            Model::Hyperbolic => 1.0,
        }
    }
}

/// A curve in the conformal frame: a circle (given by center + radius) or a
/// line (given by a unit normal `n` and offset `d`: the locus `p·n = d`).
///
/// Side convention for `AbsGeom::offset`: a curve's positive side is the one
/// its normal points toward — for a `Circle`, the outward radial side (the
/// plane normal of the supporting 3D/Minkowski plane as derived from the
/// frame circle); for a `Line`, the `+n` half-plane. `offset(c, w)` is the
/// equidistant curve at signed distance `w` on the positive side.
#[derive(Clone, Copy, Debug)]
pub enum Curve {
    /// `|p − c| = r`.
    Circle { c: P, r: f64 },
    /// `p · n = d` with `|n| = 1`.
    Line { n: P, d: f64 },
}

impl Curve {
    /// Frame curvature-style radius of curvature: `r` for a circle; lines
    /// report `f64::INFINITY`.
    pub fn radius(&self) -> f64 {
        match self {
            Curve::Circle { r, .. } => *r,
            Curve::Line { .. } => f64::INFINITY,
        }
    }

    /// The D3 geodesic discriminant `r² − |c|²` (lines report `NaN`: they
    /// are the `n₃ = c` degenerate case, never a geodesic away from the
    /// frame origin). For a geodesic of a model `m` this equals
    /// `−m.discriminant_sign()`: `+1` spherical, `−1` hyperbolic.
    pub fn discriminant(&self) -> f64 {
        match self {
            Curve::Circle { c, r } => r * r - c.dot(*c),
            Curve::Line { .. } => f64::NAN,
        }
    }
}

/// A unit-speed geodesic ray: origin `origin`, initial unit direction
/// `dir`. Built from [`AbsGeom::geodesic_from_tangent`]; the ray is the
/// forward (`t ≥ 0`) branch of that geodesic.
#[derive(Clone, Copy, Debug)]
pub struct GeoRay {
    pub origin: P,
    pub dir: P,
}

impl GeoRay {
    /// Ray from `origin` in direction `dir`, normalized to unit length.
    pub fn new(origin: P, dir: P) -> Self {
        let l = dir.length();
        Self {
            origin,
            dir: P::new(dir.x / l, dir.y / l),
        }
    }
}

/// One encoded frame arc: circle `(c, r)` from `a` to `b`; `ccw` selects the
/// traversal direction around `c` (the SEED-L1 §4.3 stream convention).
#[derive(Clone, Copy, Debug)]
pub struct ArcAbs {
    pub c: P,
    pub r: f64,
    pub a: P,
    pub b: P,
    pub ccw: bool,
}

impl ArcAbs {
    /// The swept angle (0, 2π) of the encoded arc: ccw arc `a → b`, or the
    /// cw arc `a → b` canonicalized to the ccw arc `b → a` (the span of a
    /// cw traversal equals the ccw span of the reverse traversal).
    pub fn span(&self) -> f64 {
        let aa = (self.a.y - self.c.y).atan2(self.a.x - self.c.x);
        let ba = (self.b.y - self.c.y).atan2(self.b.x - self.c.x);
        let t = if self.ccw {
            ba - aa
        } else {
            aa - ba
        };
        rem2pi(t)
    }
}

/// Positive modulo 2π (the stream's span convention).
pub(crate) fn rem2pi(x: f64) -> f64 {
    let t = x % (2.0 * std::f64::consts::PI);
    if t < 0.0 {
        t + 2.0 * std::f64::consts::PI
    } else {
        t
    }
}

/// One tile face: its three frame vertices and the three bounding wire arcs
/// (`arcs[i]` runs `verts[i] → verts[(i+1)%3]`); `parity` is the motion
/// determinant sign (the chamber two-coloring, D7 paint hook).
#[derive(Clone, Copy, Debug)]
pub struct FaceAbs {
    pub verts: [P; 3],
    pub arcs: [ArcAbs; 3],
    pub parity: bool,
}

/// One miter V at a tile corner: the meet point and the two geodesic arms,
/// each oriented foot → meet (SEED-L1 §4.3 `M` grammar).
#[derive(Clone, Copy, Debug)]
pub struct MiterAbs {
    pub tile: usize,
    pub pos: usize,
    pub class: char,
    pub meet: P,
    pub l: f64,
    pub arms: [ArcAbs; 2],
}

/// One wall-offset arc: the arc of the wall's offset circle at distance `h`
/// between the meets of the two adjacent corners, tile-side (`O` grammar).
#[derive(Clone, Copy, Debug)]
pub struct OffsetAbs {
    pub tile: usize,
    pub wall: usize,
    pub arc: ArcAbs,
}

/// The render plan of an absolute card: faces, wire arcs, join miters and
/// offset arcs, all in frame coordinates (S4).
#[derive(Clone, Debug)]
pub struct AbsPlan {
    pub card_id: &'static str,
    pub model: Model,
    pub h: f64,
    pub faces: Vec<FaceAbs>,
    pub wires: Vec<ArcAbs>,
    pub miters: Vec<MiterAbs>,
    pub offsets: Vec<OffsetAbs>,
}

/// The metric surface consumed by absolute inference (S1, sketch verbatim).
/// Three impls: [`Euclid`](crate::abs::Euclid),
/// [`Spherical`](crate::abs::Spherical),
/// [`Hyperbolic`](crate::abs::Hyperbolic).
pub trait AbsGeom: Copy {
    /// Euclid | Spherical | Hyperbolic.
    const MODEL: Model;
    /// The circumference analog `e(r) = 1 | cos r | cosh r` (pinned, 22f).
    fn e(&self, r: f64) -> f64;
    /// Model distance between two frame points.
    fn dist(&self, p: P, q: P) -> f64;
    /// Two-point geodesic constructor.
    fn geodesic(&self, a: P, b: P) -> Curve;
    /// Geodesic through `p` with initial frame tangent `tau` (unit).
    fn geodesic_from_tangent(&self, p: P, tau: Vec2) -> Curve;
    /// Unit frame tangent at `p` on curve `c`, oriented toward `toward`.
    fn tangent_at(&self, c: &Curve, p: P, toward: P) -> Vec2;
    /// Angle at `p` of the geodesic polyline prev→p→nxt. Frame angle ==
    /// model angle (conformal frames; D3).
    fn angle(&self, prev: P, p: P, nxt: P) -> f64;
    /// First forward meeting of two geodesic rays: the meet point plus the
    /// model distances travelled along each ray (D1a first-return: the
    /// minimal forward-visible meet).
    fn ray_meet(&self, r1: &GeoRay, r2: &GeoRay) -> Option<(P, f64, f64)>;
    /// Equidistant curve at signed distance `w` on the positive side
    /// (see [`Curve`]'s side convention).
    fn offset(&self, c: &Curve, w: f64) -> Curve;
    /// Gauss-Bonnet area from angles only (no coordinates beyond the
    /// vertices): spherical `Σangles − (n−2)π`, hyperbolic `(n−2)π −
    /// Σangles`, Euclid the signed-magnitude shoelace.
    fn poly_area(&self, pts: &[P]) -> f64;
    /// Lift a frame point into the model's embedding (`[x, y, z]` on the
    /// unit sphere / the hyperboloid; the plane `z = 0` for Euclid). A
    /// model check tool, not part of the metric surface.
    fn lift(&self, p: P) -> [f64; 3];
}
