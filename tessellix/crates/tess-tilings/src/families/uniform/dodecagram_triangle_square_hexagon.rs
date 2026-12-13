//! `dodecagram-triangle-square-hexagon` — the uniform star tiling
//! `3.4.6.3.12*_{π/6}` (topological 4.6.12, wallpaper group p6m):
//! {12/5} dodecagrams + unit triangles + unit squares + unit hexagons
//! — the hexagonal-lattice member of the McNeill 22-form uniform-star
//! catalogue (form d).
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
//! - lattice ⟨(−s√3/2, s/2), (s√3/2, s/2)⟩ with s = 3+√3 —
//!   HEXAGONAL, side s (120° between basis vectors), covolume
//!   s²√3/2 = 9+6√3;
//! - `12*_{π/6}` dodecagram ({12/5}) at the origin: unit edge, tips
//!   (√6+√2)/2 at 15°+30k, notches 1 at 30k (tip angle 30°, notch
//!   angle 300°, per the G&S star notation 12*_{π/6}); area exactly
//!   6 (12·R_tip·sin15°);
//! - 12 valley triangles: the two tips flanking each notch of the
//!   dodecagram — unit equilateral (the tiling has unit edge
//!   length), area √3/4 each;
//! - 3 unit squares (area 1 each): centers (s/2)·u(90°+120k) — a
//!   rot120 orbit about the origin; vertices at 45°+30k+90m about
//!   each center (side 1, Q(√3) offsets (√3±1)/4);
//! - 2 unit hexagons (circumradius 1, area 3√3/2 each): centers
//!   (1+√3)·u(−60°) and (1+√3)·u(120°) — a rot180 pair about the
//!   origin; vertices at 30°+60k about each center;
//! - Σ cell areas = 12·(√3/4) + 3·1 + 2·(3√3/2) + 6 = 9+6√3 =
//!   covolume, exact over Q(√3) — the per-cell area identity.
//!
//! VERIFICATION (battery `.scratch/uniform-star-wave3/verify_ad.py`,
//! green; in-repo mirrors in [`tests`]):
//! - Commons SVG cross-check: 523/523 dedup tiles matched (the raw
//!   SVG carries duplicate polygons — a Flac artifact, deduped
//!   first), worst vertex deviation 3.03e-05 (SVG is the
//!   cross-check; the in-repo tests stay exact-algebra);
//! - vertex census per cell domain: deg2 (60°, 300°) ×12 + deg5
//!   (30°, 60°, 60°, 90°, 120°) ×12 — the catalogue's
//!   `3.4.6.3.12*π/6` reading (60+90+120+60+30 = 360 at the
//!   ≥3-valent vertices);
//! - coverage on shifted patches (≥523 tiles/patch — the catalogue's
//!   dedup window; the region is widened to (−15,15)² because the
//!   covolume 9+6√3 needs more area per patch than the square-lattice
//!   cards to reach the same tile floor);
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
/// s = 3+√3 — the hexagonal lattice side (unit-edge tiling).
const S: f64 = 3.0 + SQRT_3;
/// Tip x-coordinate of the dodecagram at 15°/345°: R_tip = (√6+√2)/2,
/// R_tip·cos15° = (√6+√2)²/8 = (2+√3)/2; also the y-coordinate of the
/// tips at 75°/285°.
const A: f64 = (2.0 + SQRT_3) / 2.0;
/// The 1/2 coordinate (tip 15°/345° y, notch 30° y, …).
const B: f64 = 0.5;
/// Tip coordinate at 45°/135°/225°/315°: R_tip·√2/2 = (√3+1)/2.
const C: f64 = (SQRT_3 + 1.0) / 2.0;
/// √3/2 — cos30° = sin60°: the notch/hexagon vertex tables use it for
/// the 30°+60k directions.
const H: f64 = SQRT_3 / 2.0;
/// Square-vertex offset (√3−1)/4: (√2/2)·cos75° = (√12−2)/8.
const E: f64 = (SQRT_3 - 1.0) / 4.0;
/// Square-vertex offset (√3+1)/4: (√2/2)·cos15° = (√12+2)/8.
const F: f64 = (SQRT_3 + 1.0) / 4.0;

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

/// Square #1: center (0, s/2), vertices (±1/2, s/2 ± 1/2) — the
/// 45°+90k vertex angles. Unit square, area 1; CCW.
fn square_1() -> Polygon {
    let c = S / 2.0;
    Polygon::from_slice(&[
        Vec2::new(B, c + B),
        Vec2::new(-B, c + B),
        Vec2::new(-B, c - B),
        Vec2::new(B, c - B),
    ])
}

/// Square #2: center (−s√3/4, −s/4) = (s/2)·u(210°), vertices at
/// 75°+90k about the center — Q(√3) offsets (±E, ±F). Unit square,
/// area 1; CCW (the rot120 image of [`square_1`]).
fn square_2() -> Polygon {
    let cx = -S * SQRT_3 / 4.0;
    let cy = -S / 4.0;
    Polygon::from_slice(&[
        Vec2::new(cx + E, cy + F),
        Vec2::new(cx - F, cy + E),
        Vec2::new(cx - E, cy - F),
        Vec2::new(cx + F, cy - E),
    ])
}

/// Square #3: center (s√3/4, −s/4) = (s/2)·u(330°), vertices at
/// 15°+90k about the center — Q(√3) offsets (±F, ±E). Unit square,
/// area 1; CCW (the rot120 image of [`square_1`]).
fn square_3() -> Polygon {
    let cx = S * SQRT_3 / 4.0;
    let cy = -S / 4.0;
    Polygon::from_slice(&[
        Vec2::new(cx + F, cy + E),
        Vec2::new(cx - E, cy + F),
        Vec2::new(cx - F, cy - E),
        Vec2::new(cx + E, cy - F),
    ])
}

/// Unit hexagon (circumradius 1, vertices at 30°+60k, CCW) centered
/// at (cx, cy). Area 3√3/2.
fn hexagon(cx: f64, cy: f64) -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(cx + H, cy + B), // 30°
        Vec2::new(cx, cy + 1.0),   // 90°
        Vec2::new(cx - H, cy + B), // 150°
        Vec2::new(cx - H, cy - B), // 210°
        Vec2::new(cx, cy - 1.0),   // 270°
        Vec2::new(cx + H, cy - B), // 330°
    ])
}

/// Hexagon #1: center (1+√3)·u(−60°) = ((1+√3)/2, −(3+√3)/2).
fn hexagon_1() -> Polygon {
    hexagon((1.0 + SQRT_3) / 2.0, -(3.0 + SQRT_3) / 2.0)
}

/// Hexagon #2: the rot180 image of [`hexagon_1`] about the origin,
/// center (1+√3)·u(120°) = (−(1+√3)/2, (3+√3)/2).
fn hexagon_2() -> Polygon {
    hexagon(-(1.0 + SQRT_3) / 2.0, (3.0 + SQRT_3) / 2.0)
}

/// Uniform star tiling `3.4.6.3.12*π/6` (topological 4.6.12), p6m —
/// Experimental card.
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
        poly: square_1(),
        seed: 2,
    });
    cells.push(Cell {
        poly: square_2(),
        seed: 2,
    });
    cells.push(Cell {
        poly: square_3(),
        seed: 2,
    });
    cells.push(Cell {
        poly: hexagon_1(),
        seed: 3,
    });
    cells.push(Cell {
        poly: hexagon_2(),
        seed: 3,
    });
    LatticeTiling {
        id: "dodecagram-triangle-square-hexagon",
        name: "{12/5} dodecagram, triangles, squares & hexagons",
        description: "Uniform star tiling 3.4.6.3.12*π/6 (G&S Table 12.3.1 / McNeill 22-form catalogue): {12/5} dodecagrams (12*_{π/6}, unit edge; area 6) with 12 unit triangles (area √3/4) + 3 unit squares (area 1) + 2 unit hexagons (circumradius 1, area 3√3/2) per hexagonal-lattice cell of side 3+√3, covolume 9+6√3 = Σ cell areas exact over Q(√3). Vertex census per cell domain: deg2 (60°,300°) ×12 + deg5 (30°,60°,60°,90°,120°) ×12. Wallpaper group p6m; topological 4.6.12. Experimental (unproven in this registry).",
        lattice: [
            Vec2::new(-S * SQRT_3 / 2.0, S / 2.0),
            Vec2::new(S * SQRT_3 / 2.0, S / 2.0),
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
    /// per-cell area identity Σ = covolume = 9+6√3.
    #[test]
    fn exact_area_identities() {
        let t = spec();
        for (i, cell) in t.cells.iter().enumerate() {
            let want = match cell.seed {
                0 => 6.0,             // dodecagram: 12·R_tip·sin15°
                1 => SQRT_3 / 4.0,    // unit triangles: √3/4
                2 => 1.0,             // unit squares: 1
                _ => 1.5 * SQRT_3,    // unit hexagons: 3√3/2
            };
            assert!(
                (cell.poly.area() - want).abs() <= 1e-9,
                "cell {i} (seed {}) area {} != {want}",
                cell.seed,
                cell.poly.area()
            );
        }
        let det = star_testkit::covolume(&t);
        let sum = star_testkit::cell_area_sum(&t);
        assert!(
            (sum - det).abs() <= 1e-9 * det.max(1.0),
            "Σ cell areas {sum} != covolume |det| {det} (9+6√3)"
        );
        assert!(
            (det - (9.0 + 6.0 * SQRT_3)).abs() <= 1e-9,
            "covolume {det} != 9+6√3"
        );
    }

    /// Standard coverage at default parameters (the battery's base
    /// patch (−10,10)²).
    #[test]
    fn dodecagram_triangle_square_hexagon_covers_region() {
        check_covers(
            &spec(),
            "dodecagram-triangle-square-hexagon",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// Shifted-patch coverage: the three battery patches on the widened
    /// (−15,15)² window, each with a tile-count floor (≥523 — the
    /// catalogue's dedup window for form d).
    #[test]
    fn dodecagram_triangle_square_hexagon_shifted_patch_coverage() {
        star_testkit::shifted_coverage(
            &spec(),
            "dodecagram-triangle-square-hexagon shifted",
            BBox::new(v2(-15.0, -15.0), v2(15.0, 15.0)),
            &[(0.0, 0.0), (1.3, -2.7), (-4.1, 0.8)],
            523,
        );
    }

    /// Coverage survives a non-axis-aligned scale + rotation.
    #[test]
    fn dodecagram_triangle_square_hexagon_rotated_scaled() {
        check_rotated(
            &spec(),
            "dodecagram-triangle-square-hexagon(rot30,scale0.7)",
            BBox::new(v2(-4.0, -4.0), v2(4.0, 4.0)),
            0.7,
            30.0,
        );
    }

    /// Two renders byte-identical (geometry, proto, seed).
    #[test]
    fn dodecagram_triangle_square_hexagon_deterministic() {
        check_det(
            &spec(),
            "dodecagram-triangle-square-hexagon",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
        );
    }

    /// Vertex-config census over the cell window [-3,3]²: deg2
    /// (60,300) ×12 + deg5 (30,60,60,90,120) ×12 per domain (the
    /// battery's canonical-key census, mirrored in [`star_testkit`]).
    #[test]
    fn dodecagram_triangle_square_hexagon_vertex_census() {
        let cen = star_testkit::vertex_census(&spec(), 3);
        let mut want: BTreeMap<(usize, Vec<i64>), usize> = BTreeMap::new();
        // keys in millidegrees (the census's integer key form)
        want.insert((2, vec![60_000, 300_000]), 12);
        want.insert((5, vec![30_000, 60_000, 60_000, 90_000, 120_000]), 12);
        assert_eq!(
            cen, want,
            "dodecagram-triangle-square-hexagon vertex census drift"
        );
    }

    /// Wallpaper symmetry: the x- and y-mirrors through the dodecagram
    /// center (the origin) and rot60, rot120 and rot180 about the
    /// origin are orbit-closed mod the lattice (p6m), plus the declared
    /// metadata.
    #[test]
    fn dodecagram_triangle_square_hexagon_symmetry_and_metadata() {
        let t = spec();
        let r60 = |p: Vec2| v2(0.5 * p.x - H * p.y, H * p.x + 0.5 * p.y);
        let r120 = |p: Vec2| v2(-0.5 * p.x - H * p.y, H * p.x - 0.5 * p.y);
        let r180 = |p: Vec2| v2(-p.x, -p.y);
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.x, -p.y)),
            "dodecagram-triangle-square-hexagon: x-mirror thru origin not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(-p.x, p.y)),
            "dodecagram-triangle-square-hexagon: y-mirror thru origin not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, r60),
            "dodecagram-triangle-square-hexagon: rot60 (dodecagram center) not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, r120),
            "dodecagram-triangle-square-hexagon: rot120 (dodecagram center) not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, r180),
            "dodecagram-triangle-square-hexagon: rot180 (dodecagram center) not orbit-closed mod lattice"
        );
        assert_eq!(t.id, "dodecagram-triangle-square-hexagon");
        assert_eq!(t.name, "{12/5} dodecagram, triangles, squares & hexagons");
        // Unit structure: one dodecagram (seed 0) + 12 triangles
        // (seed 1) + 3 squares (seed 2, the rot120 orbit) + 2
        // hexagons (seed 3, the rot180 pair).
        assert_eq!(t.cells.len(), 18, "unit structure: 18 cells");
        assert_eq!(
            t.cells.iter().map(|c| c.seed).collect::<Vec<_>>(),
            std::iter::once(0)
                .chain(std::iter::repeat(1).take(12))
                .chain(std::iter::repeat(2).take(3))
                .chain(std::iter::repeat(3).take(2))
                .collect::<Vec<_>>(),
            "unit structure: seed layout [dodecagram, 12 triangles, 3 squares, 2 hexagons]"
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