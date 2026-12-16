//! AH-8 kit test — the "accuracy" / honesty gate for the merged parametric
//! card `ah-hsq-60-60` (defaults θK 60°/60°; module `ah_param` over the
//! measured builders of `hankin_hex_field_ah8`) — Hankin theta-field
//! orthogonal hexagons + complementary squares, STITCH composition.
//!
//! The 2026-12-06 consolidation merged the two orthogonal-hexagon registers
//! (`ah-hsq-60-60`, `ah-hsq-60-90`) into ONE card with editable hexagon and
//! square Kaplan angles (`theta_k_hex`, `theta_k_sq`). The removed
//! `ah-hsq-60-90` stays reachable at (60°, 90°): gate (d) pins its landed
//! digest **through the card's parameters** (measured 2026-12-07: exact).
//!
//! What this pins (all gates are live; none is optional). The presentation is
//! the RAY-ONLY one (substrate suppression, AH-7 pattern, user directive
//! 2026-12-02): the emitted cells are the merged faces of the global ray
//! arrangement over the two in-cell tiles, seeded by congruence cluster,
//! arranged through [`hankin::build_cells_ray_faces`] — the hexagon/square
//! substrates are construction scaffolding and are not rendered. The
//! per-class greedy pairing on the two in-cell tiles stays the construction
//! scaffold and is asserted per class.
//!
//! - **(a) Table exactness.** The substrate (hexagon + square, supercell basis
//!   [(3,0),(0,√3)]) is re-derived from the pinned constants: per-lattice-cell
//!   area = hexagon area (3√3 − 3/2) + square area (3/2) = 3√3 = |det|; the
//!   substrate interior-angle table is pinned.
//! - **(b) Per-class scaffold completeness + merged partition exactness.**
//!   `cells_for_angles` is re-run per card; each of the two returned
//!   [`HankinReport`]s must report `complete == true` with per-class Σ face
//!   areas within 1e-9 of the scaffold tile areas (hexagon 3√3 − 3/2, square
//!   3/2). The **merged** ray-face cell list then carries the render contract:
//!   the orbit representatives fill the supercell exactly once (Σ face
//!   areas = |det| = 3√3 to 1e-9) and every edge class, modulo the supercell
//!   lattice, is shared by exactly 2 cells (torus edge parity).
//! - **(c) Fine-grid coverage.** 0.04-step grid over [0,3)×[0,√3), 9 supercell
//!   translates: every sample covered by exactly one substrate cell — 0 wrong,
//!   0 gaps.
//! - **(d) Determinism + register reachability.** Two renders through the
//!   exact CLI plain-export route (`main.rs`
//!   `render_svg_with_options`, region 480×480 @
//!   scale 1.0) are byte-identical, and the byte length and FNV-1a-64 (the
//!   pane's digest convention) are pinned to both landed registers, produced
//!   through the merged card's `theta_k_*` parameters.
//! - **(f) Registration + parameter surface.** Exact id and name, the
//!   `theta_k_hex`/`theta_k_sq` specs (bounds/step/defaults/labels, declared
//!   after scale and rotation), sensitivity across the angle square, the
//!   honest refusal contract LIVE on the pair the closure gate rejects
//!   ((90°, 90°) — the engine's orbit-closure witness never closes there),
//!   refusal-sentinel caching, and the cache behavior.
//! - **(e) Distinctness rasters.** The card's 480×480 raster (the engine's
//!   own `tess_core::raster::raster`, identity palette → `paint::PALETTE`,
//!   mirroring the GUI mapping) is compared against the raster of the
//!   kit-internal uniform baselines (`uniform_baseline` at 30/45/60°) and the
//!   other hsq card and the `ah-col-*` / `ah-3col-*` / `ah-check-*` family
//!   cards: the fraction of pixels whose any channel differs by more than 10
//!   must stay above a floor. `ah-hsq-60-60` is the SAME construction as
//!   `uniform_baseline(60.0)` (both are `cells_for_angles([60.0, 60.0])`), so
//!   the 60° baseline comparison for that card is skipped by design. The 80°
//!   and 90° uniform baselines are NOT pinned: the engine's orbit-closure
//!   witness never closes for θe = 10°/0° on both classes (the `[80,80]` and
//!   `[90,90]` configurations panic at `hankin.rs:717`), so the kit re-runs
//!   them through [30,45,60] only.
//!
//! The module's public surfaces are used unchanged; the kit writes no files
//! and touches no code — it only verifies and records.
// T-9 feature gate: the kit consumes the islamic family (hankin
// substrate modules + islamic-gated imports/cards) — islamic-only.
#![cfg(feature = "islamic")]

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamId, ParamKind, ParamSet, ParamValue};
use tess_core::previews::fnv1a64;
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_core::Tiling;
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};
use tess_tilings::families::islamic::ah_param::{
    self, REFUSAL_MESSAGE, THETA_K_A_ID, THETA_K_B_ID, THETA_K_C_ID, THETA_K_HEX_ID,
    THETA_K_ISLAND_ID, THETA_K_RING_ID, THETA_K_SQ_ID,
};
use tess_tilings::families::islamic::hankin_hex_field_ah8::{
    cells_for_angles, uniform_baseline, SQ3, THETA_K_HEX, THETA_K_SQ,
};

// ---------------------------------------------------------------------------
// The two cards, keyed with their per-class theta-K pairs.
// ---------------------------------------------------------------------------

const CARDS: [(&str, [f64; 2]); 2] = [
    ("ah-hsq-60-60", [THETA_K_HEX, THETA_K_HEX]),
    ("ah-hsq-60-90", [THETA_K_HEX, THETA_K_SQ]),
];

// ---------------------------------------------------------------------------
// Substrate geometry — private to the module; the kit re-derives the same
// constants (the module's own H/C statics are unreachable from tests).
// ---------------------------------------------------------------------------

const H_SUB: f64 = 0.8660254037844386; // √3/2
const C_SUB: f64 = 0.6339745962155614; // (3−√3)/2

/// The stretched flat-top hexagon tile (6 verts CCW, in-cell position).
const TILE_HEX: [Vec2; 6] = [
    Vec2::new(1.5, 0.0),
    Vec2::new(C_SUB, H_SUB),
    Vec2::new(-C_SUB, H_SUB),
    Vec2::new(-1.5, 0.0),
    Vec2::new(-C_SUB, -H_SUB),
    Vec2::new(C_SUB, -H_SUB),
];

/// The rotated-45° square tile (4 verts CCW, bottom→right→top→left).
const TILE_SQ: [Vec2; 4] = [
    Vec2::new(1.5, 0.0),
    Vec2::new(3.0 - C_SUB, H_SUB),
    Vec2::new(1.5, SQ3),
    Vec2::new(C_SUB, H_SUB),
];

// ---------------------------------------------------------------------------
// CLI's 480×480 @ scale-1.0 export region: 20×20 world units centered on
// the origin (the census's capture size).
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
            partials.push(handle.join().expect("ah8 worker panicked"));
        }
    });
    partials.into_iter().flatten().collect()
}

fn base_params(tiling: &dyn Tiling) -> ParamSet {
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params
}

/// The former checkerboard registers (this kit's family comparators) and
/// their (island θK, ring θK) pairs on the merged checkerboard card.
const CHECK_PAIRS: [(&str, [f64; 2]); 3] = [
    ("ah-check-30-60", [30.0, 60.0]),
    ("ah-check-45-60", [45.0, 60.0]),
    ("ah-check-20-80", [20.0, 80.0]),
];

/// Wave-2 (2026-12-15): former column/tricolor comparator registers
/// absorbed into the parametric carriers — (former id) → (carrier id,
/// θK overrides at the register). The carrier reproduces each register
/// bit-identically at its pair/triple (pinned by the `ah_param` identity
/// tests), so the distinctness floors below reproduce exactly.
fn wave2_route(id: &str) -> Option<(&'static str, Vec<(&'static ParamId, f64)>)> {
    match id {
        "ah-col-20-80" => Some((
            "ah-col-35-60",
            vec![(&THETA_K_A_ID, 20.0), (&THETA_K_B_ID, 80.0)],
        )),
        "ah-col-30-60" => Some((
            "ah-col-45-60",
            vec![(&THETA_K_A_ID, 30.0), (&THETA_K_B_ID, 60.0)],
        )),
        "ah-3col-30-45-60" => Some((
            "ah-3col-45-60-67p5",
            vec![
                (&THETA_K_A_ID, 30.0),
                (&THETA_K_B_ID, 45.0),
                (&THETA_K_C_ID, 60.0),
            ],
        )),
        _ => None,
    }
}

/// The route for one id over ONE shared registry build (PERF helper: this
/// used to rebuild the whole registry per call — the eager card construction
/// dominated the suite). A former orthogonal-hexagon register goes through
/// the merged parametric card at its (hexagon θK, square θK) pair, a former
/// checkerboard comparator through the merged checkerboard card at its pair
/// (both digest-identical to the removed registers — gate (d)); a
/// wave-2-absorbed column/tricolor comparator through its carrier at its
/// θK overrides; any other id goes through the registry at its own defaults.
fn tiles_480_in(registry: &tess_core::Registry, id: &str) -> Vec<Tile> {
    let r = region_480();
    let (tiling, params) = {
        if let Some((_, [hex_k, sq_k])) = CARDS.iter().find(|(c, _)| *c == id) {
            let t = registry
                .get("ah-hsq-60-60")
                .expect("merged parametric hexagon card registered");
            let mut p = base_params(t);
            p.set(THETA_K_HEX_ID, ParamValue::Float(*hex_k));
            p.set(THETA_K_SQ_ID, ParamValue::Float(*sq_k));
            (t, p)
        } else if let Some((_, [island, ring])) = CHECK_PAIRS.iter().find(|(c, _)| *c == id) {
            let t = registry
                .get("ah-check-45-60")
                .expect("merged parametric checkerboard card registered");
            let mut p = base_params(t);
            p.set(THETA_K_ISLAND_ID, ParamValue::Float(*island));
            p.set(THETA_K_RING_ID, ParamValue::Float(*ring));
            (t, p)
        } else if let Some((carrier, overrides)) = wave2_route(id) {
            let t = registry.get(carrier).expect("wave-2 carrier registered");
            let mut p = base_params(t);
            for (pid, val) in overrides {
                p.set(*pid, ParamValue::Float(val));
            }
            (t, p)
        } else {
            let t = registry.get(id).expect("card registered");
            (t, base_params(t))
        }
    };
    let res = tiling.generate(&params, &Query { region: r });
    assert!(
        res.message.is_none(),
        "card {id} refused: {:?}",
        res.message
    );
    res.tiles
}

/// The fresh-build route: one full registry build per call (no shared card
/// cache between calls). Kept for the determinism gate, whose two runs per
/// carrier must be independent full builds.
fn tiles_480(id: &str) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    tiles_480_in(&registry, id)
}

/// The pane's render through the EXACT CLI plain-export route.
fn bare_render(id: &str) -> String {
    let tiles = tiles_480(id);
    let r = region_480();
    tess_core::svg::render_svg_with_options(&tiles, &r, ColorMode::Pattern, tess_core::svg::RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: tess_core::svg::AperiodicToggles {
            highlight_reflected: false,
            large_tile_outline: false,
        }, marks: None, insets: None, ..Default::default() })
}

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

fn poly_area(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() * 0.5
}

/// Minimum interior angle over the polygon's vertices, in degrees.
fn min_interior_angle(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut m: f64 = 1e9;
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let next = pts[(i + 1) % n];
        let p = pts[i];
        let din = Vec2::new(p.x - prev.x, p.y - prev.y);
        let dout = Vec2::new(next.x - p.x, next.y - p.y);
        let cross = din.x * dout.y - din.y * dout.x;
        let dot = din.x * dout.x + din.y * dout.y;
        let turn = cross.atan2(dot).to_degrees();
        m = m.min(180.0 - turn);
    }
    m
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

/// Quantize a real to the 1e-6 grid.
fn q6(v: f64) -> i64 {
    (v * 1e6).round() as i64
}

/// Fractional part on the 1e-6 grid with wrap.
fn fr6(v: f64) -> i64 {
    (((v.fract() + 1.0) % 1.0) * 1e6).round() as i64 % 1_000_000
}

/// Lattice coordinates w.r.t. the supercell basis [(3,0),(0,√3)]
/// (p = u.x·l1 + u.y·l2, det = 3√3).
fn lat_u(p: Vec2) -> (f64, f64) {
    let det = 3.0 * SQ3;
    let cross_p_l2 = p.x * SQ3 - p.y * 0.0;
    let cross_l1_p = 3.0 * p.y - 0.0 * p.x;
    (cross_p_l2 / det, cross_l1_p / det)
}

/// Point-in-polygon (ray-cast); points ON an edge are excluded (the
/// in/out probe offsets 0.01 inside/outside, so boundary points never
/// appear).
fn polygon_contains(pts: &[Vec2], p: Vec2) -> bool {
    let n = pts.len();
    let mut inside = false;
    for i in 0..n {
        let j = (i + 1) % n;
        let a = pts[i];
        let b = pts[j];
        if (a.y > p.y) != (b.y > p.y) {
            let x_at_y = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
            if p.x < x_at_y {
                inside = !inside;
            }
        }
    }
    inside
}

/// The substrate cells for the 9 supercell translates around the origin.
fn substrate_cells() -> Vec<Vec<Vec2>> {
    let mut all: Vec<Vec<Vec2>> = Vec::new();
    for m_i in -1i32..=1 {
        for m_j in -1i32..=1 {
            let shift = Vec2::new(3.0 * m_i as f64, SQ3 * m_j as f64);
            for poly in [&TILE_HEX[..], &TILE_SQ[..]] {
                let pts: Vec<Vec2> = poly.iter().map(|p| *p + shift).collect();
                all.push(pts);
            }
        }
    }
    all
}

// ---------------------------------------------------------------------------
// (a) Table exactness — the substrate derivation.
// ---------------------------------------------------------------------------

#[test]
fn table_exactness() {
    let hex_area = poly_area(&TILE_HEX);
    let sq_area = poly_area(&TILE_SQ);
    assert!(
        (hex_area - (3.0 * SQ3 - 1.5)).abs() < 1e-15,
        "hexagon area {hex_area:.15} ≠ 3√3 − 3/2 ({:.15})",
        3.0 * SQ3 - 1.5
    );
    assert!(
        (sq_area - 1.5).abs() < 1e-15,
        "square area {sq_area:.15} ≠ 3/2"
    );
    let supercell = hex_area + sq_area;
    assert!(
        (supercell - 3.0 * SQ3).abs() < 1e-15,
        "per-lattice-cell substrate area {supercell:.15} ≠ 3√3 ({:.15})",
        3.0 * SQ3
    );
    // flat interior-angle table sanity: 6 hex interior angles, 90° at
    // the (±1.5, 0) vertices and 135° at the four (±c, ±h) vertices.
    let hex_angles: Vec<f64> = interior_angles(&TILE_HEX);
    let mut sorted = hex_angles.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    for (i, &expected) in [90.0, 90.0, 135.0, 135.0, 135.0, 135.0].iter().enumerate() {
        assert!(
            (sorted[i] - expected).abs() < 1e-9,
            "hex interior angle #{i} = {:.9}°, expected {expected:.9}°",
            sorted[i]
        );
    }
    // square: all 4 angles 90°
    let sq_angles = interior_angles(&TILE_SQ);
    for (i, &a) in sq_angles.iter().enumerate() {
        assert!(
            (a - 90.0).abs() < 1e-9,
            "square interior angle #{i} = {a:.9}°, expected 90°"
        );
    }
}

// ---------------------------------------------------------------------------
// (b) Per-class scaffold completeness + merged partition exactness.
// ---------------------------------------------------------------------------

#[test]
fn per_class_completeness_and_merged_partition() {
    // PERF (test-only): the per-card builds are independent engine runs —
    // scoped-pool fan-out; every assert/record stays inside its worker (a
    // worker panic propagates through `scope` with its original message).
    par_map(&CARDS, |&(id, angles)| {
        let (cells, reports) = cells_for_angles(angles);
        assert_eq!(reports.len(), 2, "{id}: test expects both classes");
        for (class, report) in reports.iter().enumerate() {
            let theta_k = angles[class];
            assert!(
                report.complete,
                "{id} class {class} (θK={theta_k}°): engine reported incomplete pairing — refusing"
            );
            for tile in report.per_tile.iter() {
                let diff = (tile.area_sum - tile.tile_area).abs();
                assert!(
                    diff < 1e-9,
                    "{id} class {class} (θK={theta_k}°): scaffold face partition inexact — Σ faces − tile area = {diff:.2e}"
                );
                let expected_area = if class == 0 { 3.0 * SQ3 - 1.5 } else { 1.5 };
                assert!(
                    (tile.tile_area - expected_area).abs() < 1e-9,
                    "{id} class {class} (θK={theta_k}°): tile area {:.12} ≠ {expected_area:.12}",
                    tile.tile_area
                );
                eprintln!(
                    "{id} class {class} (θK={theta_k}°): scaffold complete, {} rays, {} pairs, {} faces, Σ={:.12}",
                    tile.rays, tile.pairs, tile.faces, tile.area_sum
                );
            }
        }
        // Merged ray-face partition, witness 1: the orbit representatives
        // fill the supercell exactly once.
        let total: f64 = cells.iter().map(|c| poly_area(&c.poly.pts)).sum();
        assert!(
            (total - 3.0 * SQ3).abs() < 1e-9,
            "{id}: merged orbit areas {total:.12} ≠ 3√3 ({:.12})",
            3.0 * SQ3
        );
        // Witness 2: torus edge parity. Canonicalize every cell edge by
        // (lattice delta, fractional anchor) — translation-invariant keys —
        // and require each class to appear exactly twice (both sides).
        let mut edges: std::collections::BTreeMap<(i64, i64, i64, i64), usize> =
            std::collections::BTreeMap::new();
        for c in &cells {
            let pts = &c.poly.pts;
            for i in 0..pts.len() {
                let (a, b) = (lat_u(pts[i]), lat_u(pts[(i + 1) % pts.len()]));
                let (a, b) = if (fr6(a.0), fr6(a.1)) <= (fr6(b.0), fr6(b.1)) {
                    (a, b)
                } else {
                    (b, a)
                };
                let key = (q6(b.0 - a.0), q6(b.1 - a.1), fr6(a.0), fr6(a.1));
                *edges.entry(key).or_default() += 1;
            }
        }
        let bad: Vec<_> = edges.iter().filter(|(_, n)| **n != 2).collect();
        assert!(
            bad.is_empty(),
            "{id}: torus edge parity broken — {} of {} edge classes not shared by exactly 2 cells: {:?}",
            bad.len(),
            edges.len(),
            bad.iter().take(4).collect::<Vec<_>>()
        );
        eprintln!(
            "{id}: merged partition — {} orbit faces, Σ area = {total:.12}, {} edge classes all paired exactly twice",
            cells.len(),
            edges.len()
        );
    });
}

// ---------------------------------------------------------------------------
// (b-ii) Merged face census — exact per-cell runs, min area, min angle.
// ---------------------------------------------------------------------------

/// Sorted, grouped list of (angle°, count) runs for one polygon's interior
/// angles (runs merge within 0.01°; the runs are exact 60/90/105/120/150/
/// 210/255 in both cards).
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

#[test]
fn merged_face_census() {
    // Per-card merged census pins (measured on the engine output; runs are
    // (angle°, count), sorted):
    //   60-60: 5 cells — 2×hex(6, 105×2/120×3/150×1) + oct(8, 120×4/150×4)
    //          + oct(8, 60×4/210×4) + dodec(12, 60×6/210×2/255×4)
    //   60-90: 4 cells — 2×hex(6, 90×1/105×2/120×1/150×2) + oct(8, 90×2/150×6)
    //          + dodec(12, 60×6/210×2/255×4)
    struct Expect {
        cells: usize,
        vertex_counts: Vec<usize>,
        min_area: f64,
        min_angle: f64,
        runs: Vec<Vec<(f64, usize)>>,
    }
    let expected: [(&str, [f64; 2], Expect); 2] = [
        (
            "ah-hsq-60-60",
            [THETA_K_HEX, THETA_K_HEX],
            Expect {
                cells: 5,
                vertex_counts: vec![6, 6, 8, 8, 12],
                min_area: 0.5490381057,
                min_angle: 60.0,
                runs: vec![
                    vec![(105.0, 2), (120.0, 3), (150.0, 1)],
                    vec![(105.0, 2), (120.0, 3), (150.0, 1)],
                    vec![(120.0, 4), (150.0, 4)],
                    vec![(60.0, 4), (210.0, 4)],
                    vec![(60.0, 6), (210.0, 2), (255.0, 4)],
                ],
            },
        ),
        (
            "ah-hsq-60-90",
            [THETA_K_HEX, THETA_K_SQ],
            Expect {
                cells: 4,
                vertex_counts: vec![6, 6, 8, 12],
                min_area: 1.1581714755,
                min_angle: 60.0,
                runs: vec![
                    vec![(90.0, 1), (105.0, 2), (120.0, 1), (150.0, 2)],
                    vec![(90.0, 1), (105.0, 2), (120.0, 1), (150.0, 2)],
                    vec![(90.0, 2), (150.0, 6)],
                    vec![(60.0, 6), (210.0, 2), (255.0, 4)],
                ],
            },
        ),
    ];
    // PERF (test-only): the two card builds are independent engine runs —
    // scoped-pool fan-out; every census assert stays inside its worker (a
    // worker panic propagates through `scope` with its original message).
    par_map(&expected, |(id, angles, exp)| {
        let (cells, _reports) = cells_for_angles(*angles);
        assert_eq!(cells.len(), exp.cells, "{id}: expected {} orbit faces, got {}", exp.cells, cells.len());
        let vertex_counts: Vec<usize> = cells.iter().map(|c| c.poly.pts.len()).collect();
        assert_eq!(
            vertex_counts, exp.vertex_counts,
            "{id}: face vertex counts drifted — {:?} vs expected {:?}",
            vertex_counts, exp.vertex_counts
        );
        let areas: Vec<f64> = cells.iter().map(|c| poly_area(&c.poly.pts)).collect();
        let min_area = areas.iter().cloned().fold(1e9, f64::min);
        assert!(
            min_area >= exp.min_area * 0.99,
            "{id}: min face area {min_area:.10} below expected {:.10}",
            exp.min_area
        );
        let min_angle = cells.iter().map(|c| min_interior_angle(&c.poly.pts)).fold(1e9, f64::min);
        assert!(
            min_angle >= exp.min_angle - 0.05,
            "{id}: min interior angle {min_angle:.3}° below expected {:.3}°",
            exp.min_angle
        );
        for (i, cell) in cells.iter().enumerate() {
            let runs = sorted_angle_runs(&cell.poly.pts);
            assert_eq!(
                runs.len(),
                exp.runs[i].len(),
                "{id} cell {i}: expected {} angle runs, got {:?}",
                exp.runs[i].len(), runs
            );
            for (j, (value, count)) in runs.iter().enumerate() {
                let (ev, en) = exp.runs[i][j];
                assert!(
                    (value - ev).abs() < 1e-4,
                    "{id} cell {i} run {j}: {value:.6}° ≠ expected {ev}°"
                );
                assert_eq!(
                    *count, en,
                    "{id} cell {i} run {j}: angle {value:.4}° count {count} ≠ expected {en}"
                );
            }
        }
        eprintln!(
            "{id}: {} faces, min area={min_area:.10}, min interior={min_angle:.3}°, Σ={:.12}",
            cells.len(),
            areas.iter().sum::<f64>()
        );
    });
}

// ---------------------------------------------------------------------------
// (c) Substrate fine-grid coverage — 0.04-step grid over the supercell.
// ---------------------------------------------------------------------------

#[test]
fn partition_substrate_fine_grid() {
    let substrate = substrate_cells();
    let mut covered = 0usize;
    let mut wrong = 0usize;
    let mut x = 0.02;
    while x < 3.0 {
        let mut y = 0.02;
        while y < SQ3 {
            let p = Vec2::new(x, y);
            let mut covers = 0usize;
            for pts in substrate.iter() {
                if polygon_contains(pts, p) {
                    covers += 1;
                }
            }
            covered += 1;
            if covers != 1 {
                wrong += 1;
                eprintln!("    covered {} times at ({x:.3}, {y:.3})", covers);
            }
            y += 0.04;
        }
        x += 0.04;
    }
    assert_eq!(wrong, 0, "substrate fine grid: {wrong}/{covered} samples not covered exactly once");
    eprintln!("substrate fine grid: {covered} samples, 0 wrong");
}

// ---------------------------------------------------------------------------
// (d) Determinism — byte-identical renders; byte/FNV pinned (the pane's
// digest convention). Re-measured after the M290 ray-only rewrite.
// ---------------------------------------------------------------------------

const EXPECTED_SVG_BYTES: [usize; 2] = [128195, 107315];
const EXPECTED_FNV: [u64; 2] = [0x6da27bb73b27c905, 0x0341833bef7eadc6];

#[test]
fn determinism_byte_and_fnv_pins() {
    // PERF (test-only): the four renders are four INDEPENDENT full runs —
    // each `bare_render` builds a fresh registry (fresh card, fresh build,
    // no shared cache between calls), preserving the two-run gate's
    // independence per carrier. They fan out on the scoped pool in order
    // [a0, b0, a1, b1]; the comparisons and pins stay on the main thread in
    // carrier order, byte-identical to the serial sweep.
    let jobs: Vec<&str> = CARDS.iter().flat_map(|(id, _)| [*id, *id]).collect();
    let renders = par_map(&jobs, |id| bare_render(id));
    for (i, (id, _angles)) in CARDS.iter().enumerate() {
        let svg_a = &renders[2 * i];
        let svg_b = &renders[2 * i + 1];
        assert_eq!(
            svg_a.len(),
            svg_b.len(),
            "{id}: two renders have different byte lengths"
        );
        assert!(
            svg_a == svg_b,
            "{id}: two renders diverge ({:#x} vs {:#x})",
            fnv1a64(svg_a.as_bytes()),
            fnv1a64(svg_b.as_bytes())
        );
        assert_eq!(
            svg_a.len(),
            EXPECTED_SVG_BYTES[i],
            "{id}: rendered byte length {:#x} ≠ pinned {:#x}",
            svg_a.len(),
            EXPECTED_SVG_BYTES[i]
        );
        assert_eq!(
            fnv1a64(svg_a.as_bytes()),
            EXPECTED_FNV[i],
            "{id}: FNV-1a-64 0x{:016x} ≠ pinned 0x{:016x}",
            fnv1a64(svg_a.as_bytes()),
            EXPECTED_FNV[i]
        );
        eprintln!(
            "{id}: RENDER BYTES {:#x} FNV-1a-64 0x{:016x} (pinned)",
            svg_a.len(),
            fnv1a64(svg_a.as_bytes())
        );
    }
}

// ---------------------------------------------------------------------------
// (e) Distinctness — 480×480 raster |diff|>10 floor.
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

fn baseline_tiles(theta_k: f64) -> Vec<Tile> {
    let baseline = uniform_baseline(theta_k);
    let mut params = ParamSet::default_for(baseline.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    let r = region_480();
    let res = baseline.generate(&params, &Query { region: r });
    assert!(
        res.message.is_none(),
        "uniform baseline (θK={theta_k}°) refused: {:?}",
        res.message
    );
    res.tiles
}

#[test]
fn distinctness_against_baselines_and_family() {
    let r = region_480();
    // PERF (test-only): the original sweep rebuilt the WHOLE registry per
    // routed id (11 rebuilds — registry construction eagerly builds every
    // eager card's geometry). Every raster is a deterministic pure function
    // of its route, so all 14 fan out on the scoped pool over ONE shared
    // registry build (Send+Sync — the browse.rs precedent); the comparison
    // sections below run unchanged on the main thread in the original
    // order over byte-identical rasters.
    enum Job {
        Card(&'static str),
        Baseline(f64),
    }
    let jobs: [Job; 14] = [
        Job::Card("ah-hsq-60-60"),
        Job::Card("ah-hsq-60-90"),
        Job::Baseline(30.0),
        Job::Baseline(45.0),
        Job::Baseline(60.0),
        Job::Card("ah-col-20-80"),
        Job::Card("ah-col-35-60"),
        Job::Card("ah-col-45-60"),
        Job::Card("ah-col-30-60"),
        Job::Card("ah-3col-30-45-60"),
        Job::Card("ah-3col-45-60-67p5"),
        Job::Card("ah-check-30-60"),
        Job::Card("ah-check-45-60"),
        Job::Card("ah-check-20-80"),
    ];
    let registry = tess_tilings::registry();
    let rasters_all: Vec<Vec<u32>> = par_map(&jobs, |job| match job {
        Job::Card(id) => raster_rgb(&tiles_480_in(&registry, id), &r),
        Job::Baseline(theta_k) => raster_rgb(&baseline_tiles(*theta_k), &r),
    });
    let hsq_60 = &rasters_all[0];
    let hsq_90 = &rasters_all[1];

    // Uniform baselines (Kit-internal; NOT registered). NOTE: 80° and 90°
    // baselines are NOT used — the engine's orbit-closure witness never
    // closes for θe = 10°/0° on both classes ([80,80] and [90,90] panic at
    // hankin.rs:717). 60-60 IS the same construction as uniform_baseline
    // (60.0) — both are cells_for_angles([60.0, 60.0]) — so its 60° baseline
    // comparison is SKIPPED by design; 60-90 is genuinely distinct from it.
    let u30 = &rasters_all[2];
    let u45 = &rasters_all[3];
    let u60 = &rasters_all[4];

    // The other hsq card.
    let frac = diff_fraction(hsq_60, hsq_90);
    eprintln!("60-60 vs 60-90: {frac:.4}");
    assert!(
        frac > 0.2,
        "60-60 and 60-90 are too similar: {frac:.4}"
    );

    // Uniform baselines vs each card.
    for (base, base_name, card, card_name, floor) in [
        (u30, "u30", hsq_60, "60-60", 0.1),
        (u45, "u45", hsq_60, "60-60", 0.5),
        (u30, "u30", hsq_90, "60-90", 0.3),
        (u45, "u45", hsq_90, "60-90", 0.3),
        (u60, "u60", hsq_90, "60-90", 0.2),
    ] {
        let frac = diff_fraction(card, base);
        eprintln!("{card_name} vs {base_name}: {frac:.4}");
        assert!(
            frac > floor,
            "{card_name} vs {base_name} only {frac:.4} (floor {floor})"
        );
    }

    // ah-col-*/ah-3col-* / ah-check-* family cards (public registry route).
    let others: [(&str, f64); 9] = [
        ("ah-col-20-80", 0.2),
        ("ah-col-35-60", 0.2),
        ("ah-col-45-60", 0.2),
        ("ah-col-30-60", 0.2),
        ("ah-3col-30-45-60", 0.5),
        ("ah-3col-45-60-67p5", 0.5),
        ("ah-check-30-60", 0.5),
        ("ah-check-45-60", 0.5),
        ("ah-check-20-80", 0.5),
    ];
    for (k, (other_id, floor)) in others.into_iter().enumerate() {
        let other = &rasters_all[5 + k];
        let f_60 = diff_fraction(hsq_60, other);
        let f_90 = diff_fraction(hsq_90, other);
        eprintln!("hsq-60-60 vs {other_id}: {f_60:.4} / hsq-60-90 vs {other_id}: {f_90:.4} (floor {floor})");
        assert!(
            f_60 > floor,
            "60-60 vs {other_id} only {f_60:.4} (floor {floor})"
        );
        assert!(
            f_90 > floor,
            "60-90 vs {other_id} only {f_90:.4} (floor {floor})"
        );
    }
}

// ---------------------------------------------------------------------------
// (f) Parameter surface of the merged orthogonal-hexagon card (2026-12-06
//     consolidation).
// ---------------------------------------------------------------------------

/// A small window: the arrangement is a full-plane build, an 8×8 view
/// exercises the same cells at a fraction of the render cost (an hsq build
/// is ~0.1 s at this size — probe `tmp_ah_timing`, 2026-12-07).
fn region_small() -> BBox {
    BBox::new(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0))
}

/// One card-level query (direct card construction — no registry, so the
/// parameter gates stay cheap).
fn query_hsq(
    t: &ah_param::AhParamCard,
    theta_hex: f64,
    theta_sq: f64,
) -> tess_core::TilingResult {
    let mut params = ParamSet::default_for(t.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params.set(THETA_K_HEX_ID, ParamValue::Float(theta_hex));
    params.set(THETA_K_SQ_ID, ParamValue::Float(theta_sq));
    t.generate(&params, &Query { region: region_small() })
}

/// Geometry digest of a tile set (quantized vertices, FNV-1a-64).
fn tiles_digest(tiles: &[Tile]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for t in tiles {
        h ^= tiles.len() as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        for p in &t.poly.pts {
            for v in [p.x, p.y] {
                h ^= (v * 1e9).round() as i64 as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
    }
    h
}

#[test]
fn card_registered_with_exact_name() {
    let registry = tess_tilings::registry();
    let t = registry
        .get("ah-hsq-60-60")
        .expect("ah-hsq-60-60 not registered");
    assert_eq!(
        t.name(),
        "Hankin θ-field orthogonal hexagons + complementary squares (parametric θK pair, defaults 60°/60°)",
        "ah-hsq-60-60: registry name drifted"
    );
    // The 2026-12-06 consolidation removed `ah-hsq-60-90`; its geometry is
    // this card at (60°, 90°) (digest pinned in gate (d)).
    assert!(
        registry.get("ah-hsq-60-90").is_none(),
        "ah-hsq-60-90: removed register must not be registered"
    );
}

#[test]
fn theta_k_pair_spec_is_declared_after_scale_and_rotation() {
    let card = ah_param::ah_hsq_60_60();
    let ids: Vec<&str> = card.params().iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        ["scale", "rotation", "theta_k_hex", "theta_k_sq"],
        "spec order: scale, rotation, then the two angle parameters"
    );
    for (id, label, default) in [
        (THETA_K_HEX_ID, "hexagon θK (deg)", 60.0f64),
        (THETA_K_SQ_ID, "square θK (deg)", 60.0),
    ] {
        let spec = card.params().iter().find(|s| s.id == id).expect("spec");
        assert_eq!(spec.label, label, "{id}: label drifted");
        match spec.kind {
            ParamKind::Float {
                min,
                max,
                step,
                default: d,
            } => {
                assert!(
                    (min - 0.0).abs() < 1e-12 && (max - 90.0).abs() < 1e-12,
                    "{id}: range {min}..{max} ≠ 0..90"
                );
                assert!((step - 5.0).abs() < 1e-12, "{id}: step {step} ≠ 5");
                assert!(
                    (d - default).abs() < 1e-12,
                    "{id}: default {d} ≠ {default} (the landed register)"
                );
            }
            other => panic!("{id} spec is {other:?}, not Float"),
        }
    }
}

#[test]
fn param_sensitivity_and_refusal() {
    let card = ah_param::ah_hsq_60_60();

    // The two landed pairs close with distinct geometry, and an
    // off-register pair closes with a third digest.
    let mut seen: Vec<([f64; 2], u64)> = Vec::new();
    for pair in [[60.0f64, 60.0], [60.0, 90.0], [45.0, 60.0]] {
        let res = query_hsq(&card, pair[0], pair[1]);
        assert!(
            res.message.is_none(),
            "({pair:?}): the measured pair must close, got {:?}",
            res.message
        );
        let d = tiles_digest(&res.tiles);
        if let Some((prev, _)) = seen.iter().find(|(_, p)| *p == d) {
            panic!("({pair:?}) reproduces the digest of {prev:?}");
        }
        seen.push((pair, d));
    }

    // Bound clamping (`ParamSet::float` does not clamp; the card does) and
    // the non-finite fallback to the spec defaults (60°/60°).
    let d_def = tiles_digest(&query_hsq(&card, 60.0, 60.0).tiles);
    assert_eq!(
        tiles_digest(&query_hsq(&card, -25.0, -25.0).tiles),
        tiles_digest(&query_hsq(&card, 0.0, 0.0).tiles),
        "out-of-range low values must clamp to the 0° edge"
    );
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            tiles_digest(&query_hsq(&card, bad, bad).tiles),
            d_def,
            "non-finite θK = {bad} must fall back to the spec defaults 60°/60°"
        );
    }

    // The refusal path, live: (90°, 90°) is the measured engine refusal of
    // this construction (both classes at θe = 0° — the orbit-closure witness
    // never closes, `hankin.rs` panic, caught by the card). The answer is
    // honest: zero tiles, the named message, the lattice still reported.
    let res = query_hsq(&card, 90.0, 90.0);
    assert_eq!(res.message, Some(REFUSAL_MESSAGE), "(90,90): must refuse with the named message — got {:?} / {} tiles", res.message, res.tiles.len());
    assert!(res.tiles.is_empty(), "(90,90): refusal with tiles");
    let l = res.periodic.expect("(90,90): refusal lost the lattice");
    assert!(
        l[0].cross(l[1]).abs() > 1.0,
        "(90,90): refusal lattice degenerate"
    );
}

#[test]
fn refusal_is_cached_like_any_other_pair() {
    // Fresh card: the refused pair builds once, its sentinel answers every
    // later query — the refusal is a measured answer, not a retry.
    let card = ah_param::ah_hsq_60_60();
    assert_eq!(card.cache_len(), 0, "fresh card has an empty cache");
    let first = query_hsq(&card, 90.0, 90.0);
    assert_eq!(first.message, Some(REFUSAL_MESSAGE), "cold (90,90)");
    assert_eq!(card.cache_len(), 1, "the refusal must cache one sentinel");
    let second = query_hsq(&card, 90.0, 90.0);
    assert_eq!(second.message, Some(REFUSAL_MESSAGE), "warm (90,90)");
    assert!(second.tiles.is_empty(), "warm (90,90): refusal with tiles");
    assert_eq!(
        card.cache_len(),
        1,
        "a repeated refusal must not rebuild (cache grew)"
    );
    // A closing pair after a refusal still builds normally.
    let ok = query_hsq(&card, 60.0, 60.0);
    assert!(ok.message.is_none(), "(60,60) after refusal: {:?}", ok.message);
    assert_eq!(card.cache_len(), 2, "one entry per queried angle pair");
}

#[test]
fn never_panics_over_a_coarse_angle_grid() {
    // A coarse sweep of the angle square — edges, diagonals, the measured
    // refusal corner and non-finite input: every query answers (tiles, no
    // message) or (zero tiles, the named message, the lattice). The engine's
    // closure panic never escapes the card (an hsq build is ~0.1 s at this
    // window, so the sweep is cheap).
    let card = ah_param::ah_hsq_60_60();
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for a in [0.0f64, 15.0, 30.0, 45.0, 60.0, 75.0, 90.0] {
        for b in [0.0f64, 30.0, 60.0, 75.0, 90.0] {
            pairs.push((a, b));
        }
    }
    pairs.push((f64::NAN, 60.0));
    pairs.push((45.0, f64::INFINITY));
    for (a, b) in pairs {
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            query_hsq(&card, a, b)
        }))
        .unwrap_or_else(|_| panic!("({a}, {b}): the card let a panic escape"));
        match &res.message {
            None => assert!(!res.tiles.is_empty(), "({a}, {b}): closed with no tiles"),
            Some(m) => {
                assert_eq!(*m, REFUSAL_MESSAGE, "({a}, {b}): unnamed refusal");
                assert!(res.tiles.is_empty(), "({a}, {b}): refusal with tiles");
                assert!(res.periodic.is_some(), "({a}, {b}): lattice lost");
            }
        }
    }
}
