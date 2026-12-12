//! FINDINGS F6 / UI-2: the pattern-mode gray-collapse two-tone fallback.
//!
//! Focus: [`tess_core::paint::PatternGuard`] — the render-level rule that
//! repaints an *exactly* all-slot-0 `Pattern` render two-tone (PALETTE slot
//! 0 light gray ↔ slot 1 blue) instead of a near-white slab. Four duties,
//! one per test group:
//!
//! * **The 18 collapsed cards render two-tone** at the standard 240×120
//!   pattern-mode view (world 40×20 at the origin — the export default):
//!   the guard fires, the only two fills emitted are the two tones, the
//!   blue share sits inside the required 35%–65% band (measured spread at
//!   this view: 47.1%–53.4%), and the per-card blue counts match the
//!   captured pins exactly; the same cards rasterize two-tone as well
//!   (the M192 raster/paint sync extended to the fallback).
//! * **The non-collapsed controls are untouched**: multi-class renders —
//!   and the hued single-class cards tagged to a nonzero family slot
//!   (`square`) — never fire the guard, and their `render_svg_with_options` output is
//!   BYTE-IDENTICAL to the pristine pre-fix render (pins captured from the
//!   unmodified tree by `git stash` at this job, byte length + FNV-1a 64).
//! * **The discriminator is view-stable**: for four collapsed cards, two
//!   overlapping viewports re-emit the interior tiles with the same
//!   two-tone classification, matched by geometry (quantized centroid +
//!   vertex signature), never by emission order.
//! * **Determinism**: rendering the same card twice yields identical bytes.
use std::collections::HashMap;
use tess_core::geometry::{BBox, Vec2};
use tess_core::params::ParamSet;
use tess_core::paint::{pattern_class, rgb, tile_rgb, two_tone_slot, PatternGuard, PALETTE};
use tess_core::previews::fnv1a64;
use tess_core::raster::{self, BORDER, GAP};
use tess_core::svg::render_svg_with_options;
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;

/// The export-default 240×120 view: ~20 world units tall, 2:1 wide, at the
/// origin (`world_h = 20 / scale`, `scale = 1`).
fn view_a() -> BBox {
    BBox::new(Vec2::new(-20.0, -10.0), Vec2::new(20.0, 10.0))
}

/// The same window panned by (+3, +2) — heavily overlapping `view_a`, the
/// tiles along the shared interior must carry the same two-tone class.
fn view_b() -> BBox {
    BBox::new(Vec2::new(-17.0, -8.0), Vec2::new(23.0, 12.0))
}

fn tiles_for(id: &str, region: BBox) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    let t = registry.get(id).expect("tiling exists");
    let params = ParamSet::default_for(t.params());
    let result = t.generate(&params, &Query { region });
    assert!(!result.tiles.is_empty(), "{id} produced tiles");
    result.tiles
}

/// (id, tile count, blue-tile count) for the 18 cards that collapsed onto
/// PALETTE slot 0 at `view_a` before the fix: 16 single-aspect IH classes,
/// plus `ih1-p1-hexagon` and `pentagon-1` (the census of FINDINGS F6). The
/// blue counts are the captured post-fix census at this exact view.
const COLLAPSED: [(&str, usize, usize); 18] = [
    ("ih1-p1-hexagon", 713, 363),
    ("ih8-p2-hexagon", 1032, 520),
    ("ih10-p3-hexagon", 363, 189),
    ("ih11-p6-hexagon", 363, 189),
    ("ih12-cm-hexagon", 1032, 551),
    ("ih14-cm-hexagon", 1032, 503),
    ("ih17-cmm-hexagon", 1032, 520),
    ("ih18-p31m-hexagon", 363, 189),
    ("ih20-p6m-hexagon", 363, 189),
    ("ih41-p1-quadrilateral", 924, 490),
    ("ih57-p2-quadrilateral", 924, 480),
    ("ih62-p4-quadrilateral", 924, 480),
    ("ih64-pm-quadrilateral", 924, 468),
    ("ih68-cm-quadrilateral", 1785, 917),
    ("ih72-pmm-quadrilateral", 924, 480),
    ("ih74-cmm-quadrilateral", 1785, 895),
    ("ih76-p4m-quadrilateral", 924, 480),
    ("pentagon-1", 189, 89),
];

/// (id, tile count, svg byte length, FNV-1a 64 of the bytes) for seven
/// controls at `view_a` — six multi-class renders plus the hued
/// single-slot `square`. The pins were captured from the PRISTINE pre-fix
/// tree (`git stash` of the fix, `render_svg` at this exact view) —
/// asserting them post-fix proves the fallback leaves these renders
/// byte-for-byte unchanged.
const CONTROLS: [(&str, usize, usize, u64); 7] = [
    ("ih2-pg-hexagon", 1032, 824075, 0x52d0cbcc7f162242),
    ("ih45-cm-quadrilateral", 924, 334995, 0xdbb749cf66a449ca),
    ("pentagon-2", 479, 98650, 0xea735b65da4f232c),
    ("pentagon-7", 1624, 333344, 0xaf9356255b4bc437),
    ("ih5-pgg-hexagon", 1032, 888551, 0xa9439bd3d47ff51a),
    ("cairo-pentagonal", 945, 194637, 0x7194c55b40d587c0),
    ("square", 924, 162189, 0x838479392c21808e),
];

/// `rgb(r,g,b)` of PALETTE slot `i`, the exact fill value pass 1 of
/// `svg::svg_body_aperiodic` paints tile paths with.
fn fill_val(i: usize) -> String {
    let (r, g, b) = rgb(PALETTE[i]);
    format!("rgb({r},{g},{b})")
}

/// Every `(vertex list, fill)` of the rgb-filled tile paths of a render, in
/// emission order. Numbers are pulled out of the path `d` (the M/L "x y"
/// pairs); a possible closing vertex contributes zero area and is harmless.
fn svg_fills(svg: &str) -> Vec<(Vec<(f64, f64)>, String)> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(i) = rest.find("<path d=\"") {
        rest = &rest[i + "<path d=\"".len()..];
        let j = rest.find('"').expect("closing quote of d");
        let d = &rest[..j];
        rest = &rest[j + 1..];
        // Pass 1 emits `<path d="…" fill="rgb(…)"/>`; pass 2/3 outline
        // paths carry no fill attribute of their own — skip those.
        if !rest.starts_with(" fill=\"rgb(") {
            continue;
        }
        rest = &rest[" fill=\"".len()..];
        let e = rest.find('"').expect("closing quote of fill");
        let fill = rest[..e].to_string();
        let mut nums = Vec::new();
        for tok in
            d.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == '+' || c == 'e' || c == 'E'))
        {
            if !tok.is_empty() {
                nums.push(tok.parse::<f64>().unwrap_or(f64::NAN));
            }
        }
        let pts: Vec<(f64, f64)> = nums.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0], c[1])).collect();
        assert!(pts.len() >= 3, "tile path with <3 vertices: {d}");
        out.push((pts, fill));
    }
    out
}

/// Signed-area centroid (vertex mean on a degenerate ring) — the same law
/// `paint::two_tone_slot` reads, so the view-stability match below compares
/// tiles in exactly the space the discriminator hashes.
fn centroid(pts: &[(f64, f64)]) -> (f64, f64) {
    let n = pts.len();
    let (mut a2, mut sx, mut sy) = (0.0f64, 0.0f64, 0.0f64);
    for i in 0..n {
        let (x, y) = pts[i];
        let (qx, qy) = pts[(i + 1) % n];
        let cr = x * qy - y * qx;
        a2 += cr;
        sx += (x + qx) * cr;
        sy += (y + qy) * cr;
    }
    if a2.abs() < 1e-12 {
        return (
            pts.iter().map(|p| p.0).sum::<f64>() / n as f64,
            pts.iter().map(|p| p.1).sum::<f64>() / n as f64,
        );
    }
    (sx / (3.0 * a2), sy / (3.0 * a2))
}

/// Geometry identity across viewports: centroid + vertex count + vertex
/// signature, all quantized at 1e-4 world units (the emitted `d` rounds at
/// 1e-4, so equal world geometry yields equal keys).
fn tile_key(pts: &[(f64, f64)]) -> (i64, i64, usize, Vec<(i64, i64)>) {
    let (cx, cy) = centroid(pts);
    let q = |v: f64| (v * 1e4).round() as i64;
    let mut shape: Vec<(i64, i64)> = pts.iter().map(|(x, y)| (q(x - cx), q(y - cy))).collect();
    shape.sort();
    (q(cx), q(cy), pts.len(), shape)
}

#[test]
fn collapsed_cards_render_two_tone() {
    // The defect fixed: every collapsed card now paints exactly the two
    // tones, from the guard firing, with the blue share inside the band.
    let gray = fill_val(0);
    let blue = fill_val(1);
    let region = view_a();
    for &(id, want_tiles, want_blue) in &COLLAPSED {
        let tiles = tiles_for(id, region);
        assert_eq!(tiles.len(), want_tiles, "{id}: tile count drifted");
        // The guard fires exactly on the collapse condition: every tile's
        // own pattern class is slot 0 (that is what made the slab).
        assert!(
            tiles.iter().all(|t| pattern_class(t) == 0),
            "{id}: pre-condition — every tile should select slot 0"
        );
        let guard = PatternGuard::detect(ColorMode::Pattern, &tiles);
        assert!(guard.active(), "{id}: the collapse guard must fire");

        let svg = render_svg_with_options(&tiles, &region, ColorMode::Pattern, tess_core::svg::RenderOptions::default());
        let fills = svg_fills(&svg);
        assert_eq!(fills.len(), want_tiles, "{id}: one rgb fill per tile");
        let n_blue = fills.iter().filter(|(_, f)| *f == blue).count();
        let n_gray = fills.iter().filter(|(_, f)| *f == gray).count();
        assert_eq!(n_gray + n_blue, fills.len(), "{id}: only the two tones may be painted");
        assert_eq!(n_blue, want_blue, "{id}: blue tile count drifted");
        assert!(n_blue > 0 && n_gray > 0, "{id}: both tones must appear");
        // The required balance band.
        let frac = n_blue as f64 / fills.len() as f64;
        assert!((0.35..=0.65).contains(&frac), "{id}: blue share {frac:.4} outside 35–65%");
        // The painted color is the tile's own two-tone class (slot 0 → the
        // collapsed gray, slot 1 → blue), independent of emission order.
        for (t, (_, f)) in tiles.iter().zip(&fills) {
            let want = if two_tone_slot(t) == 1 { &blue } else { &gray };
            assert_eq!(f, want, "{id}: fill != the tile's two-tone class");
        }
    }
}

#[test]
fn collapsed_cards_rasterize_two_tone_too() {
    // The raster surface (TUI canvas, GUI card/pane thumbnails) applies the
    // same law: with the GUI's identity palette, a collapsed card paints
    // BOTH palette index 0 and 1 pixels, balanced.
    let region = view_a();
    let palette: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    for &(id, _, _) in COLLAPSED.iter().take(6) {
        let tiles = tiles_for(id, region);
        let r = raster::raster_aperiodic(&tiles, &region, 240, 120, ColorMode::Pattern, &palette, None, None);
        let mut c0 = 0usize;
        let mut c1 = 0usize;
        let mut painted = 0usize;
        for &p in &r.pixels {
            if p == GAP || p == BORDER {
                continue;
            }
            painted += 1;
            match p {
                0 => c0 += 1,
                1 => c1 += 1,
                other => panic!("{id}: raster index {other} outside the two tones"),
            }
        }
        assert!(painted > 1000, "{id}: raster painted nothing?");
        let f0 = c0 as f64 / painted as f64;
        let f1 = c1 as f64 / painted as f64;
        assert!(
            (0.35..=0.65).contains(&f0) && (0.35..=0.65).contains(&f1),
            "{id}: raster two-tone split {f0:.3}/{f1:.3} outside 35–65%"
        );
    }
}

#[test]
fn multi_class_controls_are_byte_identical_under_the_fallback() {
    // The guard never fires on a render that already shows more than one
    // pattern class — and the renders are byte-for-byte the pristine
    // pre-fix bytes (pins captured from the unmodified tree).
    let region = view_a();
    for &(id, want_tiles, want_bytes, want_hash) in &CONTROLS {
        let tiles = tiles_for(id, region);
        assert_eq!(tiles.len(), want_tiles, "{id}: tile count drifted");
        let classes: std::collections::BTreeSet<usize> = tiles.iter().map(pattern_class).collect();
        // The control law: the render is not an all-slot-0 collapse —
        // either multi-class, or (like the hued single-shape cards `square`
        // and `triangle`, tagged to one nonzero family slot) one class ≠ 0.
        assert!(
            classes.len() >= 2 || !classes.contains(&0),
            "{id}: control must not be an all-slot-0 render, saw {classes:?}"
        );
        assert!(
            !PatternGuard::detect(ColorMode::Pattern, &tiles).active(),
            "{id}: the guard must never fire on a multi-class render"
        );
        let svg = render_svg_with_options(&tiles, &region, ColorMode::Pattern, tess_core::svg::RenderOptions::default());
        assert_eq!(svg.len(), want_bytes, "{id}: control byte length changed by the fallback");
        assert_eq!(fnv1a64(svg.as_bytes()), want_hash, "{id}: control bytes changed by the fallback");
    }
}

#[test]
fn two_tone_class_is_view_stable_across_viewports() {
    // The discriminator is tile-intrinsic: two overlapping viewports
    // re-emit the shared interior tiles with the SAME observed fill. Tiles
    // are matched by quantized centroid + vertex signature — never by
    // emission index (which the viewport changes).
    let gray = fill_val(0);
    let blue = fill_val(1);
    for id in [
        "ih1-p1-hexagon",
        "ih41-p1-quadrilateral",
        "ih68-cm-quadrilateral",
        "pentagon-1",
    ] {
        let ra = view_a();
        let rb = view_b();
        let tiles_a = tiles_for(id, ra);
        let tiles_b = tiles_for(id, rb);
        for t in [&tiles_a, &tiles_b] {
            assert!(PatternGuard::detect(ColorMode::Pattern, t).active(), "{id}: both views must still collapse");
        }
        let fa = svg_fills(&render_svg_with_options(&tiles_a, &ra, ColorMode::Pattern, tess_core::svg::RenderOptions::default()));
        let fb = svg_fills(&render_svg_with_options(&tiles_b, &rb, ColorMode::Pattern, tess_core::svg::RenderOptions::default()));

        let mut fills_of: HashMap<_, (usize, &String)> = HashMap::new();
        for (pts, f) in &fa {
            let e = fills_of.entry(tile_key(pts)).or_insert((0, f));
            e.0 += 1;
        }
        let mut counts: HashMap<_, usize> = HashMap::new();
        for (pts, _) in &fb {
            *counts.entry(tile_key(pts)).or_insert(0) += 1;
        }
        let mut matched = 0usize;
        let mut mismatched = Vec::new();
        for (pts, f) in &fb {
            let k = tile_key(pts);
            if counts[&k] == 1 {
                if let Some((1, a)) = fills_of.get(&k) {
                    matched += 1;
                    if **a != *f {
                        mismatched.push(k);
                    }
                }
            }
        }
        assert!(
            matched * 2 >= fb.len(),
            "{id}: only {matched}/{} of view-B tiles matched view A — the views must overlap widely",
            fb.len()
        );
        assert!(mismatched.is_empty(), "{id}: {matched} matched tiles, {} reclassified across viewports: {mismatched:?}", mismatched.len());
        // And the matched colors are real two-tone evidence in both views.
        for (_, f) in &fa {
            assert!(*f == gray || *f == blue, "{id}: fill {f} outside the two tones");
        }
    }
}

#[test]
fn collapsed_renders_are_deterministic() {
    // Same card, same view, twice: identical bytes (the hash is arithmetic
    // on emitted geometry, so the coloring re-derives exactly).
    let region = view_a();
    for id in ["ih1-p1-hexagon", "ih68-cm-quadrilateral", "pentagon-1"] {
        let tiles = tiles_for(id, region);
        let one = render_svg_with_options(&tiles, &region, ColorMode::Pattern, tess_core::svg::RenderOptions::default());
        let two = render_svg_with_options(&tiles_for(id, region).as_slice(), &region, ColorMode::Pattern, tess_core::svg::RenderOptions::default());
        assert_eq!(one, two, "{id}: re-render differs");
    }
}

#[test]
fn guard_is_off_for_every_other_mode_and_single_tile_renders() {
    // The blast radius law: the guard is a Pattern-mode-only rule and
    // never fires below two tiles. A collapsed-looking Single render keeps
    // its own color; the identity modes are never touched.
    let region = view_a();
    let tiles = tiles_for("ih1-p1-hexagon", region);
    for mode in [
        ColorMode::Single,
        ColorMode::Proto,
        ColorMode::Gray,
        ColorMode::PatternGray,
    ] {
        assert!(
            !PatternGuard::detect(mode, &tiles).active(),
            "{mode:?}: the guard is Pattern-only"
        );
    }
    // One tile is not a slab: the guard needs a render to speak of.
    assert!(!PatternGuard::detect(ColorMode::Pattern, &tiles[..1]).active());
    // Active-guard colors on a collapsed tile are exactly the two tones;
    // with the guard NONE, tile_rgb is its own law again.
    let g = PatternGuard::detect(ColorMode::Pattern, &tiles);
    assert_eq!(tile_rgb(ColorMode::Pattern, &tiles[0]), PALETTE[0]);
    let via = tess_core::paint::tile_rgb_guarded(ColorMode::Pattern, &tiles[0], false, g);
    assert!(via == PALETTE[0] || via == PALETTE[1]);
    assert_eq!(via, PALETTE[two_tone_slot(&tiles[0])]);
}
