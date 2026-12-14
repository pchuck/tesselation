//! `heavy-star-tetrastar-triangle` — the uniform star tiling
//! `3.3.8*π/12.4*π/3.8*π/12` (topologically related to 4.8.8,
//! wallpaper group p4m): 8*_{π/12} "heavy" stars + 4*_{π/3} stars +
//! unit triangles — the square-lattice heavy-star member of the
//! McNeill 22-form uniform-star catalogue (form c). The catalogue's
//! `4^(**)π/3` factor is the `4*_{π/3}` star seen at its notch.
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
//! CONSTRUCTION (exact closed forms; all coordinates in Q(√2,√3,√6)):
//! - lattice ⟨(0,−s), (s,0)⟩ with s = 1+√2 — SQUARE, side s, covolume
//!   s² = 3+2√2 (the same lattice as form b);
//! - `8*_{π/12}` heavy star at the origin: unit edge, tips at
//!   22.5°+45k with coordinates (±s/2, ±1/2) and (±1/2, ±s/2)
//!   (radius² = (2+√2)/2), notches at 45k with radius
//!   (1+√2−√3)/2; area exactly 2(1+√2−√3);
//! - `4*_{π/3}` star centred (s/2, s/2): unit edge, notches √2/2 on
//!   the axes (0/90/180/270), tips (1+√3)/2 on the diagonals
//!   (45°+90k; per-coordinate offset (√6+√2)/4 = cos15°); area
//!   exactly 1+√3 (= 4·sin105°·sin30°/sin45°, the G&S star-area
//!   formula with sin105° = cos15°);
//! - 4 notch-filling triangles at the heavy star's AXIS notches
//!   (0/90/180/270): the two tips flanking each notch and the notch
//!   itself — unit equilateral, area √3/4 each. The heavy star's
//!   diagonal notches are met by the `4*_{π/3}` star's tips;
//! - Σ cell areas = 2(1+√2−√3) + (1+√3) + 4·(√3/4) = 3+2√2 =
//!   covolume, exact over Q(√2,√3) — the per-cell area identity.
//!
//! VERIFICATION (battery `.scratch/uniform-star-wave4/verify_bce.py`,
//! green; in-repo mirrors in [`tests`]):
//! - Commons SVG cross-check: 150/150 dedup tiles matched (the raw
//!   SVG carries 150 polygons — no duplicates here), worst vertex
//!   deviation 1.39e-05 (the SVG is the cross-check; the in-repo
//!   tests stay exact-algebra);
//! - vertex census per cell domain: deg2 (60°, 300°) ×8 + deg5
//!   (15°, 15°, 60°, 60°, 210°) ×4 — the catalogue's
//!   `3.3.8*π/12.4*π/3.8*π/12` reading (15+15+60+60+210 = 360 at the
//!   ≥3-valent vertices; the 210° is the `4*_{π/3}` star's notch
//!   angle, 360° − 150° wedge);
//! - coverage on shifted patches (≥150 tiles/patch — the catalogue's
//!   dedup window for form c; the region is widened to (−15,15)²
//!   because the dense covolume 3+2√2 packs many cells per patch);
//! - symmetry: the x-mirror, the diagonal mirror and rot90 about the
//!   heavy-star center (the origin) are orbit-closed mod the lattice
//!   (p4m).
//!
//! WINDING: the seeds here are normalized CCW (the codebase convention
//! — `Polygon::area` is winding-agnostic, but every census/angle
//! routine here assumes CCW input); the heavy star starts at its 0°
//! notch, the `4*_{π/3}` star at its 0° notch.
//!
//! SEEDS: cross-card vocabulary shared with the wave's companion
//! cards — 0 = heavy star, 1 = triangles, 3 = `4*_{π/3}` star (2 is
//! reserved for squares on the companion card e; seeds only shift the
//! pattern-color class, mod the 8-slot palette, so contiguity is not
//! required).

use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

const SQRT_2: f64 = 1.4142135623730951;
const SQRT_3: f64 = 1.7320508075688772;
const SQRT_6: f64 = 2.449489742783178;
/// s = 1+√2 — the square-lattice side (unit-edge tiling).
const S: f64 = 1.0 + SQRT_2;
/// Heavy-star tip coordinate: s/2 = (1+√2)/2 (the tips at 22.5°+45k
/// have coordinates (±s/2, ±1/2) and (±1/2, ±s/2); radius² =
/// (s/2)² + (1/2)² = (2+√2)/2). Also the `4*_{π/3}` star center
/// coordinate.
const S2H: f64 = S / 2.0;
/// Heavy-star notch radius: (1+√2−√3)/2 (notches at 45k).
const RN: f64 = (1.0 + SQRT_2 - SQRT_3) / 2.0;
/// Diagonal-notch coordinate: RN/√2 = (2+√2−√6)/4.
const RND: f64 = RN * SQRT_2 / 2.0;
/// The 1/2 coordinate (the tips at 22.5°/202.5° etc.).
const B: f64 = 0.5;
/// Notch radius of the `4*_{π/3}` star: √2/2 (also the unit-square
/// circumradius on the companion card).
const H: f64 = SQRT_2 / 2.0;
/// `4*_{π/3}` star tip offset per diagonal coordinate:
/// (√6+√2)/4 = cos15° — the tip at 45°+90k sits at center +
/// (±cos15°, ±cos15°), radius cos15°·√2 = (1+√3)/2.
const T4: f64 = (SQRT_6 + SQRT_2) / 4.0;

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

/// The `4*_{π/3}` star seed at (s/2, s/2), CCW from the 0° notch:
/// notches √2/2 at 0/90/180/270, tips (1+√3)/2 at 45°+90k. Exact
/// Q(√2,√3,√6) coordinates; area exactly 1+√3.
fn star4() -> Polygon {
    let c = S2H;
    Polygon::from_slice(&[
        Vec2::new(c + H, c),       // notch 0°
        Vec2::new(c + T4, c + T4), // tip 45°
        Vec2::new(c, c + H),       // notch 90°
        Vec2::new(c - T4, c + T4), // tip 135°
        Vec2::new(c - H, c),       // notch 180°
        Vec2::new(c - T4, c - T4), // tip 225°
        Vec2::new(c, c - H),       // notch 270°
        Vec2::new(c + T4, c - T4), // tip 315°
    ])
}

/// Notch triangle k (k = 0..7): the two tips flanking notch 45k and
/// the notch itself — unit equilateral (unit edge length), area √3/4.
/// From the shared vertex table: indices 2k (notch 45k), 2k−1
/// (tip 45k−22.5°) and 2k+1 (tip 45k+22.5°), CCW.
fn notch_triangle(k: usize) -> Polygon {
    let p = star8_pts();
    Polygon::from_slice(&[p[2 * k], p[(2 * k + 15) % 16], p[(2 * k + 1) % 16]])
}

/// Uniform star tiling `3.3.8*π/12.4*π/3.8*π/12` (topological 4.8.8),
/// p4m — Experimental card.
pub fn spec() -> LatticeTiling {
    let mut cells = vec![
        Cell {
            poly: star8(),
            seed: 0,
        },
        Cell {
            poly: star4(),
            seed: 3,
        },
    ];
    for k in [0usize, 2, 4, 6] {
        cells.push(Cell {
            poly: notch_triangle(k),
            seed: 1,
        });
    }
    LatticeTiling {
        id: "heavy-star-tetrastar-triangle",
        name: "8*π/12 heavy star, 4*π/3 star & triangles",
        description: "Uniform star tiling 3.3.8*π/12.4*π/3.8*π/12 (topological 4.8.8; G&S Table 12.3.1 / McNeill 22-form catalogue): 8*_{π/12} heavy stars (unit edge; tips (1+√2)/2 at 22.5°+45k, notches (1+√2−√3)/2 at 45k; area 2(1+√2−√3)) with 4*_{π/3} stars (tips (1+√3)/2 at 45°+90k about (s/2,s/2), notches √2/2 on the axes; area 1+√3) + 4 unit triangles (area √3/4, at the heavy star's axis notches) per square-lattice cell of side 1+√2, covolume 3+2√2 = Σ cell areas exact over Q(√2,√3). Vertex census per cell domain: deg2 (60°,300°) ×8 + deg5 (15°,15°,60°,60°,210°) ×4. Wallpaper group p4m. Experimental (unproven in this registry).",
        lattice: [Vec2::new(0.0, -S), Vec2::new(S, 0.0)],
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
    /// per-cell area identity Σ = covolume = 3+2√2.
    #[test]
    fn exact_area_identities() {
        let t = spec();
        for (i, cell) in t.cells.iter().enumerate() {
            let want = match cell.seed {
                0 => 2.0 * (1.0 + SQRT_2 - SQRT_3), // heavy star: 2(1+√2−√3)
                1 => SQRT_3 / 4.0,                  // unit triangles: √3/4
                _ => 1.0 + SQRT_3,                  // 4*π/3 star: 1+√3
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
            "Σ cell areas {sum} != covolume |det| {det} (3+2√2)"
        );
        assert!(
            (det - (3.0 + 2.0 * SQRT_2)).abs() <= 1e-9,
            "covolume {det} != 3+2√2"
        );
    }

    /// Standard coverage at default parameters (the battery's base
    /// patch (−10,10)²).
    #[test]
    fn heavy_star_tetrastar_triangle_covers_region() {
        check_covers(
            &spec(),
            "heavy-star-tetrastar-triangle",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// Shifted-patch coverage: the three battery patches on the widened
    /// (−15,15)² window, each with a tile-count floor (≥150 — the
    /// catalogue's dedup window for form c).
    #[test]
    fn heavy_star_tetrastar_triangle_shifted_patch_coverage() {
        star_testkit::shifted_coverage(
            &spec(),
            "heavy-star-tetrastar-triangle shifted",
            BBox::new(v2(-15.0, -15.0), v2(15.0, 15.0)),
            &[(0.0, 0.0), (1.3, -2.7), (-4.1, 0.8)],
            150,
        );
    }

    /// Coverage survives a non-axis-aligned scale + rotation.
    #[test]
    fn heavy_star_tetrastar_triangle_rotated_scaled() {
        check_rotated(
            &spec(),
            "heavy-star-tetrastar-triangle(rot30,scale0.7)",
            BBox::new(v2(-4.0, -4.0), v2(4.0, 4.0)),
            0.7,
            30.0,
        );
    }

    /// Two renders byte-identical (geometry, proto, seed).
    #[test]
    fn heavy_star_tetrastar_triangle_deterministic() {
        check_det(
            &spec(),
            "heavy-star-tetrastar-triangle",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
        );
    }

    /// Vertex-config census over the cell window [-3,3]²: deg2
    /// (60,300) ×8 + deg5 (15,15,60,60,210) ×4 per domain (the
    /// battery's canonical-key census, mirrored in [`star_testkit`]).
    #[test]
    fn heavy_star_tetrastar_triangle_vertex_census() {
        let cen = star_testkit::vertex_census(&spec(), 3);
        let mut want: BTreeMap<(usize, Vec<i64>), usize> = BTreeMap::new();
        // keys in millidegrees (the census's integer key form)
        want.insert((2, vec![60_000, 300_000]), 8);
        want.insert(
            (
                5,
                vec![15_000, 15_000, 60_000, 60_000, 210_000],
            ),
            4,
        );
        assert_eq!(
            cen, want,
            "heavy-star-tetrastar-triangle vertex census drift"
        );
    }

    /// Wallpaper symmetry: x-mirror, diagonal mirror and rot90 are
    /// orbit-closed mod the lattice (full D4 → p4m), all anchored at
    /// the heavy-star center (the origin), plus the declared metadata.
    #[test]
    fn heavy_star_tetrastar_triangle_symmetry_and_metadata() {
        let t = spec();
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.x, -p.y)),
            "heavy-star-tetrastar-triangle: x-mirror not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.y, p.x)),
            "heavy-star-tetrastar-triangle: diagonal mirror not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(-p.y, p.x)),
            "heavy-star-tetrastar-triangle: rot90 not orbit-closed mod lattice"
        );
        assert_eq!(t.id, "heavy-star-tetrastar-triangle");
        assert_eq!(t.name, "8*π/12 heavy star, 4*π/3 star & triangles");
        // Unit structure: one heavy star (seed 0) + one 4*π/3 star
        // (seed 3) + 4 axis-notch triangles (seed 1).
        assert_eq!(t.cells.len(), 6, "unit structure: 6 cells");
        assert_eq!(
            t.cells.iter().map(|c| c.seed).collect::<Vec<_>>(),
            vec![0, 3, 1, 1, 1, 1],
            "unit structure: seed layout [heavy star, 4*π/3 star, 4 triangles]"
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