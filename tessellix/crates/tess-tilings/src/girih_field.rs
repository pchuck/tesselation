//! The shared /64 girih field adapter — the single implementation of the
//! exact Q(a) arithmetic at the fixed denominator 64 that the shipped
//! girih families run on, a = 2cos(π/10) with minpoly x⁴ − 5x² + 5: the
//! [`L10`](crate::fields::L10) field of `fields.rs` (its `ML10` /
//! `RED_L10` / `ISO_L10` are the certified constants of this same
//! field; the fold below is the `RED_L10` rule).
//!
//! # Why this module exists (M8 consolidation, FIELDS-AUDIT rec #2)
//!
//! Before consolidation the /64 convention was privately re-implemented
//! three times over the same field:
//!
//! * `families/islamic/girih_qc.rs` — i64 pipeline (`Ke = [i64; 4]`),
//! * `families/islamic/girih_decagon_patch.rs` — i64 pipeline (tables
//!   copied verbatim from girih_qc),
//! * `medallion/girih_infer.rs` + `medallion/hostgirih.rs` — i128
//!   pipeline (`K4 = [i128; 4]`): the boundary search runs at
//!   coefficient heights past `L10`'s certified i64 operating range,
//!   so the width must not narrow here.
//!
//! The fold rule, the /64 close and the float evaluation now live here
//! exactly once, generic over the coefficient width; the consumer files
//! keep thin local bindings (`kadd`/`ksub`/`kmul`/`kval`) over their
//! storage types, so their call sites and table vocabulary are
//! unchanged.  The cross-check batteries in this module's test block
//! pin the adapter against `fields::kmul` + `RED_L10` (the generic
//! certified engine) and against verbatim copies of the pre-
//! consolidation implementations; the consumer modules carry
//! shipped-table mutation batteries of their own.
//!
//! # Consumer map (the full L10 census, M8)
//!
//! * [`crate::fields::L10`] itself — the D = 1 core (denominator 1);
//!   consumed by [`crate::medallion::girih_m161`] through its `Kq`
//!   rational layer (legitimate wrapper, not a twin).
//! * **This adapter** (the /64 convention) — girih_qc and
//!   girih_decagon_patch at i64; girih_infer and hostgirih at i128.
//! * **Not** this field, deliberately separate:
//!   `families/islamic/andritz_bowtie_hexagon.rs` is ℤ[ζ₅] arithmetic
//!   (basis 1, ζ, ζ², ζ³ with ζ⁴ = −1−ζ−ζ²−ζ³, i.e. the cyclotomic
//!   minpoly x⁴+x³+x²+x+1, no denominator, complex emission) — a
//!   different field from Q(2cos(π/10)); FIELDS-AUDIT §2 misclassified
//!   it as an L10 twin, corrected here and in the `fields.rs` doc.
//!   `andritz_bowtie_hexagon_10gon_1/2/3.rs` are degree-8 pipelines
//!   (`Ke = [i64; 8]`), also a different field.
//!
//! # Semantics preserved bit-for-bit
//!
//! The i64 path keeps i64-native arithmetic (debug overflow-check,
//! release wrap — exactly the pre-consolidation behavior; the
//! documented operating range of the substitution recursion —
//! coefficients ≲ 5e13, raw products ≈ 3e16 « i64::MAX — keeps
//! overflow unreachable).  The i128 path keeps i128-native arithmetic
//! for the same reason (search heights).  [`kval64`] shares one
//! basis-value triple (`A`, `A2 = A·A`, `A3 = A2·A`) whose
//! const-evaluated bits equal the pinned literals the three pipelines
//! carried (`3.6180339887498945` / `6.881909602355867`); the tests
//! assert bit-identity against the pinned pre-consolidation
//! expressions and against `fields::kval10`.  The `debug_assert`
//! fixed-denominator contract and the truncating /64 close are
//! verbatim from the landed patch tables.

/// A coefficient width of the /64 girih lattice.
///
/// Two impls ship: `i64` (the girih_qc / girih_decagon_patch pipelines)
/// and `i128` (the girih_infer / hostgirih search, heights past the
/// certified i64 range).  Arithmetic is width-native — no silent
/// widening — so each pipeline keeps its pre-consolidation overflow
/// behavior exactly.
pub(crate) trait GirihCoeff: Copy {
    /// The reduction-fold scalars of a⁴ = 5a² − 5 (minpoly
    /// `ML10 = [5, 0, −5, 0, 1]` and rows `RED_L10` in
    /// [`crate::fields`]): 5, 20, 25.
    const FIVE: Self;
    const TWENTY: Self;
    const TWENTYFIVE: Self;

    /// Width-native addition.
    fn add(self, other: Self) -> Self;
    /// Width-native subtraction.
    fn sub(self, other: Self) -> Self;
    /// Width-native multiplication (convolution term).
    fn mul(self, other: Self) -> Self;
    /// The /64 close: asserts the fixed-denominator contract (debug
    /// builds) and divides.  Verbatim from the landed patch tables.
    fn close64(self) -> Self;
    /// Float value of one coefficient (float evaluation only).
    fn f64val(self) -> f64;
}

impl GirihCoeff for i64 {
    const FIVE: Self = 5;
    const TWENTY: Self = 20;
    const TWENTYFIVE: Self = 25;

    #[inline]
    fn add(self, other: Self) -> Self {
        self + other
    }
    #[inline]
    fn sub(self, other: Self) -> Self {
        self - other
    }
    #[inline]
    fn mul(self, other: Self) -> Self {
        self * other
    }
    #[inline]
    fn close64(self) -> Self {
        debug_assert!(self % 64 == 0, "K product left the fixed denominator");
        self / 64
    }
    #[inline]
    fn f64val(self) -> f64 {
        self as f64
    }
}

impl GirihCoeff for i128 {
    const FIVE: Self = 5;
    const TWENTY: Self = 20;
    const TWENTYFIVE: Self = 25;

    #[inline]
    fn add(self, other: Self) -> Self {
        self + other
    }
    #[inline]
    fn sub(self, other: Self) -> Self {
        self - other
    }
    #[inline]
    fn mul(self, other: Self) -> Self {
        self * other
    }
    #[inline]
    fn close64(self) -> Self {
        debug_assert!(self % 64 == 0, "K product left the fixed denominator");
        self / 64
    }
    #[inline]
    fn f64val(self) -> f64 {
        self as f64
    }
}

/// The basis values of a = 2cos(π/10) for float evaluation — one
/// source for all pipelines.  `A2`/`A3` are const-evaluated products;
/// their bits equal the pinned literals `3.6180339887498945` /
/// `6.881909602355867` that girih_qc / girih_decagon_patch carried,
/// and `A` equals the `A10_F` literal of `fields.rs` (bit-identity is
/// asserted in the tests below).
const A: f64 = 1.902113032590307;
const A2: f64 = A * A;
const A3: f64 = A2 * A;

/// Coefficient-wise addition at any width (the girih `kadd`).
#[inline]
pub(crate) fn kadd<C: GirihCoeff>(x: &[C; 4], y: &[C; 4]) -> [C; 4] {
    [
        x[0].add(y[0]),
        x[1].add(y[1]),
        x[2].add(y[2]),
        x[3].add(y[3]),
    ]
}

/// Coefficient-wise subtraction at any width (the girih `ksub`).
#[inline]
pub(crate) fn ksub<C: GirihCoeff>(x: &[C; 4], y: &[C; 4]) -> [C; 4] {
    [
        x[0].sub(y[0]),
        x[1].sub(y[1]),
        x[2].sub(y[2]),
        x[3].sub(y[3]),
    ]
}

/// The raw ℤ[a] product (no /64 close): the convolution folded with
/// the reduction rows of a⁴ = 5a² − 5, a⁵ = 5a³ − 5a and
/// a⁶ = 20a² − 25 — the certified `RED_L10` rule of
/// [`crate::fields`], the one copy of the fold.  The raw product is
/// denominator-blind (sign-only consumers use it directly).
#[inline]
pub(crate) fn kmul_raw<C: GirihCoeff>(x: &[C; 4], y: &[C; 4]) -> [C; 4] {
    let p0 = x[0].mul(y[0]);
    let p1 = x[0].mul(y[1]).add(x[1].mul(y[0]));
    let p2 = x[0]
        .mul(y[2])
        .add(x[1].mul(y[1]))
        .add(x[2].mul(y[0]));
    let p3 = x[0]
        .mul(y[3])
        .add(x[1].mul(y[2]))
        .add(x[2].mul(y[1]))
        .add(x[3].mul(y[0]));
    let p4 = x[1]
        .mul(y[3])
        .add(x[2].mul(y[2]))
        .add(x[3].mul(y[1]));
    let p5 = x[2].mul(y[3]).add(x[3].mul(y[2]));
    let p6 = x[3].mul(y[3]);
    // reductions: a^4 = 5a^2 - 5, a^5 = 5a^3 - 5a, a^6 = 20a^2 - 25
    [
        p0.sub(p4.mul(C::FIVE)).sub(p6.mul(C::TWENTYFIVE)),
        p1.sub(p5.mul(C::FIVE)),
        p2.add(p4.mul(C::FIVE)).add(p6.mul(C::TWENTY)),
        p3.add(p5.mul(C::FIVE)),
    ]
}

/// The field product at the closed denominator 64 (the shipped
/// convention): [`kmul_raw`] followed by the /64 close.  Every table
/// value of the girih lattices has a true denominator dividing 8, so
/// products of lattice elements re-close at /64 — the `debug_assert`
/// inside [`GirihCoeff::close64`] enforces it exactly as the landed
/// patch tables did.
#[inline]
pub(crate) fn kmul<C: GirihCoeff>(x: &[C; 4], y: &[C; 4]) -> [C; 4] {
    kmul_raw(x, y).map(|c| c.close64())
}

/// Float value of a /64 element — one source for all pipelines (used
/// for window tests, emission and analysis; every correctness
/// comparison in the consumers is an exact tuple test).  The
/// expression tree is verbatim from the landed `kval`: same
/// association order, and the trailing /64.0 is an exact
/// power-of-two scale.
#[inline]
pub(crate) fn kval64<C: GirihCoeff>(x: &[C; 4]) -> f64 {
    (x[0].f64val() + x[1].f64val() * A + x[2].f64val() * A2 + x[3].f64val() * A3) / 64.0
}

// =====================================================================
// cross-check batteries (M8 consolidation evidence)
// =====================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic 64-bit LCG (no RNG dependency; byte-reproducible
    /// across runs and hosts).
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0
        }

        /// A signed coefficient inside the documented operating band
        /// (|c| < 2²⁰ — raw products ≤ 2⁴⁰·7, far inside i64).
        fn coef(&mut self) -> i64 {
            ((self.next() >> 43) as i64).wrapping_sub(1 << 20)
        }
    }

    /// (1) The shared fold IS the certified generic engine: on random
    /// in-range inputs and the basis-product anchors, `kmul_raw` at i64
    /// equals `fields::kmul` with the certified `RED_L10` rows (which
    /// accumulates in i128 — an exact cross-check of the native path).
    #[test]
    fn fold_matches_fields_engine() {
        let mut rng = Lcg(0x600d_e157_0000_0000 + 10);
        for _ in 0..2000 {
            let x = [rng.coef(), rng.coef(), rng.coef(), rng.coef()];
            let y = [rng.coef(), rng.coef(), rng.coef(), rng.coef()];
            let engine = crate::fields::kmul(x, y, &crate::fields::RED_L10);
            assert_eq!(
                kmul_raw(&x, &y),
                engine,
                "fold vs fields::kmul on {x:?} × {y:?}"
            );
        }
        // The basis-product anchors: the pasted reduction rows exactly
        // (RED_L10 = a⁴, a⁵, a⁶ in the basis).
        assert_eq!(kmul_raw(&[0i64, 1, 0, 0], &[0, 1, 0, 0]), [0, 0, 1, 0]); // a·a = a²
        assert_eq!(kmul_raw(&[0i64, 0, 1, 0], &[0, 0, 1, 0]), [-5, 0, 5, 0]); // a⁴ = 5a²−5
        assert_eq!(kmul_raw(&[0i64, 0, 0, 1], &[0, 0, 0, 1]), [-25, 0, 20, 0]); // a⁶ = 20a²−25
        assert_eq!(kmul_raw(&[0i64, 0, 1, 0], &[0, 0, 0, 1]), [0, -5, 0, 5]); // a⁵ = 5a³−5a
        assert_eq!(kmul_raw(&[0i64, 1, 0, 0], &[0, 0, 0, 1]), [-5, 0, 5, 0]); // a·a³ = a⁴
        assert_eq!(kmul_raw(&[0i64, 1, 0, 0], &[0, 0, 1, 0]), [0, 0, 0, 1]); // a·a² = a³
    }

    /// (2) The fixed-denominator contract survived the migration: a
    /// product that leaves the /64 lattice still trips the
    /// `debug_assert` with the landed message.
    #[test]
    #[should_panic(expected = "K product left the fixed denominator")]
    fn close64_enforces_the_fixed_denominator() {
        // ONE × ONE raw = [1,0,0,0]: 1 % 64 ≠ 0.
        let _ = kmul::<i64>(&[1, 0, 0, 0], &[1, 0, 0, 0]);
    }

    /// (3) `kval64` is bit-identical to the pinned pre-consolidation
    /// expressions of all three pipelines (the girih_qc /
    /// girih_decagon_patch literal triple and the girih_infer
    /// `ALPHA_F` product chain), and to `fields::kval10` scaled.
    #[test]
    fn kval_bit_identical_to_pinned_expressions() {
        /// The landed girih_qc / girih_decagon_patch `kval`, verbatim.
        fn legacy_qc(x: [i64; 4]) -> f64 {
            const A: f64 = 1.902113032590307;
            const A2: f64 = 3.6180339887498945;
            const A3: f64 = 6.881909602355867;
            (x[0] as f64 + x[1] as f64 * A + x[2] as f64 * A2 + x[3] as f64 * A3) / 64.0
        }
        /// The landed girih_infer `kvar`, verbatim.
        fn legacy_infer(t: [i128; 4]) -> f64 {
            const ALPHA_F: f64 = 1.902113032590307;
            (t[0] as f64 + t[1] as f64 * ALPHA_F
                + t[2] as f64 * (ALPHA_F * ALPHA_F)
                + t[3] as f64 * (ALPHA_F * ALPHA_F * ALPHA_F))
                / 64.0
        }
        // The const-evaluated basis triple equals the pinned literals.
        assert_eq!(A2.to_bits(), (3.6180339887498945f64).to_bits());
        assert_eq!(A3.to_bits(), (6.881909602355867f64).to_bits());

        let mut rng = Lcg(0xc0ffee_0000_0000 + 7);
        for _ in 0..5000 {
            let x = [rng.coef(), rng.coef(), rng.coef(), rng.coef()];
            assert_eq!(kval64(&x).to_bits(), legacy_qc(x).to_bits(), "kval {x:?}");
            let t: [i128; 4] = x.map(|c| c as i128);
            assert_eq!(
                kval64(&t).to_bits(),
                legacy_infer(t).to_bits(),
                "kval i128 {x:?}"
            );
            // The fields.rs engine's float value, scaled to /64.
            assert_eq!(kval64(&x), crate::fields::kval10(x) / 64.0, "kval10 {x:?}");
        }
        // Pinned table anchors: IFK and the half element.
        for anchor in [[-384i64, 0, 256, 0], [32, 0, 0, 0], [64, 0, 0, 0], [-1, 5, -9, 2]] {
            assert_eq!(kval64(&anchor).to_bits(), legacy_qc(anchor).to_bits());
        }
    }

    /// (4) The i128 width carries the search heights: coefficients
    /// whose raw products overflow i64 stay exact — the pre-
    /// consolidation girih_infer `kmul_raw` body, verbatim, as the
    /// pinned reference.
    #[test]
    fn i128_path_carries_heights_past_i64() {
        /// The landed girih_infer `kmul_raw`, verbatim.
        fn legacy_raw(x: [i128; 4], y: [i128; 4]) -> [i128; 4] {
            let p0 = x[0] * y[0];
            let p1 = x[0] * y[1] + x[1] * y[0];
            let p2 = x[0] * y[2] + x[1] * y[1] + x[2] * y[0];
            let p3 = x[0] * y[3] + x[1] * y[2] + x[2] * y[1] + x[3] * y[0];
            let p4 = x[1] * y[3] + x[2] * y[2] + x[3] * y[1];
            let p5 = x[2] * y[3] + x[3] * y[2];
            let p6 = x[3] * y[3];
            // reductions: a^4 = 5a^2 - 5, a^5 = 5a^3 - 5a, a^6 = 20a^2 - 25
            [
                p0 - 5 * p4 - 25 * p6,
                p1 - 5 * p5,
                p2 + 5 * p4 + 20 * p6,
                p3 + 5 * p5,
            ]
        }
        // Heights past the i64 product range (raw products ≈ 2¹⁰⁰).
        let h: i128 = 1i128 << 50;
        let x = [h, -h, 3 * h, -5 * h];
        let y = [-7 * h, 2 * h, h, 4 * h];
        assert_eq!(kmul_raw(&x, &y), legacy_raw(x, y), "i128 raw fold");
        // The closed path on lattice-scaled heights (all coefficients
        // divisible by 64, so the close is exact).
        let h64: i128 = (1i128 << 50) * 64;
        let xl = [h64, -2 * h64, 3 * h64, -h64];
        let yl = [-7 * h64, 2 * h64, h64, 4 * h64];
        let closed = legacy_raw(xl, yl).map(|c| c / 64);
        assert_eq!(kmul(&xl, &yl), closed, "i128 closed fold");
        // kadd/ksub at the same heights stay width-native.
        assert_eq!(kadd(&x, &y), [x[0] + y[0], x[1] + y[1], x[2] + y[2], x[3] + y[3]]);
        assert_eq!(ksub(&x, &y), [x[0] - y[0], x[1] - y[1], x[2] - y[2], x[3] - y[3]]);
    }
}