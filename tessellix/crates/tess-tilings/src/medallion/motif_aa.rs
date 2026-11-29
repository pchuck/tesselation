//! Kepler's Aa (diss. §3.10.2) — the five-overlap rosette motif layer
//! on the Penrose carrier, **figure-only**.
//!
//! # What this emits
//!
//! One C5 placement set (measured from the figure; SPIKE-RESULTS.md
//! spike recs. 7–10), fired as raw `Wall` segments from a single
//! measured substrate edge `e` and rosette origin `O`:
//!
//! * **`aa_rosette_walls`** — the five 36° rhomb outlines: axes
//!   18° + 72°k, centers C_k = O + ρ·u_k, vertices C_k ± H·u_k /
//!   C_k ± S·v_k (H = e·cos18°, S = e·sin18°, v_k = u_k rotated
//!   +90° CCW). 20 walls.
//! * **`aa_guide_walls`** — the ten through-O construction guides:
//!   the five full rhomb long diagonals (O + (ρ−H)·u_k → O +
//!   (ρ+H)·u_k, length 2H) plus the five one-sided
//!   short-diagonal-parallel guides (O → O + (ρ+H)·v_k, reach
//!   ρ+H). 10 walls.
//! * **`aa_pentacle_ring_walls`** — the figure-only pentacle-ring
//!   default: the {5/2} pentacle (five chords T_i → T_{i+2}, length
//!   φs) plus the five ring-pentagon outlines on the tip-pentagon
//!   (convex-hull) edges, classical ratios (edge s, star chord φs,
//!   arm s/φ, inner edge s/φ²). 30 walls.
//! * **`aa_monster_walls`** — the (10, 2) monster ornament: the
//!   [`Monster104`] `{10/4}` figure chords (10 per placement,
//!   [`dec10::figure4`]) at the five rhomb centers, inflated to
//!   apothem = e/2 (the 22e contact-circle convention). 50 walls.
//!
//! [`aa_extra_walls`] concatenates the four in that fixed order (110
//! raw walls); the engine's endpoint-canonical `SegKey` dedup
//! collapses duplicates exactly as in the 22e rows.
//!
//! # Honest gate inheritance (M228, verbatim)
//!
//! > The fused `--motif` layer ships as outline/figure-chords only —
//! > decoration styles fail NAMED at every probed δ. Do not dispatch a
//! > 22e step that claims decoration-suite completion or a weave
//! > closure; the claim set is "Islamic star patterns on
//! > quasiperiodic substrates (outline figure layers) + a fused wall
//! > layer".
//!
//! This row inherits that truth for its own δ probes (pinned in
//! `tests/medallion_aa.rs`: outline passes; fill / interlace /
//! outline-interlace fail NAMED with exact counts).
//!
//! # Figure-only pentacle (existence stays OPEN)
//!
//! Kepler's remaining obstacle in Aa is the pentacle tile (diss.
//! L1966–1968: "The one remaining obstacle in building a star pattern
//! based on Aa is to figure out what to do with the pentacles"). The
//! pentacle-ring here is a **figure-only chord layer**: it draws the
//! {5/2} star and the ring-pentagon outlines as wall segments. It
//! makes no tile-existence, tiling-completion, or decoration-closure
//! claim; the existence question stays OPEN and is never asserted
//! closed in code, tests, or docs.
//!
//! # (10, 2) rung — vertex-axis honesty (design §3.3)
//!
//! The (10, 2) rung is [`Monster104`] / `{10/4}` over (10, 3): the
//! certified (10, 2) pair pins the **vertex axis** (ρ = √5/4), so
//! `Monster102` — the (10, 3) rung, mid-edge axis — is the 22e motif
//! record while `Monster104` is the Aa ornament rung. The ornament
//! placement here is the apothem-e/2 decagon at the rhomb centers: it
//! borrows the record's figure and the 22e scale convention only, and
//! does **not** consume the certified (10, 2) pair placement
//! ([`dec10::pair102`]) — that window certification is a different
//! object and is not a claim of this layer.
//!
//! # Apothem reconciliation (design §4.4)
//!
//! The monster ornament is scaled by the 22e contact-circle
//! convention — apothem = substrate edge / 2 — NOT the pentagon
//! inradius e·(4β³ − 3β)/2 ≈ 0.2939e measured in the spike. With
//! apothem e/2, each `{10/4}` chord (contacts i ↔ i+4, 144° apart on
//! the contact circle) has length 2·(e/2)·sin72° = e·cos18° = H (the
//! rhomb long semidiagonal).
//!
//! # Emission-time decisions
//!
//! * (a) **Rosette origin** O = the bbox center of all tile vertices —
//!   robust to `--center` shifts (≈ the origin on the default window),
//!   and a permutation-invariant aggregate.
//! * (b) **Even-guide orientation** w_k = +v_k (u_k rotated +90°
//!   CCW). C5-consistent: the even-guide direction classes mod 180°
//!   are {36°k}, matching the design. The semantic role (which side of
//!   the axis each one-sided guide sits on) is PROPOSED — the C5
//!   rotation test cannot distinguish ±v_k (both sets are
//!   72°-invariant).
//! * (c) **Monster ornament** apothem e/2 at the five rhomb centers,
//!   contact 0 along +u_k: the `{10/4}` figure is 10-fold symmetric,
//!   so C5 is preserved.
//! * (d) **Pentacle tip 0** at 18° (along u_0), so the chord
//!   direction classes are {36°k} — aligned with the rhomb edges and
//!   the even guides.
//!
//! # Design-doc corrections (recorded at implementation)
//!
//! * Design §2.3/§2.6 gives the obtuse-tip radius √(ρ² + H²) =
//!   245.9 px — a typo: √(ρ² + H²) = 0.95245e = 747.7 px ≠ 245.9.
//!   The measured 245.9 px is √(ρ² + S²)·e with S = e·sin18°
//!   (0.313296e at e = 785 px). This module and its tests use
//!   √(ρ² + S²).
//!
//! [`Monster104`]: super::monster::dec10::Monster104

use tess_core::geometry::Vec2;
use tess_core::strapwork::Wall;
use tess_core::tiling::Tile;

use super::monster::dec10::{self, Monster104};
use super::Medallion;

/// sin 18° — the rhomb short semidiagonal ratio S = e·sin18°.
const SIN18: f64 = 0.309_016_994_374_947_45;
/// cos 18° = sin 72° — the rhomb long semidiagonal ratio H = e·cos18°.
const COS18: f64 = 0.951_056_516_295_157_6;
/// sin 36° — the {5/2} tip circumradius factor R = s / (2 sin36°).
const SIN36: f64 = 0.587_785_252_292_473_1;
/// tan 36° — the ring-pentagon apothem factor (apothem = s / 2tan36°).
const TAN36: f64 = 0.726_542_528_005_360_6;

/// The rosette-center offset ρ in units of the substrate edge e.
/// PROPOSED grade (figure-measured; spike: ρ = 0.0516 ± 0.0026).
/// TODO(pin): unblock with the vector original or a ≥1200 dpi
/// re-raster; no motivated Z[φ] candidate is pinned — tan²18°/2 =
/// 0.0528 sits inside the ±0.0026 error bar but is deliberately not
/// pinned.
pub const AA_CENTER_OFFSET: f64 = 0.0516;

/// The pentacle edge (tip-pentagon side) as a ratio of the substrate
/// edge e: s = e · AA_PENTACLE_EDGE_RATIO. UNPINNED classical-ratio
/// default: 1/φ³ = √5 − 2 = 2φ − 3 = 0.2360679774997897. Figure-only
/// chords; this ratio is the only classical candidate whose
/// ring-pentagon outer edges land in the measured ring-fragment band
/// (352–397 px at e = 785 px). TODO(pin): same unblocking datum as
/// [`AA_CENTER_OFFSET`].
pub const AA_PENTACLE_EDGE_RATIO: f64 = 0.236_067_977_499_789_7;

fn deg(x: f64) -> f64 {
    x * std::f64::consts::PI / 180.0
}

/// The substrate edge length: the Penrose generator emits uniform-edge
/// tiles and refines by a global scale rule, so the patch edge is
/// region-dependent (e.g. 0.6305 on the 8×8 window) and must be
/// **measured, not assumed** (motif22e precedent). `max` over the
/// 4-gon carriers' first edges is exactly permutation-invariant.
fn substrate_edge(tiles: &[Tile]) -> f64 {
    let mut e = 0.0f64;
    for t in tiles {
        if t.poly.len() == 4 {
            let l = (t.poly.pts[1] - t.poly.pts[0]).length();
            if l > e {
                e = l;
            }
        }
    }
    if e > 0.0 {
        e
    } else {
        1.0
    }
}

/// The rosette frame: origin O = the bbox center of all tile vertices
/// (emission-time decision (a): robust to `--center` shifts, a
/// permutation-invariant aggregate) and the measured substrate edge.
fn rosette_frame(tiles: &[Tile]) -> (Vec2, f64) {
    let e = substrate_edge(tiles);
    let mut min = Vec2::new(f64::INFINITY, f64::INFINITY);
    let mut max = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    for t in tiles {
        for p in &t.poly.pts {
            min = Vec2::new(min.x.min(p.x), min.y.min(p.y));
            max = Vec2::new(max.x.max(p.x), max.y.max(p.y));
        }
    }
    ((min + max) * 0.5, e)
}

/// The rhomb axis at index k: the unit vector at 18° + 72°k.
fn axis(k: usize) -> Vec2 {
    let th = deg(18.0 + 72.0 * k as f64);
    Vec2::new(th.cos(), th.sin())
}

/// The rhomb center at index k: C_k = O + ρ·u_k.
fn center(k: usize, o: Vec2, e: f64) -> Vec2 {
    o + axis(k) * (AA_CENTER_OFFSET * e)
}

/// The record-frame contacts (edge midpoints) of the `Monster104`
/// decagon hull, rotated so contact 0 points along `+x` and scaled to
/// apothem `apothem` (motif22e `placed_contacts` semantics, kept
/// local per the house self-contained-motif-module convention).
fn decagon_contacts(apothem: f64) -> Vec<Vec2> {
    let hull = Monster104::hull_f64();
    let n = hull.len();
    let mut sum = Vec2::ZERO;
    for p in &hull {
        sum = sum + Vec2::new(p[0], p[1]);
    }
    let c = sum / n as f64;
    let mid = |i: usize| {
        let a = Vec2::new(hull[i][0], hull[i][1]);
        let b = Vec2::new(hull[(i + 1) % n][0], hull[(i + 1) % n][1]);
        (a + b) * 0.5
    };
    let r0 = mid(0) - c;
    let rho = -r0.y.atan2(r0.x);
    let s = apothem / r0.length();
    (0..n)
        .map(|i| (mid(i) - c).rotated(rho) * s)
        .collect()
}

/// The five 36° rhomb outlines (20 walls), C5 placements: axes
/// 18° + 72°k, centers O + ρ·u_k, vertices C_k ± H·u_k / C_k ±
/// S·v_k in CCW order (A = +u acute, B = +v obtuse, D = −u acute,
/// E = −v obtuse).
pub fn aa_rosette_walls(tiles: &[Tile]) -> Vec<Wall> {
    let (o, e) = rosette_frame(tiles);
    let (h, s) = (e * COS18, e * SIN18);
    let mut out = Vec::with_capacity(20);
    for k in 0..5 {
        let u = axis(k);
        let v = u.rotated(std::f64::consts::FRAC_PI_2);
        let c = center(k, o, e);
        let a = c + u * h;
        let b = c + v * s;
        let d = c - u * h;
        let ee = c - v * s;
        for (p, q) in [(a, b), (b, d), (d, ee), (ee, a)] {
            out.push(Wall { a: p, b: q });
        }
    }
    out
}

/// The ten through-O guides (10 walls): first the five full rhomb
/// long diagonals — O + (ρ−H)·u_k → O + (ρ+H)·u_k, length 2H, each
/// passing O — then the five one-sided short-diagonal-parallel
/// guides O → O + (ρ+H)·v_k (reach ρ+H; orientation decision (b)).
pub fn aa_guide_walls(tiles: &[Tile]) -> Vec<Wall> {
    let (o, e) = rosette_frame(tiles);
    let h = e * COS18;
    let rho = AA_CENTER_OFFSET * e;
    let mut out = Vec::with_capacity(10);
    for k in 0..5 {
        out.push(Wall {
            a: o + axis(k) * (rho - h),
            b: o + axis(k) * (rho + h),
        });
    }
    for k in 0..5 {
        let v = axis(k).rotated(std::f64::consts::FRAC_PI_2);
        out.push(Wall {
            a: o,
            b: o + v * (rho + h),
        });
    }
    out
}

/// The figure-only pentacle-ring (30 walls): the {5/2} pentacle —
/// tips T_i at radius R = s/(2sin36°), angles 18° + 72°i (tip 0
/// along u_0, decision (d)) — as five chords T_i → T_{i+2} (length
/// φs), plus the five ring-pentagon outlines: on each tip-pentagon
/// edge T_iT_{i+1} the convex-hull pentagon bulging outward (center
/// M + n·s/(2tan36°), n the outward edge normal; far vertex at
/// φ²R).
pub fn aa_pentacle_ring_walls(tiles: &[Tile]) -> Vec<Wall> {
    let (o, e) = rosette_frame(tiles);
    let s = e * AA_PENTACLE_EDGE_RATIO;
    let r = s / (2.0 * SIN36);
    let mut out = Vec::with_capacity(30);
    let tips: Vec<Vec2> = (0..5)
        .map(|i| {
            let th = deg(18.0 + 72.0 * i as f64);
            o + Vec2::new(th.cos(), th.sin()) * r
        })
        .collect();
    for i in 0..5 {
        out.push(Wall { a: tips[i], b: tips[(i + 2) % 5] });
    }
    for i in 0..5 {
        let (a, b) = (tips[i], tips[(i + 1) % 5]);
        let m = (a + b) * 0.5;
        let d = (b - a) / s;
        let n = Vec2::new(d.y, -d.x); // outward normal (d rotated −90°)
        let op = m + n * (s / (2.0 * TAN36));
        let rel = b - op;
        let c = op + rel.rotated(deg(-72.0));
        let dd = op + rel.rotated(deg(-144.0));
        let ee = op + rel.rotated(deg(-216.0));
        for (p, q) in [(a, b), (b, c), (c, dd), (dd, ee), (ee, a)] {
            out.push(Wall { a: p, b: q });
        }
    }
    out
}

/// The (10, 2) monster ornament (50 walls): the `Monster104`
/// `{10/4}` figure chords ([`dec10::figure4`], 10 per placement) at
/// the five rhomb centers, the decagon inflated to apothem = e/2
/// (the 22e contact-circle convention, design §4.4), contact 0
/// along +u_k (decision (c)).
pub fn aa_monster_walls(tiles: &[Tile]) -> Vec<Wall> {
    let (o, e) = rosette_frame(tiles);
    let base = decagon_contacts(e * 0.5);
    let mut out = Vec::with_capacity(50);
    for k in 0..5 {
        let c = center(k, o, e);
        let ang = deg(18.0 + 72.0 * k as f64);
        for &(i, j) in &dec10::figure4() {
            out.push(Wall {
                a: c + base[i].rotated(ang),
                b: c + base[j].rotated(ang),
            });
        }
    }
    out
}

/// The Aa motif layer: rosette, guides, pentacle-ring, monster —
/// fixed emission order, 110 raw walls, pure in the tile list
/// (permutation-invariant as a full `Vec`; the engine's `SegKey`
/// dedup collapses any re-emissions).
pub fn aa_extra_walls(tiles: &[Tile]) -> Vec<Wall> {
    let mut out = aa_rosette_walls(tiles);
    out.extend(aa_guide_walls(tiles));
    out.extend(aa_pentacle_ring_walls(tiles));
    out.extend(aa_monster_walls(tiles));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use tess_core::geometry::Polygon;

    /// φ = (1 + √5)/2.
    const PHI: f64 = 1.618_033_988_749_894_9;
    /// 72° in radians — the C5 step (2π/5).
    const STEP: f64 = 1.256_637_061_435_917_3;

    /// The point-in-rhomb-k LHS: |dot(P−C_k, u_k)|/H +
    /// |dot(P−C_k, v_k)|/S (≤ 1 inside).
    fn in_rhomb_lhs(p: Vec2, k: usize, o: Vec2, e: f64) -> f64 {
        let (h, s) = (e * COS18, e * SIN18);
        let u = axis(k);
        let v = u.rotated(std::f64::consts::FRAC_PI_2);
        let rel = p - center(k, o, e);
        rel.dot(u).abs() / h + rel.dot(v).abs() / s
    }

    fn key(p: Vec2) -> (i64, i64) {
        ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64)
    }

    /// Endpoint-canonical wall key on the 1e-6 grid (SegKey idiom).
    fn wkey(w: &Wall) -> ((i64, i64), (i64, i64)) {
        let (ka, kb) = (key(w.a), key(w.b));
        if ka <= kb { (ka, kb) } else { (kb, ka) }
    }

    fn square() -> Tile {
        Tile { family: tess_core::tiling::FamilyTag::None, reflected: false,
            proto: 0,
            seed: 0,
            level: 0,
            poly: Polygon::from_slice(&[
                Vec2::new(0.0, 0.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(1.0, 1.0),
                Vec2::new(0.0, 1.0),
            ]),
        }
    }

    /// The frame measures the edge and centers on the vertex bbox:
    /// the unit square has e = 1 and O = (0.5, 0.5); a shifted patch
    /// moves O with it (`--center` robustness, decision (a)).
    #[test]
    fn rosette_frame_measures_and_centers() {
        let ts = [square()];
        let (o, e) = rosette_frame(&ts);
        assert!((e - 1.0).abs() < 1e-12, "edge {e}");
        assert!((o.x - 0.5).abs() < 1e-12 && (o.y - 0.5).abs() < 1e-12, "{o:?}");
        let shifted = [Tile {
            poly: Polygon::from_slice(&[
                Vec2::new(10.0, -4.0),
                Vec2::new(11.0, -4.0),
                Vec2::new(11.0, -3.0),
                Vec2::new(10.0, -3.0),
            ]),
            ..square()
        }];
        let (o2, e2) = rosette_frame(&shifted);
        assert!((e2 - 1.0).abs() < 1e-12);
        assert!((o2.x - 10.5).abs() < 1e-12 && (o2.y - (-3.5)).abs() < 1e-12, "{o2:?}");
    }

    /// The five rhombs: 20 walls, all edge e; per rhomb the sorted
    /// pairwise distances are [2S, e, e, e, e, 2H] — diagonal ratio
    /// 2H/2S = cot18°.
    #[test]
    fn rosette_rhombi_edge_and_diagonal() {
        let ts = [square()];
        let (o, e) = rosette_frame(&ts);
        let raw = aa_rosette_walls(&ts);
        assert_eq!(raw.len(), 20);
        for w in &raw {
            assert!(((w.b - w.a).length() - e).abs() < 1e-12, "edge {}", (w.b - w.a).length());
        }
        // Group the four walls of each rhomb and check its geometry.
        let mut comps: Vec<Vec<Wall>> = Vec::new();
        for w in &raw {
            let mut placed = false;
            for comp in &mut comps {
                if comp.iter().any(|x| {
                    key(x.a) == key(w.a) || key(x.a) == key(w.b)
                        || key(x.b) == key(w.a) || key(x.b) == key(w.b)
                }) {
                    comp.push(*w);
                    placed = true;
                    break;
                }
            }
            if !placed {
                comps.push(vec![*w]);
            }
        }
        assert_eq!(comps.len(), 5, "5 connected rhomb cycles");
        for comp in &comps {
            assert_eq!(comp.len(), 4, "4 walls per rhomb");
            let mut vs: Vec<Vec2> = Vec::new();
            for w in comp.iter() {
                for p in [w.a, w.b] {
                    if !vs.iter().any(|q| q.x == p.x && q.y == p.y) {
                        vs.push(p);
                    }
                }
            }
            assert_eq!(vs.len(), 4, "4 distinct rhomb vertices");
            let mut d = Vec::new();
            for i in 0..4 {
                for j in (i + 1)..4 {
                    d.push((vs[j] - vs[i]).length());
                }
            }
            d.sort_by(|x, y| x.partial_cmp(y).unwrap());
            let (h, s) = (e * COS18, e * SIN18);
            assert!((d[0] - 2.0 * s).abs() < 1e-12, "short diag {}", d[0]);
            for x in d[1..5].iter() {
                assert!((x - e).abs() < 1e-12, "edge {x}");
            }
            assert!((d[5] - 2.0 * h).abs() < 1e-12, "long diag {}", d[5]);
            assert!((d[5] / d[0] - COS18 / SIN18).abs() < 1e-12, "cot18 ratio");
        }
        // O strictly inside every rhomb (the five-overlap core).
        for k in 0..5 {
            assert!(in_rhomb_lhs(o, k, o, e) < 1.0 - 1e-9, "O not in rhomb {k}");
        }
    }

    /// C5: rotating the full 110-wall set by 72° about O permutes it
    /// (endpoint-canonical 1e-6 keys). By construction — the test
    /// catches axis/sign errors in the five-fold replication; it is
    /// NOT figure-measured evidence (spike rec. 7).
    #[test]
    fn c5_set_equality_under_72_rotation() {
        let ts = [square()];
        let (o, _) = rosette_frame(&ts);
        let raw = aa_extra_walls(&ts);
        assert_eq!(raw.len(), 110);
        let base: BTreeSet<((i64, i64), (i64, i64))> = raw.iter().map(wkey).collect();
        let rotated: BTreeSet<((i64, i64), (i64, i64))> = raw
            .iter()
            .map(|w| {
                let a = o + (w.a - o).rotated(STEP);
                let b = o + (w.b - o).rotated(STEP);
                wkey(&Wall { a, b })
            })
            .collect();
        assert_eq!(base, rotated, "the Aa wall set is not 72°-invariant about O");
    }

    /// The ten guides: five full long diagonals (length 2H, through
    /// O) and five one-sided (length ρ+H, from O); direction classes
    /// mod 180° are {18°+72°k} and {36°k}.
    #[test]
    fn guide_census_lengths_and_classes() {
        let ts = [square()];
        let (o, e) = rosette_frame(&ts);
        let raw = aa_guide_walls(&ts);
        assert_eq!(raw.len(), 10);
        let (h, rho) = (e * COS18, AA_CENTER_OFFSET * e);
        for w in raw.iter().take(5) {
            assert!(((w.b - w.a).length() - 2.0 * h).abs() < 1e-12, "odd guide length");
            // The line through w passes O.
            let d = w.b - w.a;
            let t = (o - w.a).dot(d) / d.dot(d);
            let p = w.a + d * t;
            assert!((p - o).length() < 1e-12, "odd guide not through O");
        }
        for w in raw.iter().skip(5) {
            assert!(((w.b - w.a).length() - (rho + h)).abs() < 1e-12, "even guide reach");
            assert!((w.a - o).length() < 1e-12, "even guide must start at O");
        }
        let mut odd = Vec::new();
        let mut even = Vec::new();
        for w in raw.iter().take(5) {
            let d = w.b - w.a;
            let mut th = d.y.atan2(d.x) % (std::f64::consts::PI);
            if th < 0.0 {
                th += std::f64::consts::PI;
            }
            odd.push(th);
        }
        for w in raw.iter().skip(5) {
            let d = w.b - w.a;
            let mut th = d.y.atan2(d.x) % (std::f64::consts::PI);
            if th < 0.0 {
                th += std::f64::consts::PI;
            }
            even.push(th);
        }
        for k in 0..5 {
            let wo = deg(18.0 + 72.0 * k as f64) % std::f64::consts::PI;
            let we = deg(36.0 * k as f64) % std::f64::consts::PI;
            assert!(
                odd.iter().any(|x| (x - wo).abs() < 1e-12),
                "odd class {wo} missing: {odd:?}"
            );
            assert!(
                even.iter().any(|x| (x - we).abs() < 1e-12),
                "even class {we} missing: {even:?}"
            );
        }
    }

    /// The pentacle-ring analyticity: 30 walls; the five {5/2} chords
    /// have length φs; the 25 ring-pentagon walls have length s; the
    /// tips sit at R and the ring far vertices at φ²R.
    #[test]
    fn pentacle_chord_and_ring_analyticity() {
        let ts = [square()];
        let (o, e) = rosette_frame(&ts);
        let raw = aa_pentacle_ring_walls(&ts);
        assert_eq!(raw.len(), 30);
        let s = e * AA_PENTACLE_EDGE_RATIO;
        let r = s / (2.0 * SIN36);
        for w in raw.iter().take(5) {
            assert!(((w.b - w.a).length() - PHI * s).abs() < 1e-12, "star chord");
            for p in [w.a, w.b] {
                assert!(((p - o).length() - r).abs() < 1e-12, "tip radius");
            }
        }
        for w in raw.iter().skip(5) {
            assert!(((w.b - w.a).length() - s).abs() < 1e-12, "ring edge");
        }
        // Far vertices (two per ring pentagon are at mid-radius; the
        // far one, 144° from the base, is at φ²R): check every ring
        // pentagon's D vertex.
        let s_ = s;
        let tips: Vec<Vec2> = (0..5)
            .map(|i| {
                let th = deg(18.0 + 72.0 * i as f64);
                o + Vec2::new(th.cos(), th.sin()) * r
            })
            .collect();
        for i in 0..5 {
            let (a, b) = (tips[i], tips[(i + 1) % 5]);
            let m = (a + b) * 0.5;
            let d = (b - a) / s_;
            let n = Vec2::new(d.y, -d.x);
            let op = m + n * (s_ / (2.0 * TAN36));
            let rel = b - op;
            let dd = op + rel.rotated(deg(-144.0));
            assert!(((dd - o).length() - PHI * PHI * r).abs() < 1e-12, "far vertex");
        }
    }

    /// The monster ornament: 50 chords, each e·cos18° (contacts 144°
    /// apart on the apothem-e/2 circle), every endpoint on the
    /// apothem-e/2 contact circle about one of the five centers.
    #[test]
    fn monster_chords_on_the_contact_circle() {
        let ts = [square()];
        let (o, e) = rosette_frame(&ts);
        let raw = aa_monster_walls(&ts);
        assert_eq!(raw.len(), 50);
        let want = e * COS18; // 2·(e/2)·sin72°
        let cs: Vec<Vec2> = (0..5).map(|k| center(k, o, e)).collect();
        for w in &raw {
            assert!(((w.b - w.a).length() - want).abs() < 1e-12, "chord length");
            for p in [w.a, w.b] {
                assert!(
                    cs.iter().any(|c| ((p - *c).length() - e * 0.5).abs() < 1e-9),
                    "chord endpoint off the contact circle: {p:?}"
                );
            }
        }
    }

    /// Purity: repeated calls are bit-identical.
    #[test]
    fn emitters_are_pure() {
        let ts = [square()];
        let a = aa_extra_walls(&ts);
        let b = aa_extra_walls(&ts);
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert!(x.a.x == y.a.x && x.a.y == y.a.y && x.b.x == y.b.x && x.b.y == y.b.y);
        }
    }

    /// Permutation invariance, full `Vec` (stronger than the 22e
    /// multiset pin): the emitters are aggregates over the tile list
    /// (bbox center, max edge), so any tile permutation — reversal or
    /// rotation — gives bit-identical output.
    #[test]
    fn emission_is_permutation_invariant() {
        let shifted = Tile {
            poly: Polygon::from_slice(&[
                Vec2::new(2.0, 0.0),
                Vec2::new(3.0, 0.0),
                Vec2::new(3.0, 1.0),
                Vec2::new(2.0, 1.0),
            ]),
            ..square()
        };
        let ts = [square(), shifted];
        let base = aa_extra_walls(&ts);
        let mut rev = ts.to_vec();
        rev.reverse();
        assert_eq!(base, aa_extra_walls(&rev), "reversal moved the Vec");
        let mut rot = ts.to_vec();
        rot.rotate_left(1);
        assert_eq!(base, aa_extra_walls(&rot), "rotation moved the Vec");
    }

    /// Scale covariance: on a patch at edge e the rosette edges are
    /// e, the star chords φs, the ring edges s, the monster chords
    /// e·cos18°, and the guide lengths 2H / ρ+H.
    #[test]
    fn emitters_scale_with_the_substrate_edge() {
        let e = 0.630_5;
        let ts = [Tile {
            poly: Polygon::from_slice(&[
                Vec2::new(0.0, 0.0),
                Vec2::new(e, 0.0),
                Vec2::new(e, e),
                Vec2::new(0.0, e),
            ]),
            ..square()
        }];
        for w in aa_rosette_walls(&ts) {
            assert!(((w.b - w.a).length() - e).abs() < 1e-12);
        }
        let s = e * AA_PENTACLE_EDGE_RATIO;
        for w in aa_pentacle_ring_walls(&ts).iter().take(5) {
            assert!(((w.b - w.a).length() - PHI * s).abs() < 1e-12);
        }
        for w in aa_monster_walls(&ts) {
            assert!(((w.b - w.a).length() - e * COS18).abs() < 1e-12);
        }
        let (h, rho) = (e * COS18, AA_CENTER_OFFSET * e);
        let g = aa_guide_walls(&ts);
        for w in g.iter().take(5) {
            assert!(((w.b - w.a).length() - 2.0 * h).abs() < 1e-12);
        }
        for w in g.iter().skip(5) {
            assert!(((w.b - w.a).length() - (rho + h)).abs() < 1e-12);
        }
    }
}
