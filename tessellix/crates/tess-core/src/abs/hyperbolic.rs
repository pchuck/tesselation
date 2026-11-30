//! The hyperbolic implementation of [`AbsGeom`] — Poincaré disk frame
//! (geodesics = circles orthogonal to the unit boundary, `r² = |c|² − 1`,
//! i.e. [`Curve::discriminant`] `= −1`, D3). L1 scope: trait implementation
//! + oracle battery only (design L1: "hyperbolic = trait impl + oracle test
//! only").
//!
//! Embedding: hyperboloid `X² + Y² − Z² = −1`, `Z > 0`; the disk point `p`
//! is the gnomonic projection `(X/Z, Y/Z)`. Minkowski inner product
//! `⟨u,v⟩ = u₁v₁ + u₂v₂ − u₃v₃`; `u ×M v` = ordinary cross with the
//! third component negated (`⟨w, u ×M v⟩ = det(w, u, v)`).
//!
//! Side convention (see [`Curve`]): `offset(c, w)` positive moves the curve
//! AWAY from the frame origin; implemented by exact geodesic/line closed
//! forms plus a 3-point equidistant construction for general circles.

use super::geom::{AbsGeom, Curve, GeoRay, Model, P};
use super::euclid::cross3;
use crate::geometry::Vec2;

/// The hyperbolic geometry in the Poincaré disk frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hyperbolic;

/// Minkowski cross product: `cross3` with negated third component.
fn crossm(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    let c = cross3(a, b);
    [c[0], c[1], -c[2]]
}

/// Minkowski inner product.
fn mink(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] - a[2] * b[2]
}

impl Hyperbolic {
    pub fn new() -> Self {
        Hyperbolic
    }

    /// Lift a disk point to the hyperboloid: `((2x, 2y, 1+|p|²)/(1−|p|²))`.
    pub fn lift_h2(&self, p: P) -> [f64; 3] {
        let r2 = p.dot(p);
        let k = 1.0 / (1.0 - r2);
        [2.0 * k * p.x, 2.0 * k * p.y, k * (1.0 + r2)]
    }

    /// Inverse lift: hyperboloid point → disk point (gnomonic).
    pub fn drop_h2(&self, v: &[f64; 3]) -> P {
        let k = 1.0 / v[2];
        P::new(k * v[0], k * v[1])
    }

    /// Derivative of the lift at `p` along frame direction `tau`
    /// (tangent to the hyperboloid at `lift(p)`; exact closed form).
    fn dlift(&self, p: P, tau: P) -> [f64; 3] {
        let r2 = p.dot(p);
        let pt = p.dot(tau);
        [
            (1.0 - r2) * tau.x + 2.0 * pt * p.x,
            (1.0 - r2) * tau.y + 2.0 * pt * p.y,
            2.0 * pt,
        ]
    }

    /// Unit space-like plane normal of a frame circle (the section plane of
    /// the circle on the hyperboloid): from `(2 u₁₂)·p − u₃(1+ρ) ∝ ρ −
    /// 2(c)x·p + 1` matching, `u ∝ (c, −(1 + |c|² − R²)/2)` normalized so
    /// `⟨u,u⟩ = +1`, convention `u₃ < 0`.
    fn plane_of(&self, c: &Curve) -> ([f64; 3], f64) {
        match c {
            Curve::Circle { c: cc, r } => {
                let a = [cc.x, cc.y, -0.5 * (1.0 + cc.dot(*cc) - r * r)];
                let l = mink(&a, &a).max(1e-300).sqrt();
                let mut u = [a[0] / l, a[1] / l, a[2] / l];
                if u[2] > 0.0 {
                    u = [-u[0], -u[1], -u[2]];
                }
                // circle = {X : ⟨X,u⟩ = 0} up to sign of u (constant 0 for
                // circles that are plane sections in this normalization);
                // general circles need the affine constant: recompute so
                // that u·lift(p) = b for p on the circle.
                // The frame circle equation: ρ − 2 c·p + (|c|² − R²) = 0.
                // With lift(p) ∝ (2p, 1+ρ): ⟨lift, u⟩ = (2 u₁₂·p − u₃(1+ρ))
                // /(1−ρ). For the circle family with this u: choosing the
                // constant b = u₃(1 − (|c|² − R²))/... The L1 card never
                // offsets general circles; geodesics (the r² = |c|²−1 case)
                // give b = 0 exactly. Return the affine form:
                let d = cc.dot(*cc) - r * r; // = 1 for geodesics
                let b = -u[2] * (1.0 - d); // matches the section on-lift
                (u, b)
            }
            Curve::Line { n, d } => {
                let a = [n.x, n.y, -*d];
                let l = mink(&a, &a).max(1e-300).sqrt();
                let mut u = [a[0] / l, a[1] / l, a[2] / l];
                if u[2] > 0.0 {
                    u = [-u[0], -u[1], -u[2]];
                }
                (u, 0.0)
            }
        }
    }

    /// Frame circle of a geodesic plane normal `u` (unit space-like,
    /// `u₃ < 0`): center `u₁₂/u₃`, radius `1/|u₃|`; degenerate `Line`
    /// through the origin when `u₃ = 0`.
    fn circle_of(&self, u: &[f64; 3]) -> Curve {
        if u[2].abs() < 1e-15 {
            let l = (u[0] * u[0] + u[1] * u[1]).max(1e-300).sqrt();
            return Curve::Line {
                n: P::new(u[0] / l, u[1] / l),
                d: 0.0,
            };
        }
        let r = 1.0 / u[2].abs();
        Curve::Circle {
            c: P::new(u[0] / u[2], u[1] / u[2]),
            r,
        }
    }

    /// Unit-speed geodesic flow from disk point `p` along unit frame
    /// direction `dir` for hyperbolic arc `s` (hyperboloid closed form).
    fn flow(&self, p: P, dir: P, s: f64) -> P {
        let v = self.lift_h2(p);
        let l = dir.length();
        let d = self.dlift(p, P::new(dir.x / l, dir.y / l));
        // normalize d to Minkowski +1 (it is space-like and ⊥ v)
        let dl = mink(&d, &d).max(1e-300).sqrt();
        let w = [d[0] / dl, d[1] / dl, d[2] / dl];
        let sh = s.sinh();
        let ch = s.cosh();
        let q = [
            v[0] * ch + w[0] * sh,
            v[1] * ch + w[1] * sh,
            v[2] * ch + w[2] * sh,
        ];
        self.drop_h2(&q)
    }
}

impl AbsGeom for Hyperbolic {
    const MODEL: Model = Model::Hyperbolic;

    fn e(&self, r: f64) -> f64 {
        r.cosh()
    }

    /// Stable: `d = 2·asinh(|p−q| / (2·√((1−|p|²)(1−|q|²))))`.
    fn dist(&self, p: P, q: P) -> f64 {
        let dp = (p - q).length();
        let a = 1.0 - p.dot(p);
        let b = 1.0 - q.dot(q);
        2.0 * (dp / (2.0 * (a * b).sqrt())).asinh()
    }

    fn geodesic(&self, a: P, b: P) -> Curve {
        let va = self.lift_h2(a);
        let vb = self.lift_h2(b);
        let mut u = crossm(&va, &vb);
        let l = mink(&u, &u).max(1e-300).sqrt();
        u = [u[0] / l, u[1] / l, u[2] / l];
        if u[2] > 0.0 {
            u = [-u[0], -u[1], -u[2]];
        }
        self.circle_of(&u)
    }

    fn geodesic_from_tangent(&self, p: P, tau: Vec2) -> Curve {
        let v = self.lift_h2(p);
        let d = self.dlift(p, tau);
        let mut u = crossm(&v, &d);
        let l = mink(&u, &u).max(1e-300).sqrt();
        u = [u[0] / l, u[1] / l, u[2] / l];
        if u[2] > 0.0 {
            u = [-u[0], -u[1], -u[2]];
        }
        self.circle_of(&u)
    }

    /// Conformal frame: frame tangent of the circle at `p` toward `toward`.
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

    /// First forward meet: meet hyperboloid direction `q ∝ n1 ×M n2`
    /// (n_i the ray's geodesic plane normal); forward iff
    /// `−⟨q̂, v_i⟩ ≥ 1` (cosh of a forward arc). Distances
    /// `t_i = arcosh(−⟨q̂, v_i⟩)`.
    fn ray_meet(&self, r1: &GeoRay, r2: &GeoRay) -> Option<(P, f64, f64)> {
        let v1 = self.lift_h2(r1.origin);
        let v2 = self.lift_h2(r2.origin);
        let n1 = {
            let d = self.dlift(r1.origin, r1.dir);
            let mut u = crossm(&v1, &d);
            let l = mink(&u, &u).max(1e-300).sqrt();
            u = [u[0] / l, u[1] / l, u[2] / l];
            u
        };
        let n2 = {
            let d = self.dlift(r2.origin, r2.dir);
            let mut u = crossm(&v2, &d);
            let l = mink(&u, &u).max(1e-300).sqrt();
            u = [u[0] / l, u[1] / l, u[2] / l];
            u
        };
        let q0 = crossm(&n1, &n2);
        let qq = mink(&q0, &q0);
        if qq >= -1e-14 {
            return None; // parallel / ultraparallel
        }
        let k = (-qq).sqrt().recip();
        let mut q = [q0[0] * k, q0[1] * k, q0[2] * k];
        if q[2] < 0.0 {
            q = [-q[0], -q[1], -q[2]];
        }
        let c1 = -mink(&q, &v1);
        let c2 = -mink(&q, &v2);
        if c1 < 1.0 - 1e-9 || c2 < 1.0 - 1e-9 {
            return None; // behind at least one ray's origin
        }
        let m = self.drop_h2(&q);
        Some((m, c1.max(1.0).acosh(), c2.max(1.0).acosh()))
    }

    /// Equidistant curve at signed distance `w` (positive = away from the
    /// frame origin). Geodesics and diameter lines: exact closed forms
    /// (`{⟨X,u⟩ = −sinh w}` → frame circle center `−u₁₂/(−sinh w − u₃)`,
    /// radius `cosh w/|sinh w + u₃|`; line: center `−n̂/sinh 2w`, radius
    /// `|coth 2w|`). General circles: 3-point equidistant construction
    /// (exact up to double rounding, ~1e-13).
    fn offset(&self, c: &Curve, w: f64) -> Curve {
        if w == 0.0 {
            return *c;
        }
        match c {
            Curve::Circle { c: cc, r } if (r * r - (cc.dot(*cc) - 1.0)).abs() < 1e-9 => {
                // geodesic: plane normal from center: u ∝ (c, −(1+|c|²−R²)/2)
                // with |c|²−R² = 1 → u ∝ (c, −(2−... )/2)... use plane_of.
                let (u, _) = self.plane_of(c);
                let sh = w.sinh();
                let den = -sh - u[2];
                if den.abs() < 1e-15 {
                    let l = (u[0] * u[0] + u[1] * u[1]).max(1e-300).sqrt();
                    return Curve::Line {
                        n: P::new(u[0] / l, u[1] / l),
                        d: 0.0,
                    };
                }
                Curve::Circle {
                    c: P::new(-u[0] / den, -u[1] / den),
                    r: w.cosh() / den.abs(),
                }
            }
            Curve::Line { n, d } if d.abs() < 1e-15 => {
                // diameter-line geodesic: hypercycle center −n̂/sinh 2w
                let s = (2.0 * w).sinh();
                let lam = -1.0 / s;
                Curve::Circle {
                    c: P::new(lam * n.x, lam * n.y),
                    r: ((2.0 * w).cosh() / s).abs(),
                }
            }
            _ => {
                // general curve: 3 sample points, flow each along the
                // normal "away from the frame origin" by |w|, re-fit
                // (exact up to double rounding, ~1e-13).
                let samples: [P; 3] = match c {
                    Curve::Circle { c: cc, r } => {
                        let mut s = [P::ZERO; 3];
                        for (i, si) in s.iter_mut().enumerate() {
                            let th = std::f64::consts::PI * (i as f64) / 1.5 + 0.1;
                            *si = P::new(cc.x + r * th.cos(), cc.y + r * th.sin());
                        }
                        s
                    }
                    Curve::Line { n, d } => {
                        let foot = P::new(n.x * *d, n.y * *d);
                        let t = P::new(-n.y, n.x);
                        [
                            P::new(foot.x - t.x, foot.y - t.y),
                            foot,
                            P::new(foot.x + t.x, foot.y + t.y),
                        ]
                    }
                };
                let mut out = [P::ZERO; 3];
                for i in 0..3 {
                    let p = samples[i];
                    let dir = match c {
                        Curve::Circle { c: cc, .. } => P::new(p.x - cc.x, p.y - cc.y),
                        Curve::Line { n, .. } => *n,
                    };
                    // Side picked by the flow itself: the offset direction
                    // that increases the disk radius moves away from origin.
                    let mut nrm = dir;
                    if self.flow(p, nrm, w.abs()).length() < p.length() {
                        nrm = P::new(-dir.x, -dir.y);
                    }
                    out[i] = self.flow(p, nrm, w.abs());
                }
                fit_circle(&out)
            }
        }
    }

    fn poly_area(&self, pts: &[P]) -> f64 {
        let n = pts.len();
        let mut s = 0.0;
        for i in 0..n {
            s += self.angle(pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
        }
        (n as f64 - 2.0) * std::f64::consts::PI - s
    }

    fn lift(&self, p: P) -> [f64; 3] {
        self.lift_h2(p)
    }
}

/// Circle through three points (circumcenter formula).
fn fit_circle(pts: &[P; 3]) -> Curve {
    let (a, b, c) = (pts[0], pts[1], pts[2]);
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if d.abs() < 1e-300 {
        // collinear: line through them
        let dir = c - a;
        let l = dir.length();
        let n = P::new(-dir.y / l, dir.x / l);
        return Curve::Line { n, d: n.dot(a) };
    }
    let a2 = a.dot(a);
    let b2 = b.dot(b);
    let c2 = c.dot(c);
    let ux = (a2 * (b.y - c.y) + b2 * (c.y - a.y) + c2 * (a.y - b.y)) / d;
    let uy = (a2 * (c.x - b.x) + b2 * (a.x - c.x) + c2 * (b.x - a.x)) / d;
    let cen = P::new(ux, uy);
    Curve::Circle {
        c: cen,
        r: (b - cen).length(),
    }
}
