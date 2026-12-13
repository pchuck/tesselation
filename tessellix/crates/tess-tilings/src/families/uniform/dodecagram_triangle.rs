//! `dodecagram-triangle` — the uniform star tiling
//! `3.3.3.12*_{π/6}.3.3.12*_{π/6}` (topological 3.12.12, wallpaper
//! group p6m): {12/5} dodecagrams + unit triangles — the
//! hexagonal-lattice member of the McNeill 22-form uniform-star
//! catalogue (form a).
//!
//! ORIGIN (honest): published construction — Grünbaum & Shephard,
//! *Tilings and Patterns* (1987), Table 12.3.1, p. 640; primary source
//! Grünbaum, Miller & Shephard 1981, "Uniform Tilings with Hollow
//! Tiles", *The Geometric Vein: The Coxeter Festschrift*, Springer,
//! pp. 17–64; figure transcribed from the McNeill 22-form catalogue
//! (Commons SVG). NOT original work of this program: the construction,
//! the vertex configuration and the lattice are inherited from the
//! published catalogue. Unproven in this registry: no independent
//! validation beyond the catalogue figure itself; the card is
//! registered under [`TilingCategory::Experimental`] pending user
//! evaluation (M254 staging).
//!
//! CONSTRUCTION (exact closed forms; all coordinates in Q(√3)):
//! - lattice ⟨(−s√3/2, −s/2), (s√3/2, −s/2)⟩ with s = 2+√3 —
//!   HEXAGONAL, side s (120° between basis vectors), covolume
//!   s²√3/2 = (12+7√3)/2;
//! - `12*_{π/6}` dodecagram ({12/5}) at the origin: unit edge, tips
//!   (√6+√2)/2 at 15°+30k, notches 1 at 30k (tip angle 30°, notch
//!   angle 300°, per the G&S star notation 12*_{π/6}); area exactly
//!   6 (12·R_tip·sin15°);
//! - 12 valley triangles: the two tips flanking each notch of the
//!   dodecagram — unit equilateral (the tiling has unit edge
//!   length), area √3/4 each;
//! - 2 interstitial triangles (a rot180 pair): each spans two tips of
//!   the origin star and a tip of the star one lattice step away
//!   (#1: tips 285°/315° of the origin star + tip 195° of the star at
//!   b₂; #2: its rot180 image), unit equilateral, area √3/4 each;
//! - Σ cell areas = 14·(√3/4) + 6 = (12+7√3)/2 = covolume, exact
//!   over Q(√3) — the per-cell area identity.
//!
//! VERIFICATION (battery `.scratch/uniform-star-wave3/verify_ad.py`,
//! green; in-repo mirrors in [`tests`]):
//! - Commons SVG cross-check: 433/433 dedup tiles matched (the raw
//!   SVG carries duplicate polygons — a Flac artifact, deduped
//!   first), worst vertex deviation 4.78e-05 (SVG is the
//!   cross-check; the in-repo tests stay exact-algebra);
//! - vertex census per cell domain: deg2 (60°, 300°) ×12 + deg7
//!   (30°, 30°, 60°×5) ×6 — the catalogue's `3.3.3.12*π/6.3.3.12*π/6`
//!   reading (3×60+30+2×60+30 = 360 at the ≥3-valent vertices);
//! - coverage on shifted patches (≥433 tiles/patch — the catalogue's
//!   dedup window; the region is widened to (−15,15)² because the
//!   covolume (12+7√3)/2 needs more area per patch than the
//!   square-lattice cards to reach the same tile floor);
//! - symmetry: the x- and y-mirrors through the dodecagram center
//!   (the origin) and rot60, rot120 and rot180 about the origin are
//!   orbit-closed mod the lattice (p6m).
//!
//! WINDING: the seeds here are normalized CCW (the codebase convention
//! — `Polygon::area` is winding-agnostic, but every census/angle
//! routine here assumes CCW input); the dodecagram starts at its 0°
//! notch.

use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

const SQRT_3: f64 = 1.7320508075688772;
/// s = 2+√3 — the hexagonal lattice side (unit-edge tiling).
const S: f64 = 2.0 + SQRT_3;
/// Tip x-coordinate of the dodecagram at 15°/345°: R_tip = (√6+√2)/2,
/// R_tip·cos15° = (√6+√2)²/8 = (2+√3)/2; also the y-coordinate of the
/// tips at 75°/285°.
const A: f64 = (2.0 + SQRT_3) / 2.0;
/// The 1/2 coordinate (tip 15°/345° y, notch 30° y, …).
const B: f64 = 0.5;
/// Tip coordinate at 45°/135°/225°/315°: R_tip·√2/2 = (√3+1)/2.
const C: f64 = (SQRT_3 + 1.0) / 2.0;
/// √3/2 — cos30° = sin60°: the notch tables use it for the 30°+30k
/// directions.
const H: f64 = SQRT_3 / 2.0;

/// The 24 vertices of the `12*_{π/6}` dodecagram ({12/5}) at the
/// origin, CCW from the 0° notch: notch 30k (radius 1), tip 15°+30k
/// (radius (√6+√2)/2). Exact Q(√3) coordinates; area 6.
fn dodecagram_pts() -> [Vec2; 24] {
    [
        Vec2::new(1.0, 0.0),    // notch 0°
        Vec2::new(A, B),        // tip 15°
        Vec2::new(H, B),        // notch 30°
        Vec2::new(C, C),        // tip 45°
        Vec2::new(B, H),        // notch 60°
        Vec2::new(B, A),        // tip 75°
        Vec2::new(0.0, 1.0),    // notch 90°
        Vec2::new(-B, A),       // tip 105°
        Vec2::new(-B, H),       // notch 120°
        Vec2::new(-C, C),       // tip 135°
        Vec2::new(-H, B),       // notch 150°
        Vec2::new(-A, B),       // tip 165°
        Vec2::new(-1.0, 0.0),   // notch 180°
        Vec2::new(-A, -B),      // tip 195°
        Vec2::new(-H, -B),      // notch 210°
        Vec2::new(-C, -C),      // tip 225°
        Vec2::new(-B, -H),      // notch 240°
        Vec2::new(-B, -A),      // tip 255°
        Vec2::new(0.0, -1.0),   // notch 270°
        Vec2::new(B, -A),       // tip 285°
        Vec2::new(B, -H),       // notch 300°
        Vec2::new(C, -C),       // tip 315°
        Vec2::new(H, -B),       // notch 330°
        Vec2::new(A, -B),       // tip 345°
    ]
}

/// The `12*_{π/6}` dodecagram seed at the origin, CCW from the 0°
/// notch. Area exactly 6.
fn dodecagram() -> Polygon {
    Polygon::from_slice(&dodecagram_pts())
}

/// Valley triangle k (k = 0..11): the two tips flanking notch 30°+30k
/// and the notch itself — unit equilateral (unit edge length), area
/// √3/4. From the shared vertex table: indices 2k+1 (tip 15°+30k),
/// 2k+3 (tip 45°+30k) and 2k+2 (notch 30°+30k), CCW.
fn valley(k: usize) -> Polygon {
    let p = dodecagram_pts();
    Polygon::from_slice(&[p[2 * k + 1], p[(2 * k + 3) % 24], p[(2 * k + 2) % 24]])
}

/// Interstitial triangle #1: tips 285°/315° of the origin star plus
/// tip 195° of the star at lattice vector b₂ = (s√3/2, −s/2). Unit
/// equilateral, area √3/4; CCW.
fn interstitial_1() -> Polygon {
    let b2 = Vec2::new(S * SQRT_3 / 2.0, -S / 2.0);
    let tip195 = Vec2::new(-A, -B);
    Polygon::from_slice(&[
        Vec2::new(B, -A),  // tip 285° (origin star)
        tip195 + b2,       // tip 195° (star at b₂)
        Vec2::new(C, -C),  // tip 315° (origin star)
    ])
}

/// Interstitial triangle #2: the rot180 image of [`interstitial_1`]
/// about the origin. Unit equilateral, area √3/4; CCW (rot180
/// preserves winding).
fn interstitial_2() -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(-B, A),
        Vec2::new(-C, A + B),
        Vec2::new(-C, C),
    ])
}

/// Uniform star tiling `3.3.3.12*π/6.3.3.12*π/6` (topological
/// 3.12.12), p6m — Experimental card.
pub fn spec() -> LatticeTiling {
    let mut cells = vec![Cell {
        poly: dodecagram(),
        seed: 0,
    }];
    for k in 0..12 {
        cells.push(Cell {
            poly: valley(k),
            seed: 1,
        });
    }
    cells.push(Cell {
        poly: interstitial_1(),
        seed: 1,
    });
    cells.push(Cell {
        poly: interstitial_2(),
        seed: 1,
    });
    LatticeTiling {
        id: "dodecagram-triangle",
        name: "{12/5} dodecagram & triangles",
        description: "Uniform star tiling 3.3.3.12*π/6.3.3.12*π/6 (G&S Table 12.3.1 / McNeill 22-form catalogue): {12/5} dodecagrams (12*_{π/6}, unit edge; tip radius (√6+√2)/2, notch radius 1; area 6) with 14 unit equilateral triangles (12 valley + 2 interstitial, area √3/4 each) per hexagonal-lattice cell of side 2+√3, covolume (12+7√3)/2 = Σ cell areas exact over Q(√3). Vertex census per cell domain: deg2 (60°,300°) ×12 + deg7 (30°,30°,60°×5) ×6. Wallpaper group p6m; topological 3.12.12. Experimental (unproven in this registry).",
        lattice: [
            Vec2::new(-S * SQRT_3 / 2.0, -S / 2.0),
            Vec2::new(S * SQRT_3 / 2.0, -S / 2.0),
        ],
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        category: TilingCategory::Experimental,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::uniform::star_testkit;
    use crate::tests::{check_covers, check_det, check_rotated};
    use std::collections::BTreeMap;
    use tess_core::geometry::BBox;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// Seed shoelace areas vs the exact closed forms (≤1e-9), and the
    /// per-cell area identity Σ = covolume = (12+7√3)/2.
    #[test]
    fn exact_area_identities() {
        let t = spec();
        for (i, cell) in t.cells.iter().enumerate() {
            let want = if cell.seed == 0 {
                6.0 // dodecagram: 12·R_tip·sin15°
            } else {
                SQRT_3 / 4.0 // unit triangles: √3/4
            };
            assert!(
                (cell.poly.area() - want).abs() <= 1e-9,
                "cell {i} area {} != {want}",
                cell.poly.area()
            );
        }
        let det = star_testkit::covolume(&t);
        let sum = star_testkit::cell_area_sum(&t);
        assert!(
            (sum - det).abs() <= 1e-9 * det.max(1.0),
            "Σ cell areas {sum} != covolume |det| {det} ((12+7√3)/2)"
        );
        assert!(
            (det - (12.0 + 7.0 * SQRT_3) / 2.0).abs() <= 1e-9,
            "covolume {det} != (12+7√3)/2"
        );
    }

    /// Standard coverage at default parameters (the battery's base
    /// patch (−10,10)²).
    #[test]
    fn dodecagram_triangle_covers_region() {
        check_covers(
            &spec(),
            "dodecagram-triangle",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// Shifted-patch coverage: the three battery patches on the widened
    /// (−15,15)² window, each with a tile-count floor (≥433 — the
    /// catalogue's dedup window for form a).
    #[test]
    fn dodecagram_triangle_shifted_patch_coverage() {
        star_testkit::shifted_coverage(
            &spec(),
            "dodecagram-triangle shifted",
            BBox::new(v2(-15.0, -15.0), v2(15.0, 15.0)),
            &[(0.0, 0.0), (1.3, -2.7), (-4.1, 0.8)],
            433,
        );
    }

    /// Coverage survives a non-axis-aligned scale + rotation.
    #[test]
    fn dodecagram_triangle_rotated_scaled() {
        check_rotated(
            &spec(),
            "dodecagram-triangle(rot30,scale0.7)",
            BBox::new(v2(-4.0, -4.0), v2(4.0, 4.0)),
            0.7,
            30.0,
        );
    }

    /// Two renders byte-identical (geometry, proto, seed).
    #[test]
    fn dodecagram_triangle_deterministic() {
        check_det(
            &spec(),
            "dodecagram-triangle",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
        );
    }

    /// Vertex-config census over the cell window [-3,3]²: deg2
    /// (60,300) ×12 + deg7 (30,30,60,60,60,60,60) ×6 per domain (the
    /// battery's canonical-key census, mirrored in [`star_testkit`]).
    #[test]
    fn dodecagram_triangle_vertex_census() {
        let cen = star_testkit::vertex_census(&spec(), 3);
        let mut want: BTreeMap<(usize, Vec<i64>), usize> = BTreeMap::new();
        // keys in millidegrees (the census's integer key form)
        want.insert((2, vec![60_000, 300_000]), 12);
        want.insert((7, vec![30_000, 30_000, 60_000, 60_000, 60_000, 60_000, 60_000]), 6);
        assert_eq!(cen, want, "dodecagram-triangle vertex census drift");
    }

    /// Wallpaper symmetry: the x- and y-mirrors through the dodecagram
    /// center (the origin) and rot60, rot120 and rot180 about the
    /// origin are orbit-closed mod the lattice (p6m), plus the declared
    /// metadata.
    #[test]
    fn dodecagram_triangle_symmetry_and_metadata() {
        let t = spec();
        let r60 = |p: Vec2| v2(0.5 * p.x - H * p.y, H * p.x + 0.5 * p.y);
        let r120 = |p: Vec2| v2(-0.5 * p.x - H * p.y, H * p.x - 0.5 * p.y);
        let r180 = |p: Vec2| v2(-p.x, -p.y);
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.x, -p.y)),
            "dodecagram-triangle: x-mirror thru origin not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(-p.x, p.y)),
            "dodecagram-triangle: y-mirror thru origin not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, r60),
            "dodecagram-triangle: rot60 (dodecagram center) not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, r120),
            "dodecagram-triangle: rot120 (dodecagram center) not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, r180),
            "dodecagram-triangle: rot180 (dodecagram center) not orbit-closed mod lattice"
        );
        assert_eq!(t.id, "dodecagram-triangle");
        assert_eq!(t.name, "{12/5} dodecagram & triangles");
        // Unit structure: one dodecagram (seed 0) + 14 unit triangles
        // (seed 1: 12 valley + 2 interstitial).
        assert_eq!(t.cells.len(), 15, "unit structure: 15 cells");
        assert_eq!(
            t.cells.iter().map(|c| c.seed).collect::<Vec<_>>(),
            std::iter::once(0)
                .chain(std::iter::repeat(1).take(14))
                .collect::<Vec<_>>(),
            "unit structure: seed layout [dodecagram, 14 triangles]"
        );
        assert_eq!(t.group, WallpaperGroup::P6m);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Experimental);
        assert!(t.secondary.is_empty(), "no secondary tab membership");
        assert_eq!(t.offset, Vec2::ZERO);
        assert!(matches!(t.seed_pattern, SeedPattern::Uniform));
        assert_eq!(t.color_mode, ColorMode::Pattern);
    }
}