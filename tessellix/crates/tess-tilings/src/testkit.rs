//! Shared test-only helpers (T-6 dedup).
//!
//! The decoration batteries in `lib.rs` and the pentagon symmetry
//! batteries in `families::pentagons` each carried their own verbatim
//! copy of the SVG-finiteness predicate and of the isometry-preservation
//! check. They are collected here once so the copies cannot drift.
//!
//! `#[cfg(test)]`-only: nothing in the public API depends on these.
#![allow(dead_code)] // feature-subset builds compile the consuming tests out (T-9).

use std::collections::HashSet;

use tess_core::geometry::{BBox, Polygon, Vec2};
use tess_core::params::ParamSet;
use tess_core::tiling::{Query, Tiling};

use crate::lattice::LatticeTiling;

/// Assert the rendered SVG carries zero non-finite coordinates: no
/// `NaN`/`inf` substrings anywhere (the `{:.4}` emission prints `inf`
/// verbatim when the f64 is infinite), and every numeric token inside
/// every `d="..."` attribute parses as a finite f64.
pub(crate) fn assert_finite_svg(svg: &str, where_: &str) {
    assert!(!svg.contains("NaN"), "{where_}: NaN in rendered SVG");
    assert!(!svg.contains("inf"), "{where_}: inf in rendered SVG");
    let mut rest = svg;
    while let Some(i) = rest.find("d=\"") {
        let start = i + 3;
        let Some(close) = rest[start..].find('"') else { break };
        let d = &rest[start..start + close];
        for tok in d.split(|c: char| {
            !matches!(c, '-' | '.' | 'e' | 'E' | '+') && !c.is_ascii_digit()
        }) {
            if tok.is_empty() {
                continue;
            }
            let v: f64 = tok.parse().unwrap_or_else(|_| {
                panic!("{where_}: bad float token {tok:?} in d: {d:?}")
            });
            assert!(
                v.is_finite(),
                "{where_}: non-finite token {tok:?} in d: {d:?}"
            );
        }
        rest = &rest[start + close..];
    }
}

/// [`assert_finite_svg`] plus the decoration-layer presence check that
/// `interstitial_secondary_battery` additionally requires: the export
/// must have painted at least one `data-deco` layer.
pub(crate) fn assert_finite_svg_with_deco(svg: &str, where_: &str) {
    assert_finite_svg(svg, where_);
    assert!(
        svg.contains("data-deco"),
        "{where_}: no decoration layers painted"
    );
}

fn v2(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// Apply the isometry p -> M·p + t, M given as rows (a, b), (c, d).
fn apply_iso(m: (f64, f64, f64, f64), t: Vec2, p: Vec2) -> Vec2 {
    let (a, b, c, d) = m;
    Vec2::new(a * p.x + b * p.y + t.x, c * p.x + d * p.y + t.y)
}

fn vkey(pts: &[Vec2]) -> Vec<(i64, i64)> {
    let mut v: Vec<(i64, i64)> = pts
        .iter()
        .map(|p| ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64))
        .collect();
    v.sort_unstable();
    v
}

/// True when the tile's AABB lies inside `w`.  A tile whose AABB is
/// inside `ra` has its polygon inside `ra`, so its image under any
/// isometry g intersects g(ra) ⊆ bbox(g(ra)) — and a tile whose polygon
/// intersects the region always lies inside the generator's padded
/// index range — hence the image is always generated for rb.  Tiles
/// whose AABB merely touches the boundary (polygon outside) are
/// excluded: their images legitimately escape rb.
fn aabb_inside(poly: &Polygon, w: BBox) -> bool {
    let bb = poly.aabb();
    bb.min.x >= w.min.x
        && bb.min.y >= w.min.y
        && bb.max.x <= w.max.x
        && bb.max.y <= w.max.y
}

/// Verify that the isometry g = (M, t) preserves the tiling on `ra`:
/// images of interior-AABB tiles of ra must be tiles generated for the
/// image window bbox(g(ra)).  With `exact = true` (the half-turn case,
/// g(ra) = ra) the filtered image set must equal the interior-AABB
/// tile set of the window.
pub(crate) fn check_iso(
    t: &LatticeTiling,
    params: &ParamSet,
    m: (f64, f64, f64, f64),
    tr: Vec2,
    ra: BBox,
    exact: bool,
    label: &str,
) {
    let g = |p: Vec2| apply_iso(m, tr, p);
    let cs: Vec<Vec2> = ra.corners().iter().map(|&p| g(p)).collect();
    let rb = BBox::new(
        v2(
            cs.iter().map(|p| p.x).fold(f64::MAX, f64::min),
            cs.iter().map(|p| p.y).fold(f64::MAX, f64::min),
        ),
        v2(
            cs.iter().map(|p| p.x).fold(f64::MIN, f64::max),
            cs.iter().map(|p| p.y).fold(f64::MIN, f64::max),
        ),
    );
    let ta = t.generate(params, &Query { region: ra });
    let tb = t.generate(params, &Query { region: rb });
    assert!(ta.message.is_none(), "{label}: {:?}", ta.message);
    assert!(tb.message.is_none(), "{label}: {:?}", tb.message);
    let src: Vec<_> = ta
        .tiles
        .iter()
        .filter(|tile| aabb_inside(&tile.poly, ra))
        .collect();
    assert!(!src.is_empty(), "{label}: no interior tiles");
    let set_b: HashSet<Vec<(i64, i64)>> = tb
        .tiles
        .iter()
        .filter(|tile| !exact || aabb_inside(&tile.poly, rb))
        .map(|tile| vkey(&tile.poly.pts))
        .collect();
    let set_a: HashSet<Vec<(i64, i64)>> = src
        .iter()
        .map(|tile| vkey(&tile.poly.pts.iter().map(|&p| g(p)).collect::<Vec<_>>()))
        .collect();
    assert_eq!(
        set_a.len(),
        src.len(),
        "{label}: isometry must be injective on the patch"
    );
    if exact {
        assert_eq!(set_a, set_b, "{label}: the isometry must preserve the tiling");
    } else {
        for k in &set_a {
            assert!(set_b.contains(k), "{label}: missing image tile");
        }
    }
}