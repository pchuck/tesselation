//! The K₁₂ admission gate — exact two-level square-class test for
//! rotated (12,c) placement angles, ported verbatim from the T2 spike
//! (`.scratch/frontier-queue/T2-SPIKE.md` §2) and certified against its
//! §3 discriminator battery (8 verdicts: 5 accept / 3 reject, including
//! the cos²(π/24) trap) and the Appendix A square-recovery grid
//! (196 constructed squares + negative sweeps, 0 contradictions;
//! EXIT=0, all checks green). Every pinned value in this module's tests
//! is printed by that one battery run — hand-pinned, not re-derived.
//!
//! # The field
//!
//! `K12` = Q(√2, √3) = Q(ζ₁₂) (degree 4 over Q), written `a + b·√2`
//! with `a, b ∈ Q(√3)` — the shipped `Zq` at `d = 3` for the
//! intermediate field, the √2 formal and tracked by the type. The
//! shipped `Field` enum (medallion/mod.rs) deliberately does NOT carry
//! K₁₂ (variants exactly {Qsqrt2, Qsqrt3, L10, K9, K11, K13, K16}); the
//! gate is monster-local by design (T2-SPIKE.md §1/§8) — routed around,
//! not through, `fields.rs`.
//!
//! # The gate (T2-SPIKE.md §2, exact statement)
//!
//! For x = a + b√2 with a = p + q√3, b = r + s√3 (p, q, r, s ∈ Q):
//!
//! - **Level-1 norm (to the intermediate field):**
//!   `N₂(x) = N_{K₁₂/Q(√3)}(x) = a² − 2b²`
//!   `= (p² + 3q² − 2r² − 6s²) + (2pq − 4rs)·√3`;
//! - **Level-2 norm (full, to Q):**
//!   `N_{K₁₂/Q}(x) = (p² + 3q² − 2r² − 6s²)² − 3·(2pq − 4rs)²`;
//! - **Admission (square-class) test:** a candidate constant x is
//!   admissible at the K₁₂ level iff x is a K₁₂-square:
//!   1. `N₂` must be a Q(√3)-square `s²` (both sign branches of s
//!      tried);
//!   2. with x = (u + v√2)², u, v ∈ Q(√3): `s = u² − 2v²` ⟹
//!      **(a+s)/2 = u² must be a Q(√3)-square and (a−s)/4 = v² must be
//!      a Q(√3)-square** (branch-matched);
//!   3. soundness = square the recovered root and compare to x exactly
//!      (never compare root to x).
//!
//! The Q(√3)-square sub-test (used at both levels): z = p + q√3 is a
//! square iff `N = p² − 3q² = t²` with t ∈ Q AND ∃ sign branch with
//! **(p+t)/2 = m² and (p−t)/6 = n²** both rational squares (z =
//! (m + n√3)²: p = m² + 3n², q = 2mn, t = m² − 3n²).
//!
//! **The cos²(π/24) trap (why the gate runs at Q(√3)):** cos²(π/24)
//! has full norm N_{K₁₂/Q} = 1/256 = (1/16)², a rational square — a
//! naive TOP-norm test would accept it. It is rejected only at the
//! intermediate level: N₂ = 1/8 − (1/16)√3 is not a Q(√3)-square. The
//! named test `naive_top_norm_would_accept_the_pi_over_24_trap` pins
//! this. (The spike §3 table prints N_full = 169/4096 for the
//! √2-dropped truncation of the same element — report D1; the trap
//! shape, N_full a rational square, holds for both.)
//!
//! # Proven (script-verified by the spike battery, T2-SPIKE.md §8
//! Appendix A — EXIT=0, all checks green)
//!
//! - the §2 two-level square-class admission test — the §3 8-verdict
//!   table; all 15°-graded contact-angle classes (kπ/12, k = 0..6)
//!   admitted — including the three classes the shipped Q(√3) catalog
//!   documents as a gap (45°, 15°, 75°) — and every π/24 half-graded
//!   class (odd multiples of π/24) rejected;
//! - the 45° class root (1/2)√2 exactly; the landed-constant
//!   cross-checks (admitted: ρ₁₂₃, ρ₁₂₄, P₁₂₃_y, apothem, λ; NOT
//!   admitted: ρ₁₂₂, P₁₂₂_x/y, win122, win123);
//! - C1 (field/square-class closure — DECIDED, script-verified), C2
//!   (module/edge closure — DECIDED; unit edges = the 12 star vectors
//!   exactly; unit-edge midpoints NOT module points; mid-edge pins at
//!   4·P ∈ Z[ζ₁₂]², all three landed pins verified); C4
//!   (planarity/graph closure — DECIDED as structural property: the
//!   full 12-fold unit-step graph is non-planar, exact crossing at
//!   (√3−1, 0) ∈ module; the canonical a_w = 1/2 config is
//!   crossing-free + Euler-true, larger windows contain proper
//!   crossings — DOCUMENTED, not a blocker at the canonical scale).
//!
//! # OPEN (do not claim)
//!
//! - **O1 — (12,c)-class ↔ vertex-config bijection**: the scan
//!   realizes dodecagon faces/outlines at a_w ∈ {1/2, 3/4} but does
//!   not yet identify WHICH (12,c) monster class each realizes (needs
//!   the pin-map census run ON the accepted set) — unproven, marked
//!   unproven (T2-SPIKE.md §6).
//! - **O2 — C3 decomposition direction**: whether the dodecagon W
//!   (a_w = 1/2) decomposes into λ⁻¹-scaled sub-windows aligned with
//!   the module — NOT derived; the superset direction of inflation
//!   closure is FREE (σ₂(λ) = λ⁻¹), the decomposition direction is
//!   OPEN (T2-SPIKE.md §6).
//! - **O3 — A₆/D₆ root-lattice alternatives**: unnecessary for
//!   everything derived here (the rank-4 Z[ζ₁₂] module suffices) but
//!   unexplored — marked unnecessary-but-unexplored, not a blocker.
//! - **emF = emO = 0** (T2-SPIKE.md §4): no realized dodecagon face or
//!   outline is free of further accepted module points — the realized
//!   dodecagons are vertex-CONFIGURATION objects, not empty tile
//!   cells, at every scanned a_w; tile-cell viability would need
//!   window offsets that exclude interior module points.
//! - **O4 is RESOLVED** (T2-SPIKE.md §6): the 12 pending euler FAIL
//!   rows were re-classified as the shared-unbounded-face overcount;
//!   the per-component check is green everywhere. Documented so the
//!   next job does not re-fight it.
//!
//! **No forward-claims.** No (c)-class novel-construction claim; no
//! pane posting; no C3 decomposition claim; no (12,c)-class ↔
//! vertex-config bijection claim.
//!
//! # Inherited machinery — the M260 pattern, one level up
//!
//! This gate extends the M260 norm-obstruction proof from `n16.rs`
//! (module doc, "The remaining rungs — norm obstruction", L43-63;
//! quoted verbatim by T2-SPIKE.md §5): norm to the intermediate field
//! + a square sub-test over that field. M260 (K₁₆ = Q(√2, √d),
//! intermediate Q(√2)): the vertex-axis (16,c) norms give p² − 2q² =
//! 2, not a Q-square → rejected, the (16,c) band fully resolved. The
//! T2 lift is one level up: K₁₂ = Q(√3, √2), intermediate Q(√3),
//! sub-test p² − 3q² = t² with the two branch conditions; the exact
//! analogue is `N_{K₁₂/Q(√3)}(2 + √2) = 2`, not a Q(√3)-square —
//! discriminator row 6, the M260 obstruction value re-expressed one
//! level up. The (16,c) band itself is CLOSED at M260 — this module
//! re-proposes nothing there.
//!
//! # Tests (in-module)
//!
//! - the 8-verdict §3 discriminator battery — each row pins its exact
//!   N₂, its exact N_full and (for accepts) the exact recovered root,
//!   soundness-checked; the 3 rejects assert the rejection LEVEL
//!   (N₂ not a Q(√3)-square);
//! - the named cos²(π/24) trap test (naive TOP-norm would accept; the
//!   gate rejects at N₂);
//! - necessary-not-sufficient (N₂ a Q(√3)-square yet not admitted);
//! - the 196-point square-recovery grid with soundness;
//! - norm multiplicativity N(xy) = N(x)N(y) on the full 196×196 grid.

use crate::medallion::{qhalf, Zq};

/// Exact element of the biquadratic field K₁₂ = Q(√2, √3) =
/// Q(ζ₁₂): `a + b·√2` with `a, b ∈ Q(√3)` (shipped `Zq`, `d = 3`;
/// the √2 is formal, tracked by the type). Monster-local by design —
/// the shipped `Field` enum deliberately does not carry K₁₂.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct K12 {
    pub a: Zq,
    pub b: Zq,
}

impl K12 {
    /// Construct, asserting both components live in Q(√3).
    pub fn new(a: Zq, b: Zq) -> K12 {
        assert_eq!(a.d, 3, "K12: a must live in Q(√3)");
        assert_eq!(b.d, 3, "K12: b must live in Q(√3)");
        K12 { a, b }
    }

    /// Embed a Q(√3) element (b = 0).
    pub fn of(z: Zq) -> K12 {
        K12::new(z, Zq::zero(z.d))
    }

    /// The zero element.
    pub fn zero() -> K12 {
        K12::new(Zq::zero(3), Zq::zero(3))
    }

    pub fn add(self, o: K12) -> K12 {
        K12::new(self.a.add(o.a), self.b.add(o.b))
    }

    pub fn sub(self, o: K12) -> K12 {
        K12::new(self.a.sub(o.a), self.b.sub(o.b))
    }

    pub fn neg(self) -> K12 {
        K12::new(self.a.neg(), self.b.neg())
    }

    /// Exact integer scaling of both components.
    pub fn scale(self, c: i64) -> K12 {
        K12::new(self.a.scale(c), self.b.scale(c))
    }

    /// Field product: (a + b√2)(c + d√2) = (ac + 2bd) + (ad + bc)√2.
    pub fn mul(self, o: K12) -> K12 {
        K12::new(
            self.a.mul(o.a).add(self.b.mul(o.b).scale(2)),
            self.a.mul(o.b).add(self.b.mul(o.a)),
        )
    }

    /// Level-1 norm N_{K₁₂/Q(√3)}(x) = a² − 2b² ∈ Q(√3) — the §2
    /// one-liner; the intermediate-field level the gate runs at.
    pub fn n2(&self) -> Zq {
        self.a.mul(self.a).sub(self.b.mul(self.b).scale(2))
    }

    /// Level-2 norm N_{K₁₂/Q}(x) = N_{Q(√3)/Q}(n2(x)) — rational
    /// (the full-field norm). A naive TOP-norm test would use this —
    /// and would false-accept the cos²(π/24) trap.
    pub fn n_full(&self) -> Zq {
        let n = self.n2();
        let num = (n.a as i128) * (n.a as i128) - 3 * (n.b as i128) * (n.b as i128);
        let den = (n.den as i128) * (n.den as i128);
        Zq::new(num as i64, 0, 3, den as i64)
    }

    /// The Q(√3)-square sub-test on the embedded value: `Some(w)` iff
    /// b = 0 and a is a Q(√3)-square (w·w = a exactly).
    pub fn q3_sqrt(&self) -> Option<Zq> {
        if self.b.a == 0 && self.b.b == 0 {
            q3_sqrt(self.a)
        } else {
            None
        }
    }

    /// The §2 lifted admission (T2-SPIKE.md §2, branch-matched u/v
    /// recovery): returns the root r with r·r = self exactly
    /// (soundness-checked), or None. Mirrors the spike reference
    /// implementation's branch order (eps = +1 then −1; u = 0 requires
    /// b = 0 and takes v = √((a−s)/4); u ≠ 0 uses the exact Q(√3)
    /// division v = b/(2u)).
    pub fn k12_sqrt(&self) -> Option<K12> {
        // Level 1: N₂ must be a Q(√3)-square (both sign branches of
        // s are tried below).
        let s0 = q3_sqrt(self.n2())?;
        for eps in [1i64, -1] {
            let se = s0.scale(eps);
            // (a + s)/2 and (a − s)/4, branch-matched on this s.
            let u2 = qhalf(self.a.add(se));
            let v2 = qhalf(qhalf(self.a.sub(se)));
            let (u, v0) = match (q3_sqrt(u2), q3_sqrt(v2)) {
                (Some(u), Some(v0)) => (u, v0),
                _ => continue,
            };
            let v = if u.a == 0 && u.b == 0 {
                if self.b.a != 0 || self.b.b != 0 {
                    continue; // b = 2uv forces b = 0 when u = 0
                }
                v0
            } else {
                q3_div(self.b, u.scale(2)) // v = b / (2u), exact
            };
            let root = K12::new(u, v);
            // Soundness: square the recovered root, compare to self
            // exactly (never compare root to self).
            let sq = root.mul(root);
            if sq.a.eq_x(self.a) && sq.b.eq_x(self.b) {
                return Some(root);
            }
        }
        None
    }

    /// **The gate** (T2-SPIKE.md §2; the only public gate surface):
    /// `cos2` is admissible at the K₁₂ level iff it is a K₁₂-square —
    /// `k12_sqrt` succeeds, which requires the level-1 Q(√3)-square
    /// N₂, the branch-matched (a+s)/2 and (a−s)/4 sub-tests, and the
    /// exact square-recovered-root comparison. No `k12_sqrt` result
    /// leaks as a "proof" without that exact compare.
    ///
    /// Inherited machinery: the M260 norm-obstruction pattern
    /// (n16.rs module doc L43-63, quoted verbatim by T2-SPIKE.md §5) —
    /// norm to the intermediate field + square sub-test over that
    /// field — lifted one level up (intermediate Q(√3) instead of
    /// Q(√2)); the exact analogue N_{K₁₂/Q(√3)}(2 + √2) = 2, not a
    /// Q(√3)-square, is discriminator row 6.
    pub fn admits(cos2: K12) -> bool {
        cos2.k12_sqrt().is_some()
    }
}

/// The Q(√3)-square sub-test (T2-SPIKE.md §2, used at both levels):
/// z = p + q√3 is a square iff N = p² − 3q² = t² with t ∈ Q and, for
/// some sign branch of t, (p+t)/2 = m² and (p−t)/6 = n² are both
/// rational squares (z = (m + n√3)²: p = m² + 3n², q = 2mn,
/// t = m² − 3n²). Returns w with w·w = z exactly (soundness-checked).
pub fn q3_sqrt(z: Zq) -> Option<Zq> {
    if z.a == 0 && z.b == 0 {
        return Some(Zq::zero(z.d));
    }
    let za = z.a as i128;
    let zb = z.b as i128;
    let zd = z.den as i128;
    let n_num = za * za - 3 * zb * zb; // N · zd²
    if n_num < 0 {
        return None;
    }
    let t = isqrt_rat(n_num, zd * zd)?; // t = t_num / t_den ≥ 0
    for tsign in [1i128, -1] {
        let t_eff = tsign * t.0;
        // (p + t)/2 and (p − t)/6 as exact rational squares; a failed
        // branch moves on to the other sign of t (never the whole test).
        let u2 = match isqrt_rat(za * t.1 + t_eff * zd, 2 * zd * t.1) {
            Some(u2) => u2,
            None => continue,
        };
        let v2 = match isqrt_rat(za * t.1 - t_eff * zd, 6 * zd * t.1) {
            Some(v2) => v2,
            None => continue,
        };
        let m_num = u2.0; // m = m_num / m_den, fixed ≥ 0
        if m_num == 0 {
            // w = n√3 (n ≥ 0); q = 2mn = 0 forces zb = 0.
            if zb == 0 {
                let w = Zq::new(0, v2.0 as i64, z.d, v2.1 as i64);
                if w.mul(w).eq_x(z) {
                    return Some(w);
                }
            }
            continue;
        }
        // m ≥ 0 fixed; n's sign from q = 2mn (global root sign is
        // irrelevant — w² is invariant under (m, n) → (−m, −n)).
        let n_sign: i128 = if zb >= 0 { 1 } else { -1 };
        let n_num = n_sign * v2.0;
        let w = Zq::new(
            (m_num * v2.1) as i64,
            (n_num * u2.1) as i64,
            z.d,
            (u2.1 * v2.1) as i64,
        );
        if w.mul(w).eq_x(z) {
            return Some(w);
        }
    }
    None
}

/// Exact integer square root (i128 binary search; overflow-safe — the
/// step test is `mid > n / mid`, the final lo·lo ≤ 2^126 fits i128).
fn isqrt_nonneg(n: i128) -> Option<i128> {
    assert!(n >= 0, "isqrt_nonneg: negative input");
    let mut lo: i128 = 0;
    let mut hi: i128 = 1 << 63;
    while lo + 1 < hi {
        let mid = (lo + hi) / 2;
        if mid > n / mid {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    (lo * lo == n).then_some(lo)
}

/// i128 gcd (Euclid, sign-normalized).
fn igcd(mut a: i128, mut b: i128) -> i128 {
    if a < 0 {
        a = -a;
    }
    if b < 0 {
        b = -b;
    }
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// Exact rational square root: sqrt(num/den) = (sn, sd) with
/// sn²/sd² = num/den — after gcd reduction both parts perfect squares —
/// or None.
fn isqrt_rat(num: i128, den: i128) -> Option<(i128, i128)> {
    assert!(den > 0, "isqrt_rat: nonpositive denominator");
    if num < 0 {
        return None;
    }
    if num == 0 {
        return Some((0, 1));
    }
    let g = igcd(num, den);
    match (isqrt_nonneg(num / g), isqrt_nonneg(den / g)) {
        (Some(sn), Some(sd)) => Some((sn, sd)),
        _ => None,
    }
}

/// Exact Q(√3) division p / q (q a non-zero divisor, N(q) ≠ 0):
/// p·conj(q) / N(q) with conjugation and the norm exact.
fn q3_div(p: Zq, q: Zq) -> Zq {
    let qa = q.a as i128;
    let qb = q.b as i128;
    let nq = qa * qa - 3 * qb * qb;
    assert!(nq != 0, "q3_div: zero divisor in Q(√3)");
    let num_a = (p.a as i128) * qa - 3 * (p.b as i128) * qb;
    let num_b = (p.b as i128) * qa - (p.a as i128) * qb;
    let a = (q.den as i128) * num_a;
    let b = (q.den as i128) * num_b;
    let den = (p.den as i128) * nq;
    let (a, b, den) = if den < 0 {
        (-a, -b, -den)
    } else {
        (a, b, den)
    };
    Zq::new(a as i64, b as i64, 3, den as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zq(v: (i64, i64, i64)) -> Zq {
        Zq::new(v.0, v.1, 3, v.2)
    }

    fn mk12(a: (i64, i64, i64), b: (i64, i64, i64)) -> K12 {
        K12::new(zq(a), zq(b))
    }

    /// The 14-element U grid of the spike battery (T2-SPIKE.md
    /// L437-439, verbatim mapping): the Q(√3) substrate of the
    /// square-recovery census.
    fn u_grid() -> [Zq; 14] {
        [
            zq((0, 0, 1)),   // Q3(0)
            zq((1, 0, 1)),   // Q3(1)
            zq((1, 0, 2)),   // Q3(1/2)
            zq((3, 0, 2)),   // Q3(3/2)
            zq((2, 0, 1)),   // Q3(2)
            zq((1, 0, 3)),   // Q3(1/3)
            zq((2, 0, 3)),   // Q3(2/3)
            zq((5, 0, 2)),   // Q3(5/2)
            zq((0, 1, 1)),   // √3
            zq((1, 1, 1)),   // 1 + √3
            zq((1, -1, 1)),  // 1 − √3
            zq((1, 1, 2)),   // 1/2 + (1/2)√3
            zq((4, -1, 2)),  // 2 − (1/2)√3
            zq((9, -2, 6)),  // 3/2 − (1/3)√3
        ]
    }

    // ── The 8-verdict §3 discriminator battery (5 accept / 3 reject) ──

    /// Row 1: cos²45° = 1/2 (the mod.rs field-gap instance) — ACCEPT,
    /// root (1/2)√2, N₂ = 1/4, N_full = 1/16.
    #[test]
    fn disc_row1_cos2_45_admits_root_half_sqrt2() {
        let x = mk12((1, 0, 2), (0, 0, 1));
        assert_eq!(x.n2(), zq((1, 0, 4)));
        assert_eq!(x.n_full(), zq((1, 0, 16)));
        assert!(K12::admits(x), "row 1 admits");
        let root = x.k12_sqrt().expect("row 1 root");
        assert_eq!(root, mk12((0, 0, 1), (1, 0, 2)), "pinned root (1/2)√2");
        let sq = root.mul(root);
        assert!(sq.a.eq_x(x.a) && sq.b.eq_x(x.b), "soundness");
    }

    /// Row 2: cos²15° = (2+√3)/4 — ACCEPT, N₂ = 7/16 + (1/4)√3,
    /// N_full = 1/256, pinned root (1/4 + (1/4)√3)√2.
    #[test]
    fn disc_row2_cos2_15_admits() {
        let x = mk12((2, 1, 4), (0, 0, 1));
        assert_eq!(x.n2(), zq((7, 4, 16)));
        assert_eq!(x.n_full(), zq((1, 0, 256)));
        assert!(K12::admits(x), "row 2 admits");
        let root = x.k12_sqrt().expect("row 2 root");
        assert_eq!(root, mk12((0, 0, 1), (1, 1, 4)), "pinned root");
        let sq = root.mul(root);
        assert!(sq.a.eq_x(x.a) && sq.b.eq_x(x.b), "soundness");
    }

    /// Row 3: cos²75° = (2−√3)/4 — ACCEPT, N₂ = 7/16 − (1/4)√3,
    /// N_full = 1/256, pinned root (1/4 − (1/4)√3)√2.
    #[test]
    fn disc_row3_cos2_75_admits() {
        let x = mk12((2, -1, 4), (0, 0, 1));
        assert_eq!(x.n2(), zq((7, -4, 16)));
        assert_eq!(x.n_full(), zq((1, 0, 256)));
        assert!(K12::admits(x), "row 3 admits");
        let root = x.k12_sqrt().expect("row 3 root");
        assert_eq!(root, mk12((0, 0, 1), (1, -1, 4)), "pinned root");
        let sq = root.mul(root);
        assert!(sq.a.eq_x(x.a) && sq.b.eq_x(x.b), "soundness");
    }

    /// Row 4: λ = 2+√3 = R² (inflation constant) — ACCEPT, root
    /// 2cos(π/12) = (√6+√2)/2 = ((1+√3)/2)√2, N₂ = 7+4√3, N_full = 1.
    #[test]
    fn disc_row4_lambda_admits_root_2cos_pi_over_12() {
        let x = mk12((2, 1, 1), (0, 0, 1));
        assert_eq!(x.n2(), zq((7, 4, 1)));
        assert_eq!(x.n_full(), zq((1, 0, 1)));
        assert!(K12::admits(x), "row 4 admits");
        let root = x.k12_sqrt().expect("row 4 root");
        assert_eq!(root, mk12((0, 0, 1), (1, 1, 2)), "pinned root (√6+√2)/2");
        let sq = root.mul(root);
        assert!(sq.a.eq_x(x.a) && sq.b.eq_x(x.b), "soundness");
    }

    /// Row 5: cos²30° = 3/4 (the landed (12,4) angle) — ACCEPT, already
    /// a Q(√3)-square: root (√3/2)·1 (u = √3/2, v = 0 — the m = 0
    /// sub-case of the Q(√3) sub-test), N₂ = 9/16, N_full = 81/256.
    #[test]
    fn disc_row5_cos2_30_admits_q3_square_root() {
        let x = mk12((3, 0, 4), (0, 0, 1));
        assert_eq!(x.n2(), zq((9, 0, 16)));
        assert_eq!(x.n_full(), zq((81, 0, 256)));
        assert!(K12::admits(x), "row 5 admits");
        let root = x.k12_sqrt().expect("row 5 root");
        assert_eq!(root, mk12((0, 1, 2), (0, 0, 1)), "pinned root √3/2");
        let sq = root.mul(root);
        assert!(sq.a.eq_x(x.a) && sq.b.eq_x(x.b), "soundness");
    }

    /// Row 6: 2+√2 (the exact M260 obstruction value) — REJECT at
    /// level 1: N₂ = 2 is not a Q(√3)-square, N_full = 4.
    #[test]
    fn disc_row6_2_plus_sqrt2_rejects_level1() {
        let x = mk12((2, 0, 1), (1, 0, 1));
        assert_eq!(x.n2(), zq((2, 0, 1)));
        assert_eq!(x.n_full(), zq((4, 0, 1)));
        assert!(!K12::admits(x), "row 6 rejects");
        assert!(q3_sqrt(x.n2()).is_none(), "rejected at level 1 (N₂)");
    }

    /// Row 7: cos²22.5° = (2+√2)/4 — REJECT at level 1: N₂ = 1/8 is
    /// not a Q(√3)-square, N_full = 1/64.
    #[test]
    fn disc_row7_cos2_22_5_rejects_level1() {
        let x = mk12((2, 0, 4), (1, 0, 4));
        assert_eq!(x.n2(), zq((1, 0, 8)));
        assert_eq!(x.n_full(), zq((1, 0, 64)));
        assert!(!K12::admits(x), "row 7 rejects");
        assert!(q3_sqrt(x.n2()).is_none(), "rejected at level 1 (N₂)");
    }

    /// Row 8: cos²(π/24) = (4+√6+√2)/8 — REJECT at level 1: N₂ =
    /// 1/8 − (1/16)√3 is not a Q(√3)-square, N_full = 1/256.
    #[test]
    fn disc_row8_cos2_pi_over_24_rejects_level1() {
        let x = mk12((1, 0, 2), (1, 1, 8));
        assert_eq!(x.n2(), zq((2, -1, 16)));
        assert_eq!(x.n_full(), zq((1, 0, 256)));
        assert!(!K12::admits(x), "row 8 rejects");
        assert!(q3_sqrt(x.n2()).is_none(), "rejected at level 1 (N₂)");
    }

    /// Reproduces the SPIKE §3 table's literal row-8 element exactly —
    /// the √2-dropped truncation x₀ = 1/2 + (1/8)√3 that the spike's
    /// `K3` constructor actually built (report D1). The published
    /// columns are reproduced verbatim: N₂ = 19/64 + (1/8)√3,
    /// N_full = 169/4096 = (13/64)², verdict REJECT. Review note D9:
    /// x₀ is p + q√3 with b = 0, so N₂ = a² is trivially a
    /// Q(√3)-square (root a itself) — the spike trap paragraph's
    /// "N₂ not a Q(√3)-square" reading is FALSE for the truncation.
    /// The literal row-8 truncation rejects at the branch-matched u/v
    /// recovery (level 2), not at N₂; the TRUE cos²(π/24) element —
    /// the row-8 test above — has N₂ = (2−√3)/16 genuinely
    /// non-square and rejects at level 1. Both verdicts and the
    /// top-norm trap shape hold.
    #[test]
    fn spike_row8_literal_truncation_reproduces_published_norms() {
        let x0 = mk12((4, 1, 8), (0, 0, 1)); // 1/2 + (1/8)√3
        assert_eq!(x0.n2(), zq((19, 8, 64)));
        assert_eq!(x0.n_full(), zq((169, 0, 4096)));
        assert!(
            q3_sqrt(x0.n_full()).is_some(),
            "published N_full is a rational square"
        );
        let s = q3_sqrt(x0.n2()).expect("truncation N₂ IS a Q(√3)-square");
        assert_eq!(s, x0.a, "N₂ root is the truncation itself");
        assert!(!K12::admits(x0), "literal spike row 8 rejects");
    }

    /// The named trap (T2-SPIKE.md §3): cos²(π/24) has full norm
    /// 1/256 = (1/16)² — a rational square — so a naive TOP-norm
    /// test would accept it. The gate runs at the intermediate level:
    /// N₂ = 1/8 − (1/16)√3 is not a Q(√3)-square → REJECT. (The spike
    /// table's 169/4096 = (13/64)² is the norm of the √2-dropped
    /// truncation — report D1; the trap holds for both values. The
    /// literal truncation rejects at u/v recovery instead of N₂ —
    /// review note D9 above.)
    #[test]
    fn naive_top_norm_would_accept_the_pi_over_24_trap() {
        let x = mk12((1, 0, 2), (1, 1, 8)); // (4 + √6 + √2)/8
        // The naive TOP-norm view: N_full is a rational square (1/16)²
        // — a top-norm gate would accept.
        assert_eq!(x.n_full(), zq((1, 0, 256)));
        assert!(q3_sqrt(x.n_full()).is_some(), "naive top-norm accepts");
        // The gate: rejected exactly at the N₂ level.
        assert!(!K12::admits(x), "the trap must not be admitted");
        assert!(q3_sqrt(x.n2()).is_none(), "reject is at level 1 (N₂)");
    }

    /// N₂ a Q(√3)-square is NECESSARY, not SUFFICIENT: x = 5 has
    /// N₂ = 25 = 5² (a Q(√3)-square, root 5) yet admits == false — 5
    /// is neither a Q(√3)-square nor twice one. With b = 0, x = u² +
    /// 2v² forces u = 0 or v = 0; the brute-force grid confirms i² +
    /// 2j² ≠ 20 (the (i/2, j/2) parametrization of u² + 2v² = 5).
    #[test]
    fn n2_square_is_necessary_not_sufficient() {
        let x = mk12((5, 0, 1), (0, 0, 1));
        assert_eq!(x.n2(), zq((25, 0, 1)));
        assert_eq!(q3_sqrt(x.n2()), Some(zq((5, 0, 1))));
        assert!(!K12::admits(x), "N₂ square alone must not admit");
        for i in -10i64..=10 {
            for j in -10i64..=10 {
                assert_ne!(
                    i * i + 2 * j * j,
                    20,
                    "no u² = 5 or 2v² = 5 on the (i/2, j/2) grid"
                );
            }
        }
    }

    /// Every (u + v√2)² on the 14×14 grid (196 constructed squares) is
    /// admitted, and k12_sqrt recovers a root r with r·r == x exactly
    /// (soundness) — the spike Appendix A recovery census, re-run
    /// in-tree.
    #[test]
    fn square_grids_recover_all_196_with_soundness() {
        let g = u_grid();
        let mut count = 0usize;
        for u in g {
            for v in g {
                let r = K12::new(u, v);
                let x = r.mul(r);
                assert!(K12::admits(x), "constructed square must be admitted");
                let root = x.k12_sqrt().expect("root recovery");
                let sq = root.mul(root);
                assert!(sq.a.eq_x(x.a) && sq.b.eq_x(x.b), "soundness: r² == x");
                count += 1;
            }
        }
        assert_eq!(count, 196);
    }

    /// Norm multiplicativity N(xy) = N(x)N(y) on the full 196×196 grid
    /// of constructed squares (both levels; per-x norms hoisted).
    #[test]
    fn norms_are_multiplicative_on_the_196_grid() {
        let g = u_grid();
        let xs: Vec<K12> = g
            .iter()
            .flat_map(|&u| g.iter().map(move |&v| K12::new(u, v).mul(K12::new(u, v))))
            .collect();
        assert_eq!(xs.len(), 196);
        let n2s: Vec<Zq> = xs.iter().map(|x| x.n2()).collect();
        let nfs: Vec<Zq> = xs.iter().map(|x| x.n_full()).collect();
        let mut checked = 0usize;
        for (i, x) in xs.iter().enumerate() {
            for (j, y) in xs.iter().enumerate() {
                let xy = x.mul(*y);
                assert!(xy.n2().eq_x(n2s[i].mul(n2s[j])), "n2 multiplicative");
                assert!(xy.n_full().eq_x(nfs[i].mul(nfs[j])), "n_full multiplicative");
                checked += 1;
            }
        }
        assert_eq!(checked, 196 * 196);
    }
}
