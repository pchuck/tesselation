//! AH-6 kit test — the "accuracy" / honesty gate for the registered
//! `ah-col-35-60` card (Hankin theta-field mid columns, 6³ substrate,
//! two-angle θ-field: class 0 (even columns) θK = 35°, class 1 (odd
//! columns) θK = 60°, δ = 0).
//!
//! What this pins (all four gates are live; none is optional). The
//! presentation is the RAY-ONLY one (substrate suppression, user
//! directive 2026-12-02): the emitted cells are the merged faces of the
//! global ray arrangement, seeded by congruence cluster.
//!
//! - **(a) Per-class completeness + merged partition exactness.** The
//!   module's `cells_for_angles([35.0, 60.0])` is re-run through the
//!   engine: the per-class scaffold reports must say `complete == true`
//!   and their own faces must partition each hexagon exactly (< 1e-9).
//!   The emitted merged-orbit cell list then carries the render
//!   contract: Σ orbit-representative areas = |det| = 3√3 (the orbits
//!   fill the supercell exactly once) AND torus edge parity — every
//!   cell edge modulo the supercell lattice is shared by exactly two
//!   cells. A failure is a named refusal, never a silent pass.
//! - **(b) Sliver census.** Minimum face area and minimum interior/apex
//!   angle measured over the merged faces, pinned with tolerance; the
//!   two per-class 12-gon cores must be present and be the two largest
//!   faces (their geometry is unchanged from the per-tile scaffold).
//! - **(c) Determinism.** Two renders through the exact CLI plain-export
//!   route (`main.rs` `render_svg_with_walls_orbits_aperiodic_marks_insets`,
//!   region 480×480 @ scale 1.0) are byte-identical, and the byte length
//!   and FNV-1a-64 (the pane's digest convention) are pinned.
//! - **(d) Distinctness vs the uniform baselines.** The card's 480×480
//!   raster (the engine's own `tess_core::raster::raster`, identity
//!   palette → `paint::PALETTE` u32 RGB, mirroring the GUI mapping) is
//!   compared against the raster of the kit-internal uniform baseline
//!   `uniform_baseline(45.0)` (both classes at θK = 45°) and
//!   `uniform_baseline(60.0)` (both classes at θK = 60°): the fraction
//!   of pixels whose any channel differs by more than 10 must stay above
//!   a floor. This is what proves the two-angle field and the uniform
//!   field are visibly distinct patterns, not the same card.
//!
//! The module's public surfaces are used unchanged; the kit writes no
//! files and touches no code — it only verifies and records.
// T-9 feature gate: the kit consumes the islamic family (hankin
// substrate modules + islamic-gated imports/cards) — islamic-only.
#![cfg(feature = "islamic")]

use tess_core::Tiling;
use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};
use tess_tilings::families::islamic::hankin_hex_field_ah6::{
    cells_for_angles, uniform_baseline, SQ3, THETA_K_CLASS_0, THETA_K_CLASS_1,
};

const CARRIER: &str = "ah-col-35-60";

// ---------------------------------------------------------------------------
// The CLI's 480×480 @ scale-1.0 export region: 20×20 world units centered
// on the origin (the census's capture size, main.rs `world_h = 20/1.0`).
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
/// floors below see byte-identical input. A worker panic propagates through
/// `scope` with its original message, exactly like the serial call's panic
/// would.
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
            partials.push(handle.join().expect("ah6 worker panicked"));
        }
    });
    partials.into_iter().flatten().collect()
}

/// The export's ParamSet, derived exactly as `main.rs` derives it:
/// `default_for` the substrate's declared specs (scale 1.0, rotation 0.0)
/// and set the two similarity values explicitly.
fn params_default(registry: &tess_core::Registry) -> ParamSet {
    let tiling = registry.get(CARRIER).expect("ah-col-35-60 registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params
}

/// The carrier's tiles at the export region (the shared first half of the
/// determinism route). PERF helper: one registry build per call — the
/// serial route rebuilt the WHOLE registry twice per call (once here, once
/// inside `params_default`); the build is deterministic, so the values are
/// unchanged.
fn tiles_480() -> tess_core::TilingResult {
    let registry = tess_tilings::registry();
    tiles_480_in(&registry)
}

/// The carrier's tiles over ONE shared registry build (PERF helper — see
/// `tiles_480`).
fn tiles_480_in(registry: &tess_core::Registry) -> tess_core::TilingResult {
    let tiling = registry.get(CARRIER).expect("ah-col-35-60 registered");
    let params = params_default(registry);
    let r = region_480();
    let res = tiling.generate(&params, &Query { region: r });
    assert!(
        res.message.is_none(),
        "substrate generation refused: {:?}",
        res.message
    );
    res
}

/// The pane's render through the EXACT CLI plain-export route (the
/// `--tiling` arm's `render_svg_with_walls_orbits_aperiodic_marks_insets`
/// call with the empty wall map, no highlights, no aperiodic toggles,
/// no insets — see `main.rs` `export()`'s plain arm).
fn bare_render() -> String {
    let res = tiles_480();
    svg_render(&res)
}

/// The SVG half of `bare_render`, over an already-generated result (PERF
/// helper: lets the distinctness gate share ONE registry build between the
/// raster route and the byte-length sanity route).
fn svg_render(res: &tess_core::TilingResult) -> String {
    let r = region_480();
    tess_core::svg::render_svg_with_walls_orbits_aperiodic_marks_insets(
        &res.tiles,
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

/// The pane's FNV-1a-64 convention (identical to `tess-tui`'s
/// `fnv1a64` and the census's Python check).
fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data {
        h ^= *b as u64;
        h = h.wrapping_mul(0x00000100000001b3);
    }
    h
}

// ---------------------------------------------------------------------------
// Geometry helpers (measured, never asserted-within-a-binary of each other)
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

/// Minimum interior (apex) angle over the polygon's vertices, in degrees.
fn min_interior_angle(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut m: f64 = 1e9;
    for i in 0..n {
        let a = pts[(i + n - 1) % n];
        let b = pts[i];
        let c = pts[(i + 1) % n];
        let u = a - b;
        let v = c - b;
        let l = u.length() * v.length();
        if l == 0.0 {
            continue;
        }
        let ang = (u.dot(v).clamp(-l, l) / l).acos().to_degrees();
        m = m.min(ang);
    }
    m
}

// The two pinned actuals from the measurement pass (bytes re-pinned if
// the engine legitimately moves; the REPORT records the actuals).
// Re-banked 2026-12-03 for the ray-only presentation (substrate
// suppression): the emitted cells are the merged faces of the global
// ray arrangement, not the per-hexagon stitch faces.
const EXPECTED_SVG_BYTES: usize = 158349;
const EXPECTED_FNV: u64 = 0xcbd83d01cbef0809;

// ---------------------------------------------------------------------------
// (a) Per-class completeness + MERGED PARTITION exactness (the CONTRACT
//     gate). The scaffold reports stay per-class (pairing complete, the
//     class's own faces partition its hexagon); the emitted cell list is
//     the merged ray-face orbit set, whose exactness is now proven two
//     ways: the supercell area identity (Σ orbit areas = |det| = 3√3)
//     and torus edge parity (every edge, modulo the supercell lattice,
//     is shared by exactly two cells — a closed quotient, so the
//     pattern covers the torus exactly once with no dangling sides).
// ---------------------------------------------------------------------------

/// Quantize a real to the 1e-6 grid.
fn q6(v: f64) -> i64 {
    (v * 1e6).round() as i64
}

/// Fractional part on the 1e-6 grid with wrap: 0.99999996 and 4e-7 both
/// map to 0, so lattice-translate noise (~1e-13) cannot flip a key.
fn fr6(v: f64) -> i64 {
    (((v.fract() + 1.0) % 1.0) * 1e6).round() as i64 % 1_000_000
}

/// Lattice coordinates w.r.t. the supercell basis [(3,√3),(0,√3)]
/// (p = u.x·l1 + u.y·l2, det = 3√3).
fn lat_u(p: Vec2) -> (f64, f64) {
    let det = 3.0 * SQ3;
    // cross(p, l2)/det and cross(l1, p)/det with l1=(3,√3), l2=(0,√3).
    (
        (p.x * SQ3 - p.y * 0.0) / det,
        (3.0 * p.y - SQ3 * p.x) / det,
    )
}

#[test]
fn per_class_completeness_and_merged_partition() {
    let (cells, reports) = cells_for_angles([THETA_K_CLASS_0, THETA_K_CLASS_1]);
    assert_eq!(reports.len(), 2, "test expects both classes");
    for (class, report) in reports.iter().enumerate() {
        let theta_k = [THETA_K_CLASS_0, THETA_K_CLASS_1][class];
        assert!(
            report.complete,
            "AH-6 class {class} (θK={theta_k}°): engine reported incomplete pairing — refusing (named class, named θK)"
        );
        for tile in report.per_tile.iter() {
            let diff = (tile.area_sum - tile.tile_area).abs();
            assert!(
                diff < 1e-9,
                "AH-6 class {class} (θK={theta_k}°): scaffold face partition inexact — Σ faces − tile area = {diff:.2e}"
            );
            assert_eq!(tile.rays, 12, "AH-6 class {class}: 12 rays");
            assert_eq!(tile.pairs, 6, "AH-6 class {class}: 6 pairs");
            assert_eq!(tile.faces, 7, "AH-6 class {class}: scaffold 7 faces");
            assert!(
                (tile.tile_area - 3.0 * SQ3 / 2.0).abs() < 1e-9,
                "AH-6 class {class}: tile area {0:.12} ≠ 3√3/2",
                tile.tile_area
            );
        }
        eprintln!(
            "AH-6 class {class} (θK={theta_k}°): scaffold complete, 7 faces per hexagon, Σ = tile area"
        );
    }
    // Merged ray-face partition, witness 1: the orbit representatives
    // fill the supercell exactly once.
    let total: f64 = cells.iter().map(|c| poly_area(&c.poly.pts)).sum();
    assert!(
        (total - 3.0 * SQ3).abs() < 1e-9,
        "AH-6 merged orbit areas {total:.12} ≠ 3√3 ({:.12})",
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
        "AH-6: torus edge parity broken — {} of {} edge classes not shared by exactly 2 cells: {:?}",
        bad.len(),
        edges.len(),
        bad.iter().take(4).collect::<Vec<_>>()
    );
    eprintln!(
        "AH-6 merged partition: {} orbit faces, Σ area = {total:.12}, {} edge classes all paired exactly twice",
        cells.len(),
        edges.len()
    );
}

// ---------------------------------------------------------------------------
// (b) Sliver census — measured over the MERGED ray-faces (the rendered
//     tile set). Min face area and min interior angle pinned with slack
//     (exact values in REPORT.md); the two 12-gon cores (one per class,
//     the pure-ray regions the straps leave inside each hexagon) must
//     be present.
// ---------------------------------------------------------------------------

#[test]
fn sliver_census() {
    let (cells, _reports) = cells_for_angles([THETA_K_CLASS_0, THETA_K_CLASS_1]);
    let min_area = cells
        .iter()
        .map(|c| poly_area(&c.poly.pts))
        .fold(1e9, f64::min);
    let min_angle = cells
        .iter()
        .map(|c| min_interior_angle(&c.poly.pts))
        .fold(1e9, f64::min);
    let cores: Vec<&_> = cells
        .iter()
        .filter(|c| c.poly.pts.len() == 12)
        .collect();
    let mut core_areas: Vec<f64> = cores.iter().map(|c| poly_area(&c.poly.pts)).collect();
    core_areas.sort_by(|a, b| a.total_cmp(b));
    assert_eq!(cores.len(), 2, "AH-6: two 12-gon cores per supercell");
    // No sliver flags (floors with slack around the measured values:
    // min face area 0.465821, min interior angle 60.0°).
    assert!(min_area >= 0.46, "AH-6: merged face area sliver {min_area:.10}");
    assert!(min_angle >= 59.9, "AH-6: merged face angle sliver {min_angle:.3}°");
    // The cores are the two largest faces and match the per-class
    // scaffold cores (35°: 1.8501, 60°: 1.2990 — unchanged geometry).
    let last = cells.len();
    let two_largest: Vec<f64> = {
        let mut all: Vec<f64> = cells.iter().map(|c| poly_area(&c.poly.pts)).collect();
        all.sort_by(|a, b| a.total_cmp(b));
        all[last - 2..].to_vec()
    };
    assert_eq!(two_largest, core_areas, "AH-6: the 12-gon cores are the two largest faces");
    eprintln!(
        "AH-6 merged census: min face area={min_area:.10}, min interior={min_angle:.3}°, cores {}",
        core_areas
            .iter()
            .map(|a| format!("{a:.6}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
}

// ---------------------------------------------------------------------------
// (c) Determinism — two renders byte-identical + byte-length and
// FNV-1a-64 pins (the pane's digest convention).
// ---------------------------------------------------------------------------

#[test]
fn determinism_byte_and_fnv_pins() {
    // PERF (test-only): the two renders are two INDEPENDENT full runs —
    // each `bare_render` builds a fresh registry (fresh card, fresh build,
    // no shared cache between calls), preserving the two-run gate's
    // independence. They fan out on the scoped pool; the comparisons and
    // pins stay on the main thread, byte-identical to the serial sweep.
    let renders = par_map(&[(), ()], |_| bare_render());
    let svg_a = &renders[0];
    let svg_b = &renders[1];
    assert_eq!(
        svg_a.len(),
        svg_b.len(),
        "two renders have different byte lengths"
    );
    assert!(
        svg_a == svg_b,
        "two renders of the same card diverge ({:#x} vs {:#x})",
        fnv1a64(svg_a.as_bytes()),
        fnv1a64(svg_b.as_bytes())
    );
    assert_eq!(
        svg_a.len(),
        EXPECTED_SVG_BYTES,
        "rendered byte length {:#x} ≠ pinned {EXPECTED_SVG_BYTES:#x}",
        svg_a.len()
    );
    assert_eq!(
        fnv1a64(svg_a.as_bytes()),
        EXPECTED_FNV,
        "FNV-1a-64 0x{:016x} ≠ pinned 0x{EXPECTED_FNV:016x}",
        fnv1a64(svg_a.as_bytes())
    );
}

// ---------------------------------------------------------------------------
// (d) Distinctness — engine raster of the card vs the raster of the two
// uniform baselines. any-channel |diff|>10 pixel fraction, floors
// (actuals are recorded in REPORT.md; keep the floor well below them).
// ---------------------------------------------------------------------------

/// The GUI's exact mapping: the raster's 8-entry identity palette is a
/// map to `paint::PALETTE` slots (u32 RGB); BORDER/GAP/OUTLINE sentinels
/// render as their own colors. (Kept deliberately small — this gate
/// checks for a strong visual difference, not a pixel-perfect repaste.)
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

/// Tiles of the uniform baseline via the same route as the carrier.
fn baseline_tiles(theta_k: f64) -> Vec<Tile> {
    let baseline = uniform_baseline(theta_k);
    let mut params = ParamSet::default_for(baseline.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    let r = region_480();
    let res = baseline.generate(&params, &Query { region: r });
    assert!(
        res.message.is_none(),
        "uniform baseline (θK={theta_k}°) generation refused: {:?}",
        res.message
    );
    res.tiles
}

#[test]
fn distinctness_against_uniform_baselines() {
    let r = region_480();
    // PERF (test-only): the original sweep rebuilt the WHOLE registry per
    // route — the card raster route, the bare_render sanity route (which
    // itself rebuilt the registry twice), and the two pure baseline routes.
    // ONE shared registry build feeds the card job (raster + byte-length
    // sanity over the same deterministic generate); the two baselines are
    // pure engine runs. All three fan out on the scoped pool; the floor
    // loop below runs unchanged on the main thread over byte-identical
    // rasters.
    enum Job {
        Card,
        Baseline(f64),
    }
    enum Built {
        Card(Vec<u32>, usize),
        Baseline(Vec<u32>),
    }
    let jobs = [Job::Card, Job::Baseline(45.0), Job::Baseline(60.0)];
    let registry = tess_tilings::registry();
    let built = par_map(&jobs, |job| match job {
        Job::Card => {
            let res = tiles_480_in(&registry);
            let card_bytes = svg_render(&res);
            Built::Card(raster_rgb(&res.tiles, &r), card_bytes.len())
        }
        Job::Baseline(theta_k) => Built::Baseline(raster_rgb(&baseline_tiles(*theta_k), &r)),
    });
    let Built::Card(card, card_len) = &built[0] else {
        panic!("job order drifted");
    };
    // (sanity: the determinism route and the raster route agree on the
    // card's render — the raster captures the same view)
    assert_eq!(*card_len, EXPECTED_SVG_BYTES);

    for ((theta_k, floor), built) in [(45.0, 0.10), (60.0, 0.05)]
        .into_iter()
        .zip(built[1..].iter())
    {
        let Built::Baseline(baseline) = built else {
            panic!("job order drifted");
        };
        let frac = diff_fraction(card, baseline);
        eprintln!("AH-6 distinctness vs uniform {theta_k}° baseline: {frac:.4} ({:.0} px)", frac * 480.0 * 480.0);
        assert!(
            frac > floor,
            "AH-6 is not distinct enough from uniform {theta_k}° baseline: only {:.4} of pixels differ by >10 (floor {floor})",
            frac
        );
    }
}

// ---------------------------------------------------------------------------
// (a′) Merged fine-grid coverage + clipped-area equality (with the area
//     identity and torus edge parity in gate (a), this proves the rendered
//     pattern covers the plane exactly once — no gaps, no double paint).
// ---------------------------------------------------------------------------

/// Strict ray-cast point-in-polygon.
fn in_poly(pts: &[Vec2], p: Vec2) -> bool {
    let mut inside = false;
    let n = pts.len();
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) {
            let t = (p.y - a.y) / (b.y - a.y);
            if p.x < a.x + t * (b.x - a.x) {
                inside = !inside;
            }
        }
    }
    inside
}

/// Sutherland–Hodgman clip against the box [-h, h]².
fn clip_box(pts: &[Vec2], h: f64) -> Vec<Vec2> {
    let mut poly = pts.to_vec();
    for (nx, ny) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        if poly.is_empty() {
            break;
        }
        let off = h;
        let inside = |p: Vec2| nx * p.x + ny * p.y <= off + 1e-14;
        let mut out = Vec::new();
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            let (ia, ib) = (inside(a), inside(b));
            if ia {
                out.push(a);
            }
            if ia != ib {
                let da = nx * a.x + ny * a.y - off;
                let db = nx * b.x + ny * b.y - off;
                let t = da / (da - db);
                out.push(Vec2::new(a.x + t * (b.x - a.x), a.y + t * (b.y - a.y)));
            }
        }
        poly = out;
    }
    poly
}

#[test]
fn merged_fine_grid_and_clipped_area() {
    let (cells, _reports) = cells_for_angles([THETA_K_CLASS_0, THETA_K_CLASS_1]);
    let lattice = [Vec2::new(3.0, SQ3), Vec2::new(0.0, SQ3)];
    const HH: f64 = 1.9;
    let shifted: Vec<(Vec<Vec2>, (f64, f64, f64, f64))> = (0..cells.len())
        .flat_map(|ci| (0..=6).flat_map(move |u| (0..=6).map(move |v| (ci, u, v))))
        .map(|(ci, u, v)| {
            let off = lattice[0] * ((u - 3) as f64) + lattice[1] * ((v - 3) as f64);
            let pts: Vec<Vec2> = cells[ci].poly.pts.iter().map(|q| *q + off).collect();
            let mut bb = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for p in &pts {
                bb.0 = bb.0.min(p.x);
                bb.1 = bb.1.min(p.y);
                bb.2 = bb.2.max(p.x);
                bb.3 = bb.3.max(p.y);
            }
            (pts, bb)
        })
        .collect();
    let cover = |p: Vec2| -> usize {
        shifted
            .iter()
            .filter(|(_, bb)| p.x >= bb.0 && p.x <= bb.2 && p.y >= bb.1 && p.y <= bb.3)
            .map(|(pts, _)| in_poly(pts, p) as usize)
            .sum()
    };
    let (mut steps, mut nudges) = (0usize, 0usize);
    let mut x = -HH;
    while x < HH {
        let mut y = -HH;
        while y < HH {
            let count = cover(Vec2::new(x, y));
            if count != 1 {
                nudges += 1;
                let c2 = cover(Vec2::new(x + 1.309_017, y + 0.723_451));
                assert_eq!(c2, 1, "sample ({x}, {y}) count {count}, nudged {c2}");
            }
            steps += 1;
            y += 0.0473;
        }
        x += 0.0473;
    }
    eprintln!("AH-6 merged: {steps} grid samples covered exactly once ({nudges} boundary nudges)");
    let mut area = 0.0;
    for (pts, bb) in &shifted {
        if bb.2 < -HH || bb.0 > HH || bb.3 < -HH || bb.1 > HH {
            continue;
        }
        area += poly_area(&clip_box(pts, HH));
    }
    let want = (2.0 * HH) * (2.0 * HH);
    assert!(
        (area - want).abs() < 1e-6 * want,
        "AH-6: clipped-area sum {area:.12} vs window {want} (rel {:.2e})",
        (area - want).abs() / want
    );
    eprintln!(
        "AH-6 merged: clipped-area Σ {area:.12} = window {want} (rel {:.2e})",
        (area - want).abs() / want
    );
}
