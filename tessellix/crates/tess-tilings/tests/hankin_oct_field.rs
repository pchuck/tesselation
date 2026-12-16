//! AH-O kit test — the honesty gate for the registered `ah-oct-45`,
//! `ah-oct-60` and `ah-oct-30` cards plus the eight 2026-12-05 uniform
//! registers `ah-oct-25/35/40/50/55/65/75/85` (extended-ray Hankin θ-field
//! on the orthogonal octagon grid, module `hankin_oct_field`, engine entry
//! [`hankin::build_cells_ray_lines`]).
//!
//! The construction: regular side-1 octagons on the square lattice
//! ⟨(L,0),(0,L)⟩, L = 1+√2 (the 4.8.8 truncated-square tiling; the gap
//! squares at the four-octagon corners carry NO rays of their own), with
//! every octagon edge midpoint firing its two Hankin rays PLUS their
//! colinear outward continuations, each ray running (globally, no tile
//! clipping) until it meets a ray. The emitted cells are the faces of the
//! global arrangement merged one per lattice orbit.
//!
//! What this pins (all gates live; none optional):
//!
//! - **(a) Table exactness.** L = 1+√2 and |det| = L² = 3+2√2 (nearest
//!   double); the substrate bookkeeping 2(1+√2) + 1 = 3+2√2 (octagon +
//!   gap square per lattice cell).
//! - **(b) Orbit census + coverage.** Six orbit faces per lattice cell at
//!   every registered angle; Σ orbit areas = |det| to ≤1e-12 relative
//!   (measured ≤2 ulp); per-class scaffold report COMPLETE with the octagon
//!   class at 16 rays / 8 pairs / 9 faces and an exact per-tile partition.
//! - **(c) Orbit-area pins.** θ=45: gap 4-gon **exactly 1/2**, four axis
//!   5-gons 1/8+√2/4, centered 16-gon 2+√2 (exact-form asserts). θ=30: gap
//!   8-gon **(√3−1)/2 exactly**; pocket/16-gon measured decimal pins.
//!   θ=60 and the eight 2026-12-05 registers (θe = 25/35/40/50/55/65/75/85):
//!   measured decimal pins (no Q(√2,√3,√6) form was found by search; the
//!   pins are the engine output reproduced to 1e-12 relative).
//! - **(d) Face shapes.** Vertex-count multisets and interior-angle runs
//!   per face (0.01° buckets). The three original cards carry three orbit
//!   signatures; the eight 2026-12-05 registers all carry the corner
//!   histogram {6: 4, 8: 1, 16: 1} — four axis-midpoint hexagons, the
//!   clipped gap-square 8-gon, the centered 16-gon — with θ-dependent
//!   angle runs (2θ and 180−2θ X-crossings).
//! - **(e) θ=45 inscribed-square gate.** The gap face is the axis-aligned
//!   square through the gap-square edge midpoints: vertices exactly
//!   (±1/(2√2), ±1/(2√2)) about the gap center, side 1/√2, area exactly 1/2
//!   — the directive's secondary square pattern reappearing in the ornament.
//! - **(f) Never-clean @60.** δ=60 Fill must REFUSE all eleven cards with
//!   the honest odd-degree gate (recorded in the lib.rs NEVER_CLEAN_60
//!   census; duplicated here as a live gate).
//! - **(g) Determinism.** Two renders byte-identical; SVG byte length and
//!   FNV-1a-64 pinned (the pane's digest convention).
//! - **(h) Distinctness.** Mutual (all cards), vs the SAME-substrate
//!   `hankin-4-8-8-*` cards (the extension is the differentiator), vs the
//!   `ah-col-*`/`ah-check-*`/`ah-3col-*`/`ah-hsq-*` family, vs the landed
//!   higher registers (`ah-oct-70/80`, checkerboard `ah-oct-50-70`), and vs
//!   the no-extension uniform baselines (Kit-internal, NOT registered) —
//!   measured floors with margin; pairs below the kit-calibrated 0.10
//!   anti-identical floor are flagged honestly, never massaged.
//!
//! AH-O kit test — the honesty gate for the merged parametric card
//! `ah-oct-25` (extended-ray Hankin θ-field on the orthogonal octagon
//! grid): module `ah_param` over the measured builders of
//! `hankin_oct_field`, engine entry [`hankin::build_cells_ray_lines`].
//!
//! The 2026-12-06 consolidation turned the thirteen uniform registers
//! `ah-oct-25/30/35/40/45/50/55/60/65/70/75/80/85` into ONE card whose
//! engine field angle `theta` is editable over 25..85 in 5° steps. Every
//! measurement of the removed registers stays alive here: `LADDER` below is
//! the old register set (labels are the former register ids), the geometry
//! gates run on the module builders the card delegates to, and the
//! byte/FNV and never-clean gates now drive the CARD at each grid angle —
//! proving every removed register's geometry is still reachable at its
//! parameter value. The θ = 70°/80° landed digests are pinned by the sister
//! kit `hankin_oct_field_cb`.
//!
//! The construction: regular side-1 octagons on the square lattice
//! ⟨(L,0),(0,L)⟩, L = 1+√2 (the 4.8.8 truncated-square tiling; the gap
//! squares at the four-octagon corners carry NO rays of their own), with
//! every octagon edge midpoint firing its two Hankin rays PLUS their
//! colinear outward continuations, each ray running (globally, no tile
//! clipping) until it meets a ray. The emitted cells are the faces of the
//! global arrangement merged one per lattice orbit.
//!
//! What this pins (all gates live; none optional):
//!
//! - **(a) Table exactness.** L = 1+√2 and |det| = L² = 3+2√2 (nearest
//!   double); the substrate bookkeeping 2(1+√2) + 1 = 3+2√2 (octagon +
//!   gap square per lattice cell).
//! - **(b) Orbit census + coverage.** Six orbit faces per lattice cell at
//!   every ladder angle; Σ orbit areas = |det| to ≤1e-12 relative
//!   (measured ≤2 ulp); per-class scaffold report COMPLETE with the octagon
//!   class at 16 rays / 8 pairs / 9 faces and an exact per-tile partition.
//! - **(c) Orbit-area pins.** θ=45: gap 4-gon **exactly 1/2**, four axis
//!   5-gons 1/8+√2/4, centered 16-gon 2+√2 (exact-form asserts). θ=30: gap
//!   8-gon **(√3−1)/2 exactly**; pocket/16-gon measured decimal pins.
//!   The other ladder angles: measured decimal pins (no Q(√2,√3,√6) form
//!   was found by search; the pins are the engine output reproduced to
//!   1e-12 relative).
//! - **(d) Face shapes.** Vertex-count multisets and interior-angle runs
//!   per face (0.01° buckets). The three original registers carry three
//!   orbit signatures; the 2026-12-05 ladder angles all carry the corner
//!   histogram {6: 4, 8: 1, 16: 1} — four axis-midpoint hexagons, the
//!   clipped gap-square 8-gon, the centered 16-gon — with θ-dependent
//!   angle runs (2θ and 180−2θ X-crossings).
//! - **(e) θ=45 inscribed-square gate.** The gap face is the axis-aligned
//!   square through the gap-square edge midpoints: vertices exactly
//!   (±1/(2√2), ±1/(2√2)) about the gap center, side 1/√2, area exactly 1/2
//!   — the directive's secondary square pattern reappearing in the ornament.
//! - **(f) Never-clean @60.** δ=60 Fill must REFUSE the card at every
//!   ladder angle with the honest odd-degree gate (recorded in the lib.rs
//!   NEVER_CLEAN_60 census for the default; exercised here across θ).
//! - **(g) Determinism + register reachability.** Two renders
//!   byte-identical; SVG byte length and FNV-1a-64 pinned to the eleven
//!   REMOVED registers' landed digests, produced through the card's `theta`
//!   parameter (measured 2026-12-07: every one reproduces exactly).
//! - **(h) Distinctness.** Mutual (all ladder angles), vs the SAME-substrate
//!   `hankin-4-8-8-*` cards (the extension is the differentiator), vs the
//!   `ah-col-*`/`ah-check-*`/`ah-3col-*`/`ah-hsq-*` family, vs the landed
//!   checkerboard (`ah-oct-50-70`) and the former higher registers
//!   (`ah-oct-70/80`, now card angles), and vs the no-extension uniform
//!   baselines (Kit-internal, NOT registered) — measured floors with
//!   margin; pairs below the kit-calibrated 0.10 anti-identical floor are
//!   flagged honestly, never massaged.
//! - **(i) Parameter surface.** The `theta` spec (bounds/step/default/label
//!   and the scale-rotation-angle order), sensitivity (every ladder angle's
//!   geometry digest differs), bound clamping and non-finite fallback, the
//!   honest refusal contract (zero tiles + the named message + the lattice,
//!   never a partial render, never a panic) and refusal-sentinel caching.
//!
//! The kit writes no files and touches no code — it only verifies.
// T-9 feature gate: the kit consumes the islamic family (hankin
// substrate modules + islamic-gated imports/cards) — islamic-only.
#![cfg(feature = "islamic")]


use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamId, ParamKind, ParamSet, ParamValue};
use tess_core::previews::fnv1a64;
use tess_core::strapwork::{Decoration, plan_decoration, walls};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_core::Tiling;
use tess_tilings::families::islamic::hankin_oct_field::{
    L, THETA_25, THETA_30, THETA_35, THETA_40, THETA_45, THETA_50, THETA_55, THETA_60, THETA_65,
    THETA_75, THETA_85, cells_for_angle, uniform_baseline,
};
use tess_tilings::families::islamic::ah_param::{
    self, REFUSAL_MESSAGE, THETA_ID, THETA_K_A_ID, THETA_K_B_ID, THETA_K_C_ID,
};
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

// ---------------------------------------------------------------------------
// The measured angle ladder: the eleven registers this kit measured
// (2026-12-05), each now a grid value of the merged card's `theta` param.
// The labels are the former register ids — they key the face-signature
// table below; gate (g) proves the card reproduces each at its angle.
// ---------------------------------------------------------------------------

const LADDER: [(&str, f64); 11] = [
    ("ah-oct-45", THETA_45),
    ("ah-oct-60", THETA_60),
    ("ah-oct-30", THETA_30),
    ("ah-oct-25", THETA_25),
    ("ah-oct-35", THETA_35),
    ("ah-oct-40", THETA_40),
    ("ah-oct-50", THETA_50),
    ("ah-oct-55", THETA_55),
    ("ah-oct-65", THETA_65),
    ("ah-oct-75", THETA_75),
    ("ah-oct-85", THETA_85),
];


// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-8 kit).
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
/// shared mutable state; the card's per-angle cache is interior-mutable and
/// self-synchronised), so per-item results are deterministic and the pair
/// loops, pins, and floors below see byte-identical input. A worker panic
/// propagates through `scope` with its original message, exactly like the
/// serial loop's panic would.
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
            partials.push(handle.join().expect("oct_field worker panicked"));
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

/// PERF helper: the route over ONE shared registry build (registry
/// construction eagerly builds every eager card's geometry — the dominant
/// per-call cost). The fresh-build route is kept inline at the call sites
/// whose gate semantics require independent full runs. Wave-2-absorbed
/// comparator registers route through their carriers at their θK
/// overrides.
fn registry_tiles_in(registry: &tess_core::Registry, id: &str) -> Vec<Tile> {
    if let Some((carrier, overrides)) = wave2_route(id) {
        let tiling = registry.get(carrier).expect("wave-2 carrier registered");
        let mut params = ParamSet::default_for(tiling.params());
        params.set(SCALE_ID, ParamValue::Float(1.0));
        params.set(ROTATION_ID, ParamValue::Angle(0.0));
        for (pid, val) in overrides {
            params.set(*pid, ParamValue::Float(val));
        }
        let res = tiling.generate(&params, &Query { region: region_480() });
        assert!(res.message.is_none(), "refused: {:?}", res.message);
        return res.tiles;
    }
    let tiling = registry.get(id).expect("card registered");
    tiles_of(tiling)
}

/// Tiles of the merged parametric card at engine field angle `theta_e` —
/// the geometry of the removed register of that angle. Gate (g) pins the
/// landed digests through this route. PERF helper: the shared-registry
/// route; the fresh-build wrapper below keeps the determinism gate's
/// independent-full-run semantics.
fn tiles_at_theta_in(registry: &tess_core::Registry, theta_e: f64) -> Vec<Tile> {
    let tiling = registry
        .get("ah-oct-25")
        .expect("merged parametric card registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params.set(THETA_ID, ParamValue::Float(theta_e));
    let res = tiling.generate(&params, &Query { region: region_480() });
    assert!(res.message.is_none(), "refused at θ = {theta_e}");
    res.tiles
}

/// The fresh-build route: one full registry build per call (no shared card
/// cache between calls).
fn tiles_at_theta(theta_e: f64) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    tiles_at_theta_in(&registry, theta_e)
}

/// The EXACT CLI plain-export route on an explicit tile set.
fn render_plain(tiles: &[Tile]) -> String {
    let r = region_480();
    tess_core::svg::render_svg_with_options(&tiles, &r, ColorMode::Pattern, tess_core::svg::RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: tess_core::svg::AperiodicToggles {
            highlight_reflected: false,
            large_tile_outline: false,
        }, marks: None, insets: None, ..Default::default() })
}

/// The pane's render of the merged card at `theta_e`.
fn bare_render_theta(theta_e: f64) -> String {
    render_plain(&tiles_at_theta(theta_e))
}

/// A geometry digest of a tile set (quantized vertices, FNV-1a-64): the
/// cheap sensitivity check — no SVG, no raster.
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

fn centroid(pts: &[Vec2]) -> Vec2 {
    let (mut cx, mut cy) = (0.0, 0.0);
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        let cr = p.x * q.y - q.x * p.y;
        cx += (p.x + q.x) * cr;
        cy += (p.y + q.y) * cr;
    }
    let a = shoelace(pts);
    Vec2::new(cx / (6.0 * a), cy / (6.0 * a))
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

/// Wrap `v` into the half-open cell [0, L) on one axis.
fn wrap(v: f64) -> f64 {
    let w = v - L * (v / L).floor();
    // snap the -0 / L boundary to 0
    if L - w < 1e-9 {
        0.0
    } else {
        w
    }
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

// ---------------------------------------------------------------------------
// (a) Table exactness
// ---------------------------------------------------------------------------

#[test]
fn substrate_table_is_exact() {
    // L = 1+√2 to within the last ulp; |det| = L² = 3+2√2.
    assert!(close(L, 1.0 + 2f64.sqrt(), 1e-15), "L drifted: {L}");
    let det = L * L; // axis-aligned basis -> |det| = L^2
    assert!(
        (det - (3.0 + 2.0 * 2f64.sqrt())).abs() <= 3e-16 * det,
        "|det| = {det} ≠ 3+2√2"
    );
    // Per-lattice-cell substrate bookkeeping (module doc §"Substrate"):
    // one octagon 2(1+√2) + one 45°-rotated gap square of side 1 (area 1)
    // exactly fills |det|: 2(1+√2) + 1 = 3 + 2√2.
    let oct = 2.0 * (1.0 + 2f64.sqrt());
    assert!(
        (oct + 1.0 - det).abs() <= 3e-16 * det,
        "octagon {oct} + gap 1 ≠ |det| {det}"
    );
    // Vertex configuration 4.8.8: interior angle of the regular octagon
    // (n-2)·180/n = 135; two octagons + one gap square close a vertex:
    // 135 + 135 + 90 = 360.
    let oct_int: f64 = 6.0 * 180.0 / 8.0;
    assert!((oct_int + oct_int + 90.0 - 360.0).abs() < 1e-12);
}

// ---------------------------------------------------------------------------
// (b) Orbit census + coverage + scaffold completeness
// ---------------------------------------------------------------------------

#[test]
fn orbit_census_covers_the_cell_exactly() {
    // PERF (test-only): the eleven angle builds are independent engine
    // builds — they run on the scoped pool; every census assert stays
    // inside its worker (a worker panic propagates through `scope` with its
    // original message, exactly like the serial assert).
    par_map(&LADDER, |&(id, th)| {
        let (cells, report) = cells_for_angle(th);
        assert!(report.complete, "{id}: pairing not COMPLETE");
        assert_eq!(cells.len(), 6, "{id}: expected 6 orbit faces per cell");
        let det = L * L;
        let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
        assert!(
            (sum - det).abs() <= 1e-12 * det,
            "{id}: Σ orbit areas {sum} ≠ |det| {det} (diff {:.3e})",
            sum - det
        );
        // Scaffold (per-class greedy pairing on the in-cell octagon):
        // 8 edges × 2 rays = 16 rays, 8 pairs, 9 tile faces, exact
        // partition of the octagon.
        assert_eq!(report.per_tile.len(), 1, "{id}: one substrate class");
        let t = &report.per_tile[0];
        assert_eq!(t.rays, 16, "{id}: octagon class ray count");
        assert_eq!(t.pairs, 8, "{id}: octagon class pair count");
        assert_eq!(t.faces, 9, "{id}: octagon class face count");
        assert!(t.complete, "{id}: scaffold pairing incomplete");
        let oct = 2.0 * (1.0 + 2f64.sqrt());
        assert!(
            (t.area_sum - oct).abs() <= 1e-9 * oct,
            "{id}: scaffold partition inexact: {} vs {oct}",
            t.area_sum
        );
    });
}

// ---------------------------------------------------------------------------
// (c) + (d) Orbit-area pins and face-shape signatures
// ---------------------------------------------------------------------------

/// Per-card expected orbit faces: (seed, vertex-count, area, angle runs).
/// Areas are the exact closed forms where one exists (θ=45 fully exact,
/// θ=30 gap 8-gon exactly (√3−1)/2); the remaining entries are the
/// measured engine output (reproduced to 1e-12 relative — no Q(√2,√3,√6)
/// form exists for them: searched with denominators ≤ 40 over the basis
/// {1, √2, √3, √6}, best residual 1.6e-07).
struct Expect {
    seed: u32,
    n: usize,
    area: f64,
    exact: Option<f64>,
    runs: Vec<(f64, usize)>,
}

fn expected() -> [(&'static str, [Expect; 6]); 11] {
    [
    (
        "ah-oct-45",
        [
            // gap square: inscribed axis-aligned 4-gon, EXACTLY 1/2.
            Expect { seed: 0, n: 4, area: 0.5, exact: Some(0.5), runs: vec![(90.0, 4)] },
            // four axis-midpoint pentagons: 1/8 + √2/4.
            Expect {
                seed: 1,
                n: 5,
                area: 0.125 + 2f64.sqrt() / 4.0,
                exact: Some(0.125 + 2f64.sqrt() / 4.0),
                runs: vec![(90.0, 3), (135.0, 2)],
            },
            Expect {
                seed: 1,
                n: 5,
                area: 0.125 + 2f64.sqrt() / 4.0,
                exact: Some(0.125 + 2f64.sqrt() / 4.0),
                runs: vec![(90.0, 3), (135.0, 2)],
            },
            Expect {
                seed: 1,
                n: 5,
                area: 0.125 + 2f64.sqrt() / 4.0,
                exact: Some(0.125 + 2f64.sqrt() / 4.0),
                runs: vec![(90.0, 3), (135.0, 2)],
            },
            Expect {
                seed: 1,
                n: 5,
                area: 0.125 + 2f64.sqrt() / 4.0,
                exact: Some(0.125 + 2f64.sqrt() / 4.0),
                runs: vec![(90.0, 3), (135.0, 2)],
            },
            // centered octagon pocket 16-gon: 2+√2.
            Expect {
                seed: 2,
                n: 16,
                area: 2.0 + 2f64.sqrt(),
                exact: Some(2.0 + 2f64.sqrt()),
                runs: vec![(90.0, 8), (225.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-60",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.324469264091363,
                exact: None,
                runs: vec![(60.0, 3), (165.0, 2), (210.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.324469264091363,
                exact: None,
                runs: vec![(60.0, 3), (165.0, 2), (210.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.324469264091363,
                exact: None,
                runs: vec![(60.0, 3), (165.0, 2), (210.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.324469264091363,
                exact: None,
                runs: vec![(60.0, 3), (165.0, 2), (210.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.633974596215563,
                exact: None,
                runs: vec![(120.0, 4), (150.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 3.896575472168274,
                exact: None,
                runs: vec![(120.0, 8), (195.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-30",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.662747620491543,
                exact: None,
                runs: vec![(105.0, 2), (120.0, 3), (150.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.662747620491543,
                exact: None,
                runs: vec![(105.0, 2), (120.0, 3), (150.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.662747620491543,
                exact: None,
                runs: vec![(105.0, 2), (120.0, 3), (150.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.662747620491543,
                exact: None,
                runs: vec![(105.0, 2), (120.0, 3), (150.0, 1)],
            },
            // gap 8-gon: EXACTLY (√3−1)/2.
            Expect {
                seed: 1,
                n: 8,
                area: (3f64.sqrt() - 1.0) / 2.0,
                exact: Some((3f64.sqrt() - 1.0) / 2.0),
                runs: vec![(60.0, 4), (210.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 2.811411238993077,
                exact: None,
                runs: vec![(60.0, 8), (255.0, 8)],
            },
        ],
    ),
    // The eight 2026-12-05 uniform registers (ascending θe). All eight
    // share the corner histogram {6: 4, 8: 1, 16: 1} — four axis-midpoint
    // hexagons, the clipped gap-square 8-gon, the centered 16-gon — but
    // NO closed Q(√2,√3,√6) form was found for any of their areas by the
    // same denominator-≤40 search that pinned θ=60; every entry below is
    // the measured engine output (probe 2026-12-05, reproduced to 1e-12
    // relative).
    (
        "ah-oct-25",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.7383417648243555,
                exact: None,
                runs: vec![(95.0, 2), (130.0, 3), (140.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.7383417648243555,
                exact: None,
                runs: vec![(95.0, 2), (130.0, 3), (140.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.7383417648243555,
                exact: None,
                runs: vec![(95.0, 2), (130.0, 3), (140.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.7383417648243555,
                exact: None,
                runs: vec![(95.0, 2), (130.0, 3), (140.0, 1)],
            },
            // gap 8-gon: 2θ = 50° X.
            Expect {
                seed: 1,
                n: 8,
                area: 0.3180148828668985,
                exact: None,
                runs: vec![(50.0, 4), (220.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 2.5570451825818665,
                exact: None,
                runs: vec![(50.0, 8), (265.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-35",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.5957043084643838,
                exact: None,
                runs: vec![(110.0, 3), (115.0, 2), (160.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5957043084643838,
                exact: None,
                runs: vec![(110.0, 3), (115.0, 2), (160.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5957043084643838,
                exact: None,
                runs: vec![(110.0, 3), (115.0, 2), (160.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5957043084643838,
                exact: None,
                runs: vec![(110.0, 3), (115.0, 2), (160.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.41183650964576746,
                exact: None,
                runs: vec![(70.0, 4), (200.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 3.03377338124289,
                exact: None,
                runs: vec![(70.0, 8), (245.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-40",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.5348786637521701,
                exact: None,
                runs: vec![(100.0, 3), (125.0, 2), (170.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5348786637521701,
                exact: None,
                runs: vec![(100.0, 3), (125.0, 2), (170.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5348786637521701,
                exact: None,
                runs: vec![(100.0, 3), (125.0, 2), (170.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5348786637521701,
                exact: None,
                runs: vec![(100.0, 3), (125.0, 2), (170.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.4562556682370378,
                exact: None,
                runs: vec![(80.0, 4), (190.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 3.232656801500473,
                exact: None,
                runs: vec![(80.0, 8), (235.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-50",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.42540278750470284,
                exact: None,
                runs: vec![(80.0, 3), (145.0, 2), (190.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.42540278750470284,
                exact: None,
                runs: vec![(80.0, 3), (145.0, 2), (190.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.42540278750470284,
                exact: None,
                runs: vec![(80.0, 3), (145.0, 2), (190.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.42540278750470284,
                exact: None,
                runs: vec![(80.0, 3), (145.0, 2), (190.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.5437443317629622,
                exact: None,
                runs: vec![(100.0, 4), (170.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 3.5830716429644207,
                exact: None,
                runs: vec![(100.0, 8), (215.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-55",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.3743499381957358,
                exact: None,
                runs: vec![(70.0, 3), (155.0, 2), (200.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.3743499381957358,
                exact: None,
                runs: vec![(70.0, 3), (155.0, 2), (200.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.3743499381957358,
                exact: None,
                runs: vec![(70.0, 3), (155.0, 2), (200.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.3743499381957358,
                exact: None,
                runs: vec![(70.0, 3), (155.0, 2), (200.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.5881634903542325,
                exact: None,
                runs: vec![(110.0, 4), (160.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 3.7428638816090154,
                exact: None,
                runs: vec![(110.0, 8), (205.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-65",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.27491388894139224,
                exact: None,
                runs: vec![(50.0, 3), (175.0, 2), (220.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.27491388894139224,
                exact: None,
                runs: vec![(50.0, 3), (175.0, 2), (220.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.27491388894139224,
                exact: None,
                runs: vec![(50.0, 3), (175.0, 2), (220.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.27491388894139224,
                exact: None,
                runs: vec![(50.0, 3), (175.0, 2), (220.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.681985117133102,
                exact: None,
                runs: vec![(130.0, 4), (140.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 4.04678645184752,
                exact: None,
                runs: vec![(130.0, 8), (185.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-75",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.17342169380003636,
                exact: None,
                runs: vec![(30.0, 3), (195.0, 2), (240.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.17342169380003636,
                exact: None,
                runs: vec![(30.0, 3), (195.0, 2), (240.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.17342169380003636,
                exact: None,
                runs: vec![(30.0, 3), (195.0, 2), (240.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.17342169380003636,
                exact: None,
                runs: vec![(30.0, 3), (195.0, 2), (240.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.7886751345948131,
                exact: None,
                runs: vec![(120.0, 4), (150.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 4.346065214951233,
                exact: None,
                runs: vec![(150.0, 8), (165.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-85",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.0623270662506723,
                exact: None,
                runs: vec![(10.0, 3), (215.0, 2), (260.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.0623270662506723,
                exact: None,
                runs: vec![(10.0, 3), (215.0, 2), (260.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.0623270662506723,
                exact: None,
                runs: vec![(10.0, 3), (215.0, 2), (260.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.0623270662506723,
                exact: None,
                runs: vec![(10.0, 3), (215.0, 2), (260.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.9195498155886423,
                exact: None,
                runs: vec![(100.0, 4), (170.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 4.6595690441548605,
                exact: None,
                runs: vec![(145.0, 8), (170.0, 8)],
            },
        ],
    )]
}

#[test]
fn orbit_areas_and_face_signatures() {
    // PERF (test-only): the eleven angle builds are independent engine
    // builds — scoped-pool fan-out; every pin assert stays inside its
    // worker (a worker panic propagates through `scope` with its original
    // message).
    par_map(&expected(), |(id, expect)| {
        let th = LADDER
            .iter()
            .find(|(c, _)| *c == *id)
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
            if let Some(x) = e.exact {
                // exact closed form: the measured value must agree at the
                // ulp level (1e-12 absolute on O(1) areas).
                assert!(
                    (a - x).abs() <= 1e-12,
                    "{id}: exact-form assert failed for seed={} n={}: {a} vs {x}",
                    e.seed,
                    e.n
                );
            }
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
    });
}

// ---------------------------------------------------------------------------
// (e) θ=45 inscribed-square gate
// ---------------------------------------------------------------------------

#[test]
fn theta45_gap_face_is_the_inscribed_axis_square() {
    let (cells, _) = cells_for_angle(THETA_45);
    let gap = cells
        .iter()
        .find(|c| c.poly.pts.len() == 4)
        .expect("gap 4-gon");
    let f = &gap.poly.pts;
    // Centered on a lattice point (the gap squares sit at the corners
    // where four octagons meet): centroid wraps to (0,0).
    let cen = centroid(f);
    assert!(
        wrap(cen.x) < 1e-9 && wrap(cen.y) < 1e-9,
        "gap face center {:?} is not on a lattice point",
        (cen.x, cen.y)
    );
    // Vertices exactly at (±1/(2√2), ±1/(2√2)) modulo L — the axis-aligned
    // square THROUGH the four edge midpoints of the 45°-rotated gap square
    // (side 1/√2, area 1/2). Signed wrap into (−L/2, L/2].
    let a = 0.5 / 2f64.sqrt();
    let mut corners = vec![];
    for p in f {
        let x = p.x - L * (p.x / L).round();
        let y = p.y - L * (p.y / L).round();
        assert!(
            close(x.abs(), a, 1e-12) && close(y.abs(), a, 1e-12),
            "vertex ({},{}) not at (±1/(2√2), ±1/(2√2)) = ({a},{a})",
            p.x,
            p.y
        );
        corners.push((x > 0.0, y > 0.0));
    }
    // all four sign combinations present
    for want in [(true, true), (true, false), (false, true), (false, false)] {
        assert!(corners.contains(&want), "missing quadrant {want:?}");
    }
    // Side length 1/√2 and area exactly 1/2.
    let side = (f[0].x - f[1].x).hypot(f[0].y - f[1].y);
    assert!(close(side, 1.0 / 2f64.sqrt(), 1e-12), "side {side}");
    assert!(close(shoelace(f), 0.5, 1e-12));
}

// ---------------------------------------------------------------------------
// (f) Never-clean @60 gate (live; mirrors the lib.rs NEVER_CLEAN_60 entry)
// ---------------------------------------------------------------------------

#[test]
fn all_cards_refuse_delta60_fill() {
    let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    let registry = tess_tilings::registry();
    let tiling = registry
        .get("ah-oct-25")
        .expect("merged parametric card registered");
    for (id, th) in LADDER {
        let tiles = {
            let mut params = ParamSet::default_for(tiling.params());
            params.set(THETA_ID, ParamValue::Float(th));
            tiling.generate(&params, &Query { region }).tiles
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

/// Landed register digests for the plain-export route, 480×480 (indexed in
/// `LADDER` order): the byte length and FNV-1a-64 of each REMOVED uniform
/// register's render, reproduced through the merged card's `theta` param
/// (measured 2026-12-07: every one matches exactly).
const EXPECTED_SVG_BYTES: [usize; 11] = [
    125919, 144202, 153082, 153082, 153082, 153082, 144202, 144202, 144202, 144202, 144202,
];
const EXPECTED_FNV: [u64; 11] = [
    0xd6eedf8052eada63,
    0xb6e6339733ef354c,
    0xf560fde1e95717a0,
    0x9ce3b0865c81f914,
    0x0a9eb00dc812a454,
    0x7a095ec82ea0654c,
    0x876dd510e3d061e0,
    0x2dac624f3f134ce4,
    0x8eeaa93427803c70,
    0xb2fc95eb2aaaf620,
    0x9fa8b45b76073ed4,
];

#[test]
fn determinism_byte_and_fnv_pins() {
    // PERF (test-only): the 22 renders are 22 INDEPENDENT full runs — each
    // `bare_render_theta` builds a fresh registry (fresh card, fresh build,
    // no shared cache between calls), preserving the two-run gate's
    // independence per ladder angle. They fan out on the scoped pool in
    // order [a0, b0, a1, b1, ...]; the comparisons and pins stay on the
    // main thread in ladder order, byte-identical to the serial sweep.
    let jobs: Vec<f64> = LADDER.iter().flat_map(|(_, th)| [*th, *th]).collect();
    let renders = par_map(&jobs, |th| bare_render_theta(*th));
    for (i, (id, _)) in LADDER.iter().enumerate() {
        let svg_a = &renders[2 * i];
        let svg_b = &renders[2 * i + 1];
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
// Registry registration + parameter surface pins.
// ---------------------------------------------------------------------------

/// The merged card's registry name (docs H1 pins the same string).
const OCT_CARD_NAME: &str =
    "Extended-ray Hankin θ-field on the orthogonal octagon grid (parametric θ, default 25°)";

#[test]
fn cards_registered_with_exact_names() {
    let registry = tess_tilings::registry();
    let t = registry
        .get("ah-oct-25")
        .expect("ah-oct-25 not registered");
    assert_eq!(t.name(), OCT_CARD_NAME, "ah-oct-25: registry name drifted");
    // The 2026-12-06 consolidation removed the uniform registers whose
    // geometry this kit now reproduces at grid angles; they stay gone.
    for id in [
        "ah-oct-30",
        "ah-oct-35",
        "ah-oct-40",
        "ah-oct-45",
        "ah-oct-50",
        "ah-oct-55",
        "ah-oct-60",
        "ah-oct-65",
        "ah-oct-70",
        "ah-oct-75",
        "ah-oct-80",
        "ah-oct-85",
    ] {
        assert!(
            registry.get(id).is_none(),
            "{id}: removed register must not be registered"
        );
    }
    // (Their landed digests are reproduced here at θ = 70/80 in the
    // distinctness matrix, and in kit `hankin_oct_field_cb`.)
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

#[test]
fn distinctness_matrix() {
    let r = region_480();
    // PERF (test-only): the original sweep rebuilt the WHOLE registry per
    // routed angle/id (24 rebuilds — registry construction eagerly builds
    // every eager card's geometry) and re-rendered c45/c60/c30 a second
    // time inside the matrix. Every raster is a deterministic pure function
    // of its route, so all 35 rasters fan out on the scoped pool over ONE
    // shared registry build (the registry is Send+Sync — the browse.rs
    // precedent; the card's per-angle build cache is interior-mutable and
    // self-synchronised). The per-route build COUNT is identical to the
    // serial sweep (16 θ-card routes, 8 registry-id routes, 11 pure
    // baselines) — only the schedule changes, and every comparison section
    // below runs unchanged on the main thread in the original order.
    enum Job {
        Theta(f64),
        RegId(&'static str),
        Baseline(f64),
    }
    let mut jobs: Vec<Job> = Vec::new();
    // The three original registers, now card angles of `theta`.
    jobs.push(Job::Theta(THETA_45));
    jobs.push(Job::Theta(THETA_60));
    jobs.push(Job::Theta(THETA_30));
    // Same-substrate cards (rosette / rosette-transform / motifs).
    for other in [
        "hankin-4-8-8-rosette",
        "hankin-4-8-8-rosette-transform",
        "hankin-4-8-8-motifs",
    ] {
        jobs.push(Job::RegId(other));
    }
    // The wider ah-* θ-field family.
    for other in ["ah-col-45-60", "ah-check-45-60", "ah-3col-30-45-60", "ah-hsq-60-60"] {
        jobs.push(Job::RegId(other));
    }
    // The no-extension baselines at the three original angles.
    for th in [THETA_45, THETA_60, THETA_30] {
        jobs.push(Job::Baseline(th));
    }
    // The eight-register matrix, in the order the pair table consumes it:
    // the eleven ladder angles, the two former higher registers, the landed
    // checkerboard, then the eight no-extension baselines (same thetas and
    // order as `eight` below — the labels are value-keyed, so any drift
    // fails the floors loudly, never silently).
    for (_, th) in LADDER {
        jobs.push(Job::Theta(th));
    }
    jobs.push(Job::Theta(70.0));
    jobs.push(Job::Theta(80.0));
    jobs.push(Job::RegId("ah-oct-50-70"));
    for th in [
        THETA_25, THETA_35, THETA_40, THETA_50, THETA_55, THETA_65, THETA_75, THETA_85,
    ] {
        jobs.push(Job::Baseline(th));
    }
    let registry = tess_tilings::registry();
    let rasters_all: Vec<Vec<u32>> = par_map(&jobs, |job| match job {
        Job::Theta(th) => raster_rgb(&tiles_at_theta_in(&registry, *th), &r),
        Job::RegId(id) => raster_rgb(&registry_tiles_in(&registry, id), &r),
        Job::Baseline(th) => raster_rgb(&tiles_of(&uniform_baseline(*th)), &r),
    });

    let c45 = &rasters_all[0];
    let c60 = &rasters_all[1];
    let c30 = &rasters_all[2];

    // Mutual distinctness (measured 0.4578 / 0.5582 / 0.3252).
    let f_45_60 = diff_fraction(&c45, &c60);
    let f_45_30 = diff_fraction(&c45, &c30);
    let f_60_30 = diff_fraction(&c60, &c30);
    eprintln!("mutual: 45v60 {f_45_60:.4} 45v30 {f_45_30:.4} 60v30 {f_60_30:.4}");
    for (name, f) in [
        ("45 vs 60", f_45_60),
        ("45 vs 30", f_45_30),
        ("60 vs 30", f_60_30),
    ] {
        assert!(f > 0.2, "{name} only {f:.4} (floor 0.2)");
    }

    // Same-substrate cards: the cross-boundary EXTENSION is the
    // differentiator (measured: rosette 0.986/0.881/0.675,
    // rosette-transform 0.928/0.934/0.893, motifs 0.953/0.877/0.865).
    for (k, (other, floor)) in [
        ("hankin-4-8-8-rosette", 0.2),
        ("hankin-4-8-8-rosette-transform", 0.2),
        ("hankin-4-8-8-motifs", 0.2),
    ]
    .into_iter()
    .enumerate()
    {
        let o = &rasters_all[3 + k];
        for (name, c) in [("45", &c45), ("60", &c60), ("30", &c30)] {
            let f = diff_fraction(c, &o);
            eprintln!("ah-oct-{name} vs {other}: {f:.4}");
            assert!(f > floor, "ah-oct-{name} vs {other} only {f:.4} (floor {floor})");
        }
    }

    // The wider ah-* θ-field family (measured ≥ 0.7355).
    for (k, (other, floor)) in [
        ("ah-col-45-60", 0.2),
        ("ah-check-45-60", 0.2),
        ("ah-3col-30-45-60", 0.2),
        ("ah-hsq-60-60", 0.2),
    ]
    .into_iter()
    .enumerate()
    {
        let o = &rasters_all[6 + k];
        for (name, c) in [("45", &c45), ("60", &c60), ("30", &c30)] {
            let f = diff_fraction(c, &o);
            eprintln!("ah-oct-{name} vs {other}: {f:.4}");
            assert!(f > floor, "ah-oct-{name} vs {other} only {f:.4} (floor {floor})");
        }
    }

    // The no-extension baselines (same substrate + same θ, tile-clipped
    // rays): the extension is what these cards add, and each card must
    // differ visibly from its OWN baseline (measured: b45 vs 45 = 0.6381,
    // b60 vs 60 = 0.8248, b30 vs 30 = 0.8679; cross-baselines all ≥ 0.69).
    for (k, th) in [THETA_45, THETA_60, THETA_30].into_iter().enumerate() {
        let o = &rasters_all[10 + k];
        for (name, c) in [("45", &c45), ("60", &c60), ("30", &c30)] {
            let f = diff_fraction(c, &o);
            eprintln!("ah-oct-{name} vs baseline{th:.0}: {f:.4}");
            assert!(
                f > 0.2,
                "ah-oct-{name} vs uniform baseline {th:.0} only {f:.4} (floor 0.2)"
            );
        }
    }

    // ---- the eight 2026-12-05 uniform registers (2026-12-05 job) ----

    // Mutual matrix over ALL eleven registers, plus the three landed
    // higher cards (ah-oct-70/80, checkerboard ah-oct-50-70) and the
    // eight no-extension baselines at the new angles.
    let eight: [(&str, f64); 8] = [
        ("ah-oct-25", THETA_25),
        ("ah-oct-35", THETA_35),
        ("ah-oct-40", THETA_40),
        ("ah-oct-50", THETA_50),
        ("ah-oct-55", THETA_55),
        ("ah-oct-65", THETA_65),
        ("ah-oct-75", THETA_75),
        ("ah-oct-85", THETA_85),
    ];
    let mut rasters: Vec<(&str, &Vec<u32>)> = Vec::new();
    let mut cursor = 13usize;
    for (id, _) in LADDER {
        rasters.push((id, &rasters_all[cursor]));
        cursor += 1;
    }
    // The landed checkerboard, plus the two former higher registers as
    // card angles (the labels keep their former ids for the tight-pair
    // table below).
    for (label, _) in [("ah-oct-70", 70.0f64), ("ah-oct-80", 80.0)] {
        rasters.push((label, &rasters_all[cursor]));
        cursor += 1;
    }
    rasters.push(("ah-oct-50-70", &rasters_all[cursor]));
    cursor += 1;
    for (_, th) in eight {
        let label: &'static str = match th as i32 {
            25 => "baseline25",
            35 => "baseline35",
            40 => "baseline40",
            50 => "baseline50",
            55 => "baseline55",
            65 => "baseline65",
            75 => "baseline75",
            _ => "baseline85",
        };
        rasters.push((label, &rasters_all[cursor]));
        cursor += 1;
    }
    assert_eq!(
        cursor,
        rasters_all.len(),
        "every prebuilt raster consumed exactly once"
    );

    // The ten ADJACENT-register pairs that measure BELOW the kit's
    // calibrated 0.10 anti-identical floor (M296) — flagged honestly,
    // never massaged. At adjacent θ the rays are near-parallel enough
    // that the global strap layout is visually near-duplicate at 480px,
    // while the cards remain geometrically distinct: different orbit-face
    // areas (gate (c)), different angle runs (gate (d)) and different
    // determinism digests (gate (g) — every FNV pin differs). These ten
    // are gated at the 0.05 anti-identical floor (measured ≥ 0.0708,
    // ≥41% margin); every other pair is gated at the full 0.10.
    // Flagged for the visual evaluator; measured 2026-12-05.
    let tight: &[(&str, &str)] = &[
        ("ah-oct-25", "ah-oct-30"), // 0.0997
        ("ah-oct-30", "ah-oct-35"), // 0.0897
        ("ah-oct-35", "ah-oct-40"), // 0.0831
        ("ah-oct-50", "ah-oct-55"), // 0.0724
        ("ah-oct-55", "ah-oct-60"), // 0.0708
        ("ah-oct-60", "ah-oct-65"), // 0.0708
        ("ah-oct-65", "ah-oct-70"), // 0.0715
        ("ah-oct-70", "ah-oct-75"), // 0.0719
        ("ah-oct-75", "ah-oct-80"), // 0.0741
        ("ah-oct-80", "ah-oct-85"), // 0.0912
    ];
    let is_tight = |a: &str, b: &str| {
        tight.iter().any(|(x, y)| (x == &a && y == &b) || (x == &b && y == &a))
    };
    for (i, (a, ra)) in rasters.iter().enumerate() {
        for (b, rb) in rasters.iter().skip(i + 1) {
            let f = diff_fraction(ra, rb);
            eprintln!("{a} vs {b}: {f:.4}");
            let registry_pair = !a.starts_with("baseline") && !b.starts_with("baseline");
            if registry_pair {
                let floor = if is_tight(a, b) { 0.05 } else { 0.10 };
                let flag = if is_tight(a, b) { " — FLAGGED TIGHT PAIR" } else { "" };
                assert!(
                    f > floor,
                    "{a} vs {b} only {f:.4} (floor {floor}{flag})"
                );
            }
        }
    }

    // The eight new cards vs the eight new baselines (same substrate +
    // same θ, tile-clipped rays): the extension is the differentiator.
    // Own-baseline measured 0.8717/0.8624/0.8556/0.8401/0.8328/0.8164/
    // 0.7991/0.8208; cross-baselines all ≥ 0.6527 — floor 0.2.
    for (id, _) in eight {
        for (_, th) in eight {
            let label = format!("baseline{th:.0}");
            let o = rasters
                .iter()
                .find(|(rid, _)| *rid == label)
                .map(|(_, o)| o)
                .expect("baseline raster built above");
            let c = rasters
                .iter()
                .find(|(rid, _)| *rid == id)
                .map(|(_, c)| c)
                .unwrap();
            let f = diff_fraction(c, o);
            eprintln!("{id} vs {label}: {f:.4}");
            assert!(
                f > 0.2,
                "{id} vs uniform baseline {th:.0} only {f:.4} (floor 0.2)"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// (i) Parameter surface of the merged card (2026-12-06 consolidation).
// ---------------------------------------------------------------------------

/// A small window: the arrangement is a full-plane build, an 8×8 view
/// exercises the same cells at a fraction of the render cost.
fn region_small() -> BBox {
    BBox::new(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0))
}

/// One card-level query at `theta` (direct card construction — no registry
/// needed, so the parameter gates stay cheap).
fn query_theta(t: &ah_param::AhParamCard, theta: f64) -> tess_core::TilingResult {
    let mut params = ParamSet::default_for(t.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params.set(THETA_ID, ParamValue::Float(theta));
    t.generate(&params, &Query { region: region_small() })
}

#[test]
fn theta_spec_is_declared_after_scale_and_rotation() {
    let card = ah_param::ah_oct_25();
    let ids: Vec<&str> = card.params().iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        ["scale", "rotation", "theta"],
        "spec order: scale, rotation, then the angle parameter"
    );
    let spec = card
        .params()
        .iter()
        .find(|s| s.id == THETA_ID)
        .expect("theta spec");
    assert_eq!(spec.label, "θ (engine field angle, deg)");
    match spec.kind {
        ParamKind::Float {
            min,
            max,
            step,
            default,
        } => {
            assert!(
                (min - 25.0).abs() < 1e-12 && (max - 85.0).abs() < 1e-12,
                "theta range {min}..{max} ≠ 25..85"
            );
            assert!(
                (step - 5.0).abs() < 1e-12,
                "theta step {step} ≠ 5 (the register grid)"
            );
            assert!(
                (default - 25.0).abs() < 1e-12,
                "theta default {default} ≠ 25 (the landed register)"
            );
        }
        other => panic!("theta spec is {other:?}, not Float"),
    }
}

#[test]
fn param_sensitivity_and_refusal() {
    let card = ah_param::ah_oct_25();

    // Sensitivity: every ladder angle's geometry digest differs — the
    // parameter drives the ornament, no two grid values collapse.
    let mut seen: Vec<(f64, u64)> = Vec::new();
    for (_, th) in LADDER {
        let res = query_theta(&card, th);
        assert!(
            res.message.is_none(),
            "θ = {th}: the measured ladder must close, got {:?}",
            res.message
        );
        let d = tiles_digest(&res.tiles);
        if let Some((prev, _)) = seen.iter().find(|(_, p)| *p == d) {
            panic!("θ = {th} reproduces the geometry digest of θ = {prev}");
        }
        seen.push((th, d));
    }

    // Off-grid values are judged, not silently ignored: 27.5° is a genuine
    // different arrangement (measured 2026-12-07: it closes, digest
    // distinct from both neighbours).
    let mid = query_theta(&card, 27.5);
    assert!(mid.message.is_none(), "θ = 27.5: {:?}", mid.message);
    let d = tiles_digest(&mid.tiles);
    for (th, prev) in &seen {
        assert_ne!(d, *prev, "θ = 27.5 collapses onto θ = {th}");
    }

    // Bound clamping: `ParamSet::float` does not clamp, so the card does —
    // out-of-range values behave as the nearest spec edge, and a non-finite
    // value falls back to the spec default (θ = 25).
    let clamp_hi = tiles_digest(&query_theta(&card, 1000.0).tiles);
    let edge_hi = tiles_digest(&query_theta(&card, 85.0).tiles);
    assert_eq!(clamp_hi, edge_hi, "θ = 1000 must clamp to the 85° edge");
    let clamp_lo = tiles_digest(&query_theta(&card, -40.0).tiles);
    let edge_lo = tiles_digest(&query_theta(&card, 25.0).tiles);
    assert_eq!(clamp_lo, edge_lo, "θ = −40 must clamp to the 25° edge");
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let res = query_theta(&card, bad);
        assert!(res.message.is_none(), "non-finite θ must not refuse");
        assert_eq!(
            tiles_digest(&res.tiles),
            edge_lo,
            "non-finite θ = {bad} must fall back to the spec default 25°"
        );
    }

    // Refusal contract (honest shape, measured 2026-12-07): the octagon
    // ladder closes throughout the measured range — no in-range angle
    // refuses at THIS card. Where the engine's closure gate does trip (the
    // column and orthogonal-hexagon cards, kits `hankin_oct_field_col` /
    // `hankin_hex_field_ah8`) the refusal is pinned live: zero tiles, the
    // named message, the lattice reported, never a panic.
    assert_eq!(
        REFUSAL_MESSAGE,
        "θ-field register refused closure at this angle — measured registers only; see doc",
        "the named refusal message drifted"
    );
}

#[test]
fn never_panics_over_a_coarse_angle_grid() {
    // A 5° sweep across the whole declared range, plus the off-grid mid
    // points: every query returns (tiles, no message) or (zero tiles, the
    // named message) — the engine's closure panic never escapes the card.
    let card = ah_param::ah_oct_25();
    let mut angles: Vec<f64> = (25..=85).step_by(5).map(|v| v as f64).collect();
    angles.extend((25..85).step_by(5).map(|v| v as f64 + 2.5));
    for th in angles {
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            query_theta(&card, th)
        }))
        .unwrap_or_else(|_| panic!("θ = {th}: the card let a panic escape"));
        match &res.message {
            None => assert!(!res.tiles.is_empty(), "θ = {th}: closed with no tiles"),
            Some(m) => {
                assert!(res.tiles.is_empty(), "θ = {th}: refusal with tiles");
                assert_eq!(*m, REFUSAL_MESSAGE, "θ = {th}: unnamed refusal");
                assert!(res.periodic.is_some(), "θ = {th}: lattice lost");
            }
        }
    }
}

#[test]
fn angle_cache_builds_once_per_angle() {
    // Fresh card: the first query builds, later queries at the same angle
    // hit the cache (one entry per angle). A refusal caches its sentinel
    // the same way — pinned live on the cards that refuse, kits
    // `hankin_oct_field_col` and `hankin_hex_field_ah8`.
    let card = ah_param::ah_oct_25();
    assert_eq!(card.cache_len(), 0, "fresh card has an empty cache");
    query_theta(&card, 30.0);
    assert_eq!(card.cache_len(), 1, "first build caches one angle");
    query_theta(&card, 30.0);
    assert_eq!(card.cache_len(), 1, "a repeated angle must not rebuild");
    query_theta(&card, 45.0);
    assert_eq!(card.cache_len(), 2, "a new angle adds one entry");
    // The cached route is the built route: identical geometry.
    let a = tiles_digest(&query_theta(&card, 45.0).tiles);
    let fresh = ah_param::ah_oct_25();
    let b = tiles_digest(&query_theta(&fresh, 45.0).tiles);
    assert_eq!(a, b, "the cached render differs from a fresh build");
}
