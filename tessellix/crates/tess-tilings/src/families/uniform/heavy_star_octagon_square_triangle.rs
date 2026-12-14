//! `heavy-star-octagon-square-triangle` — the uniform star tiling
//! `3.4.8.3.8*π/12` (topologically related to 4.8.8, wallpaper group
//! p4m): 8*_{π/12} "heavy" stars + regular octagons + unit squares +
//! unit triangles — the rotated-lattice heavy-star member of the
//! McNeill 22-form uniform-star catalogue (form e).
//!
//! ORIGIN (honest): published construction — Grünbaum & Shephard,
//! *Tilings and Patterns* (1987), Table 12.3.1, p. 640; primary source
//! Grünbaum, Miller & Shephard 1981, "Uniform Tilings with Hollow
//! Tiles", *The Geometric Vein: The Coxeter Festschrift*, Springer,
//! pp. 17–64; figure transcribed from the McNeill 22-form catalogue.
//! NOT original work of this program: the construction, the vertex
//! configuration and the lattice are inherited from the published
//! catalogue. Unproven in this registry: no independent validation
//! beyond the catalogue figure itself; the card is registered under
//! [`TilingCategory::Experimental`] pending user evaluation
//! (M254 staging).
//!
//! CONSTRUCTION (exact closed forms; all coordinates in Q(√2) — the
//! √3 terms cancel in the area identity):
//! - lattice ⟨(−s, s), (s, s)⟩ with s = 1+√2 — SQUARE, side s·√2 =
//!   2+√2, rotated 45° w.r.t. the forms b/c axes, covolume
//!   (2+√2)² = 6+4√2;
//! - `8*_{π/12}` heavy star at the origin: unit edge, tips at
//!   22.5°+45k with coordinates (±s/2, ±1/2) and (±1/2, ±s/2)
//!   (radius² = (2+√2)/2), notches at 45k with radius
//!   (1+√2−√3)/2; area exactly 2(1+√2−√3);
//! - 8 notch-filling triangles: the two tips flanking each notch of
//!   the heavy star — unit equilateral (unit edge length), area √3/4
//!   each;
//! - 2 unit squares (area 1): diamond orientation, circumradius
//!   1/√2, centers (s/2, s/2) and (s/2, −s/2);
//! - 1 regular octagon (area 2(1+√2) = 2√2·Rt²): center (s, 0),
//!   circumradius Rt = √((2+√2)/2) — the heavy star's tip radius —
//!   vertices at 22.5°+45k, i.e. exactly the star's tip offsets;
//! - Σ cell areas = 2(1+√2−√3) + 8·(√3/4) + 2 + 2(1+√2) = 6+4√2 =
//!   covolume, exact over Q(√2) — the per-cell area identity.
//!
//! VERIFICATION (battery `.scratch/uniform-star-wave4/verify_bce.py`,
//! green; in-repo mirrors in [`tests`]):
//! - Commons SVG cross-check: 384/384 dedup tiles matched (the raw
//!   SVG carries 384 polygons — no duplicates here), worst vertex
//!   deviation 1.85e-05 (the SVG is the cross-check; the in-repo
//!   tests stay exact-algebra);
//! - vertex census per cell domain: deg2 (60°, 300°) ×8 (all eight
//!   heavy-star notches filled by triangle corners) + deg5
//!   (15°, 60°, 60°, 90°, 135°) ×8 — the catalogue's
//!   `3.4.8.3.8*π/12` reading (15+60+60+90+135 = 360: star tip +
//!   two triangles + square corner + octagon corner, the octagon's
//!   interior angle being 135°);
//! - coverage on shifted patches (≥384 tiles/patch — the catalogue's
//!   dedup window for form e; the region is widened to (−15,15)²
//!   because the covolume 6+4√2 packs many cells per patch);
//! - symmetry: the x-mirror, the diagonal mirror and rot90 about the
//!   heavy-star center (the origin) are orbit-closed mod the lattice
//!   (p4m) — note the rot-45 lattice maps (−s,s) ↦ (−s,−s) =
//!   0·(−s,s) − 1·(s,s), so all three generators preserve it.
//!
//! WINDING: the seeds here are normalized CCW (the codebase convention
//! — `Polygon::area` is winding-agnostic, but every census/angle
//! routine here assumes CCW input); the heavy star starts at its 0°
//! notch, the octagon at its 22.5° vertex.
//!
//! SEEDS: cross-card vocabulary shared with the wave's companion
//! cards — 0 = heavy star, 1 = triangles, 2 = squares, 4 = octagon
//! (3 is reserved for the 4*π/3 star on the companion card c; seeds
//! only shift the pattern-color class, mod the 8-slot palette, so
//! contiguity is not required).

use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

const SQRT_2: f64 = 1.4142135623730951;
const SQRT_3: f64 = 1.7320508075688772;
/// s = 1+√2 — the cell-scale parameter (the rot-45 lattice side is
/// s·√2 = 2+√2; the covolume is 2s² = 6+4√2).
const S: f64 = 1.0 + SQRT_2;
/// Heavy-star tip coordinate: s/2 = (1+√2)/2 (the tips at 22.5°+45k
/// have coordinates (±s/2, ±1/2) and (±1/2, ±s/2); radius² =
/// (s/2)² + (1/2)² = (2+√2)/2 — also the octagon's circumradius²).
const S2H: f64 = S / 2.0;
/// Heavy-star notch radius: (1+√2−√3)/2 (notches at 45k).
const RN: f64 = (1.0 + SQRT_2 - SQRT_3) / 2.0;
/// Diagonal-notch coordinate: RN/√2 = (2+√2−√6)/4.
const RND: f64 = RN * SQRT_2 / 2.0;
/// The 1/2 coordinate (the tips at 22.5°/202.5° etc.).
const B: f64 = 0.5;
/// Unit-square circumradius: 1/√2 = √2/2.
const H: f64 = SQRT_2 / 2.0;

/// The 16 vertices of the `8*_{π/12}` heavy star at the origin, CCW
/// from the 0° notch: notch 45k (radius (1+√2−√3)/2), tip 22.5°+45k
/// (coordinates (±s/2, ±1/2)/(±1/2, ±s/2)). Exact Q(√2,√3)
/// coordinates; area 2(1+√2−√3).
fn star8_pts() -> [Vec2; 16] {
    [
        Vec2::new(RN, 0.0),      // notch 0°
        Vec2::new(S2H, B),       // tip 22.5°
        Vec2::new(RND, RND),     // notch 45°
        Vec2::new(B, S2H),       // tip 67.5°
        Vec2::new(0.0, RN),      // notch 90°
        Vec2::new(-B, S2H),      // tip 112.5°
        Vec2::new(-RND, RND),    // notch 135°
        Vec2::new(-S2H, B),      // tip 157.5°
        Vec2::new(-RN, 0.0),     // notch 180°
        Vec2::new(-S2H, -B),     // tip 202.5°
        Vec2::new(-RND, -RND),   // notch 225°
        Vec2::new(-B, -S2H),     // tip 247.5°
        Vec2::new(0.0, -RN),     // notch 270°
        Vec2::new(B, -S2H),      // tip 292.5°
        Vec2::new(RND, -RND),    // notch 315°
        Vec2::new(S2H, -B),      // tip 337.5°
    ]
}

/// The `8*_{π/12}` heavy star seed at the origin, CCW from the 0°
/// notch. Area exactly 2(1+√2−√3).
fn star8() -> Polygon {
    Polygon::from_slice(&star8_pts())
}

/// Notch triangle k (k = 0..7): the two tips flanking notch 45k and
/// the notch itself — unit equilateral (unit edge length), area √3/4.
/// From the shared vertex table: indices 2k (notch 45k), 2k−1
/// (tip 45k−22.5°) and 2k+1 (tip 45k+22.5°), CCW.
fn notch_triangle(k: usize) -> Polygon {
    let p = star8_pts();
    Polygon::from_slice(&[p[2 * k], p[(2 * k + 15) % 16], p[(2 * k + 1) % 16]])
}

/// The unit square (diamond) at (cx, cy): circumradius 1/√2, vertices
/// at 90k about the center, CCW. Area 1.
fn diamond_square(cx: f64, cy: f64) -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(cx + H, cy),
        Vec2::new(cx, cy + H),
        Vec2::new(cx - H, cy),
        Vec2::new(cx, cy - H),
    ])
}

/// The regular octagon at (s, 0): circumradius Rt = √((2+√2)/2) (the
/// heavy star's tip radius), vertices at 22.5°+45k — exactly the
/// star's tip offsets. CCW from 22.5°. Area 2(1+√2) = 2√2·Rt².
fn octagon() -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(S + S2H, B),
        Vec2::new(S + B, S2H),
        Vec2::new(S - B, S2H),
        Vec2::new(S - S2H, B),
        Vec2::new(S - S2H, -B),
        Vec2::new(S - B, -S2H),
        Vec2::new(S + B, -S2H),
        Vec2::new(S + S2H, -B),
    ])
}

/// Uniform star tiling `3.4.8.3.8*π/12` (topological 4.8.8),
/// p4m — Experimental card.
pub fn spec() -> LatticeTiling {
    let mut cells = vec![Cell {
        poly: star8(),
        seed: 0,
    }];
    for k in 0..8 {
        cells.push(Cell {
            poly: notch_triangle(k),
            seed: 1,
        });
    }
    cells.push(Cell {
        poly: diamond_square(S2H, S2H),
        seed: 2,
    });
    cells.push(Cell {
        poly: diamond_square(S2H, -S2H),
        seed: 2,
    });
    cells.push(Cell {
        poly: octagon(),
        seed: 4,
    });
    LatticeTiling {
        id: "heavy-star-octagon-square-triangle",
        name: "8*π/12 heavy star, octagon, squares & triangles",
        description: "Uniform star tiling 3.4.8.3.8*π/12 (topological 4.8.8; G&S Table 12.3.1 / McNeill 22-form catalogue): 8*_{π/12} heavy stars (unit edge; tips (1+√2)/2 at 22.5°+45k, notches (1+√2−√3)/2 at 45k; area 2(1+√2−√3)) with 8 unit triangles (area √3/4) + 2 unit squares (area 1, diamond centers (s/2,±s/2)) + 1 regular octagon (circumradius √((2+√2)/2) = the star tip radius; area 2(1+√2)) per 45°-rotated square-lattice cell of side 2+√2 ⟨(−s,s),(s,s)⟩, covolume 6+4√2 = Σ cell areas exact over Q(√2). Vertex census per cell domain: deg2 (60°,300°) ×8 + deg5 (15°,60°,60°,90°,135°) ×8. Wallpaper group p4m. Experimental (unproven in this registry).",
        lattice: [Vec2::new(-S, S), Vec2::new(S, S)],
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P4m,
        lattice_kind: LatticeKind::Square,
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
    /// per-cell area identity Σ = covolume = 6+4√2.
    #[test]
    fn exact_area_identities() {
        let t = spec();
        for (i, cell) in t.cells.iter().enumerate() {
            let want = match cell.seed {
                0 => 2.0 * (1.0 + SQRT_2 - SQRT_3), // heavy star: 2(1+√2−√3)
                1 => SQRT_3 / 4.0,                  // unit triangles: √3/4
                2 => 1.0,                           // unit squares: 1
                _ => 2.0 * (1.0 + SQRT_2),          // octagon: 2(1+√2)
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
            "Σ cell areas {sum} != covolume |det| {det} (6+4√2)"
        );
        assert!(
            (det - (6.0 + 4.0 * SQRT_2)).abs() <= 1e-9,
            "covolume {det} != 6+4√2"
        );
    }

    /// Standard coverage at default parameters (the battery's base
    /// patch (−10,10)²).
    #[test]
    fn heavy_star_octagon_square_triangle_covers_region() {
        check_covers(
            &spec(),
            "heavy-star-octagon-square-triangle",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// Shifted-patch coverage: the three battery patches on the widened
    /// (−15,15)² window, each with a tile-count floor (≥384 — the
    /// catalogue's dedup window for form e).
    #[test]
    fn heavy_star_octagon_square_triangle_shifted_patch_coverage() {
        star_testkit::shifted_coverage(
            &spec(),
            "heavy-star-octagon-square-triangle shifted",
            BBox::new(v2(-15.0, -15.0), v2(15.0, 15.0)),
            &[(0.0, 0.0), (1.3, -2.7), (-4.1, 0.8)],
            384,
        );
    }

    /// Coverage survives a non-axis-aligned scale + rotation.
    #[test]
    fn heavy_star_octagon_square_triangle_rotated_scaled() {
        check_rotated(
            &spec(),
            "heavy-star-octagon-square-triangle(rot30,scale0.7)",
            BBox::new(v2(-4.0, -4.0), v2(4.0, 4.0)),
            0.7,
            30.0,
        );
    }

    /// Two renders byte-identical (geometry, proto, seed).
    #[test]
    fn heavy_star_octagon_square_triangle_deterministic() {
        check_det(
            &spec(),
            "heavy-star-octagon-square-triangle",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
        );
    }

    /// Vertex-config census over the cell window [-3,3]²: deg2
    /// (60,300) ×8 + deg5 (15,60,60,90,135) ×8 per domain (the
    /// battery's canonical-key census, mirrored in [`star_testkit`]).
    #[test]
    fn heavy_star_octagon_square_triangle_vertex_census() {
        let cen = star_testkit::vertex_census(&spec(), 3);
        let mut want: BTreeMap<(usize, Vec<i64>), usize> = BTreeMap::new();
        // keys in millidegrees (the census's integer key form)
        want.insert((2, vec![60_000, 300_000]), 8);
        want.insert(
            (
                5,
                vec![15_000, 60_000, 60_000, 90_000, 135_000],
            ),
            8,
        );
        assert_eq!(
            cen, want,
            "heavy-star-octagon-square-triangle vertex census drift"
        );
    }

    /// Wallpaper symmetry: x-mirror, diagonal mirror and rot90 are
    /// orbit-closed mod the lattice (full D4 → p4m), all anchored at
    /// the heavy-star center (the origin), plus the declared metadata.
    #[test]
    fn heavy_star_octagon_square_triangle_symmetry_and_metadata() {
        let t = spec();
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.x, -p.y)),
            "heavy-star-octagon-square-triangle: x-mirror not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.y, p.x)),
            "heavy-star-octagon-square-triangle: diagonal mirror not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(-p.y, p.x)),
            "heavy-star-octagon-square-triangle: rot90 not orbit-closed mod lattice"
        );
        assert_eq!(t.id, "heavy-star-octagon-square-triangle");
        assert_eq!(
            t.name,
            "8*π/12 heavy star, octagon, squares & triangles"
        );
        // Unit structure: one heavy star (seed 0) + 8 notch triangles
        // (seed 1) + 2 squares (seed 2) + one octagon (seed 4).
        assert_eq!(t.cells.len(), 12, "unit structure: 12 cells");
        assert_eq!(
            t.cells.iter().map(|c| c.seed).collect::<Vec<_>>(),
            std::iter::once(0)
                .chain(std::iter::repeat(1).take(8))
                .chain(std::iter::repeat(2).take(2))
                .chain(std::iter::once(4))
                .collect::<Vec<_>>(),
            "unit structure: seed layout [star, 8 triangles, 2 squares, octagon]"
        );
        assert_eq!(t.group, WallpaperGroup::P4m);
        assert_eq!(t.lattice_kind, LatticeKind::Square);
        assert_eq!(t.category, TilingCategory::Experimental);
        assert!(t.secondary.is_empty(), "no secondary tab membership");
        assert_eq!(t.offset, Vec2::ZERO);
        assert!(matches!(t.seed_pattern, SeedPattern::Uniform));
        assert_eq!(t.color_mode, ColorMode::Pattern);
    }
}