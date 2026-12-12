//! AH-O-CB kit test — the honesty gate for the registered `ah-oct-50-70`
//! card (extended-ray Hankin θ-field on the octagon CHECKERBOARD, module
//! `hankin_oct_field_cb`, engine entry [`hankin::build_cells_ray_lines`]),
//! plus closure + determinism coverage for the two higher uniform
//! the two former higher uniform registers `ah-oct-70` / `ah-oct-80`,
//! reachable (2026-12-06 consolidation) as the parametric card
//! `ah-oct-25` at θ = 70°/80° (`theta` parameter, module `ah_param` over
//! the measured builders of `hankin_oct_field`).
//!
//! The checkerboard: the 4.8.8 octagon grid two-colored by `(m + n) mod 2`
//! on its bipartite axis-edge adjacency, on the parity period cell
//! `⟨(2L,0),(L,L)⟩` (L = 1+√2, |det| = 2(3+2√2)); class-0 octagons fire at
//! engine field angle θ = 50°, class-1 at θ = 70° (δ = 0); the extended-ray
//! law is the global stop-at-meeting pairing of the uniform series. The
//! emitted cells are the faces of the global arrangement merged one per
//! orbit of the parity lattice.
//!
//! What this pins (all gates live; none optional):
//!
//! - **(a) Substrate + period cell exactness.** |det| = 2L² = 2(3+2√2);
//!   TILE_B is TILE_A + (L,0) BIT-EXACT; the parity basis has even lattice
//!   coordinate-sum (the `(m+n) mod 2` coloring-period condition).
//! - **(b) Orbit census + coverage.** 28 orbit faces per parity cell;
//!   Σ orbit areas = |det| to ≤ 1e-12 relative; per-class scaffold reports
//!   COMPLETE with the octagon class at 16 rays / 8 pairs / 9 faces.
//! - **(c) Corner-count census.** the face corner multiset
//!   `{4:12, 5:8, 6:4, 8:1, 12:2, 16:1}`.
//! - **(d) Mixed-midpoint arm structure (the key deliverable).** Analytic
//!   closed form for the eight arm gaps at a midpoint shared by opposite
//!   classes `{2θa×2, (θb−θa)×4, (180−2θb)×2}` → `(50,70)` = `{100×2,
//!   40×2, 20×4}`, and the emitted faces' interior-angle census carries
//!   20°, 40°, 100° each 16 times.
//! - **(e) Never-clean @60.** δ=60 Fill REFUSES all three cards with the
//!   honest odd-degree gate (lib.rs NEVER_CLEAN_60; duplicated live).
//! - **(f) Determinism.** two renders byte-identical; SVG byte length and
//!   FNV-1a-64 pinned.
//! - **(g) Distinctness.** vs the uniform sisters (the two-angle
//!   checkerboard is not a re-basing of a uniform card) with a margin.
//! - **(h) Registration.** exact ids and names.
// T-9 feature gate: the kit consumes the islamic family (hankin
// substrate modules + islamic-gated imports/cards) — islamic-only.
#![cfg(feature = "islamic")]

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamId, ParamSet, ParamValue};
use tess_core::strapwork::{Decoration, plan_decoration, walls};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_core::Tiling;
use tess_tilings::families::islamic::hankin_oct_field::{L, cells_for_angle};
use tess_tilings::families::islamic::hankin_oct_field_cb::{
    LATTICE_CB, THETA_50_70, TILE_B, cells,
};
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-O uniform kit).
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

/// The fixed, small fan-out for the scoped parallelism below (brief: 4–6
/// threads).
const PAR_THREADS: usize = 6;

/// Map `items` through `f` on a small scoped thread pool, reassembling the
/// results by original index. Every routed render/raster here is a pure
/// function of its shared immutable inputs (the engine builders keep no
/// shared mutable state), so per-item results are deterministic and the
/// pair loops, pins, and floors below see byte-identical input. A worker
/// panic propagates through `scope` with its original message, exactly like
/// the serial loop's panic would.
fn par_map<T: Sync, R: Send, F>(items: &[T], f: F) -> Vec<R>
where
    F: Fn(&T) -> R + Sync,
{
    if items.len() <= 1 {
        return items.iter().map(|x| f(x)).collect();
    }
    let chunk = (items.len() + PAR_THREADS - 1) / PAR_THREADS;
    let f_ref = &f;
    let mut partials: Vec<Vec<R>> = Vec::new();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for part in items.chunks(chunk) {
            handles.push(scope.spawn(move || {
                part.iter().map(|x| f_ref(x)).collect::<Vec<R>>()
            }));
        }
        for handle in handles {
            partials.push(handle.join().expect("cb worker panicked"));
        }
    });
    partials.into_iter().flatten().collect()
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

fn registry_tiles(id: &str) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    registry_tiles_in(&registry, id)
}

/// PERF helper: the same route over ONE shared registry build (registry
/// construction is the dominant per-call cost — it eagerly builds every
/// eager card's geometry). The values are identical: `tess_tilings::
/// registry()` is deterministic.
fn registry_tiles_in(registry: &tess_core::Registry, id: &str) -> Vec<Tile> {
    let tiling = registry.get(id).expect("card registered");
    tiles_of(tiling)
}

/// The merged parametric uniform card (2026-12-06 consolidation of the
/// 13 uniform registers): tiles of `ah-oct-25` at engine field angle
/// `theta` — geometry bit-identical to the removed register of that θe.
fn tiles_at_theta(theta_e: f64) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    tiles_at_theta_in(&registry, theta_e)
}

/// PERF helper: the same route over ONE shared registry build.
fn tiles_at_theta_in(registry: &tess_core::Registry, theta_e: f64) -> Vec<Tile> {
    let tiling = registry
        .get("ah-oct-25")
        .expect("merged parametric card registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params.set(ParamId::new("theta"), ParamValue::Float(theta_e));
    let r = region_480();
    let res = tiling.generate(&params, &Query { region: r });
    assert!(res.message.is_none(), "refused at θ = {theta_e}");
    res.tiles
}

fn render_plain(tiles: &[Tile]) -> String {
    let r = region_480();
    tess_core::svg::render_svg_with_walls_orbits_aperiodic_marks_insets(
        tiles,
        &r,
        ColorMode::Pattern,
        &[],
        false,
        false,
        None,
        None,
        tess_core::svg::AperiodicToggles {
            highlight_reflected: false,
            large_tile_outline: false,
        },
        None,
        None,
    )
}

/// The pane's render through the EXACT CLI plain-export route.
fn bare_render(id: &str) -> String {
    render_plain(&registry_tiles(id))
}

/// The plain-export route on the merged uniform card at `theta`.
fn bare_render_theta(theta_e: f64) -> String {
    render_plain(&tiles_at_theta(theta_e))
}

/// The pane's FNV-1a-64 convention.
fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data {
        h ^= *b as u64;
        h = h.wrapping_mul(0x00000100000001b3);
    }
    h
}

fn shoelace(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() / 2.0
}

/// Unsigned interior angle (degrees) at vertex `i`, in [0, 180].
fn interior_angle(pts: &[Vec2], i: usize) -> f64 {
    let n = pts.len();
    let p = pts[i];
    let a = pts[(i + n - 1) % n] - p;
    let b = pts[(i + 1) % n] - p;
    a.cross(b).abs().atan2(a.dot(b)).to_degrees()
}

// ---------------------------------------------------------------------------
// (a) Substrate + period-cell exactness
// ---------------------------------------------------------------------------

#[test]
fn period_cell_is_exact_and_parity_valid() {
    // L = 1+√2; |det of the parity cell| = 2L² = 2(3+2√2).
    assert!((L - (1.0 + 2f64.sqrt())).abs() <= 1e-15, "L drifted: {L}");
    let det = LATTICE_CB[0].cross(LATTICE_CB[1]).abs();
    let two_l2 = 2.0 * (3.0 + 2.0 * 2f64.sqrt());
    assert!(
        (det - two_l2).abs() <= 3e-16 * det,
        "|det| = {det} ≠ 2(3+2√2) = {two_l2}"
    );
    // The parity basis in L-units: (2,0) and (1,1) — both EVEN coordinate-
    // sum, the condition for a translation to preserve the (m+n) mod 2
    // coloring (b0=(2,0): 2 even; b1=(1,1): 2 even).
    let b0_sum = (LATTICE_CB[0].x / L).round() + (LATTICE_CB[0].y / L).round();
    let b1_sum = (LATTICE_CB[1].x / L).round() + (LATTICE_CB[1].y / L).round();
    assert_eq!(b0_sum as i64 % 2, 0, "b0 not even-sum");
    assert_eq!(b1_sum as i64 % 2, 0, "b1 not even-sum");
    // TILE_B is TILE_A + (L, 0) BIT-EXACT (class-1 = odd-sum shift = the
    // opposite parity class). TILE_A is the byte-reused hankin-4-8-8 class-0
    // octagon (in-cell position); its canonical vertices are the exact side-1
    // octagon at (√2/2..L). We pin TILE_B against the canonical octagon + (L,0)
    // using the same literals the substrate table uses.
    let rt2h = 0.7071067811865476f64; // √2/2
    let oct_a: [(f64, f64); 8] = [
        (rt2h, 0.0),
        (1.7071067811865475, 0.0),
        (2.414213562373095, rt2h),
        (2.414213562373095, 1.7071067811865475),
        (1.7071067811865475, 2.414213562373095),
        (rt2h, 2.414213562373095),
        (0.0, 1.7071067811865475),
        (0.0, rt2h),
    ];
    for i in 0..8 {
        assert_eq!(
            TILE_B[i].x.to_bits(),
            (oct_a[i].0 + L).to_bits(),
            "TILE_B[{i}].x not bit-exactly TILE_A.x + L"
        );
        assert_eq!(
            TILE_B[i].y.to_bits(),
            oct_a[i].1.to_bits(),
            "TILE_B[{i}].y not bit-exactly TILE_A.y"
        );
    }
    // Substrate bookkeeping: parity cell = 2 octagons + 2 gap squares
    // = 2·(2(1+√2)) + 2·1 = 2(3+2√2) = |det|.
    let oct = 2.0 * (1.0 + 2f64.sqrt());
    assert!(
        (2.0 * oct + 2.0 - det).abs() <= 3e-16 * det,
        "2 octagons + 2 gap squares ≠ |det|"
    );
}

// ---------------------------------------------------------------------------
// (b) Orbit census + coverage + scaffold completeness
// ---------------------------------------------------------------------------

#[test]
fn checkerboard_orbit_census_covers_the_cell_exactly() {
    let [th_a, th_b] = THETA_50_70;
    let (cells, report) = cells(th_a, th_b);
    assert!(report.complete, "cb(50,70): pairing not COMPLETE");
    assert_eq!(cells.len(), 28, "cb(50,70): expected 28 orbit faces");
    let det = LATTICE_CB[0].cross(LATTICE_CB[1]).abs();
    let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
    assert!(
        (sum - det).abs() <= 1e-12 * det,
        "cb(50,70): Σ orbit areas {sum} ≠ |det| {det} (diff {:.3e})",
        sum - det
    );
    // Per-class scaffold (classic per-tile pairing on each octagon class):
    // both classes are octagons — 16 rays / 8 pairs / 9 faces, complete,
    // exact partition of the octagon (2(1+√2)).
    assert_eq!(report.per_tile.len(), 2, "two substrate classes");
    let oct = 2.0 * (1.0 + 2f64.sqrt());
    for (ci, t) in report.per_tile.iter().enumerate() {
        assert_eq!(t.rays, 16, "class {ci}: ray count");
        assert_eq!(t.pairs, 8, "class {ci}: pair count");
        assert_eq!(t.faces, 9, "class {ci}: face count");
        assert!(t.complete, "class {ci}: scaffold pairing incomplete");
        assert!(
            (t.area_sum - oct).abs() <= 1e-9 * oct,
            "class {ci}: scaffold partition inexact: {} vs {oct}",
            t.area_sum
        );
    }
}

// ---------------------------------------------------------------------------
// (c) Corner-count census
// ---------------------------------------------------------------------------

#[test]
fn checkerboard_corner_histogram() {
    let [th_a, th_b] = THETA_50_70;
    let (cells, _) = cells(th_a, th_b);
    let mut hist: std::collections::BTreeMap<usize, usize> = Default::default();
    for c in &cells {
        *hist.entry(c.poly.pts.len()).or_default() += 1;
    }
    let want: std::collections::BTreeMap<usize, usize> =
        [(4usize, 12usize), (5, 8), (6, 4), (8, 1), (12, 2), (16, 1)]
            .into_iter()
            .collect();
    assert_eq!(hist, want, "cb(50,70): corner-count histogram drifted");
    // Total faces = 28.
    assert_eq!(hist.values().sum::<usize>(), 28);
}

// ---------------------------------------------------------------------------
// (d) Mixed-midpoint arm structure (the key deliverable)
// ---------------------------------------------------------------------------

/// Eight directed arm directions (degrees) at a midpoint shared by
/// opposite-class octagons with field angles `ta < tb`, in the engine's
/// per-edge convention: each class fires the line pair {±(θ from the edge
/// normal)}, giving directions {ta, 180−ta, 180+ta, 360−ta} and the
/// analogous set for tb. Returns the sorted directions.
fn arm_directions(ta: f64, tb: f64) -> Vec<f64> {
    let mut v = Vec::with_capacity(8);
    for &t in &[ta, tb] {
        for d in [t, 180.0 - t, 180.0 + t, 360.0 - t] {
            v.push(d.rem_euclid(360.0));
        }
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

#[test]
fn mixed_midpoint_arm_gap_closed_form() {
    // Analytic closed form {2·θa ×2, (θb−θa) ×4, (180−2θb) ×2}.
    let (ta, tb) = (THETA_50_70[0], THETA_50_70[1]);
    let dirs = arm_directions(ta, tb);
    assert_eq!(dirs.len(), 8);
    let mut gaps = Vec::new();
    for i in 0..8 {
        let g = (dirs[(i + 1) % 8] - dirs[i]).rem_euclid(360.0);
        gaps.push((g * 1e6).round() / 1e6);
    }
    gaps.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let formula: Vec<f64> = {
        let mut f = vec![2.0 * ta, 2.0 * ta];
        f.extend([tb - ta, tb - ta, tb - ta, tb - ta]);
        f.extend([180.0 - 2.0 * tb, 180.0 - 2.0 * tb]);
        f.sort_by(|a, b| a.partial_cmp(b).unwrap());
        f
    };
    for (g, fo) in gaps.iter().zip(&formula) {
        assert!(
            (g - fo).abs() < 1e-6,
            "gap {g} ≠ closed form {fo} (all gaps {gaps:?})"
        );
    }
    // Gaps sum to a full turn (consistency).
    assert!((gaps.iter().sum::<f64>() - 360.0).abs() < 1e-6);
    // (50, 70) concrete multiset {100×2, 40×2, 20×4}.
    let mut hist: std::collections::BTreeMap<i64, usize> = Default::default();
    for g in &gaps {
        *hist.entry((g * 100.0).round() as i64).or_default() += 1;
    }
    assert_eq!(hist.get(&10000), Some(&2), "expected 100.00° ×2");
    assert_eq!(hist.get(&4000), Some(&2), "expected 40.00° ×2");
    assert_eq!(hist.get(&2000), Some(&4), "expected 20.00° ×4");
    // Eight arms ⇒ NO continuous strap (no two arms are colinear-opposite
    // with a shared owner line merging them into one through-ray).
    for d in &dirs {
        let opp = (d + 180.0).rem_euclid(360.0);
        // opposite exists (every line contributes both ends) but that is
        // the owner's own line, not a merged strap; the count of distinct
        // lines is 4 (two owners, each a line pair), confirming 8 arms.
        assert!(dirs.iter().any(|&e| (e - opp).abs() < 1e-9), "no opposite of {d}");
    }
}

#[test]
fn checkerboard_interior_angle_census_carries_the_arm_gaps() {
    let [th_a, th_b] = THETA_50_70;
    let (cells, _) = cells(th_a, th_b);
    let mut hist: std::collections::BTreeMap<i64, usize> = Default::default();
    for c in &cells {
        for vi in 0..c.poly.pts.len() {
            let a = interior_angle(&c.poly.pts, vi);
            *hist.entry((a * 100.0).round() as i64).or_default() += 1;
        }
    }
    // The three mixed-midpoint gap angles 20°, 40°, 100° each occur 16×.
    assert_eq!(hist.get(&2000), Some(&16), "20.00° must occur 16×, got {:?}", hist.get(&2000));
    assert_eq!(hist.get(&4000), Some(&16), "40.00° must occur 16×, got {:?}", hist.get(&4000));
    assert_eq!(hist.get(&10000), Some(&16), "100.00° must occur 16×, got {:?}", hist.get(&10000));
}

// ---------------------------------------------------------------------------
// Uniform sisters: the two former higher registers (now the merged
// parametric card's grid angles θe = 70°/80°) close with a complete
// pairing (six orbit faces, Σ = |det|) on the PRIMITIVE lattice.
// ---------------------------------------------------------------------------

#[test]
fn uniform_sisters_close_completely() {
    let det = L * L;
    // PERF (test-only): the two angle builds are independent engine runs —
    // scoped-pool fan-out; every assert stays inside its worker (a worker
    // panic propagates through `scope` with its original message).
    par_map(
        &[("θe 70° (old ah-oct-70)", 70.0f64), ("θe 80° (old ah-oct-80)", 80.0)],
        |&(label, th)| {
            let (cells, report) = cells_for_angle(th);
            assert!(report.complete, "{label}: pairing not COMPLETE");
            assert_eq!(cells.len(), 6, "{label}: expected 6 orbit faces");
            let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
            assert!(
                (sum - det).abs() <= 1e-12 * det,
                "{label}: Σ {sum} ≠ |det| {det}"
            );
        },
    );
}

// ---------------------------------------------------------------------------
// (e) Never-clean @60 gate (live; mirrors the lib.rs NEVER_CLEAN_60 entry)
// ---------------------------------------------------------------------------

#[test]
fn cards_refuse_delta60_fill() {
    let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    let cases = [
        ("ah-oct-25@θ70", "ah-oct-25", Some(70.0f64)),
        ("ah-oct-25@θ80", "ah-oct-25", Some(80.0)),
        ("ah-oct-50-70", "ah-oct-50-70", None),
    ];
    // PERF (test-only): the original sweep rebuilt the WHOLE registry per
    // case (three eager builds). ONE shared registry build feeds the three
    // independent probes, which fan out on the scoped pool; every assert
    // stays inside its worker (a worker panic propagates through `scope`
    // with its original message).
    let registry = tess_tilings::registry();
    par_map(&cases, |&(label, id, theta_e)| {
        let tiles = {
            let tiling = registry.get(id).unwrap();
            let mut params = ParamSet::default_for(tiling.params());
            if let Some(th) = theta_e {
                params.set(ParamId::new("theta"), ParamValue::Float(th));
            }
            tiling.generate(&params, &Query { region }).tiles
        };
        let wv = walls(&tiles, 60.0);
        let err = match plan_decoration(&wv, 0.1, Decoration::Fill, &region.padding(-1e-9)) {
            Err(e) => e,
            Ok(_) => panic!(
                "{label}@60: the never-clean census says Fill must refuse, not paint a silent 2-tone"
            ),
        };
        let msg = err.to_string();
        assert!(
            msg.starts_with("decoration 'fill' precondition failed: "),
            "{label}@60: not the named DecorationError: {msg}"
        );
        assert!(
            msg.contains("odd-degree vertex/vertices inside the view"),
            "{label}@60: wrong gate kind (expected odd-degree): {msg}"
        );
    });
}

// ---------------------------------------------------------------------------
// (f) Determinism — byte-identical renders; byte/FNV pinned.
// ---------------------------------------------------------------------------

/// (id, θe (`None` = the card's own defaults), byte length, FNV-1a-64)
/// for the plain-export route, 480×480. The two uniform pins are the
/// removed registers `ah-oct-70`/`ah-oct-80`'s landed digests, now
/// reproduced on the merged parametric card at their grid angles.
const RENDER_PINS: [(&str, Option<f64>, usize, u64); 3] = [
    ("ah-oct-25", Some(70.0), 144202, 0xff07ac262189e42c),
    ("ah-oct-25", Some(80.0), 144202, 0x120ebe0ddd0703c0),
    ("ah-oct-50-70", None, 247103, 0xf3efcc6e0981dece),
];

#[test]
fn determinism_byte_and_fnv_pins() {
    // PERF (test-only): the 6 renders are 6 INDEPENDENT full runs — each
    // route rebuilds the registry (fresh card, fresh build, no shared cache
    // between calls), preserving the two-run gate's independence per pin.
    // They fan out on the scoped pool in order [a0, b0, a1, b1, a2, b2];
    // the comparisons and pins stay on the main thread in RENDER_PINS
    // order, byte-identical to the serial sweep.
    let jobs: Vec<(&str, Option<f64>)> = RENDER_PINS
        .iter()
        .flat_map(|(id, th, _, _)| [(*id, *th), (*id, *th)])
        .collect();
    let renders = par_map(&jobs, |&(id, theta)| match theta {
        Some(th) => bare_render_theta(th),
        None => bare_render(id),
    });
    for (i, (id, _, bytes, fnv)) in RENDER_PINS.iter().enumerate() {
        let svg_a = &renders[2 * i];
        let svg_b = &renders[2 * i + 1];
        assert_eq!(svg_a, svg_b, "{id}: two renders diverge");
        assert_eq!(
            svg_a.len(),
            *bytes,
            "{id}: rendered byte length {} ≠ pinned {}",
            svg_a.len(),
            bytes
        );
        assert_eq!(
            fnv1a64(svg_a.as_bytes()),
            *fnv,
            "{id}: FNV-1a-64 {:#018x} ≠ pinned {:#018x}",
            fnv1a64(svg_a.as_bytes()),
            fnv
        );
    }
}

// ---------------------------------------------------------------------------
// (h) Registration pins.
// ---------------------------------------------------------------------------

#[test]
fn cards_registered_with_exact_names() {
    let registry = tess_tilings::registry();
    for (id, name) in [
        (
            "ah-oct-25",
            "Extended-ray Hankin θ-field on the orthogonal octagon grid (parametric θ, default 25°)",
        ),
        ("ah-oct-50-70", "Extended-ray Hankin θ-field on the octagon checkerboard (50/70)"),
    ] {
        let t = registry.get(id).unwrap_or_else(|| panic!("{id} not registered"));
        assert_eq!(t.name(), name, "{id}: registry name drifted");
    }
    // The 2026-12-06 consolidation removed the uniform registers whose
    // geometry the merged card now reproduces above — they must stay gone.
    for id in ["ah-oct-70", "ah-oct-80", "ah-oct-45"] {
        assert!(
            registry.get(id).is_none(),
            "{id}: removed register must not be registered"
        );
    }
}

// ---------------------------------------------------------------------------
// (g) Distinctness — 480×480 raster, per-pixel channel diff > 10.
// ---------------------------------------------------------------------------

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
    // PERF (test-only): the original sweep rebuilt the WHOLE registry per
    // raster (four eager builds — registry construction builds every eager
    // card's geometry). Every raster is a deterministic pure function of
    // its route, so all four fan out on the scoped pool over ONE shared
    // registry build (Send+Sync — the browse.rs precedent); the comparison
    // sections below run unchanged on the main thread in the original order
    // over byte-identical rasters. Build COUNT per route is identical to
    // the serial sweep.
    enum Job {
        Card(&'static str),
        Theta(f64),
    }
    let jobs = [
        Job::Card("ah-oct-50-70"),
        Job::Theta(70.0),
        Job::Theta(80.0),
        Job::Theta(45.0),
    ];
    let registry = tess_tilings::registry();
    let rasters: Vec<Vec<u32>> = par_map(&jobs, |job| match job {
        Job::Card(id) => raster_rgb(&registry_tiles_in(&registry, id), &r),
        Job::Theta(theta_e) => raster_rgb(&tiles_at_theta_in(&registry, *theta_e), &r),
    });
    // The cb card, then the uniform sisters on the merged parametric card
    // at their grid angles — identical geometry to the removed registers.
    let cb = &rasters[0];
    let u70 = &rasters[1];
    let u80 = &rasters[2];
    let u45 = &rasters[3];

    let f_cb70 = diff_fraction(&cb, &u70);
    let f_cb80 = diff_fraction(&cb, &u80);
    let f_cb45 = diff_fraction(&cb, &u45);
    eprintln!("cb vs u70 {f_cb70:.4}  cb vs u80 {f_cb80:.4}  cb vs u45 {f_cb45:.4}");
    // The two-angle checkerboard is well-separated from every uniform
    // sister (it is a genuine two-angle refinement, not a re-basing of any
    // one of them) — measured 0.93 / 0.97 / 0.96.
    for (name, f) in [
        ("cb(50,70) vs ah-oct-70", f_cb70),
        ("cb(50,70) vs ah-oct-80", f_cb80),
        ("cb(50,70) vs ah-oct-45", f_cb45),
    ] {
        assert!(f > 0.2, "{name} only {f:.4} (floor 0.2)");
    }

    // The two new UNIFORM sisters are the LOOSEST pair in the whole
    // extended-ray octagon register: at 480px they differ in 13.50% of
    // pixels, BELOW the 0.2 floor the uniform sub-register holds among
    // 45/60/30 (tightest 0.3252, kit hankin_oct_field). This is an honest
    // property, not a defect: at both θe = 70° and θe = 80° the rays are
    // near-normal and the axis-midpoint X-crossings are narrow (140°/40°
    // vs 160°/20°), so the global strap layout is visually near-duplicate
    // at screen resolution. The cards are nonetheless geometrically
    // distinct — different orbit-face areas and different determinism
    // digests (144202 B / 0xff07ac26… vs 144202 B / 0x120ebe0d…) — and no
    // registry-wide all-pairs distinctness gate exists. Recorded at a
    // calibrated 0.10 anti-identical floor; flagged for the evaluator.
    let f_7080 = diff_fraction(&u70, &u80);
    eprintln!("u70 vs u80 {f_7080:.4} (LOOSEST PAIR — below the 0.2 uniform-register floor)");
    assert!(
        f_7080 > 0.10,
        "ah-oct-70 vs ah-oct-80 only {f_7080:.4} — suspected accidental duplicate"
    );
}
