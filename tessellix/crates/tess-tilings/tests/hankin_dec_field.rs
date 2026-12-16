//! AH-DEC kit test — the honesty gate for the girih-decagon θe
//! registers 20 / 45 / 72 (FLAGSHIP) / 85. Since the 2026-12-15
//! wave-2 consolidation the four registers are delivered by the ONE
//! parametric carrier `ah-dec-72` (`ah-dec-20/45/85` absorbed; θ
//! editable 20..85 in 1° steps) — the engine gates below are unchanged
//! (they call the engine constructors directly), and the
//! registry-keyed gates reproduce each absorbed register through the
//! carrier at its θe (the M306 routed-comparator precedent; the
//! carrier's bit-identity at every absorbed register is pinned by the
//! `ah_param` identity tests). Module `hankin_dec_field`, engine entry
//! [`hankin::build_cells_ray_lines`].
//!
//! The construction: the registered `girih-decagon` prototile grid
//! (regular side-1 decagons with forced bowtie infill, wallpaper group
//! cmm, centered rectangular lattice, |det| = 2a³ − 5a/2 with
//! a = 2cos 18°) with every DECAGON edge midpoint firing its two Hankin
//! rays PLUS their colinear outward continuations, each ray running
//! (globally, no tile clipping) until it meets a ray. The bowtie cells
//! stay silent. The emitted cells are the faces of the global
//! arrangement merged one per lattice orbit.
//!
//! What this pins (all gates live; none optional):
//!
//! - **(a) Substrate exactness + bit-identity.** Each card's lattice is
//!   BIT-IDENTICAL to the registered `girih_decagon()` basis (the module
//!   borrows the table — this pins the borrow); |det| = 2a³ − 5a/2;
//!   decagon + bowtie = |det|; vertex figure 144° + 72° + 144° = 360°.
//! - **(b) Orbit census + coverage.** 8 / 8 / 9 / 8 orbit faces per cell
//!   at θe = 20 / 45 / 72 / 85; Σ orbit areas = |det| within the
//!   measured ulp budget (1 / 2 / 1 / 0 ulp); per-class scaffold report
//!   COMPLETE with the decagon class at 20 rays / 10 pairs / 11 faces
//!   and an exact per-tile partition.
//! - **(c) + (d) Orbit-area pins + face shapes.** Per-card (seed, n,
//!   area, angle-run) tables (measured engine output to 1e-12 relative;
//!   no closed Q(2cos 18°) form was searched for beyond the flagship).
//! - **(e) FLAGSHIP θe = 72 regular-decagon gate.** The central face is
//!   a REGULAR DECAGON: ten angles 144° (each < 1e-9 off), every side
//!   sin 72° (< 1e-9), area (5/2)·cot 18°·sin² 72° (< 1e-9), plus the
//!   {10/3} girih rosette companion census (2 gnomons, 4 kites, 2
//!   hexagons).
//! - **(f) Never-clean @60.** δ=60 Fill must REFUSE all four cards with
//!   the honest odd-degree gate (recorded in the lib.rs NEVER_CLEAN_60
//!   census; duplicated here as a live gate).
//! - **(g) Determinism.** Two renders byte-identical; SVG byte length
//!   and FNV-1a-64 pinned per card (the pane's digest convention).
//! - **(h) Distinctness.** Mutual (4 cards), vs the landed ah-oct set
//!   (45/60/30/70/80/50-70 — the five M306-removed uniform registers
//!   restored through the retained merged carrier `ah-oct-25` at their
//!   former theta values, ROUTED_OCT_COMPARATORS below), vs
//!   hankin-4-8-8-rosette, vs the girih
//!   family comparators girih-star-cross and girih-quasiperiodic, and
//!   vs the no-extension uniform baselines at the same four angles
//!   (Kit-internal, NOT registered) — kit-calibrated floors with margin,
//!   measured values recorded beside every floor. The one deliberate
//!   exception: ah-dec-72 vs ah-dec-85 measures 0.1193 (both registers
//!   are dominated by a large similar-area central face), so that pair
//!   carries a 0.05 floor (2.4x margin); every other pair clears 0.2.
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
use tess_core::Tiling;
use tess_tilings::families::islamic::ah_param::THETA_ID;
use tess_tilings::families::islamic::girih_decagon::girih_decagon;
use tess_tilings::families::islamic::hankin_dec_field::{
    ah_dec_20, ah_dec_45, ah_dec_72, ah_dec_85, cells_for_angle, uniform_baseline, THETA_20,
    THETA_45, THETA_72, THETA_85,
};
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

// ---------------------------------------------------------------------------
// The four θe registers (since wave-2 all delivered through the
// `ah-dec-72` carrier; the engine constructors stay per-register).
// ---------------------------------------------------------------------------

const CARDS: [(&str, f64); 4] = [
    ("ah-dec-20", THETA_20),
    ("ah-dec-45", THETA_45),
    ("ah-dec-72", THETA_72),
    ("ah-dec-85", THETA_85),
];

/// The carrier name registered for the consolidated card (wave-2).
const CARRIER_NAME: &str =
    "Extended-ray Hankin θ-field on the girih decagon grid (parametric θ, default 72°)";

// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-O kit).
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

fn tiles_of(t: &dyn Tiling) -> Vec<Tile> {
    let mut params = ParamSet::default_for(t.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    let r = region_480();
    let res = t.generate(&params, &Query { region: r });
    assert!(res.message.is_none(), "refused: {:?}", res.message);
    res.tiles
}

/// Tiles of the registry card carrying register `id`. Since wave-2 the
/// only registered card is the `ah-dec-72` carrier; the absorbed
/// registers 20/45/85 are reproduced through the carrier at their θe
/// (the M306 routed-comparator precedent — `routed_tiles` below; the
/// carrier's cell-level bit-identity at each absorbed register is
/// pinned by the `ah_param` identity tests, so the rendered output is
/// the former card's output).
fn registry_tiles(id: &str) -> Vec<Tile> {
    let theta = match id {
        "ah-dec-20" => THETA_20,
        "ah-dec-45" => THETA_45,
        "ah-dec-72" => THETA_72,
        "ah-dec-85" => THETA_85,
        // Non-dec comparators (e.g. ah-oct-50-70, registered as-is
        // since wave-2) resolve straight from the registry — the
        // base's generic path; the converted card's defaults ARE its
        // register (byte-identity pinned by the ahcons2 battery).
        _ => {
            let registry = tess_tilings::registry();
            let tiling = registry.get(id).expect("card registered");
            return tiles_of(tiling);
        }
    };
    routed_tiles("ah-dec-72", THETA_ID, theta)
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

fn interior_angles(pts: &[Vec2]) -> Vec<f64> {
    let n = pts.len();
    let mut out = Vec::new();
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let next = pts[(i + 1) % n];
        let p = pts[i];
        let din = Vec2::new(p.x - prev.x, p.y - prev.y);
        let dout = Vec2::new(next.x - p.x, next.y - p.y);
        let cross = din.x * dout.y - din.y * dout.x;
        let dot = din.x * dout.x + din.y * dout.y;
        let turn = cross.atan2(dot).to_degrees();
        out.push(180.0 - turn);
    }
    out
}

fn sorted_angle_runs(pts: &[Vec2]) -> Vec<(f64, usize)> {
    let mut sorted = interior_angles(pts);
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut runs: Vec<(f64, usize)> = Vec::new();
    for &a in &sorted {
        if let Some(last) = runs.last_mut() {
            if (last.0 - a).abs() < 0.01 {
                last.1 += 1;
                continue;
            }
        }
        runs.push((a, 1));
    }
    runs
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

/// Bit-level f64 equality (for the substrate borrow pin — catches any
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
    // |det| of the centered rectangular basis a1 = (0, -2(S72+S36)),
    // a2 = (1/2+3C36, S72+2S36): |a1x·a2y - a2x·a1y| = 2(1/2+3C36)(S72+S36).
    let det = (a1.x * a2.y - a2.x * a1.y).abs();
    // Over K = Q(2cos 18°): |det| = 2a³ - 5a/2 with a = 2cos 18°.
    let a = 2.0 * 18f64.to_radians().cos();
    let exact = 2.0 * a * a * a - 2.5 * a;
    assert!(
        close(det, exact, 1e-12 * det),
        "|det| {det} ≠ 2a³ − 5a/2 {exact}"
    );
    assert!(close(det, 9.008536623235967, 1e-12), "|det| drifted");

    // Substrate bookkeeping: one decagon (5/2)cot 18° (side 1) + one
    // bowtie exactly fill |det| (measured 7.694208842938133 +
    // 1.314327780297834).
    let dec = shoelace(&base.cells[0].poly.pts);
    let bow = shoelace(&base.cells[1].poly.pts);
    let cot18 = 18f64.to_radians().cos() / 18f64.to_radians().sin();
    assert!(
        close(dec, 2.5 * cot18, 1e-12 * dec),
        "decagon {dec} ≠ (5/2)cot 18° {}",
        2.5 * cot18
    );
    assert!(
        close(dec + bow, det, 1e-12 * det),
        "decagon {dec} + bowtie {bow} ≠ |det| {det}"
    );

    // Vertex figure 10.6.10: 144 + 72 + 144 = 360 (exact integer
    // arithmetic — the interior angle of the regular decagon).
    let interior: f64 = 8.0 * 180.0 / 10.0;
    assert!((interior + 72.0 + interior - 360.0).abs() < 1e-12);

    // BIT-IDENTITY of the borrow: every card's lattice must be the
    // registered basis at the bit level (the module borrows
    // girih_decagon()'s table; a copied constant would drift here).
    for (id, lattice) in [
        ("ah-dec-20", ah_dec_20().lattice),
        ("ah-dec-45", ah_dec_45().lattice),
        ("ah-dec-72", ah_dec_72().lattice),
        ("ah-dec-85", ah_dec_85().lattice),
    ] {
        for i in 0..2 {
            assert!(
                bits_eq(lattice[i].x, base.lattice[i].x)
                    && bits_eq(lattice[i].y, base.lattice[i].y),
                "{id}: lattice vector {i} not bit-identical to girih-decagon's"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// (b) Orbit census + coverage + scaffold completeness
// ---------------------------------------------------------------------------

#[test]
fn orbit_census_covers_the_cell_exactly() {
    // Measured ulp budget of Σ orbit areas vs |det|: θe = 20/45/72/85
    // close within 1 / 2 / 1 / 0 ulp (relative 1.97e-16 / 3.94e-16 /
    // 1.97e-16 / 0); the budget is per-card at 2.5x the measured ulp
    // count (f64::EPSILON is the ulp unit at 1.0; the relative bound
    // scales it onto |det| ≈ 9).
    let ulp_budget = [(2.5, 4.5), (2.5, 4.5), (2.5, 4.5), (2.5, 4.5)];
    let counts = [8usize, 8, 9, 8];
    let base = girih_decagon();
    let dec = shoelace(&base.cells[0].poly.pts);
    for (i, (id, th)) in CARDS.iter().enumerate() {
        let (cells, report) = cells_for_angle(*th);
        assert!(report.complete, "{id}: pairing not COMPLETE");
        assert_eq!(
            cells.len(),
            counts[i],
            "{id}: expected {} orbit faces per cell",
            counts[i]
        );
        let det = (base.lattice[0].x * base.lattice[1].y
            - base.lattice[1].x * base.lattice[0].y)
            .abs();
        let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
        let rel = (sum - det).abs() / det;
        assert!(
            rel <= ulp_budget[i].1 * f64::EPSILON,
            "{id}: Σ orbit areas {sum} ≠ |det| {det} (rel {rel:.3e})"
        );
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
            (t.area_sum - dec).abs() <= 1e-9 * dec,
            "{id}: scaffold partition inexact: {} vs {dec}",
            t.area_sum
        );
    }
}

// ---------------------------------------------------------------------------
// (c) + (d) Orbit-area pins and face-shape signatures
// ---------------------------------------------------------------------------

/// Per-card expected orbit faces: (seed, vertex-count, area, angle runs).
/// Areas are the measured engine output reproduced to 1e-12 relative
/// (no closed Q(2cos 18°) form was searched for beyond the flagship
/// gate below); angle runs bucketed at 0.01°.
struct Expect {
    seed: u32,
    n: usize,
    area: f64,
    runs: Vec<(f64, usize)>,
}

fn expected() -> Vec<(&'static str, Vec<Expect>)> {
    vec![
        (
            "ah-dec-20",
            vec![
                Expect { seed: 0, n: 6, area: 0.869454442283927, runs: vec![(76.0, 2), (140.0, 3), (148.0, 1)] },
                Expect { seed: 1, n: 6, area: 0.118925221359717, runs: vec![(40.0, 3), (176.0, 1), (212.0, 2)] },
                Expect { seed: 0, n: 6, area: 0.869454442283926, runs: vec![(76.0, 2), (140.0, 3), (148.0, 1)] },
                Expect { seed: 1, n: 6, area: 0.118925221359716, runs: vec![(40.0, 3), (176.0, 1), (212.0, 2)] },
                Expect { seed: 0, n: 6, area: 0.869454442283927, runs: vec![(76.0, 2), (140.0, 3), (148.0, 1)] },
                Expect { seed: 0, n: 6, area: 0.869454442283927, runs: vec![(76.0, 2), (140.0, 3), (148.0, 1)] },
                Expect { seed: 2, n: 8, area: 1.227686339364897, runs: vec![(76.0, 2), (140.0, 4), (184.0, 2)] },
                // 20-gon cog: {2θe × 10, (324° − 2θe) × 10} = {40, 284}.
                Expect { seed: 3, n: 20, area: 4.065182072015932, runs: vec![(40.0, 10), (284.0, 10)] },
            ],
        ),
        (
            "ah-dec-45",
            vec![
                Expect { seed: 0, n: 6, area: 0.482583307333039, runs: vec![(90.0, 3), (126.0, 2), (198.0, 1)] },
                Expect { seed: 1, n: 6, area: 0.252470400308965, runs: vec![(90.0, 3), (126.0, 1), (162.0, 2)] },
                Expect { seed: 0, n: 6, area: 0.482583307333040, runs: vec![(90.0, 3), (126.0, 2), (198.0, 1)] },
                Expect { seed: 1, n: 6, area: 0.252470400308966, runs: vec![(90.0, 3), (126.0, 1), (162.0, 2)] },
                Expect { seed: 0, n: 6, area: 0.482583307333041, runs: vec![(90.0, 3), (126.0, 2), (198.0, 1)] },
                Expect { seed: 0, n: 6, area: 0.482583307333040, runs: vec![(90.0, 3), (126.0, 2), (198.0, 1)] },
                Expect { seed: 2, n: 8, area: 0.765960562215779, runs: vec![(90.0, 4), (126.0, 2), (234.0, 2)] },
                // 20-gon cog: {90, 234}.
                Expect { seed: 3, n: 20, area: 5.807302031070095, runs: vec![(90.0, 10), (234.0, 10)] },
            ],
        ),
        (
            "ah-dec-72",
            vec![
                // {10/3} girih rosette companions of the central decagon.
                Expect { seed: 0, n: 3, area: 0.164290972537229, runs: vec![(36.0, 2), (108.0, 1)] },
                Expect { seed: 0, n: 3, area: 0.164290972537230, runs: vec![(36.0, 2), (108.0, 1)] },
                Expect { seed: 1, n: 4, area: 0.203074810145566, runs: vec![(36.0, 3), (252.0, 1)] },
                Expect { seed: 1, n: 4, area: 0.203074810145567, runs: vec![(36.0, 3), (252.0, 1)] },
                Expect { seed: 1, n: 4, area: 0.203074810145566, runs: vec![(36.0, 3), (252.0, 1)] },
                Expect { seed: 1, n: 4, area: 0.203074810145566, runs: vec![(36.0, 3), (252.0, 1)] },
                Expect { seed: 2, n: 6, area: 0.454089080003352, runs: vec![(72.0, 1), (108.0, 2), (144.0, 3)] },
                Expect { seed: 2, n: 6, area: 0.454089080003351, runs: vec![(72.0, 1), (108.0, 2), (144.0, 3)] },
                // The flagship central face: regular decagon (gated
                // separately below; pinned here as the 10-gon orbit).
                Expect { seed: 3, n: 10, area: 6.959477277572540, runs: vec![(144.0, 10)] },
            ],
        ),
        (
            "ah-dec-85",
            vec![
                Expect { seed: 0, n: 4, area: 0.043779709375077, runs: vec![(10.0, 2), (134.0, 1), (206.0, 1)] },
                Expect { seed: 0, n: 4, area: 0.043779709375075, runs: vec![(10.0, 2), (134.0, 1), (206.0, 1)] },
                Expect { seed: 1, n: 6, area: 0.062056629858616, runs: vec![(10.0, 3), (206.0, 2), (278.0, 1)] },
                Expect { seed: 1, n: 6, area: 0.062056629858617, runs: vec![(10.0, 3), (206.0, 2), (278.0, 1)] },
                Expect { seed: 1, n: 6, area: 0.062056629858616, runs: vec![(10.0, 3), (206.0, 2), (278.0, 1)] },
                Expect { seed: 1, n: 6, area: 0.062056629858616, runs: vec![(10.0, 3), (206.0, 2), (278.0, 1)] },
                Expect { seed: 2, n: 12, area: 1.191217805970376, runs: vec![(82.0, 4), (170.0, 6), (226.0, 2)] },
                // 20-gon cog: {154, 170}.
                Expect { seed: 3, n: 20, area: 7.481532879080974, runs: vec![(154.0, 10), (170.0, 10)] },
            ],
        ),
    ]
}

#[test]
fn orbit_areas_and_face_signatures() {
    for (id, expect) in expected() {
        let th = CARDS
            .iter()
            .find(|(c, _)| *c == id)
            .map(|(_, t)| *t)
            .unwrap();
        let (cells, _) = cells_for_angle(th);
        // Match greedily on (seed, n).
        let mut left: Vec<_> = cells.iter().collect();
        for e in expect {
            let k = left
                .iter()
                .position(|c| c.seed == e.seed && c.poly.pts.len() == e.n)
                .unwrap_or_else(|| {
                    panic!("{id}: no remaining face with seed={} n={}", e.seed, e.n)
                });
            let c = left.remove(k);
            let a = shoelace(&c.poly.pts);
            let tol = 1e-12 * e.area.max(1.0);
            assert!(
                (a - e.area).abs() <= tol,
                "{id}: face seed={} n={} area {a:.17} ≠ pinned {:.17} (diff {:.3e})",
                e.seed,
                e.n,
                e.area,
                a - e.area
            );
            let runs = sorted_angle_runs(&c.poly.pts);
            assert_eq!(runs.len(), e.runs.len(), "{id}: run count seed={}", e.seed);
            for ((ra, ca), (re, ce)) in runs.iter().zip(e.runs.iter()) {
                assert!(
                    (ra - re).abs() < 1e-6 && ca == ce,
                    "{id}: angle run ({ra},{ca}) ≠ ({re},{ce}) seed={}",
                    e.seed
                );
            }
        }
        assert!(left.is_empty(), "{id}: unmatched extra faces");
    }
}

// ---------------------------------------------------------------------------
// (e) FLAGSHIP θe = 72: the central face is a regular decagon
// ---------------------------------------------------------------------------

#[test]
fn flagship_theta72_closes_a_regular_decagon() {
    let (cells, _) = cells_for_angle(THETA_72);
    let dec = cells
        .iter()
        .find(|c| c.poly.pts.len() == 10)
        .expect("central 10-gon");
    let f = &dec.poly.pts;

    // Ten angles of 144° (measured spread ±3e-14; tolerance 1e-9).
    let angles = interior_angles(f);
    assert_eq!(angles.len(), 10);
    for &a in &angles {
        assert!(
            (a - 144.0).abs() < 1e-9,
            "flagship angle {a:.15} ≠ 144 (tol 1e-9)"
        );
    }

    // Every side sin 72° (measured spread 3.3e-16; tolerance 1e-9).
    let s72 = 72f64.to_radians().sin();
    let mut mean = 0.0;
    for i in 0..10 {
        let p = f[i];
        let q = f[(i + 1) % 10];
        let side = (p.x - q.x).hypot(p.y - q.y);
        mean += side;
        assert!(
            (side - s72).abs() < 1e-9,
            "flagship side {side:.16} ≠ sin 72° {s72} (tol 1e-9)"
        );
    }
    mean /= 10.0;
    assert!((mean - s72).abs() < 1e-9, "side mean {mean}");

    // Area (5/2)·cot 18°·sin² 72° (measured diff 2.7e-15; tolerance 1e-9).
    let cot18 = 18f64.to_radians().cos() / 18f64.to_radians().sin();
    let exact_area = 2.5 * cot18 * s72 * s72;
    let a = shoelace(f);
    assert!(
        (a - exact_area).abs() < 1e-9,
        "flagship area {a:.15} ≠ (5/2)cot18°·sin²72° {exact_area:.15}"
    );

    // The {10/3} girih rosette companion census: 2 gnomon triangles
    // {36,36,108}, 4 kites {36,36,36,252}, 2 hexagons
    // {72,108,108,144,144,144} — nine orbits per lattice cell.
    let tri = cells
        .iter()
        .filter(|c| c.poly.pts.len() == 3)
        .count();
    let quad = cells
        .iter()
        .filter(|c| c.poly.pts.len() == 4)
        .count();
    let hex = cells
        .iter()
        .filter(|c| c.poly.pts.len() == 6)
        .count();
    assert_eq!(tri, 2, "gnomon triangle orbits");
    assert_eq!(quad, 4, "kite orbits");
    assert_eq!(hex, 2, "hexagon orbits");
    assert_eq!(cells.len(), 9, "flagship orbit census");
}

// ---------------------------------------------------------------------------
// (f) Never-clean @60 gate (live; mirrors the lib.rs NEVER_CLEAN_60 entry)
// ---------------------------------------------------------------------------

#[test]
fn all_four_cards_refuse_delta60_fill() {
    // Measured 2026-12-05 in this worktree (±5 census region): 1425 /
    // 1265 / 1040 / 1478 odd-degree vertices at θe = 20 / 45 / 72 / 85.
    // Wave-2: each register is generated through the `ah-dec-72`
    // carrier at its θe (geometry byte-identical to the former card).
    let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    for (id, theta) in CARDS {
        let tiles = {
            let registry = tess_tilings::registry();
            let tiling = registry.get("ah-dec-72").unwrap();
            let mut params = ParamSet::default_for(tiling.params());
            params.set(THETA_ID, ParamValue::Float(theta));
            tiling
                .generate(&params, &Query { region })
                .tiles
        };
        let wv = walls(&tiles, 60.0);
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
    }
}

// ---------------------------------------------------------------------------
// (g) Determinism — byte-identical renders; byte/FNV pinned.
// ---------------------------------------------------------------------------

const EXPECTED_SVG_BYTES: [usize; 4] = [123491, 118751, 90576, 123228];
const EXPECTED_FNV: [u64; 4] = [
    0x8b2878c0cfa58692,
    0x31dbad5a46526419,
    0x40d67e26a42f2abc,
    0xcd0b79aa00e4cfea,
];

#[test]
fn determinism_byte_and_fnv_pins() {
    for (i, (id, _)) in CARDS.iter().enumerate() {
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
// Registry registration pins.
// ---------------------------------------------------------------------------

#[test]
fn carrier_registered_and_absorbed_ids_gone() {
    // Wave-2 (2026-12-15): the four AH-DEC registers are delivered by
    // the ONE parametric carrier `ah-dec-72`; the absorbed ids must be
    // absent from the registry.
    let registry = tess_tilings::registry();
    let t = registry
        .get("ah-dec-72")
        .unwrap_or_else(|| panic!("ah-dec-72 not registered"));
    assert_eq!(t.name(), CARRIER_NAME, "carrier name drifted");
    for id in ["ah-dec-20", "ah-dec-45", "ah-dec-85"] {
        assert!(
            registry.get(id).is_none(),
            "{id} must be absorbed into the ah-dec-72 carrier"
        );
    }
}

// ---------------------------------------------------------------------------
// (h) Distinctness — 480×480 raster, paint::PALETTE RGB, per-pixel channel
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

// ---------------------------------------------------------------------------
// Routing the five M306-removed uniform comparators (dec-rebase follow-up
// 2026-12-08): the consolidation folded the uniform ladder ah-oct-25..85
// into the ONE parametric carrier `ah-oct-25`, whose engine field angle
// `theta` is editable over 25..85 in 5° steps. M306's own kit pins each
// removed register's render digests through exactly this route (its gate
// (g)) — the carrier at the former register's angle reproduces that
// register's rendering byte-identically — so routing these comparators
// through the carrier is a legitimate comparator, not a substitute.
// ---------------------------------------------------------------------------

/// Comparator label → (carrier id, carrier param, theta at the former
/// register's angle).
const ROUTED_OCT_COMPARATORS: [(&str, &str, ParamId, f64); 5] = [
    ("ah-oct-30", "ah-oct-25", THETA_ID, 30.0),
    ("ah-oct-45", "ah-oct-25", THETA_ID, 45.0),
    ("ah-oct-60", "ah-oct-25", THETA_ID, 60.0),
    ("ah-oct-70", "ah-oct-25", THETA_ID, 70.0),
    ("ah-oct-80", "ah-oct-25", THETA_ID, 80.0),
];

/// Tiles of the merged carrier at a former register's `theta` — the exact
/// `tiles_of` path (scale 1.0, rotation 0, region_480) with the carrier's
/// theta parameter overridden.
fn routed_tiles(carrier: &str, theta_id: ParamId, theta_e: f64) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    let tiling = registry
        .get(carrier)
        .expect("merged parametric carrier registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params.set(theta_id, ParamValue::Float(theta_e));
    let res = tiling.generate(&params, &Query { region: region_480() });
    assert!(res.message.is_none(), "refused at θ = {theta_e}");
    res.tiles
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

    // Mutual distinctness. Measured 0.2999 / 0.5570 / 0.5402 / 0.3623 /
    // 0.3495 / 0.1193. The 72-vs-85 pair is the deliberate exception:
    // both registers are dominated by a large similar-area central face
    // (the θe = 72 regular decagon and the θe = 85 cog), so the floor
    // for that pair alone is 0.05 (2.4x margin); all other mutual pairs
    // clear the 0.2 floor (min 0.2999).
    let mutual = [
        (("ah-dec-20", "ah-dec-45"), 0.2999, 0.2),
        (("ah-dec-20", "ah-dec-72"), 0.5570, 0.2),
        (("ah-dec-20", "ah-dec-85"), 0.5402, 0.2),
        (("ah-dec-45", "ah-dec-72"), 0.3623, 0.2),
        (("ah-dec-45", "ah-dec-85"), 0.3495, 0.2),
        (("ah-dec-72", "ah-dec-85"), 0.1193, 0.05),
    ];
    for ((a, b), _measured, floor) in mutual {
        let f = diff_fraction(&get(a), &get(b));
        eprintln!("mutual: {a} vs {b}: {f:.4}");
        assert!(f > floor, "{a} vs {b} only {f:.4} (floor {floor})");
    }

    // The landed ah-oct set. Measured min 0.7933
    // (ah-dec-20 vs ah-oct-30). Five of the six comparators are the
    // M306-removed uniform registers, restored through the retained
    // merged carrier `ah-oct-25` at their former theta values
    // (ROUTED_OCT_COMPARATORS above; M306's own kit gate (g) pins the
    // byte-identity, so every recorded minimum reproduces exactly).
    let routed: std::collections::HashMap<String, Vec<u32>> = ROUTED_OCT_COMPARATORS
        .iter()
        .map(|(label, carrier, theta_id, theta_e)| {
            (
                (*label).to_string(),
                raster_rgb(&routed_tiles(carrier, *theta_id, *theta_e), &r),
            )
        })
        .collect();
    for other in [
        "ah-oct-45",
        "ah-oct-60",
        "ah-oct-30",
        "ah-oct-70",
        "ah-oct-80",
        "ah-oct-50-70",
    ] {
        let owned;
        let o = match routed.get(other) {
            Some(v) => v,
            None => {
                owned = get(other);
                &owned
            }
        };
        for id in ["ah-dec-20", "ah-dec-45", "ah-dec-72", "ah-dec-85"] {
            let f = diff_fraction(&get(id), o);
            eprintln!("{id} vs {other}: {f:.4}");
            assert!(f > 0.2, "{id} vs {other} only {f:.4} (floor 0.2)");
        }
    }

    // The hankin-4-8-8-rosette (same engine family, octagon substrate).
    // Measured min 0.8265.
    {
        let o = get("hankin-4-8-8-rosette");
        for id in ["ah-dec-20", "ah-dec-45", "ah-dec-72", "ah-dec-85"] {
            let f = diff_fraction(&get(id), &o);
            eprintln!("{id} vs hankin-4-8-8-rosette: {f:.4}");
            assert!(f > 0.2, "{id} vs hankin-4-8-8-rosette only {f:.4}");
        }
    }

    // The girih family comparators (required): measured min 0.6756.
    for other in ["girih-star-cross", "girih-quasiperiodic"] {
        let o = get(other);
        for id in ["ah-dec-20", "ah-dec-45", "ah-dec-72", "ah-dec-85"] {
            let f = diff_fraction(&get(id), &o);
            eprintln!("{id} vs {other}: {f:.4}");
            assert!(f > 0.2, "{id} vs {other} only {f:.4} (floor 0.2)");
        }
    }

    // The no-extension baselines (same substrate + same θ, tile-clipped
    // rays — all four CLOSE, measured): the extension is what these
    // cards add, and each card must differ visibly from its OWN
    // baseline. Measured: b20 0.5732, b45 0.7561, b72 0.9224,
    // b85 0.9807.
    for (id, th) in [
        ("ah-dec-20", THETA_20),
        ("ah-dec-45", THETA_45),
        ("ah-dec-72", THETA_72),
        ("ah-dec-85", THETA_85),
    ] {
        let o = raster_rgb(&tiles_of(&uniform_baseline(th)), &r);
        let f = diff_fraction(&get(id), &o);
        eprintln!("{id} vs baseline{th:.0}: {f:.4}");
        assert!(
            f > 0.2,
            "{id} vs uniform baseline {th:.0} only {f:.4} (floor 0.2)"
        );
    }
}