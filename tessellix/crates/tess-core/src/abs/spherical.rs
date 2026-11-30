//! The spherical implementation of [`AbsGeom`] — stereographic frame,
//! projection from the NORTH pole, frame origin = SOUTH pole (design S1:
//! "stereographic sphere (project from the north pole, origin = south
//! pole)"; the seed card fixes the same frame, SEED-L1 §4: "stereographic,
//! project from north pole; frame origin = south pole = central-tile
//! incenter").
//!
//! Currency: geodesics = circles whose frame circle satisfies
//! `r² − |c|² = +1` ([`Curve::discriminant`], D3). Offsets of geodesics are
//! small circles (plane sections `n·X = sin w`), closed-form below.
//!
//! Side convention (see [`Curve`]): `offset(c, w)` positive moves the curve
//! AWAY from the frame origin (for a circle enclosing the origin this is
//! `r + w`-like, matching [`Euclid`](crate::abs::Euclid)).

use super::geom::{AbsGeom, Curve, GeoRay, Model, P};
use super::euclid::{cross3, TOL};
use crate::geometry::Vec2;

/// The spherical geometry in the stereographic frame (north-pole
/// projection; origin = south pole).
#[derive(Clone, Copy, Debug, Default)]
pub struct Spherical;

impl Spherical {
    pub fn new() -> Self {
        Spherical
    }

    /// Lift a frame point to the unit sphere: `X = (2x, 2y, |p|² − 1)/(1 + |p|²)`.
    pub fn lift_s2(&self, p: P) -> [f64; 3] {
        let r2 = p.dot(p);
        let k = 1.0 / (1.0 + r2);
        [2.0 * k * p.x, 2.0 * k * p.y, k * (r2 - 1.0)]
    }

    /// Inverse lift: sphere point (not the north pole) → frame point.
    pub fn drop_s2(&self, x: &[f64; 3]) -> P {
        let k = 1.0 / (1.0 - x[2]);
        P::new(k * x[0], k * x[1])
    }

    /// Frame circle of the great circle in the (unit) plane `n·X = 0`:
    /// center `−(n₁,n₂)/n₃`, radius `1/|n₃|`; degenerate `Line` (a great
    /// circle through both poles → a frame line through the origin) when
    /// `n₃ = 0`.
    fn circle_of(&self, n: &[f64; 3]) -> Curve {
        if n[2].abs() < 1e-15 {
            let l = (n[0] * n[0] + n[1] * n[1]).max(1e-300).sqrt();
            return Curve::Line {
                n: P::new(n[0] / l, n[1] / l),
                d: 0.0,
            };
        }
        let k = -1.0 / n[2];
        Curve::Circle {
            c: P::new(k * n[0], k * n[1]),
            r: 1.0 / n[2].abs(),
        }
    }

    /// The plane section `(n, b)` (unit `n`) of any frame curve: the sphere
    /// image is `{X : n·X = b}`. Circle `(C, R)`: `n ∝ (2C, |C|²−R²−1)`,
    /// `b ∝ |C|²−R²+1` (same scale). Line `p·n_f = d`: `n ∝ (n_f, d)`,
    /// `b ∝ d`.
    fn plane_of(&self, c: &Curve) -> ([f64; 3], f64) {
        let (a, b) = match c {
            Curve::Circle { c: cc, r } => {
                let k = cc.dot(*cc) - r * r;
                ([2.0 * cc.x, 2.0 * cc.y, k - 1.0], k + 1.0)
            }
            Curve::Line { n, d } => ([n.x, n.y, *d], *d),
        };
        let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
        ([a[0] / l, a[1] / l, a[2] / l], b / l)
    }

    /// Derivative direction of the lift at `p` along frame direction `tau`
    /// (tangent to the sphere at `lift(p)`; exact, closed form).
    fn dlift(&self, p: P, tau: P) -> [f64; 3] {
        let r2 = p.dot(p);
        let pt = p.dot(tau);
        [
            (r2 + 1.0) * tau.x - 2.0 * pt * p.x,
            (r2 + 1.0) * tau.y - 2.0 * pt * p.y,
            2.0 * pt,
        ]
    }
}

impl AbsGeom for Spherical {
    const MODEL: Model = Model::Spherical;

    fn e(&self, r: f64) -> f64 {
        r.cos()
    }

    /// Chord-stable: `d = 2·asin(|p−q| / √((1+|p|²)(1+|q|²)))` (the
    /// stereographic chord over the lift norms; `asin` of half-chord).
    fn dist(&self, p: P, q: P) -> f64 {
        let dp = (p - q).length();
        let den = ((1.0 + p.dot(p)) * (1.0 + q.dot(q))).sqrt();
        2.0 * (dp / den).min(1.0).asin()
    }

    fn geodesic(&self, a: P, b: P) -> Curve {
        let x = self.lift_s2(a);
        let y = self.lift_s2(b);
        let mut n = cross3(&x, &y);
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if l < 1e-15 {
            // a ≈ b or antipodal: pick any plane through X — cross with the
            // least-parallel axis (degenerate; cards never hit this).
            let e = if x[2].abs() < 0.9 {
                [0.0, 0.0, 1.0]
            } else {
                [1.0, 0.0, 0.0]
            };
            n = cross3(&x, &e);
            let l2 = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-300);
            return self.circle_of(&[n[0] / l2, n[1] / l2, n[2] / l2]);
        }
        self.circle_of(&[n[0] / l, n[1] / l, n[2] / l])
    }

    fn geodesic_from_tangent(&self, p: P, tau: Vec2) -> Curve {
        let x = self.lift_s2(p);
        let d = self.dlift(p, tau);
        let n = cross3(&x, &d);
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-300);
        self.circle_of(&[n[0] / l, n[1] / l, n[2] / l])
    }

    /// Conformal frame: the frame tangent of the circle at `p` (perpendicular
    /// to the frame radius) oriented toward `toward`.
    fn tangent_at(&self, c: &Curve, p: P, toward: P) -> Vec2 {
        match c {
            Curve::Line { n, .. } => {
                let t = P::new(-n.y, n.x);
                if t.dot(toward - p) < 0.0 {
                    P::new(-t.x, -t.y)
                } else {
                    t
                }
            }
            Curve::Circle { c: cc, .. } => {
                let v = p - *cc;
                let l = v.length();
                let t = P::new(-v.y / l, v.x / l);
                if t.dot(toward - p) < 0.0 {
                    P::new(-t.x, -t.y)
                } else {
                    t
                }
            }
        }
    }

    fn angle(&self, prev: P, p: P, nxt: P) -> f64 {
        let c1 = self.geodesic(prev, p);
        let c2 = self.geodesic(p, nxt);
        let t1 = self.tangent_at(&c1, p, prev);
        let t2 = self.tangent_at(&c2, p, nxt);
        (t1.cross(t2)).abs().atan2(t1.dot(t2))
    }

    /// First forward meeting of two geodesic rays (D1a: minimal forward
    /// meet). Circle/circle (plus line degenerates) in the frame; forward
    /// = frame tangent at each origin toward the candidate matches the
    /// ray direction.
    fn ray_meet(&self, r1: &GeoRay, r2: &GeoRay) -> Option<(P, f64, f64)> {
        let c1 = self.geodesic_from_tangent(r1.origin, r1.dir);
        let c2 = self.geodesic_from_tangent(r2.origin, r2.dir);
        let mut best: Option<(P, f64, f64)> = None;
        for q in circle_intersections(&c1, &c2) {
            let d1 = (q - r1.origin).length();
            let d2 = (q - r2.origin).length();
            let (f1, f2) = if d1 < 1e-12 {
                (true, forward_on(self, &c2, r2, q))
            } else if d2 < 1e-12 {
                (forward_on(self, &c1, r1, q), true)
            } else {
                (forward_on(self, &c1, r1, q), forward_on(self, &c2, r2, q))
            };
            if !(f1 && f2) {
                continue;
            }
            let t1 = if d1 < 1e-12 { 0.0 } else { self.dist(r1.origin, q) };
            let t2 = if d2 < 1e-12 { 0.0 } else { self.dist(r2.origin, q) };
            let better = match &best {
                None => true,
                Some((_, bt1, _)) => t1 < *bt1,
            };
            if better {
                best = Some((q, t1, t2));
            }
        }
        best
    }

    /// Closed-form equidistant small circle: section `(n, b)` → angular
    /// radius `φ = acos b` about pole `n`; `φ' = φ + σ·w` with `σ = +1`
    /// when the origin is inside the cap (`+w` moves away from the origin);
    /// back to the frame circle `(center, radius)` of `n·X = cos φ'`.
    fn offset(&self, c: &Curve, w: f64) -> Curve {
        let (n, b) = self.plane_of(c);
        let phi = b.clamp(-1.0, 1.0).acos();
        let inside = -n[2] > b; // south pole in the cap {n·X > b}
        let sigma = if inside { 1.0 } else { -1.0 };
        let (s, cs) = (phi + sigma * w).sin_cos();
        let den = n[2] - cs;
        if den.abs() < 1e-15 {
            // Image is a frame line: 2 n₁₂·p = n₃ + cs.
            let l = (n[0] * n[0] + n[1] * n[1]).max(1e-300).sqrt();
            return Curve::Line {
                n: P::new(n[0] / l, n[1] / l),
                d: (n[2] + cs) / (2.0 * l),
            };
        }
        Curve::Circle {
            c: P::new(-n[0] / den, -n[1] / den),
            r: s.abs() / den.abs(),
        }
    }

    fn poly_area(&self, pts: &[P]) -> f64 {
        let n = pts.len();
        let mut s = 0.0;
        for i in 0..n {
            s += self.angle(pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
        }
        s - (n as f64 - 2.0) * std::f64::consts::PI
    }

    fn lift(&self, p: P) -> [f64; 3] {
        self.lift_s2(p)
    }
}

/// `q` is forward on ray `r` along curve `c`: the frame tangent at the
/// ray origin toward `q` matches the ray direction (same travel branch).
fn forward_on(s: &Spherical, c: &Curve, r: &GeoRay, q: P) -> bool {
    s.tangent_at(c, r.origin, q).dot(r.dir) > 0.0
}

/// Frame-circle intersections of two curves (0, 1 (tangent) or 2 points;
/// coincident-degenerate returns none).
fn circle_intersections(a: &Curve, b: &Curve) -> Vec<P> {
    let (ca, ra) = match a {
        Curve::Circle { c, r } => (*c, *r),
        Curve::Line { n, d } => {
            // line-circle / line-line
            return match b {
                Curve::Circle { c, r } => line_circle(n, *d, *c, *r),
                Curve::Line { n: n2, d: d2 } => {
                    let det = n.cross(*n2);
                    if det.abs() < TOL {
                        vec![]
                    } else {
                        // solve p·n = d, p·n2 = d2
                        let px = (d * n2.y - d2 * n.y) / det;
                        let py = (n.x * d2 - n2.x * d) / det;
                        vec![P::new(px, py)]
                    }
                }
            };
        }
    };
    match b {
        Curve::Circle { c: cb, r: rb } => {
            let d = *cb - ca;
            let dd = d.length();
            if dd < TOL {
                return vec![];
            }
            let x = (ra * ra - rb * rb + dd * dd) / (2.0 * dd);
            let h2 = ra * ra - x * x;
            if h2 < -1e-12 {
                return vec![];
            }
            let h = h2.max(0.0).sqrt();
            let u = P::new(d.x / dd, d.y / dd);
            let base = P::new(ca.x + x * u.x, ca.y + x * u.y);
            let perp = P::new(-u.y, u.x);
            let mut out = vec![P::new(base.x + h * perp.x, base.y + h * perp.y)];
            if h > 1e-12 {
                out.push(P::new(base.x - h * perp.x, base.y - h * perp.y));
            }
            out
        }
        Curve::Line { n, d } => line_circle(n, *d, ca, ra),
    }
}

fn line_circle(n: &P, d: f64, c: P, r: f64) -> Vec<P> {
    // Foot of circle center on the line, then ± along the line direction.
    let t0 = c.dot(*n); // signed offset from the line
    let h2 = r * r - (t0 - d) * (t0 - d);
    if h2 < -1e-12 {
        return vec![];
    }
    let h = h2.max(0.0).sqrt();
    let foot = P::new(c.x - (t0 - d) * n.x, c.y - (t0 - d) * n.y);
    let dir = P::new(-n.y, n.x);
    let mut out = vec![P::new(foot.x + h * dir.x, foot.y + h * dir.y)];
    if h > 1e-12 {
        out.push(P::new(foot.x - h * dir.x, foot.y - h * dir.y));
    }
    out
}
