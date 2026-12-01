//! The hyperbolic implementation of [`AbsGeom`] — Poincaré disk frame
//! (geodesics = circles orthogonal to the unit boundary, `r² = |c|² − 1`,
//! i.e. [`Curve::discriminant`] `= −1`, D3). L2 scope: the arm is
//! render-real — the [hyp-45](super::card_hyp45) card replicates via
//! [`super::replicate`] (Dunham BFS over [`Hyperbolic::reflect_point`]) and
//! renders through [`super::svg_abs::render_svg_abs`].
//!
//! Breakage-list status (DESIGN-ABSOLUTE-GEOMETRY §1, the 8 Euclidean
//! assumptions; PROVEN = battery-gated at this landing, OPEN = deferred):
//! 1 contact rays — PROVEN (`ray_meet` + ultraparallel-None contract, L1
//! oracle + C4 contrast); 2 replication — PROVEN at L2 (Dunham BFS,
//! [`super::replicate`, no translation lattice); 3 wall currency —
//! PROVEN (`Curve` arcs end-to-end, hyp_fill PAINT gate); 4 band offsets —
//! PROVEN for the join plan (equidistant frame circles, shared ideal
//! endpoints; the `plan_decoration_abs` planner itself is L4); 5 paint —
//! PROVEN additively (`render_svg_abs`, existing fns byte-untouched);
//! 6 exactness — DEFERRED-WITH-REASON (D6: f64 + invariance gates);
//! 7 registry — PROVEN (parallel D7 registry, main census unmoved);
//! 8 architecture — PROVEN (additive lower-geometry module).
//! OPEN beyond this landing: exact fields (D6), TUI/GUI raster of abs
//! cards (§7 honest stop), further {p,q} cards (L5).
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

    /// Inverse lift: hyperboloid point → Poincaré disk point,
    /// `x = v₀/(1 + v₂)` (the true inverse of [`Self::lift_h2`]; the L1
    /// code divided by `v₂` — gnomonic projection into the KLEIN model —
    /// so `drop∘lift` was not the identity and every flow-based
    /// construction inherited the distortion; hyp-45 caught it).
    pub fn drop_h2(&self, v: &[f64; 3]) -> P {
        let k = 1.0 / (1.0 + v[2]);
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

    /// Reflection of a frame point across a GEODESIC curve (isometry of
    /// H²; the curve must be a geodesic, `discriminant = −1` or a diameter
    /// line — the Dunham BFS calls this only with [`AbsGeom::geodesic`]
    /// outputs). Circle case: inversion `w = c + r²/conj(z − c)`; diameter
    /// line with unit direction `u`: `w = u²·conj(z)` (complex form).
    pub fn reflect_point(&self, z: P, geo: &Curve) -> P {
        match geo {
            Curve::Circle { c, r } => {
                let v = z - *c;
                let s = r * r / v.dot(v);
                P::new(c.x + s * v.x, c.y + s * v.y)
            }
            Curve::Line { n, .. } => {
                debug_assert!(n.dot(*n) - 1.0 < 1e-12 && n.dot(*n) - 1.0 > -1e-12);
                let u = P::new(-n.y, n.x);
                let (a, b) = (u.x * u.x - u.y * u.y, 2.0 * u.x * u.y);
                P::new(a * z.x + b * z.y, b * z.x - a * z.y)
            }
        }
    }

    /// Hyperbolic midpoint of `p`, `q` (closed form: flow along the
    /// geodesic by half the distance; the design fact "midpoint =
    /// tanh(d/4) rule" in frame terms).
    pub fn midpoint(&self, p: P, q: P) -> P {
        // Exact hyperboloid chord midpoint: in the plane of the geodesic,
        // lift(p) + lift(q) = 2·cosh(d/2)·lift(mid) — normalize and drop.
        // (The flow-based construction round-tripped tangent + distance
        // and cost ~5e-10 on far tiles; this is ~1e-15.)
        let va = self.lift_h2(p);
        let vb = self.lift_h2(q);
        let m = [va[0] + vb[0], va[1] + vb[1], va[2] + vb[2]];
        let lam = (-mink(&m, &m)).sqrt();
        self.drop_h2(&[m[0] / lam, m[1] / lam, m[2] / lam])
    }
}

impl AbsGeom for Hyperbolic {
    const MODEL: Model = Model::Hyperbolic;

    fn e(&self, r: f64) -> f64 {
        r.cosh()
    }

    fn dist(&self, p: P, q: P) -> f64 {
        // Poincaré distance (Ratcliffe): sinh(d/2) = |p−q| / √((1−|p|²)(1−|q|²)).
        // The L1 code carried an extra factor 2 in the denominator — the
        // Klein-model form pasted into the disk model — so it returned
        // ≈ d/2 (hyp-45 caught it pinning cosh(dist(0, vertex)) against
        // the {4,5} circumradius law; L1 had no hyperbolic distance pin).
        let dp = (p - q).length();
        let a = 1.0 - p.dot(p);
        let b = 1.0 - q.dot(q);
        2.0 * (dp / (a * b).sqrt()).asinh()
    }

    /// Geodesic through two frame points: center solved LINEARLY from the
    /// orthogonality condition at each endpoint, `a·c = (|a|²+1)/2` and
    /// `b·c = (|b|²+1)/2` (spike_seam doctrine). The hyperboloid
    /// cross-product form of this constructor cancels catastrophically
    /// near LIGHTLIKE planes: a {4,5} patch about a symmetric seed
    /// carries true DIAMETER edges whose plane cross product is null, and
    /// normalizing by `sqrt(mink(u,u)) → 0` yielded garbage circles of
    /// radius ~1e15 (the L2 finding — untested at L1, where no battery
    /// touched hyperbolic construction). `det = a×b ≈ 0` is exactly the
    /// diameter/meridian case: return the frame line.
    fn geodesic(&self, a: P, b: P) -> Curve {
        let det = a.x * b.y - a.y * b.x;
        if det.abs() < 1e-13 {
            let base = if a.length() > 1e-12 { a } else { b };
            let l = base.length().max(1e-300);
            return Curve::Line {
                n: P::new(-base.y / l, base.x / l),
                d: 0.0,
            };
        }
        let ba = (a.dot(a) + 1.0) / 2.0;
        let bb = (b.dot(b) + 1.0) / 2.0;
        let c = P::new((ba * b.y - a.y * bb) / det, (a.x * bb - ba * b.x) / det);
        Curve::Circle { c, r: (a - c).length() }
    }

    /// Geodesic from `p` with frame tangent `tau`: center solved from
    /// `p·c = (|p|²+1)/2` and `tau·c = p·tau` (radius ⟂ tangent, the
    /// spike_seam doctrine; same conditioning argument as
    /// [`Self::geodesic`]). `p × tau ≈ 0` is the radial case — the
    /// diameter through `p`.
    fn geodesic_from_tangent(&self, p: P, tau: Vec2) -> Curve {
        let det = p.x * tau.y - p.y * tau.x;
        if det.abs() < 1e-13 {
            let l = p.length().max(1e-300);
            return Curve::Line {
                n: P::new(-p.y / l, p.x / l),
                d: 0.0,
            };
        }
        let b1 = (p.dot(p) + 1.0) / 2.0;
        let b2 = p.x * tau.x + p.y * tau.y;
        let c = P::new((b1 * tau.y - p.y * b2) / det, (p.x * b2 - b1 * tau.x) / det);
        Curve::Circle { c, r: (p - c).length() }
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
    /// frame origin). GEODESIC circles (r² = |c|² − 1): the equidistant
    /// curves share the geodesic's ideal endpoints and form the coaxal
    /// family `center = c/(1 + s·r·sinh w)`, `radius = r·cosh w/|1 +
    /// s·r·sinh w|` with `s = −sign(w)` (s = +1 displaces toward the
    /// origin). Derived by solving `⟨lift(p), u⟩ = ±sinh w` for the geodesic's
    /// plane normal — exact, axis-verified to 1.2e-15. `den < 0` (the side
    /// past the chord limit `w = asinh(1/r)`) is the circle flipped
    /// through the chord line; the closed form remains exact. Diameter
    /// lines (u = (n, 0)): `{⟨X, u⟩ = −sinh w}` reduces to the frame circle
    /// `center = −n/sinh w`, `radius = coth w` on the `+n` side (L1 had a
    /// `sinh 2w` here — off by 2 in the argument; hyp-45's join battery
    /// foot distances caught it; L1 had no hyperbolic offset test).
    /// General circles: 3-point equidistant construction (exact up to
    /// double rounding, ~1e-13).
    fn offset(&self, c: &Curve, w: f64) -> Curve {
        if w == 0.0 {
            return *c;
        }
        match c {
            Curve::Circle { c: cc, r } if (r * r - (cc.dot(*cc) - 1.0)).abs() < 1e-9 => {
                let den = 1.0 - r * w.sinh();
                Curve::Circle {
                    c: P::new(cc.x / den, cc.y / den),
                    r: r * w.cosh() / den.abs(),
                }
            }
            Curve::Line { n, d } if d.abs() < 1e-15 => {
                let s = w.sinh();
                Curve::Circle {
                    c: P::new(-n.x / s, -n.y / s),
                    r: (w.cosh() / s).abs(),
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
