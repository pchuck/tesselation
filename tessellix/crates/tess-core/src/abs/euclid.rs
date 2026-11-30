//! The Euclid implementation of [`AbsGeom`] — the engine's own straight-line
//! arithmetic mirrored exactly (D9 ORACLE model). `ray_meet` reproduces the
//! operation order of the live engine function
//! `ray_pair_intersection` (tess-tilings `hankin.rs:191`: unit/cross det,
//! TOL guard, `t1`/`t2 ≥ −TOL`), so the off-state is not "compatible", it is
//! the SAME arithmetic. The equality against the live function is asserted
//! in that function's own `#[cfg(test)]` module (the test-only oracle gate;
//! the function is private, so this landing touches no production line in
//! tess-tilings).

use super::geom::{AbsGeom, Curve, GeoRay, Model, P};
use crate::geometry::Vec2;

/// Geometric tolerance: the engine's own `TOL` (hankin.rs:47), pinned here
/// because the oracle gate demands the same guard, not a renamed one.
pub(crate) const TOL: f64 = 1e-9;

/// The Euclid geometry: the plane is its own conformal frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Euclid;

impl Euclid {
    pub fn new() -> Self {
        Euclid
    }
}

/// 3D cross product helper for the `[f64; 3]` lifts.
pub(crate) fn cross3(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

impl AbsGeom for Euclid {
    const MODEL: Model = Model::Euclid;

    fn e(&self, _r: f64) -> f64 {
        1.0
    }

    fn dist(&self, p: P, q: P) -> f64 {
        (p - q).length()
    }

    fn geodesic(&self, a: P, b: P) -> Curve {
        let d = b - a;
        let l = d.length();
        let n = P::new(-d.y / l, d.x / l);
        Curve::Line { n, d: n.dot(a) }
    }

    fn geodesic_from_tangent(&self, p: P, tau: Vec2) -> Curve {
        let l = tau.length();
        let t = P::new(tau.x / l, tau.y / l);
        let n = P::new(-t.y, t.x);
        Curve::Line { n, d: n.dot(p) }
    }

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
        let u = prev - p;
        let v = nxt - p;
        (u.cross(v)).abs().atan2(u.dot(v))
    }

    /// Verbatim engine operation order (hankin.rs:191): `det = d1 × d2`,
    /// `|det| < TOL` guard, `ab = b − a`, `t1 = ab × d2 / det`, `t2 = ab ×
    /// d1 / det`, `t1/t2 ≥ −TOL`. Bit-identical: no re-normalization, no
    /// reordered multiply.
    fn ray_meet(&self, r1: &GeoRay, r2: &GeoRay) -> Option<(P, f64, f64)> {
        let (a, d1) = (r1.origin, r1.dir);
        let (b, d2) = (r2.origin, r2.dir);
        let det = d1.cross(d2);
        if det.abs() < TOL {
            return None; // parallel: no single meeting point
        }
        let ab = b - a;
        let t1 = ab.cross(d2) / det;
        let t2 = ab.cross(d1) / det;
        if t1 < -TOL || t2 < -TOL {
            return None;
        }
        let q = a + d1 * t1;
        Some((q, t1, t2))
    }

    fn offset(&self, c: &Curve, w: f64) -> Curve {
        match c {
            Curve::Line { n, d } => Curve::Line { n: *n, d: d + w },
            Curve::Circle { c, r } => Curve::Circle { c: *c, r: r + w },
        }
    }

    /// Shoelace magnitude (the ORACLE comparison quantity: hankin's own
    /// area sum is a shoelace; the spike pinned bitwise equality).
    fn poly_area(&self, pts: &[P]) -> f64 {
        let n = pts.len();
        let mut a = 0.0;
        for i in 0..n {
            let p = pts[i];
            let q = pts[(i + 1) % n];
            a += p.x * q.y - q.x * p.y;
        }
        (a * 0.5).abs()
    }

    fn lift(&self, p: P) -> [f64; 3] {
        [p.x, p.y, 0.0]
    }
}
