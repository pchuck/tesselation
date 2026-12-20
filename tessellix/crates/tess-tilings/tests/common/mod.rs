//! Shared harness helpers for the `tess-tilings` integration binaries.
//!
//! Each integration test binary is its own crate root, so helpers declared in
//! one binary are not visible to another. This module is the idiomatic
//! internal sharing path: files under `tests/common/` are not standalone test
//! binaries; binaries opt in with `mod common; use common::*;`.
//!
//! Behavior is byte-for-byte the union of the helpers previously duplicated
//! across the binaries (same rounding/dedup/FNV/palette choices). Per-file
//! routing helpers (`registry_tiles`, pinned `determinism_byte_and_fnv_pins`,
//! per-card `distinctness_matrix`) stay in their binaries because their
//! constants and pins are test-specific.
#![allow(dead_code)]

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::tiling::{Query, Tile};
use tess_core::Tiling;

/// Worker fan-out for the scoped test-only parallel helpers (all callers
/// historically used 6).
pub const PAR_THREADS: usize = 6;

/// The default CLI export view: 1200×800 at scale 1, rotation 0 →
/// a 30×20 world region centered at the origin.
pub fn region() -> BBox {
    BBox::new(Vec2::new(-15.0, -10.0), Vec2::new(15.0, 10.0))
}

/// A square region `[-half, half]²` centered on the origin.
pub fn region_square(half: f64) -> BBox {
    BBox::new(Vec2::new(-half, -half), Vec2::new(half, half))
}

/// The CLI's 480×480 @ scale-1.0 export region: 20×20 world units centered
/// on the origin (the census's capture size, main.rs `world_h = 20/1.0`).
pub fn region_480() -> BBox {
    region_square(10.0)
}

/// The compact `[-4, 4]²` probe window used by the angle-parameter kits.
pub fn region_small() -> BBox {
    region_square(4.0)
}

/// Fan independent test jobs out on `PAR_THREADS` scoped threads, preserving
/// input order. (Test-only performance helper; the serial fallback keeps a
/// single-item slice on the calling thread.)
pub fn par_map<T: Sync, R: Send, F>(items: &[T], f: F) -> Vec<R>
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
            partials.push(handle.join().expect("test worker panicked"));
        }
    });
    partials.into_iter().flatten().collect()
}

/// A tile's default 480×480 pattern-mode raster mapped through the GUI's
/// 8-entry identity palette to `paint::PALETTE` RGB words (BORDER/GAP/OUTLINE
/// sentinels render as their own colors).
pub fn raster_rgb(tiles: &[Tile], r: &BBox) -> Vec<u32> {
    let palette = [0u8, 1, 2, 3, 4, 5, 6, 7];
    let out = tess_core::raster::raster(tiles, r, 480, 480, tess_core::view::ColorMode::Pattern, &palette);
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

/// Split a 24-bit RGB word into `(r, g, b)`.
pub fn channels(c: u32) -> (u32, u32, u32) {
    ((c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF)
}

/// Fraction of pixels whose channels differ by more than 10.
pub fn diff_fraction(a: &[u32], b: &[u32]) -> f64 {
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

/// Unsigned shoelace area of a polygon.
pub fn shoelace(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() / 2.0
}

/// Signed shoelace area of a polygon (orientation preserved, `a * 0.5`).
pub fn shoelace_signed(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut a = 0.0;
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        a += p.x * q.y - q.x * p.y;
    }
    a * 0.5
}

/// Unsigned polygon area (the same shoelace formula).
pub fn poly_area(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() * 0.5
}

/// Interior angles of a polygon at every vertex, in degrees.
pub fn interior_angles(pts: &[Vec2]) -> Vec<f64> {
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

/// The single interior angle at vertex `i`, in degrees.
pub fn interior_angle(pts: &[Vec2], i: usize) -> f64 {
    let n = pts.len();
    let p = pts[i];
    let a = pts[(i + n - 1) % n] - p;
    let b = pts[(i + 1) % n] - p;
    a.cross(b).abs().atan2(a.dot(b)).to_degrees()
}

/// Interior angles grouped into `(angle, multiplicity)` runs (0.01° match).
pub fn sorted_angle_runs(pts: &[Vec2]) -> Vec<(f64, usize)> {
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

pub fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

pub fn bits_eq(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

/// Quantize to the 1e-6 grid (nearest, half away from zero).
pub fn q6(v: f64) -> i64 {
    (v * 1e6).round() as i64
}

/// Quantize the fractional 1e-6 grid coordinate.
pub fn fr6(v: f64) -> i64 {
    (((v.fract() + 1.0) % 1.0) * 1e6).round() as i64 % 1_000_000
}

/// Default-view (scale 1, rotation 0, 480-square window) tiles of a tiling.
pub fn tiles_of(t: &dyn Tiling) -> Vec<Tile> {
    let mut params = ParamSet::default_for(t.params());
    params.set(tess_tilings::lattice::SCALE_ID, ParamValue::Float(1.0));
    params.set(tess_tilings::lattice::ROTATION_ID, ParamValue::Angle(0.0));
    let r = region_480();
    let res = t.generate(&params, &Query { region: r });
    assert!(res.message.is_none(), "refused: {:?}", res.message);
    res.tiles
}

/// Default-parameter tiles of a registry card over an explicit region.
pub fn tiles_of_id(id: &str, r: BBox) -> Vec<Tile> {
    let reg = tess_tilings::registry();
    let t = reg.get(id).expect("carrier registered");
    let p = ParamSet::default_for(t.params());
    let res = t.generate(&p, &Query { region: r });
    assert!(res.message.is_none(), "{id}: {:?}", res.message);
    res.tiles
}

/// Registry tiles of one card from a caller-owned registry.
pub fn registry_tiles_in(registry: &tess_core::Registry, id: &str) -> Vec<Tile> {
    let tiling = registry.get(id).expect("card registered");
    tiles_of(tiling)
}

/// The tiles of one tiling's default export view over [`region`].
pub fn view_of(id: &str) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    let tiling = registry
        .get(id)
        .unwrap_or_else(|| panic!("{id} registered"));
    let mut params = ParamSet::default_for(tiling.params());
    params.set(tess_tilings::lattice::SCALE_ID, ParamValue::Float(1.0));
    params.set(
        tess_tilings::lattice::ROTATION_ID,
        ParamValue::Angle(0.0),
    );
    let result = tiling.generate(&params, &Query { region: region() });
    assert!(
        result.message.is_none(),
        "{id} refused the default view: {:?}",
        result.message
    );
    result.tiles
}

/// The pane's render through the EXACT CLI plain-export route over `r`:
/// pattern colors, empty walls, no highlights, no overlay/orbits/toggles,
/// no marks/insets.
pub fn render_pattern(tiles: &[Tile], r: &BBox) -> String {
    tess_core::svg::render_svg_with_options(tiles, r, tess_core::view::ColorMode::Pattern, tess_core::svg::RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: tess_core::svg::AperiodicToggles {
            highlight_reflected: false,
            large_tile_outline: false,
        }, marks: None, insets: None, ..Default::default() })
}

/// [`render_pattern`] over the 480-square export view.
pub fn render_plain(tiles: &[Tile]) -> String {
    render_pattern(tiles, &region_480())
}

/// Order- and geometry-sensitive FNV-style digest of a tile list (1e-9
/// quantized vertex coordinates, pinned `tiles_digest` law).
pub fn tiles_digest(tiles: &[Tile]) -> u64 {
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

/// The GUI/TUI preview-window tiles of a tiling (two-pass probe + shrink
/// retry at 4/3 margin).
pub fn preview_tiles(t: &dyn Tiling) -> Vec<Tile> {
    let params = ParamSet::default_for(t.params());
    let probe = t.generate(
        &params,
        &Query {
            region: BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0)),
        },
    );
    let mut window = tess_core::app::preview_window(
        probe.periodic,
        tess_core::app::mean_tile_side(&probe.tiles),
        4.0 / 3.0,
    );
    let mut result = t.generate(
        &params,
        &Query {
            region: window,
        },
    );
    let mut shrink = 0.4;
    while (result.message.is_some() || result.tiles.is_empty()) && shrink > 0.01 {
        let cx = (window.min.x + window.max.x) / 2.0;
        let cy = (window.min.y + window.max.y) / 2.0;
        let hx = (window.max.x - window.min.x) / 2.0 * shrink;
        let hy = (window.max.y - window.min.y) / 2.0 * shrink;
        window = BBox::new(Vec2::new(cx - hx, cy - hy), Vec2::new(cx + hx, cy + hy));
        result = t.generate(
            &params,
            &Query {
                region: window,
            },
        );
        shrink *= 0.4;
    }
    result.tiles
}

/// Dot-joined shape signature string for a polygon.
pub fn sig_key(poly: &tess_core::geometry::Polygon) -> String {
    tess_core::paint::shape_signature(poly)
        .iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(".")
}

/// Endpoint-canonical (order- and direction-independent) wall multiset on the
/// engine's 1e-6 endpoint grid.
pub fn multiset(ws: &[tess_core::strapwork::Wall]) -> std::collections::BTreeMap<((i64, i64), (i64, i64)), usize> {
    let mut m: std::collections::BTreeMap<((i64, i64), (i64, i64)), usize> =
        std::collections::BTreeMap::new();
    for w in ws {
        let ka = ((w.a.x * 1e6).round() as i64, (w.a.y * 1e6).round() as i64);
        let kb = ((w.b.x * 1e6).round() as i64, (w.b.y * 1e6).round() as i64);
        let (a, b) = if ka <= kb { (ka, kb) } else { (kb, ka) };
        *m.entry((a, b)).or_insert(0) += 1;
    }
    m
}

/// 1e-6-grid point key for the medallion wall censuses.
pub fn key(p: Vec2) -> (i64, i64) {
    ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64)
}

/// The uniform substrate edge, measured as in the emitter (max over the
/// 4-gon tile edges).
pub fn substrate_edge(tiles: &[Tile]) -> f64 {
    let mut e = 0.0f64;
    for t in tiles {
        if t.poly.len() == 4 {
            let l = (t.poly.pts[1] - t.poly.pts[0]).length();
            if l > e {
                e = l;
            }
        }
    }
    e
}

/// Is wall `c` covered end-to-end by the collinear walls in `ws`?
pub fn covered(ws: &[tess_core::strapwork::Wall], c: &tess_core::strapwork::Wall) -> bool {
    let d = c.b - c.a;
    let l = d.length();
    if l <= 0.0 {
        return true;
    }
    let u = d / l;
    let mut spans: Vec<(f64, f64)> = Vec::new();
    for w in ws {
        let wa = w.a - c.a;
        let wb = w.b - c.a;
        if wa.cross(u).abs() > 1e-9 || wb.cross(u).abs() > 1e-9 {
            continue;
        }
        let (mut s0, mut s1) = (wa.dot(u), wb.dot(u));
        if s0 > s1 {
            std::mem::swap(&mut s0, &mut s1);
        }
        let (a, b) = (s0.max(0.0), s1.min(l));
        if b > a {
            spans.push((a, b));
        }
    }
    spans.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut pos = 0.0f64;
    for (a, b) in spans {
        if a > pos + 1e-9 {
            return false;
        }
        if b > pos {
            pos = b;
        }
    }
    (pos - l).abs() < 1e-7
}

/// Point-in-polygon (ray casting, half-open edge rule).
pub fn in_poly(pts: &[Vec2], p: Vec2) -> bool {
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

/// Clip a polygon to the axis-aligned box `|x|, |y| <= h`.
pub fn clip_box(pts: &[Vec2], h: f64) -> Vec<Vec2> {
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

/// Minimum interior (apex) angle over a polygon's vertices, in degrees
/// (law-of-cosines form shared by the hex-field kits).
pub fn min_interior_angle(pts: &[Vec2]) -> f64 {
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

/// The wave-2 absorbed-register routes shared by the hex-field kits: a
/// removed register id resolves to its retained carrier card at the pinned
/// angle overrides.
#[cfg(feature = "islamic")]
pub fn wave2_route(id: &str) -> Option<(&'static str, Vec<(&'static tess_core::ParamId, f64)>)> {
    use tess_tilings::families::islamic::ah_param::{
        THETA_K_A_ID, THETA_K_B_ID, THETA_K_C_ID,
    };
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

/// Tiles of the kit-internal uniform baseline card at `theta_k` over the
/// 480-square export view (caller supplies its card module's baseline
/// constructor).
#[cfg(feature = "islamic")]
pub fn baseline_tiles(
    uniform_baseline: fn(f64) -> tess_tilings::lattice::LatticeTiling,
    theta_k: f64,
) -> Vec<Tile> {
    let baseline = uniform_baseline(theta_k);
    let mut params = ParamSet::default_for(baseline.params());
    params.set(tess_tilings::lattice::SCALE_ID, ParamValue::Float(1.0));
    params.set(tess_tilings::lattice::ROTATION_ID, ParamValue::Angle(0.0));
    let r = region_480();
    let res = baseline.generate(&params, &Query { region: r });
    assert!(
        res.message.is_none(),
        "uniform baseline (θK={theta_k}°) generation refused: {:?}",
        res.message
    );
    res.tiles
}
