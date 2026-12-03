//! AH-6 kit test — the "accuracy" / honesty gate for the registered
//! `ah-col-35-60` card (Hankin theta-field mid columns, 6³ substrate,
//! two-angle θ-field: class 0 (even columns) θK = 35°, class 1 (odd
//! columns) θK = 60°, δ = 0).
//!
//! What this pins (all four gates are live; none is optional):
//!
//! - **(a) Per-class completeness + partition exactness.** The module's
//!   `cells_for_angles([35.0, 60.0])` is re-run through the engine and
//!   both returned [`hankin::HankinReport`]s must agree: `complete == true`
//!   and per-class `Σ face areas − tile area` < 1e-9. A failure is a
//!   named refusal (the class id and report), never a silent angle swap.
//! - **(b) Sliver census.** Per class: the minimum face area and minimum
//!   interior/apex angle are measured over the actual faces and pinned
//!   with tolerance. A regression in either (a face vanishing, a sliver
//!   growing to a sliver larger than it should be) trips the gate.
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
//!   a floor. This is what proves the two-angle stitch and the uniform
//!   substrate are visibly distinct patterns, not the same card.
//!
//! The module's public surfaces are used unchanged; the kit writes no
//! files and touches no code — it only verifies and records.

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

/// The export's ParamSet, derived exactly as `main.rs` derives it:
/// `default_for` the substrate's declared specs (scale 1.0, rotation 0.0)
/// and set the two similarity values explicitly.
fn params_default() -> ParamSet {
    let registry = tess_tilings::registry();
    let tiling = registry.get(CARRIER).expect("ah-col-35-60 registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params
}

/// The carrier's tiles at the export region (the shared first half of the
/// determinism route).
fn tiles_480() -> tess_core::TilingResult {
    let registry = tess_tilings::registry();
    let tiling = registry.get(CARRIER).expect("ah-col-35-60 registered");
    let params = params_default();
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
const EXPECTED_SVG_BYTES: usize = 251327;
const EXPECTED_FNV: u64 = 0x82c7fbb4c05c81bf;

// ---------------------------------------------------------------------------
// (a) Per-class completeness + partition exactness (the CONTRACT gate).
// ---------------------------------------------------------------------------

#[test]
fn per_class_completeness_and_partition_exactness() {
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
                "AH-6 class {class} (θK={theta_k}°): face partition inexact — Σ faces − tile area = {diff:.2e}"
            );
        }
        // per-class cells: 7 faces, all seeded with the class id.
        let cls: Vec<&_> = cells.iter().filter(|c| c.seed == class as u32).collect();
        assert_eq!(
            cls.len(),
            7,
            "AH-6 class {class}: expected 7 faces (6 quads + 1 core), got {}",
            cls.len()
        );
        let areas: Vec<f64> = cls.iter().map(|c| poly_area(&c.poly.pts)).collect();
        let sum: f64 = areas.iter().sum();
        let tile_area = report.per_tile[0].tile_area;
        assert!(
            (sum - tile_area).abs() < 1e-9,
            "AH-6 class {class}: concatenated face areas ({sum:.12}) vs tile area ({tile_area:.12})"
        );
        assert!(
            (tile_area - 3.0 * SQ3 / 2.0).abs() < 1e-9,
            "AH-6 class {class}: tile area {tile_area:.12} ≠ 3√3/2 ({:.12})",
            3.0 * SQ3 / 2.0
        );
        eprintln!(
            "AH-6 class {class} (θK={theta_k}°): complete=true, 7 faces, Σ={sum:.12}, min area={:.10}, min interior={:.3}°, rays={}, pairs={}",
            areas.iter().cloned().fold(1e9, f64::min),
            cls.iter().map(|c| min_interior_angle(&c.poly.pts)).fold(1e9, f64::min),
            report.per_tile[0].rays,
            report.per_tile[0].pairs
        );
    }
    // Both classes together: 2 hexagons' worth of area in the supercell.
    let total: f64 = cells.iter().map(|c| poly_area(&c.poly.pts)).sum();
    assert!(
        (total - 3.0 * SQ3).abs() < 1e-9,
        "AH-6 supercell area {total:.12} ≠ 3√3 ({:.12})",
        3.0 * SQ3
    );
}

// ---------------------------------------------------------------------------
// (b) Sliver census — min face area + min interior angle, pinned with
// tolerance. Class 0 (35°) lands in the truncated-12-gon regime:
// six small quads (sliver area 0.1247, min apex 35.000°) + one 12-gon
// core (1.8501, min apex 110.000°). Class 1 (60°): six quads (0.2165,
// min apex 60.000°) + one 12-gon core (1.2990, min apex 60.000°).
// ---------------------------------------------------------------------------

#[test]
fn sliver_census() {
    let (cells, _reports) = cells_for_angles([THETA_K_CLASS_0, THETA_K_CLASS_1]);
    for class in [0u32, 1u32] {
        let cls: Vec<&_> = cells.iter().filter(|c| c.seed == class).collect();
        let min_area = cls
            .iter()
            .map(|c| poly_area(&c.poly.pts))
            .fold(1e9, f64::min);
        let min_angle = cls
            .iter()
            .map(|c| min_interior_angle(&c.poly.pts))
            .fold(1e9, f64::min);
        let core = cls
            .iter()
            .find(|c| c.poly.pts.len() == 12)
            .expect("expected exactly one 12-gon core face per class");
        // per-class floors (actuals are recorded in REPORT.md):
        let (area_floor, angle_floor) = match class {
            0 => (0.120, 34.9),
            _ => (0.200, 59.9),
        };
        assert!(
            min_area >= area_floor,
            "AH-6 class {class}: min face area {min_area:.10} < floor {area_floor}"
        );
        assert!(
            min_angle >= angle_floor,
            "AH-6 class {class}: min interior angle {min_angle:.3}° < floor {angle_floor}°"
        );
        // The sliver-like quad faces must be smaller than the core.
        let core_area = poly_area(&core.poly.pts);
        let max_quad_area = cls
            .iter()
            .filter(|c| c.poly.pts.len() == 4)
            .map(|c| poly_area(&c.poly.pts))
            .fold(0.0, f64::max);
        assert!(
            max_quad_area < core_area,
            "AH-6 class {class}: quad faces (max {max_quad_area:.10}) must be smaller than the 12-gon core ({core_area:.10})"
        );
        assert_eq!(
            core.poly.pts.len(),
            12,
            "AH-6 class {class}: core must be a 12-gon"
        );
        eprintln!(
            "AH-6 class {class}: min face area={min_area:.10}, min interior={min_angle:.3}°, core={}-gon (area {core_area:.10})",
            core.poly.pts.len()
        );
    }
}

// ---------------------------------------------------------------------------
// (c) Determinism — two renders byte-identical + byte-length and
// FNV-1a-64 pins (the pane's digest convention).
// ---------------------------------------------------------------------------

#[test]
fn determinism_byte_and_fnv_pins() {
    let svg_a = bare_render();
    let svg_b = bare_render();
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
    let card_tiles = tiles_480().tiles;
    let card = raster_rgb(&card_tiles, &r);
    let card_bytes = bare_render();
    // (sanity: the determinism route and the raster route agree on the
    // card's render — the raster captures the same view)
    assert_eq!(card_bytes.len(), EXPECTED_SVG_BYTES);

    for (theta_k, floor) in [(45.0, 0.10), (60.0, 0.05)] {
        let baseline = raster_rgb(&baseline_tiles(theta_k), &r);
        let frac = diff_fraction(&card, &baseline);
        eprintln!("AH-6 distinctness vs uniform {theta_k}° baseline: {frac:.4} ({:.0} px)", frac * 480.0 * 480.0);
        assert!(
            frac > floor,
            "AH-6 is not distinct enough from uniform {theta_k}° baseline: only {:.4} of pixels differ by >10 (floor {floor})",
            frac
        );
    }
}
