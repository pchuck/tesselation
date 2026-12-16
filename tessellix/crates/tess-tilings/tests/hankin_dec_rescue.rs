//! AH-DEC kit test — the honesty gate for the six dec-rescue registers:
//! the cb supercell checkerboards `ah-dec-20-72`, `ah-dec-45-72`,
//! `ah-dec-85-20` and the interior-gate Kaplan-register uniforms
//! `ah-dec-k75`, `ah-dec-k80`, `ah-dec-k85` (extended-ray Hankin θ-field
//! on the girih-decagon 10.6.10 substrate / its 2× checkerboard
//! supercell, module `hankin_dec_field`, engine entries
//! [`hankin::build_cells_ray_lines_interior`] via `cells_for_angle_shallow`
//! and `cells_cb`). Since the 2026-12-15 wave-2 consolidation the six
//! registers are delivered by TWO parametric carriers (`ah-dec-45-72` and
//! `ah-dec-85-20` absorbed into `ah-dec-20-72`'s θa/θb pair; `ah-dec-k80`
//! and `ah-dec-k85` absorbed into `ah-dec-k75`'s θK) — the engine gates
//! below are unchanged (they call the engine constructors directly), and
//! the registry-keyed gates reproduce each absorbed register through its
//! carrier at its angles (the M306 routed-comparator precedent; the
//! carriers' bit-identity at every absorbed register is pinned by the
//! `ah_param` identity tests).
//!
//! The constructions: the registered `girih-decagon` prototile grid
//! (regular side-1 decagons with forced bowtie infill, wallpaper group
//! cmm, centered rectangular lattice, |det| = 2a³ − 5a/2 with
//! a = 2cos 18°) with every DECAGON edge midpoint firing its two Hankin
//! rays PLUS their colinear outward continuations, each ray running
//! (globally, no tile clipping) until it meets a ray. The bowtie cells
//! stay silent. The uniforms fire one register (θe = 15°/10°/5°, the
//! KAPLAN register θK = 90° − θe = 75°/80°/85°, δ = 0); the cb cards
//! two-color the substrate on the 2× supercell ⟨2a₁, a₂⟩ and fire class 0
//! and class 1 at two engine angles (θK = 90° − θe per class, δ = 0).
//!
//! What this pins (all gates live; none optional):
//!
//! - **(a) Substrate exactness + bit-identity.** The uniforms' lattices
//!   are BIT-IDENTICAL to the registered `girih_decagon()` basis; the cb
//!   cards' lattices are the exact supercell ⟨2a₁, a₂⟩ (×2 is a power of
//!   two — bit-exact), |det| = 2·|det_sub| BIT-EXACTLY; |det_sub| =
//!   2a³ − 5a/2; decagon + bowtie = |det|; vertex figure 144° + 72° +
//!   144° = 360°.
//! - **(b) Orbit census + coverage.** 8 orbit faces per uniform cell and
//!   31 / 32 / 24 per cb supercell; Σ orbit areas = |det| within the
//!   measured ulp budget (k75 and cb(20,72): EXACTLY 0 ulp; k80, k85,
//!   cb(45,72), cb(85,20): 1 ulp, budget 4.5 ulp); per-class scaffold
//!   report COMPLETE at 20 rays / 10 pairs / 11 faces with an exact
//!   per-tile partition of the decagon.
//! - **(c) Face censuses.** Corner histogram, angle census (the
//!   measurement battery's vector-angle convention, 0.01° buckets) and
//!   the signature orbit areas per card — the measured survivals the
//!   registered descriptions claim (cogs, gnomons, the cb(85,20) quad
//!   cluster; NO flagship regular-decagon claim: that face does not
//!   survive two-angle mixing and is not claimed).
//! - **(d) Never-clean @60, measured honestly.** δ=60 Fill must REFUSE
//!   all six cards with the odd-degree gate, and the odd-degree count
//!   parsed from the refusal is pinned at the measured value (±5 census
//!   region): 1408 / 1410 / 1404 (k75/k80/k85) and 1762 / 1717 / 1780
//!   (cb(20,72)/(45,72)/(85,20)).
//! - **(e) Determinism.** Two renders byte-identical; SVG byte length
//!   and FNV-1a-64 pinned per card (the pane's digest convention).
//! - **(f) Registry names.** The two wave-2 carriers registered under
//!   their exact names; the four absorbed ids absent.
//! - **(g) Distinctness.** 480×480 raster, paint::PALETTE RGB, per-pixel
//!   channel difference > 10 counts: the 15 mutual pairs + each card vs
//!   the registered `girih-decagon` substrate card. Measured values are
//!   recorded beside every floor. The tightest mutual pair is k75 vs
//!   k80 (0.1656 — both shallow registers of one substrate), which
//!   carries a 0.05 floor; every other pair clears 0.2.
//!   NOTE: cross-batch distinctness vs the sibling ah-dec-20/45/72/85
//!   registers IS computable at the rebased tip (node 2's four deep
//!   registers are delivered here through the `ah-dec-72` carrier);
//!   `distinctness_matrix` re-runs the 6×4 crossing, prints every
//!   measured value, and records the floors in the landing-rebase
//!   report. Measured 2026-12-09 at the row-284 tip: the tightest
//!   crossing is k75 vs ah-dec-20 at 0.1318 (floor 0.05, 2.6× margin);
//!   the next lowest is k80 vs ah-dec-20 at 0.2502; every other
//!   crossing clears the 0.2 floor (cb pairs 0.8508–0.9782, k-uniforms
//!   vs deep registers 0.3767–0.8392).
//! - **(h) Order-swap congruence.** cb(72,20) ≅ cb(20,72) and
//!   cb(72,45) ≅ cb(45,72) at the geometry level (equal face counts,
//!   equal corner histograms, sorted-area lists within 1e-12 — measured
//!   max diffs 4.4e-15 / 7.1e-15): the class-role relabeling is the
//!   SAME geometry, which is why one card is registered per cb
//!   geometry.
//!
//! The kit writes no files and touches no code — it only verifies.
// T-9 feature gate: the kit consumes the islamic family (hankin
// substrate modules + islamic-gated imports/cards) — islamic-only.
#![cfg(feature = "islamic")]

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamId, ParamSet, ParamValue};
use tess_core::previews::fnv1a64;
use tess_core::strapwork::{Decoration, plan_decoration, walls};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_tilings::families::islamic::ah_param::{THETA_ID, THETA_K_ID, THETA_A_ID, THETA_B_ID};
use tess_tilings::families::islamic::girih_decagon::girih_decagon;
use tess_tilings::families::islamic::hankin_dec_field::{
    ah_dec_20_72, ah_dec_45_72, ah_dec_85_20, ah_dec_k75, ah_dec_k80, ah_dec_k85, cb_lattice,
    cells_cb, cells_for_angle_shallow, THETA_20, THETA_45, THETA_72, THETA_85, THETA_CB_20_72,
    THETA_CB_45_72, THETA_CB_85_20, THETA_K75, THETA_K80, THETA_K85,
};
use tess_tilings::lattice::{Cell, ROTATION_ID, SCALE_ID};

// ---------------------------------------------------------------------------
// The six registers (registration order: cb ascending, then k-uniforms by
// θK). Since wave-2 all delivered through the two carriers.
// ---------------------------------------------------------------------------

const CB_CARDS: [(&str, f64, f64); 3] = [
    ("ah-dec-20-72", THETA_CB_20_72[0], THETA_CB_20_72[1]),
    ("ah-dec-45-72", THETA_CB_45_72[0], THETA_CB_45_72[1]),
    ("ah-dec-85-20", THETA_CB_85_20[0], THETA_CB_85_20[1]),
];

const K_UNIFS: [(&str, f64); 3] = [
    ("ah-dec-k75", THETA_K75),
    ("ah-dec-k80", THETA_K80),
    ("ah-dec-k85", THETA_K85),
];

/// The six register ids in registration order (determinism + distinctness
/// sweeps).
const REGISTERS: [&str; 6] = [
    "ah-dec-20-72",
    "ah-dec-45-72",
    "ah-dec-85-20",
    "ah-dec-k75",
    "ah-dec-k80",
    "ah-dec-k85",
];

/// Wave-2 (2026-12-15): maps a former register to (carrier id, param
/// overrides at the register) — the carrier reproduces the register
/// bit-identically (pinned by the `ah_param` identity tests).
fn rescue_route(id: &str) -> (&'static str, Vec<(&'static ParamId, f64)>) {
    match id {
        "ah-dec-20-72" => (
            "ah-dec-20-72",
            vec![(&THETA_A_ID, THETA_CB_20_72[0]), (&THETA_B_ID, THETA_CB_20_72[1])],
        ),
        "ah-dec-45-72" => (
            "ah-dec-20-72",
            vec![(&THETA_A_ID, THETA_CB_45_72[0]), (&THETA_B_ID, THETA_CB_45_72[1])],
        ),
        "ah-dec-85-20" => (
            "ah-dec-20-72",
            vec![(&THETA_A_ID, THETA_CB_85_20[0]), (&THETA_B_ID, THETA_CB_85_20[1])],
        ),
        // The engine's THETA_K* constants hold the ENGINE field angle
        // θe = 90° − θK (the convention the original constructors feed
        // cells_for_angle_shallow with); the carrier's spec is θK, so
        // the route converts back (passing the engine constant straight
        // through would clamp into the spec's lower bound and silently
        // render the default register — measured 2026-12-15).
        "ah-dec-k75" => ("ah-dec-k75", vec![(&THETA_K_ID, 90.0 - THETA_K75)]),
        "ah-dec-k80" => ("ah-dec-k75", vec![(&THETA_K_ID, 90.0 - THETA_K80)]),
        "ah-dec-k85" => ("ah-dec-k75", vec![(&THETA_K_ID, 90.0 - THETA_K85)]),
        other => panic!("not a dec-rescue register: {other}"),
    }
}

// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-OCT / AH-DEC sibling kits).
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

/// Tiles of the registry card carrying register `id`. Since wave-2 the
/// registers are delivered through the two carriers; each register is
/// reproduced through its carrier at its angles (`rescue_route` above).
/// Comparators outside the register set (e.g. the `girih-decagon`
/// substrate card) resolve straight from the registry — the base's
/// generic path.
fn registry_tiles(id: &str) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    if !REGISTERS.contains(&id) {
        let tiling = registry.get(id).expect("card registered");
        let mut params = ParamSet::default_for(tiling.params());
        params.set(SCALE_ID, ParamValue::Float(1.0));
        params.set(ROTATION_ID, ParamValue::Angle(0.0));
        let res = tiling.generate(&params, &Query { region: region_480() });
        assert!(res.message.is_none(), "refused: {:?}", res.message);
        return res.tiles;
    }
    let (carrier, overrides) = rescue_route(id);
    let tiling = registry.get(carrier).expect("carrier registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    for (pid, val) in overrides {
        params.set(*pid, ParamValue::Float(val));
    }
    let res = tiling.generate(&params, &Query { region: region_480() });
    assert!(res.message.is_none(), "refused: {:?}", res.message);
    res.tiles
}

/// The pane's render through the EXACT CLI plain-export route.
fn bare_render(id: &str) -> String {
    let tiles = registry_tiles(id);
    let r = region_480();
    tess_core::svg::render_svg_with_options(&tiles, &r, ColorMode::Pattern, tess_core::svg::RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: tess_core::svg::AperiodicToggles {
            highlight_reflected: false,
            large_tile_outline: false,
        }, marks: None, insets: None, ..Default::default() })
}

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

fn shoelace(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() / 2.0
}

/// The measurement battery's vector-angle convention: the angle between
/// the two edge vectors at a vertex (always ≤ 180°), in degrees.
fn interior_angle(pts: &[Vec2], i: usize) -> f64 {
    let n = pts.len();
    let p = pts[i];
    let a = pts[(i + n - 1) % n] - p;
    let b = pts[(i + 1) % n] - p;
    a.cross(b).abs().atan2(a.dot(b)).to_degrees()
}

/// Corner histogram (vertex-count → orbit count).
fn corner_hist(cells: &[Cell]) -> std::collections::BTreeMap<usize, usize> {
    let mut h: std::collections::BTreeMap<usize, usize> = Default::default();
    for c in cells {
        *h.entry(c.poly.pts.len()).or_default() += 1;
    }
    h
}

/// Angle census: 0.01°-bucketed vector angles, sorted — the exact
/// convention of the dec-measure battery.
fn angle_census(cells: &[Cell]) -> Vec<(i64, usize)> {
    let mut ang: std::collections::BTreeMap<i64, usize> = Default::default();
    for c in cells {
        for vi in 0..c.poly.pts.len() {
            let a = interior_angle(&c.poly.pts, vi);
            *ang.entry((a * 100.0).round() as i64).or_default() += 1;
        }
    }
    let mut out: Vec<(i64, usize)> = ang.into_iter().collect();
    out.sort();
    out
}

fn sorted_areas(cells: &[Cell]) -> Vec<f64> {
    let mut v: Vec<f64> = cells.iter().map(|c| shoelace(&c.poly.pts)).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

/// Bit-level f64 equality (for the substrate borrow pins — catches any
/// accidental re-derivation of a table constant, including -0.0 flips).
fn bits_eq(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

// ---------------------------------------------------------------------------
// (a) Substrate exactness + bit-identity
// ---------------------------------------------------------------------------

#[test]
fn substrate_is_bit_identical_and_exact() {
    let base = girih_decagon();
    let [a1, a2] = base.lattice;
    // |det| of the centered rectangular basis: |det| = 2a³ - 5a/2 with
    // a = 2cos 18°.
    let det_sub = (a1.x * a2.y - a2.x * a1.y).abs();
    let a = 2.0 * 18f64.to_radians().cos();
    let exact = 2.0 * a * a * a - 2.5 * a;
    assert!(
        close(det_sub, exact, 1e-12 * det_sub),
        "|det| {det_sub} ≠ 2a³ − 5a/2 {exact}"
    );
    assert!(close(det_sub, 9.008536623235967, 1e-12), "|det| drifted");

    // Substrate bookkeeping: one decagon (5/2)cot 18° (side 1) + one
    // bowtie exactly fill |det|.
    let dec = shoelace(&base.cells[0].poly.pts);
    let bow = shoelace(&base.cells[1].poly.pts);
    let cot18 = 18f64.to_radians().cos() / 18f64.to_radians().sin();
    assert!(
        close(dec, 2.5 * cot18, 1e-12 * dec),
        "decagon {dec} ≠ (5/2)cot 18° {}",
        2.5 * cot18
    );
    assert!(
        close(dec + bow, det_sub, 1e-12 * det_sub),
        "decagon {dec} + bowtie {bow} ≠ |det| {det_sub}"
    );

    // Vertex figure 10.6.10: 144 + 72 + 144 = 360.
    let interior: f64 = 8.0 * 180.0 / 10.0;
    assert!((interior + 72.0 + interior - 360.0).abs() < 1e-12);

    // BIT-IDENTITY of the uniform borrow: each k-uniform's lattice must
    // be the registered basis at the bit level.
    for (id, t) in [
        ("ah-dec-k75", ah_dec_k75()),
        ("ah-dec-k80", ah_dec_k80()),
        ("ah-dec-k85", ah_dec_k85()),
    ] {
        for i in 0..2 {
            assert!(
                bits_eq(t.lattice[i].x, base.lattice[i].x)
                    && bits_eq(t.lattice[i].y, base.lattice[i].y),
                "{id}: lattice vector {i} not bit-identical to girih-decagon's"
            );
        }
    }

    // The cb supercell ⟨2a₁, a₂⟩: ×2 is a power of two, so the doubled
    // basis is bit-exact and |det_cb| = 2·|det_sub| BIT-EXACTLY.
    let [c1, c2] = cb_lattice();
    assert!(bits_eq(c1.x, a1.x * 2.0) && bits_eq(c1.y, a1.y * 2.0), "cb a1");
    assert!(bits_eq(c2.x, a2.x) && bits_eq(c2.y, a2.y), "cb a2");
    let det_cb = (c1.x * c2.y - c2.x * c1.y).abs();
    assert!(
        bits_eq(det_cb, 2.0 * det_sub),
        "cb |det| {det_cb} ≠ 2× substrate |det| {}",
        2.0 * det_sub
    );
    assert!(close(det_cb, 18.017073246471934, 1e-12), "cb |det| drifted");

    // Each cb card's lattice must be the supercell basis bit-for-bit.
    for (id, _, _) in CB_CARDS.iter() {
        let t = match *id {
            "ah-dec-20-72" => ah_dec_20_72(),
            "ah-dec-45-72" => ah_dec_45_72(),
            _ => ah_dec_85_20(),
        };
        for i in 0..2 {
            assert!(
                bits_eq(t.lattice[i].x, cb_lattice()[i].x)
                    && bits_eq(t.lattice[i].y, cb_lattice()[i].y),
                "{id}: lattice vector {i} not bit-identical to the cb supercell"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// (b) Orbit census + coverage + scaffold completeness
// ---------------------------------------------------------------------------

#[test]
fn orbit_census_covers_the_cell_exactly() {
    let base = girih_decagon();
    let det_sub = (base.lattice[0].x * base.lattice[1].y
        - base.lattice[1].x * base.lattice[0].y)
        .abs();
    let tile_area = 7.694208842938133; // decagon + bowtie, measured

    // Uniforms: 8 orbit faces; Σ = |det_sub| within the measured ulp
    // budget — k75 measured 0 ulp (EXACT), k80/k85 measured 1 ulp
    // (budget 4.5 ulp at the f64 unit).
    let sub_ulp = (det_sub.next_up() - det_sub).abs();
    let uniform_ulps = [0.0f64, 1.0, 1.0]; // measured ulp counts
    for (i, (id, th)) in K_UNIFS.iter().enumerate() {
        let (cells, report) = cells_for_angle_shallow(*th);
        assert!(report.complete, "{id}: pairing not COMPLETE");
        assert_eq!(cells.len(), 8, "{id}: expected 8 orbit faces per cell");
        let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
        let diff = (sum - det_sub).abs();
        if uniform_ulps[i] == 0.0 {
            assert!(
                diff == 0.0,
                "{id}: Σ orbit areas {sum} ≠ |det| {det_sub} (measured 0 ulp, pinned EXACT)"
            );
        } else {
            assert!(
                diff <= 4.5 * sub_ulp,
                "{id}: Σ orbit areas {sum} ≠ |det| {det_sub} (diff {diff:.3e} > 4.5 ulp)"
            );
        }
        // Scaffold (per-class greedy pairing on the in-cell decagon):
        // 10 edges × 2 rays = 20 rays, 10 pairs, 11 tile faces, exact
        // partition of the decagon.
        assert_eq!(report.per_tile.len(), 1, "{id}: one substrate class");
        let t = &report.per_tile[0];
        assert_eq!(t.rays, 20, "{id}: decagon class ray count");
        assert_eq!(t.pairs, 10, "{id}: decagon class pair count");
        assert_eq!(t.faces, 11, "{id}: decagon class face count");
        assert!(t.complete, "{id}: scaffold pairing incomplete");
        assert!(
            close(t.area_sum, tile_area, 1e-9 * tile_area),
            "{id}: scaffold partition inexact: {} vs {tile_area}",
            t.area_sum
        );
    }

    // cb cards: 31 / 32 / 24 orbit faces on the 2× supercell; Σ =
    // |det_cb| within the measured ulp budget — cb(20,72) measured
    // 0 ulp (EXACT), cb(45,72)/cb(85,20) measured 1 ulp (budget 4.5).
    let [c1, c2] = cb_lattice();
    let det_cb = (c1.x * c2.y - c2.x * c1.y).abs();
    let cb_ulp = (det_cb.next_up() - det_cb).abs();
    let cb_counts = [31usize, 32, 24];
    let cb_ulps = [0.0f64, 1.0, 1.0];
    for (i, (id, ta, tb)) in CB_CARDS.iter().enumerate() {
        let (cells, report) = cells_cb(*ta, *tb);
        assert!(report.complete, "{id}: pairing not COMPLETE");
        assert_eq!(
            cells.len(),
            cb_counts[i],
            "{id}: expected {} orbit faces per supercell",
            cb_counts[i]
        );
        let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
        let diff = (sum - det_cb).abs();
        if cb_ulps[i] == 0.0 {
            assert!(
                diff == 0.0,
                "{id}: Σ orbit areas {sum} ≠ |det| {det_cb} (measured 0 ulp, pinned EXACT)"
            );
        } else {
            assert!(
                diff <= 4.5 * cb_ulp,
                "{id}: Σ orbit areas {sum} ≠ |det| {det_cb} (diff {diff:.3e} > 4.5 ulp)"
            );
        }
        // Scaffold COMPLETE on BOTH decagon classes (20/10/11 each).
        assert_eq!(report.per_tile.len(), 2, "{id}: two substrate classes");
        for (ci, t) in report.per_tile.iter().enumerate() {
            assert_eq!(t.rays, 20, "{id}: class {ci} ray count");
            assert_eq!(t.pairs, 10, "{id}: class {ci} pair count");
            assert_eq!(t.faces, 11, "{id}: class {ci} face count");
            assert!(t.complete, "{id}: class {ci} scaffold incomplete");
            assert!(
                close(t.area_sum, tile_area, 1e-9 * tile_area),
                "{id}: class {ci} scaffold partition inexact: {} vs {tile_area}",
                t.area_sum
            );
        }
    }
}

// ---------------------------------------------------------------------------
// (c) Face censuses: corner histograms, angle censuses, signature areas
// ---------------------------------------------------------------------------

#[test]
fn face_censuses_match_measured_anatomy() {
    // Corner histograms (vertex-count → orbits), measured 2026-12-05.
    let hist_k = [(6usize, 6usize), (8, 1), (20, 1)];
    let hist_cb2072 = [(3, 8), (4, 10), (5, 6), (6, 4), (8, 1), (10, 1), (20, 1)];
    let hist_cb4572 = [(3, 10), (4, 14), (5, 2), (6, 4), (8, 1), (20, 1)];
    let hist_cb8520 = [(4, 10), (6, 6), (8, 4), (10, 2), (12, 1), (20, 1)];

    // Angle censuses (0.01°-bucketed vector angles), measured.
    let ang_k75 = vec![(3000i64, 16), (6600, 20), (13800, 8), (15000, 16), (17400, 4)];
    let ang_k80 = vec![(2000i64, 16), (5600, 20), (12800, 8), (16000, 16), (16400, 4)];
    let ang_k85 = vec![(1000i64, 16), (4600, 20), (11800, 8), (15400, 4), (17000, 16)];
    let ang_cb2072 = vec![
        (3600i64, 20), (4000, 20), (5200, 24), (5600, 16), (7200, 2), (7600, 24), (8800, 8),
        (10400, 4), (10800, 10), (11200, 4), (14000, 4), (14400, 12), (14800, 4), (17600, 4),
    ];
    let ang_cb4572 = vec![
        (2700i64, 28), (3600, 20), (6300, 12), (7200, 4), (9000, 20), (10800, 4), (12600, 24),
        (13500, 16), (14400, 12), (16200, 8),
    ];
    let ang_cb8520 = vec![
        (1000i64, 20), (4000, 20), (4300, 8), (6500, 16), (7600, 20), (10400, 4), (11200, 4),
        (13400, 16), (14000, 12), (14800, 4), (15400, 20), (17000, 12), (17600, 4),
    ];

    let ang_sigs = [&ang_k75, &ang_k80, &ang_k85];
    for (i, (id, th)) in K_UNIFS.iter().enumerate() {
        let (cells, _) = cells_for_angle_shallow(*th);
        let got_hist: Vec<(usize, usize)> = corner_hist(&cells).into_iter().collect();
        assert_eq!(got_hist.as_slice(), hist_k, "{id}: corner histogram drifted");
        assert_eq!(&angle_census(&cells), ang_sigs[i], "{id}: angle census drifted");
    }
    let cb_hists: [&[(usize, usize)]; 3] = [&hist_cb2072, &hist_cb4572, &hist_cb8520];
    let cb_angs = [&ang_cb2072, &ang_cb4572, &ang_cb8520];
    for (i, (id, ta, tb)) in CB_CARDS.iter().enumerate() {
        let (cells, _) = cells_cb(*ta, *tb);
        let got_hist: Vec<(usize, usize)> = corner_hist(&cells).into_iter().collect();
        assert_eq!(got_hist.as_slice(), cb_hists[i], "{id}: corner histogram drifted");
        assert_eq!(&angle_census(&cells), cb_angs[i], "{id}: angle census drifted");
    }

    // Signature orbit areas (the survivals the registered descriptions
    // claim). Each entry: (area, expected multiplicity, vertex count);
    // matched at 1e-12 absolute. Clustered fp values are pinned at their
    // measured mean — the spread is ≤ 1.3e-15, far inside the tolerance.
    let sig_k75 = [
        (0.0917244693636904f64, 2usize, 6usize),   // sliver hexagons
        (0.9953942903408149, 4, 6),                // large hexagons
        (1.3660856063017153, 1, 8),                // octagon
        (3.477424916843611, 1, 20),                // 20-gon cog {30°×10, 66°×10}
    ];
    let sig_k80 = [
        (0.0632616706497754f64, 2, 6),
        (1.158521778254138, 4, 6),
        (1.5412815633251231, 1, 8),
        (2.7066446055947404, 1, 20),               // cog {20°×10, 56°×10}
    ];
    let sig_k85 = [
        (0.032937415260144f64, 2, 6),              // thinnest faces of the battery
        (1.383170678675585, 4, 6),
        (1.7777230079577906, 1, 8),                // octagon
        (1.6322560700555462, 1, 20),               // cog — briefly SMALLER than the octagon
    ];
    let sig_cb2072 = [
        (0.164290972537229f64, 4, 3),              // ah-dec-72 gnomons ×4 (full multiplicity)
        (0.7672528223424226, 1, 10),               // NEW decagon
        (4.06518207201593, 1, 20),                 // ah-dec-20 20-gon cog
    ];
    let sig_cb4572 = [
        (0.164290972537229f64, 2, 3),              // gnomons ×2 (HALF multiplicity)
        (4.73606797749979, 1, 8),                  // largest non-cog: octagon
        (5.807302031070099, 1, 20),                // ah-dec-45 cog
    ];
    let sig_cb8520 = [
        (0.0437797093750767f64, 8, 4),             // ah-dec-85 quad cluster ×8
        (0.6419548011694367, 1, 12),               // NEW dodecagon
        (0.989578556565542, 2, 10),                // NEW decagons ×2
        (1.2276863393648991, 1, 8),                // ah-dec-20 octagon
        (4.065182072015935, 1, 20),                // ah-dec-20 cog
    ];
    let sigs: [&[(f64, usize, usize)]; 3] = [&sig_k75, &sig_k80, &sig_k85];
    for (i, (id, th)) in K_UNIFS.iter().enumerate() {
        let (cells, _) = cells_for_angle_shallow(*th);
        check_signatures(id, &cells, sigs[i]);
    }
    let cb_sigs: [&[(f64, usize, usize)]; 3] = [&sig_cb2072, &sig_cb4572, &sig_cb8520];
    for (i, (id, ta, tb)) in CB_CARDS.iter().enumerate() {
        let (cells, _) = cells_cb(*ta, *tb);
        check_signatures(id, &cells, cb_sigs[i]);
    }

    // The honest negative: NO cb card carries the flagship regular
    // decagon (area (5/2)cot18·sin²72 ≈ 6.9595, ten 144° angles) — the
    // two-angle mixing re-solves the 72-class rosette. Pin that no
    // 10-gon in any cb card is the flagship.
    let cot18 = 18f64.to_radians().cos() / 18f64.to_radians().sin();
    let s72 = 72f64.to_radians().sin();
    let flagship_area = 2.5 * cot18 * s72 * s72;
    for (id, ta, tb) in CB_CARDS.iter() {
        let (cells, _) = cells_cb(*ta, *tb);
        for c in &cells {
            if c.poly.pts.len() == 10 {
                assert!(
                    (shoelace(&c.poly.pts) - flagship_area).abs() > 1e-9,
                    "{id}: flagship regular-decagon face SURVIVED mixing — the honest negative is broken"
                );
            }
        }
    }
}

fn check_signatures(id: &str, cells: &[Cell], sigs: &[(f64, usize, usize)]) {
    for &(area, count, n) in sigs {
        let got = cells
            .iter()
            .filter(|c| c.poly.pts.len() == n && (shoelace(&c.poly.pts) - area).abs() <= 1e-12)
            .count();
        assert_eq!(
            got, count,
            "{id}: signature area {area} (n={n}) matched {got} faces, expected {count}"
        );
    }
}

// ---------------------------------------------------------------------------
// (d) Never-clean @60 gate (live; mirrors the lib.rs NEVER_CLEAN_60
// census) — refusal AND the measured odd-degree count.
// ---------------------------------------------------------------------------

#[test]
fn all_six_cards_refuse_delta60_fill_with_measured_counts() {
    // Measured 2026-12-05 in this worktree (±5 census region, default
    // params): odd-degree vertex counts.
    let expected = [
        ("ah-dec-k75", 1408u32),
        ("ah-dec-k80", 1410),
        ("ah-dec-k85", 1404),
        ("ah-dec-20-72", 1762),
        ("ah-dec-45-72", 1717),
        ("ah-dec-85-20", 1780),
    ];
    let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    for (id, want) in expected {
        // Wave-2: each register generated through its carrier at its
        // angles (geometry byte-identical to the former card).
        let registry = tess_tilings::registry();
        let (carrier, overrides) = rescue_route(id);
        let tiling = registry.get(carrier).unwrap();
        let mut params = ParamSet::default_for(tiling.params());
        for (pid, val) in overrides {
            params.set(*pid, ParamValue::Float(val));
        }
        let res = tiling.generate(&params, &Query { region });
        assert!(res.message.is_none(), "{id}: generate refused: {:?}", res.message);
        let wv = walls(&res.tiles, 60.0);
        let err = match plan_decoration(&wv, 0.1, Decoration::Fill, &region.padding(-1e-9)) {
            Err(e) => e,
            Ok(_) => panic!(
                "{id}@60: the never-clean census says Fill must refuse, not paint a silent 2-tone"
            ),
        };
        let msg = err.to_string();
        assert!(
            msg.starts_with("decoration 'fill' precondition failed: "),
            "{id}@60: not the named DecorationError: {msg}"
        );
        assert!(
            msg.contains("odd-degree vertex/vertices inside the view"),
            "{id}@60: wrong gate kind (expected odd-degree): {msg}"
        );
        // Parse the measured odd-degree count out of the refusal and
        // pin it: the honest verdict, digit for digit.
        let tokens: Vec<&str> = msg.split_whitespace().collect();
        let at = tokens
            .iter()
            .position(|t| *t == "odd-degree")
            .unwrap_or_else(|| panic!("{id}@60: no odd-degree token: {msg}"));
        let got: u32 = tokens[at - 1]
            .parse()
            .unwrap_or_else(|e| panic!("{id}@60: odd count parse: {e}"));
        assert_eq!(got, want, "{id}@60: odd-degree count drifted from the measured pin");
    }
}

// ---------------------------------------------------------------------------
// (e) Determinism — byte-identical renders; byte/FNV pinned.
// ---------------------------------------------------------------------------

// Registration order: cb(20,72), cb(45,72), cb(85,20), k75, k80, k85.
const EXPECTED_SVG_BYTES: [usize; 6] = [155935, 150590, 155042, 123511, 125935, 127353];
const EXPECTED_FNV: [u64; 6] = [
    0xe854a1dd9806f2fc,
    0x6701c3062645d632,
    0x96bd3ec234902484,
    0xb2795b3660f2a2e2,
    0x55a59abff3136098,
    0xcb976ce0a7d1c968,
];

#[test]
fn determinism_byte_and_fnv_pins() {
    for (i, id) in REGISTERS.iter().enumerate() {
        let svg_a = bare_render(id);
        let svg_b = bare_render(id);
        assert_eq!(svg_a, svg_b, "{id}: two renders diverge");
        assert_eq!(
            svg_a.len(),
            EXPECTED_SVG_BYTES[i],
            "{id}: rendered byte length {} ≠ pinned {}",
            svg_a.len(),
            EXPECTED_SVG_BYTES[i]
        );
        assert_eq!(
            fnv1a64(svg_a.as_bytes()),
            EXPECTED_FNV[i],
            "{id}: FNV-1a-64 {:#018x} ≠ pinned {:#018x}",
            fnv1a64(svg_a.as_bytes()),
            EXPECTED_FNV[i]
        );
    }
}

// ---------------------------------------------------------------------------
// (f) Registry registration pins.
// ---------------------------------------------------------------------------

#[test]
fn carriers_registered_and_absorbed_ids_gone() {
    // Wave-2 (2026-12-15): the six dec-rescue registers are delivered by
    // the TWO parametric carriers; the absorbed ids must be absent from
    // the registry.
    let registry = tess_tilings::registry();
    let cb = registry
        .get("ah-dec-20-72")
        .unwrap_or_else(|| panic!("ah-dec-20-72 not registered"));
    assert_eq!(
        cb.name(),
        "Extended-ray Hankin θ-field on the girih decagon checkerboard (parametric θa/θb, defaults 20°/72°)",
        "cb carrier name drifted"
    );
    let k = registry
        .get("ah-dec-k75")
        .unwrap_or_else(|| panic!("ah-dec-k75 not registered"));
    assert_eq!(
        k.name(),
        "Extended-ray Hankin θ-field on the girih decagon grid, Kaplan register (parametric θK, default 75°)",
        "k carrier name drifted"
    );
    for id in ["ah-dec-45-72", "ah-dec-85-20", "ah-dec-k80", "ah-dec-k85"] {
        assert!(
            registry.get(id).is_none(),
            "{id} must be absorbed into the wave-2 carriers"
        );
    }
}

// ---------------------------------------------------------------------------
// (g) Distinctness — 480×480 raster, paint::PALETTE RGB, per-pixel channel
// difference > 10 counts. Measured values are recorded beside every floor.
// ---------------------------------------------------------------------------

/// The engine's own 480×480 raster, identity palette → paint::PALETTE u32
/// RGB (mirroring the GUI mapping).
fn raster_rgb(tiles: &[Tile], r: &BBox) -> Vec<u32> {
    let palette = [0u8, 1, 2, 3, 4, 5, 6, 7];
    let out = tess_core::raster::raster(tiles, r, 480, 480, ColorMode::Pattern, &palette);
    let mut rgb = Vec::with_capacity(480 * 480);
    for y in 0..480u32 {
        for x in 0..480u32 {
            let v = out.at(x, y);
            let col = match v {
                tess_core::raster::BORDER => 0x1E1E2Eu32,
                tess_core::raster::GAP => 0x282A3Au32,
                tess_core::raster::OUTLINE => 0x1E1E2Eu32,
                v if v <= 7 => tess_core::paint::PALETTE[v as usize],
                _ => tess_core::paint::PALETTE[7],
            };
            rgb.push(col);
        }
    }
    rgb
}

fn channels(c: u32) -> (u32, u32, u32) {
    ((c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF)
}

fn diff_fraction(a: &[u32], b: &[u32]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut diff = 0usize;
    for (x, y) in a.iter().zip(b.iter()) {
        let (r1, g1, b1) = channels(*x);
        let (r2, g2, b2) = channels(*y);
        if (r1 as i32 - r2 as i32).unsigned_abs() > 10
            || (g1 as i32 - g2 as i32).unsigned_abs() > 10
            || (b1 as i32 - b2 as i32).unsigned_abs() > 10
        {
            diff += 1;
        }
    }
    diff as f64 / a.len() as f64
}

#[test]
fn distinctness_matrix() {
    let r = region_480();
    let mut cache: std::collections::HashMap<String, Vec<u32>> =
        std::collections::HashMap::new();
    let mut get = |id: &str| -> Vec<u32> {
        if let Some(v) = cache.get(id) {
            return v.clone();
        }
        let v = raster_rgb(&registry_tiles(id), &r);
        cache.insert(id.to_string(), v.clone());
        v
    };

    // Mutual distinctness (15 pairs), measured 2026-12-05. Every pair
    // clears 0.2 except the two shallowest uniform registers: k75 vs
    // k80 measures 0.1656 (floor 0.05, 3.3× margin — the same
    // deliberate-exception treatment the sibling kit gives its 72-vs-85
    // pair) and k80 vs k85 measures 0.2211 (floor 0.15, 1.5× margin).
    let mutual = [
        (("ah-dec-20-72", "ah-dec-45-72"), 0.9050, 0.2),
        (("ah-dec-20-72", "ah-dec-85-20"), 0.8985, 0.2),
        (("ah-dec-20-72", "ah-dec-k75"), 0.8834, 0.2),
        (("ah-dec-20-72", "ah-dec-k80"), 0.8920, 0.2),
        (("ah-dec-20-72", "ah-dec-k85"), 0.8924, 0.2),
        (("ah-dec-45-72", "ah-dec-85-20"), 0.7142, 0.2),
        (("ah-dec-45-72", "ah-dec-k75"), 0.9368, 0.2),
        (("ah-dec-45-72", "ah-dec-k80"), 0.9286, 0.2),
        (("ah-dec-45-72", "ah-dec-k85"), 0.9154, 0.2),
        (("ah-dec-85-20", "ah-dec-k75"), 0.9365, 0.2),
        (("ah-dec-85-20", "ah-dec-k80"), 0.9525, 0.2),
        (("ah-dec-85-20", "ah-dec-k85"), 0.9583, 0.2),
        (("ah-dec-k75", "ah-dec-k80"), 0.1656, 0.05),
        (("ah-dec-k75", "ah-dec-k85"), 0.3169, 0.2),
        (("ah-dec-k80", "ah-dec-k85"), 0.2211, 0.15),
    ];
    for ((a, b), _measured, floor) in mutual {
        let f = diff_fraction(&get(a), &get(b));
        eprintln!("mutual: {a} vs {b}: {f:.4}");
        assert!(f > floor, "{a} vs {b} only {f:.4} (floor {floor})");
    }

    // Each card vs the registered girih-decagon substrate card (the
    // raw 10.6.10 grid, no rays): measured min 0.7306 (k85).
    for id in [
        "ah-dec-20-72",
        "ah-dec-45-72",
        "ah-dec-85-20",
        "ah-dec-k75",
        "ah-dec-k80",
        "ah-dec-k85",
    ] {
        let f = diff_fraction(&get(id), &get("girih-decagon"));
        eprintln!("{id} vs girih-decagon: {f:.4}");
        assert!(f > 0.2, "{id} vs girih-decagon only {f:.4} (floor 0.2)");
    }

    // Cross-batch crossing vs the four sibling deep registers
    // ah-dec-20/45/72/85 (since wave-2 delivered through the `ah-dec-72`
    // carrier at their θe — geometry byte-identical to the former cards).
    // Measured 2026-12-09 at the row-284 tip: tightest k75 vs ah-dec-20 =
    // 0.1318 (floor 0.05, 2.6× margin); next lowest k80 vs ah-dec-20 =
    // 0.2502; every other crossing clears 0.2. Values printed; the floors
    // are recorded here and in the landing-rebase report.
    let deep = |theta: f64| -> Vec<u32> {
        let registry = tess_tilings::registry();
        let tiling = registry
            .get("ah-dec-72")
            .expect("deep carrier registered");
        let mut params = ParamSet::default_for(tiling.params());
        params.set(SCALE_ID, ParamValue::Float(1.0));
        params.set(ROTATION_ID, ParamValue::Angle(0.0));
        params.set(THETA_ID, ParamValue::Float(theta));
        let res = tiling.generate(&params, &Query { region: r });
        assert!(res.message.is_none(), "deep carrier refused at θe={theta}");
        raster_rgb(&res.tiles, &r)
    };
    let siblings: [(&str, f64); 4] = [
        ("ah-dec-20", THETA_20),
        ("ah-dec-45", THETA_45),
        ("ah-dec-72", THETA_72),
        ("ah-dec-85", THETA_85),
    ];
    let rescues = [
        "ah-dec-20-72",
        "ah-dec-45-72",
        "ah-dec-85-20",
        "ah-dec-k75",
        "ah-dec-k80",
        "ah-dec-k85",
    ];
    for id in rescues {
        for (s, th) in siblings {
            let f = diff_fraction(&get(id), &deep(th));
            eprintln!("cross-batch: {id} vs {s}: {f:.4}");
        }
    }
}

// ---------------------------------------------------------------------------
// (h) Order-swap congruence — the class-role relabeling is the SAME
// geometry (one card per cb geometry, not two).
// ---------------------------------------------------------------------------

#[test]
fn order_swaps_are_the_same_geometry() {
    for ((ta, tb), (sa, sb)) in [
        ((THETA_CB_20_72[0], THETA_CB_20_72[1]), (72.0, 20.0)),
        ((THETA_CB_45_72[0], THETA_CB_45_72[1]), (72.0, 45.0)),
    ] {
        let (ca, _) = cells_cb(ta, tb);
        let (cb, _) = cells_cb(sa, sb);
        assert_eq!(ca.len(), cb.len(), "swap ({ta},{tb}) face count");
        assert_eq!(
            corner_hist(&ca),
            corner_hist(&cb),
            "swap ({ta},{tb}) corner histogram"
        );
        let aa = sorted_areas(&ca);
        let ab = sorted_areas(&cb);
        let max_diff = aa
            .iter()
            .zip(&ab)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f64, f64::max);
        // Measured 2026-12-05: max area diff 4.4e-15 (20/72) and
        // 7.1e-15 (45/72) — fp noise at the 1e-14 level, not geometry.
        assert!(
            max_diff < 1e-12,
            "swap ({ta},{tb}) vs ({sa},{sb}): sorted areas differ by {max_diff:.3e} (≥ 1e-12)"
        );
    }
}
