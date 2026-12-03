//! AH-5 — "Extreme columns": `ah-col-20-80` (Hankin theta-field).
//!
//! Pins (banked at 480×480 in `.scratch/pane-rebuild/ah5-col-20-80/`, uptimes
//! recorded in `.scratch/pane-rebuild/ah5-col-20-80/REPORT.md`):
//!
//! * (a) per-class completeness: both class reports fully pair — 12 rays,
//!   6 pairs, 7 faces, 7 cells, at class θe = 70.0° (class 0, θK = 20°) and
//!   θe = 10.0° (class 1, θK = 80°);
//! * (b) partition exactness per class: |Σ faces − tile area| < 1e-9;
//! * (c) sliver census: min face area and min interior angle across all
//!   faces — class 0 min area 7.519187e-2 / min angle 20.0°; class 1 min
//!   area 3.317070e-1 / min angle 20.0°; no sliver flags at either angle
//!   (thresholds area < 1e-3, angle < 2° — the 280° reflex notches are large
//!   reflexes, not slivers);
//! * (d) determinism: two in-process renders through the exact CLI export
//!   route are byte-identical, and both match the banked CLI export
//!   (251,327 B, FNV-1a-64 0xa49a3e6064dd93f3, md5
//!   a264b3bb394b5db8c0c0ce6d76071f20; the CLI's own two runs agree
//!   byte-for-byte);
//! * (e) distinctness: a 480×480 raster of the card differs from both
//!   kit-internal uniform baselines (both classes at the same angle — 45°
//!   and 60°, NOT registered cards; the CLI refuses unregistered tilings, so
//!   the baselines are constructed in-process through the same stitch
//!   architecture) — measured fractions recorded in the REPORT.
//!
//! Everything is computed in-process — no image reads (the harness's
//! file-based-evidence rule). The raster route mirrors the GUI preview's
//! Pattern mode (`paint::PALETTE`, identity palette, BORDER/GAP sentinels).

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::paint::{rgb, BACKGROUND, BORDER as BORDER_COLOR, PALETTE};
use tess_core::raster::{raster, BORDER, GAP};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::tiling::{Query, Tiling};
use tess_core::view::ColorMode;
use tess_core::TilingCategory;
use tess_core::svg::{
    render_svg_with_walls_orbits_aperiodic_marks_insets, AperiodicToggles,
};
use tess_tilings::families::islamic::hankin_hex_field_ah5 as card;
use tess_tilings::lattice::{
    similarity_map, LatticeTiling, SeedPattern, SIMILARITY_PARAMS, ROTATION_ID, SCALE_ID,
};
use tess_tilings::hankin::{build_cells, HankinReport};

/// The registered card id (the pane's target).
const ID: &str = "ah-col-20-80";

/// The banked 480×480 CLI export pins (two CLI runs agree byte-for-byte).
const BANKED_BYTES: usize = 251_327;
const BANKED_FNV: u64 = 0xa49a3e6064dd93f3;
const BANKED_MD5: &str = "a264b3bb394b5db8c0c0ce6d76071f20";

/// The banked class θe values (the card bakes 90 − θK; θK = 20° / 80°).
const CLASS_0_THETA_E: f64 = 70.0;
const CLASS_1_THETA_E: f64 = 10.0;

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

/// The CLI's 480×480 export region: 20×20 world units centered on the origin
/// (scale 1.0 — `width:height = 1:1` ⇒ world_h = world_w).
fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

/// The CLI's ParamSet derivation, exactly as `main.rs`'s `export` derives it:
/// `default_for` the tiling's declared specs, explicit scale 1.0 and rotation
/// 0.0 (the flags absent ⇒ these defaults, which are exactly the declared ones).
fn params_default() -> ParamSet {
    let registry = tess_tilings::registry();
    let tiling = registry.get(ID).expect("ah-col-20-80 registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params
}

fn shoelace(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut a = 0.0;
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() * 0.5
}

fn interior_angles(pts: &[Vec2]) -> Vec<f64> {
    let n = pts.len();
    let mut out = Vec::new();
    for i in 0..n {
        let p = pts[i];
        let prev = pts[(i + n - 1) % n];
        let next = pts[(i + 1) % n];
        let din = p - prev;
        let dout = next - p;
        let ld = din.length();
        let lo = dout.length();
        if ld < 1e-15 || lo < 1e-15 {
            continue;
        }
        let din = din / ld;
        let dout = dout / lo;
        let cross = din.x * dout.y - din.y * dout.x;
        let dot = din.x * dout.x + din.y * dout.y;
        let mut ang = cross.atan2(-dot).to_degrees();
        if ang < 0.0 {
            ang += 360.0;
        }
        out.push(ang);
    }
    out
}

/// Both per-class builds, exactly as the card bakes them: the two shifted
/// unit hexagons, δ = 0.
fn per_class() -> (
    Vec<tess_tilings::lattice::Cell>,
    HankinReport,
    Vec<tess_tilings::lattice::Cell>,
    HankinReport,
) {
    let tiles = card::tiles();
    let (c0, r0) = build_cells(&[tiles[0]], CLASS_0_THETA_E, 0.0);
    let (c1, r1) = build_cells(&[tiles[1]], CLASS_1_THETA_E, 0.0);
    (c0, r0, c1, r1)
}

// ---------------------------------------------------------------------------
// (a) per-class completeness
// ---------------------------------------------------------------------------

#[test]
fn a_per_class_completeness() {
    let (c0, r0, c1, r1) = per_class();

    assert!(r0.complete, "class 0 pairing incomplete (θe = 70°)");
    assert!(r1.complete, "class 1 pairing incomplete (θe = 10°)");
    assert_eq!(r0.per_tile.len(), 1, "class 0: one tile");
    assert_eq!(r1.per_tile.len(), 1, "class 1: one tile");
    assert!(r0.per_tile[0].complete, "class 0: tile incomplete");
    assert!(r1.per_tile[0].complete, "class 1: tile incomplete");
    assert_eq!(r0.per_tile[0].rays, 12, "class 0: 12 rays");
    assert_eq!(r1.per_tile[0].rays, 12, "class 1: 12 rays");
    assert_eq!(r0.per_tile[0].pairs, 6, "class 0: 6 pairs");
    assert_eq!(r1.per_tile[0].pairs, 6, "class 1: 6 pairs");
    assert_eq!(r0.per_tile[0].faces, 7, "class 0: 7 faces");
    assert_eq!(r1.per_tile[0].faces, 7, "class 1: 7 faces");
    assert_eq!(c0.len(), 7, "class 0: 7 cells");
    assert_eq!(c1.len(), 7, "class 1: 7 cells");
}

// ---------------------------------------------------------------------------
// (b) partition exactness per class
// ---------------------------------------------------------------------------

#[test]
fn b_partition_exactness() {
    let (_c0, r0, _c1, r1) = per_class();
    for (label, rep) in [("class 0", &r0), ("class 1", &r1)] {
        for t in &rep.per_tile {
            assert!(
                (t.area_sum - t.tile_area).abs() < 1e-9,
                "{label}: partition inexact — |{:.15} - {:.15}| = {:.3e}",
                t.area_sum,
                t.tile_area,
                (t.area_sum - t.tile_area).abs()
            );
        }
    }
}

// ---------------------------------------------------------------------------
// (c) sliver census
// ---------------------------------------------------------------------------

#[test]
fn c_sliver_census() {
    let (c0, _r0, c1, _r1) = per_class();

    fn min_area_angle(cells: &[tess_tilings::lattice::Cell], label: &str) -> (f64, f64) {
        let mut min_area = f64::MAX;
        let mut min_ang = f64::MAX;
        for cell in cells {
            let poly = &cell.poly.pts;
            let area = shoelace(poly);
            assert!(area > 0.0, "{label}: degenerate face (area {area})");
            for &ang in &interior_angles(poly) {
                if ang > 0.0 {
                    min_ang = min_ang.min(ang);
                }
            }
            min_area = min_area.min(area);
        }
        (min_area, min_ang)
    }

    let (m0, a0) = min_area_angle(&c0, "class 0");
    let (m1, a1) = min_area_angle(&c1, "class 1");
    eprintln!(
        "ah-col-20-80 sliver census — class 0: min_area {m0:.9} min_angle {a0:.6}°; class 1: min_area {m1:.9} min_angle {a1:.6}°"
    );

    // No sliver flags at either angle (large reflexes are not slivers).
    assert!(m0 > 1e-3, "class 0 has a sliver face (min area {m0})");
    assert!(m1 > 1e-3, "class 1 has a sliver face (min area {m1})");
    assert!(
        a0 > 2.0 && a1 > 2.0,
        "sliver angle — class 0 min {a0:.6}°, class 1 min {a1:.6}°"
    );
    // Pins (measured, with 1e-3 slack): no regression below the banked census.
    assert!(
        (m0 - 0.075192).abs() < 1e-3,
        "class 0 min area drifted: {m0}"
    );
    assert!(
        (m1 - 0.331707).abs() < 1e-3,
        "class 1 min area drifted: {m1}"
    );
}

// ---------------------------------------------------------------------------
// (d) determinism — two CLI-route renders byte-identical, pinned
// ---------------------------------------------------------------------------

/// The registered card through the exact CLI export route (no strapwork,
/// no decoration, no overlays, no marks, no insets, no highlights — the
/// shipped default render).
fn cli_render() -> String {
    let registry = tess_tilings::registry();
    let tiling = registry.get(ID).expect("ah-col-20-80 registered");
    let params = params_default();
    let region = region_480();
    let result = tiling.generate(&params, &Query { region });
    assert!(
        result.message.is_none(),
        "export generation refused: {:?}",
        result.message
    );
    render_svg_with_walls_orbits_aperiodic_marks_insets(
        &result.tiles,
        &region,
        ColorMode::Pattern,
        &[],
        false,
        false,
        None,
        None,
        AperiodicToggles::default(),
        None,
        None,
    )
}

fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(0x00000100000001b3);
    }
    h
}

/// Hand-rolled MD5 (no crate in the workspace; RFC 1321 §3.4). Self-checked
/// against RFC 1321's known answers below before the pin is trusted.
fn md5_hex(data: &[u8]) -> String {
    fn k(i: usize) -> u32 {
        (f64::sin((i + 1) as f64).abs() * 4_294_967_296.0) as u32
    }
    fn s(i: usize) -> u32 {
        match i {
            0..=15 => [7, 12, 17, 22][i % 4],
            16..=31 => [5, 9, 14, 20][i % 4],
            32..=47 => [4, 11, 16, 23][i % 4],
            _ => [6, 10, 15, 21][i % 4],
        }
    }
    fn rotl(x: u32, n: u32) -> u32 {
        (x << n) | (x >> (32 - n))
    }
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());

    let mut h: [u32; 4] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];
    for chunk in msg.chunks_exact(64) {
        let mut x = [0u32; 16];
        for (i, w) in chunk.chunks_exact(4).enumerate() {
            x[i] = u32::from_le_bytes([w[0], w[1], w[2], w[3]]);
        }
        let mut regs = h;
        for j in 0..64 {
            let idx = [(0, 1, 2, 3), (3, 0, 1, 2), (2, 3, 0, 1), (1, 2, 3, 0)][j % 4];
            let a_old = regs[idx.0];
            let b_old = regs[idx.1];
            let c_old = regs[idx.2];
            let d_old = regs[idx.3];
            let (f, g) = match j {
                0..=15 => (
                    (b_old & c_old) | (!b_old & d_old),
                    j,
                ),
                16..=31 => (
                    (b_old & d_old) | (c_old & !d_old),
                    (5 * j + 1) % 16,
                ),
                32..=47 => (b_old ^ c_old ^ d_old, (3 * j + 5) % 16),
                _ => (c_old ^ (b_old | !d_old), (7 * j) % 16),
            };
            // RFC 1321: a = b + ((a + f(b,c,d) + X[g] + T[j]) <<< s), where
            // (a,b,c,d) is cycling through register positions.
            regs[idx.0] = b_old.wrapping_add(rotl(
                a_old.wrapping_add(f).wrapping_add(x[g]).wrapping_add(k(j)),
                s(j),
            ));
        }
        for i in 0..4 {
            h[i] = h[i].wrapping_add(regs[i]);
        }
    }
    let mut out = [0u8; 16];
    for (i, w) in h.iter().enumerate() {
        out[i * 4..(i + 1) * 4].copy_from_slice(&w.to_le_bytes());
    }
    out.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn d_determinism_re_export_pin() {
    // Self-check the hand-rolled MD5 before trusting the pin.
    assert_eq!(
        md5_hex(b""),
        "d41d8cd98f00b204e9800998ecf8427e",
        "md5 self-check: empty"
    );
    assert_eq!(
        md5_hex(b"abc"),
        "900150983cd24fb0d6963f7d28e17f72",
        "md5 self-check: abc"
    );

    let a = cli_render();
    let b = cli_render();
    assert_eq!(a, b, "two in-process CLI-route renders must be byte-identical");
    assert_eq!(
        a.len(),
        BANKED_BYTES,
        "the rendered byte length drifted from the banked CLI export"
    );
    assert_eq!(
        fnv1a64(a.as_bytes()),
        BANKED_FNV,
        "the rendered bytes drifted from the banked CLI export's FNV-1a-64"
    );
    assert_eq!(
        md5_hex(a.as_bytes()),
        BANKED_MD5,
        "the rendered bytes drifted from the banked CLI export's md5"
    );
}

// ---------------------------------------------------------------------------
// (e) distinctness vs the kit-internal uniform baselines (45° / 60°)
// ---------------------------------------------------------------------------

/// The kit-internal uniform baseline construction: the same stitch
/// architecture, both classes at the same angle (45° → θe = 45.0; 60° →
/// θe = 30.0). NOT a registered card — constructed in-process for the
/// distinctness gate only (the CLI refuses unregistered tilings).
fn uniform_baseline(theta_e: f64, id: &'static str) -> LatticeTiling {
    let tiles = card::tiles();
    let (mut c0, r0) = build_cells(&[tiles[0]], theta_e, 0.0);
    let (mut c1, r1) = build_cells(&[tiles[1]], theta_e, 0.0);
    assert!(
        r0.complete && r1.complete,
        "uniform baseline (θe = {theta_e}) pairing incomplete"
    );
    for cell in c0.iter_mut() {
        cell.seed = 0;
    }
    for cell in c1.iter_mut() {
        cell.seed = 1;
    }
    let mut cells = c0;
    cells.append(&mut c1);
    LatticeTiling {
        id,
        name: "kit-internal uniform baseline",
        description: "uniform-angle twin of ah-col-20-80 (both classes at the same θe), for the distinctness gate",
        lattice: [
            Vec2::new(3.0, 1.7320508075688772),
            Vec2::new(0.0, 1.7320508075688772),
        ],
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P2,
        lattice_kind: LatticeKind::Rectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The 480×480 raster of the given tiling through the GUI preview's Pattern-mode
/// route (identity palette, BORDER/GAP sentinels), mapped to RGB pixels.
fn raster_pixels(tiling: &LatticeTiling) -> Vec<[u8; 3]> {
    let params = params_default();
    let region = region_480();
    let result = tiling.generate(&params, &Query { region });
    assert!(
        result.message.is_none(),
        "raster generation refused: {:?}",
        result.message
    );
    let identity: Vec<u8> = (0..PALETTE.len() as u8).collect();
    let r = raster(&result.tiles, &region, 480, 480, ColorMode::Pattern, &identity);
    let (br, bgr, bb) = rgb(BORDER_COLOR);
    let (ar, ag, ab) = rgb(BACKGROUND);
    let mut pixels = Vec::with_capacity(480 * 480);
    for y in 0..480 {
        for x in 0..480 {
            let idx = r.at(x, y);
            let p = match idx {
                BORDER => [br, bgr, bb],
                GAP => [ar, ag, ab],
                i => {
                    let (pr, pg, pb) = rgb(PALETTE[i as usize]);
                    [pr, pg, pb]
                }
            };
            pixels.push(p);
        }
    }
    pixels
}

/// Fraction of 480×480 pixels where any channel differs by more than 10
/// between the two renders.
fn any_channel_frac(a: &[[u8; 3]], b: &[[u8; 3]]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut n = 0usize;
    for (x, y) in a.iter().zip(b.iter()) {
        if (x[0] as i16 - y[0] as i16).abs() > 10
            || (x[1] as i16 - y[1] as i16).abs() > 10
            || (x[2] as i16 - y[2] as i16).abs() > 10
        {
            n += 1;
        }
    }
    n as f64 / a.len() as f64
}

#[test]
fn e_distinctness_vs_uniform_baselines() {
    let card_pixels = raster_pixels(&card::hankin_hex_field_ah5());
    let b45 = uniform_baseline(45.0, "ah-uniform-45");
    let b60 = uniform_baseline(30.0, "ah-uniform-60");
    let p45 = raster_pixels(&b45);
    let p60 = raster_pixels(&b60);

    let f45 = any_channel_frac(&card_pixels, &p45);
    let f60 = any_channel_frac(&card_pixels, &p60);
    eprintln!("ah-col-20-80 distinctness vs ah-uniform-45 (both 45°): {f45:.6}");
    eprintln!("ah-col-20-80 distinctness vs ah-uniform-60 (both 60°): {f60:.6}");

    // Measured floors with slack: the card is a clearly different picture
    // from both uniform baselines.
    assert!(f45 > 0.15, "too close to the uniform-45° baseline: {f45}");
    assert!(f60 > 0.15, "too close to the uniform-60° baseline: {f60}");
}
