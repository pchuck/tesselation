//! `hexagram-hexagon-triangle` — the uniform star tiling
//! `3.6.6*π/3.6` (wallpaper group p6m): the {6/2} hexagram with three
//! unit hexagons and two triangles, the p6m representative of the
//! McNeill 22-form catalogue.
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
//! NOT a duplicate of the islamic hexagram card (`families/islamic/
//! hexagram.rs`, the (6.6*π/3)² = `(6.6*_{π/3})²` form): that card has
//! NO triangles and a different cell; the catalogue's `j` form is that
//! duplicate and is excluded from this landing, while `f` — hexagram +
//! hexagons + triangles on the 120° hexagonal lattice — is distinct
//! (RECON §3.3–3.4).
//!
//! CONSTRUCTION (exact closed forms; all coordinates in Q(√3)):
//! - lattice ⟨(−2, 2√3), (2, 2√3)⟩ — HEXAGONAL (120° between basis
//!   vectors), side 4, covolume |det| = 8√3;
//! - {6/2} hexagram at the origin: tips √3 at 30°+60k, notches 1 at
//!   60°+60k (the star polygon {6/2}: two overlapping unit triangles);
//!   area 3√3 (union of the two triangles: 2·(9√3/4) − 3√3/2);
//! - three unit hexagons (circumradius 1, vertices at 60k) at (2,0),
//!   (1,√3), (−1,√3); area 3√3/2 each;
//! - two triangles (circumradius 1/√3, side 1) at (2,−2√3/3) pointing
//!   down (vertices 30/150/270°) and (2,2√3/3) pointing up
//!   (90/210/330°); area √3/4 each;
//! - Σ cell areas = 3√3 + 3·(3√3/2) + 2·(√3/4) = 8√3 = covolume,
//!   exact over Q(√3) — the per-cell area identity.
//!
//! VERIFICATION (battery `.scratch/uniform-stars/verify_stars.py`,
//! green; in-repo mirrors in [`tests`]):
//! - Commons SVG cross-check (recon, `verify_models.py`): 127/127 tiles
//!   matched, worst vertex deviation 1.76e-05 (SVG is the cross-check;
//!   the in-repo tests stay exact-algebra);
//! - vertex census per cell domain: deg4 (60°, 60°, 120°, 120°) ×6 +
//!   deg2 (120°, 240°) ×6 — the catalogue's `3.6.6*π/3.6` reading
//!   (60+120+60+120 = 360 at the ≥3-valent vertices);
//! - coverage on shifted patches (≥127 tiles/patch, three shifts);
//! - symmetry: y-mirror (x ↦ −x) and rot60 are orbit-closed mod the
//!   lattice (D6 → p6m).
//!
//! WINDING: the G&S figure winds the hexagram CW from tip 270°; the
//! seeds here are normalized CCW (the codebase convention —
//! `Polygon::area` is winding-agnostic, but every census/angle routine
//! here assumes CCW input).

use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

const SQRT_3: f64 = 1.7320508075688772;
/// √3/2 — the y-coordinate of every hexagram tip/notch and hexagon
/// vertex at ±30°/±150°.
const H3: f64 = SQRT_3 / 2.0;
/// Hexagram tip radius: √3.
const TIP: f64 = SQRT_3;
/// Lattice basis: a1 = (−2, 2√3), a2 = (2, 2√3) (120° between them).
const A1: Vec2 = Vec2 { x: -2.0, y: 2.0 * SQRT_3 };
const A2: Vec2 = Vec2 { x: 2.0, y: 2.0 * SQRT_3 };

/// The {6/2} hexagram seed, CCW from tip 30°, exact Q(√3) coordinates:
/// tips √3 at 30°+60k, notches 1 at 60°+60k. Area 3√3.
fn hexagram() -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(1.5, H3),     // tip 30°
        Vec2::new(0.5, H3),     // notch 60°
        Vec2::new(0.0, TIP),    // tip 90°
        Vec2::new(-0.5, H3),    // notch 120°
        Vec2::new(-1.5, H3),    // tip 150°
        Vec2::new(-1.0, 0.0),   // notch 180°
        Vec2::new(-1.5, -H3),   // tip 210°
        Vec2::new(-0.5, -H3),   // notch 240°
        Vec2::new(0.0, -TIP),   // tip 270°
        Vec2::new(0.5, -H3),    // notch 300°
        Vec2::new(1.5, -H3),    // tip 330°
        Vec2::new(1.0, 0.0),    // notch 0°
    ])
}

/// One unit hexagon (circumradius 1, vertices at 60k, CCW), centered
/// at `c`. Area 3√3/2.
fn hexagon(c: Vec2) -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(c.x + 1.0, c.y),
        Vec2::new(c.x + 0.5, c.y + H3),
        Vec2::new(c.x - 0.5, c.y + H3),
        Vec2::new(c.x - 1.0, c.y),
        Vec2::new(c.x - 0.5, c.y - H3),
        Vec2::new(c.x + 0.5, c.y - H3),
    ])
}

/// The downward triangle (circumradius 1/√3, side 1): center
/// (2, −2√3/3), vertices at 30/150/270°, CCW. Area √3/4.
fn triangle_down() -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(2.5, -H3),    // 30°
        Vec2::new(1.5, -H3),    // 150°
        Vec2::new(2.0, -SQRT_3), // 270°
    ])
}

/// The upward triangle (circumradius 1/√3, side 1): center
/// (2, 2√3/3), vertices at 90/210/330°, CCW. Area √3/4.
fn triangle_up() -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(2.0, SQRT_3), // 90°
        Vec2::new(1.5, H3),     // 210°
        Vec2::new(2.5, H3),     // 330°
    ])
}

/// Uniform star tiling `3.6.6*π/3.6`, p6m — Experimental card.
pub fn spec() -> LatticeTiling {
    LatticeTiling {
        id: "hexagram-hexagon-triangle",
        name: "{6/2} hexagram, hexagons & triangles",
        description: "Uniform star tiling 3.6.6*π/3.6 (G&S Table 12.3.1 / McNeill 22-form catalogue): the {6/2} hexagram (tips √3, notches 1; area 3√3) with three unit hexagons (area 3√3/2 each) and two triangles (circumradius 1/√3; area √3/4 each) on the hexagonal lattice ⟨(−2,2√3),(2,2√3)⟩ (120° between basis vectors), covolume 8√3 = Σ cell areas exact over Q(√3). Vertex census per cell domain: deg4 (60°,60°,120°,120°) ×6 + deg2 (120°,240°) ×6. Wallpaper group p6m; the p6m representative of the catalogue (not the islamic hexagram card's cell). Experimental (unproven in this registry).",
        lattice: [A1, A2],
        cells: vec![
            Cell { poly: hexagram(), seed: 0 },
            Cell { poly: hexagon(Vec2::new(2.0, 0.0)), seed: 1 },
            Cell { poly: hexagon(Vec2::new(1.0, SQRT_3)), seed: 1 },
            Cell { poly: hexagon(Vec2::new(-1.0, SQRT_3)), seed: 1 },
            Cell { poly: triangle_down(), seed: 2 },
            Cell { poly: triangle_up(), seed: 2 },
        ],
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
    /// per-cell area identity Σ = covolume = 8√3.
    #[test]
    fn exact_area_identities() {
        let t = spec();
        let hex_area = t.cells[0].poly.area();
        assert!(
            (hex_area - 3.0 * SQRT_3).abs() <= 1e-9,
            "hexagram area {hex_area} != 3√3 = {}",
            3.0 * SQRT_3
        );
        for (i, cell) in t.cells.iter().enumerate().skip(1) {
            let want = if cell.seed == 1 {
                1.5 * SQRT_3 // hexagon: 3√3/2
            } else {
                SQRT_3 / 4.0 // triangle: √3/4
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
            "Σ cell areas {sum} != covolume |det| {det} (8√3)"
        );
        assert!((det - 8.0 * SQRT_3).abs() <= 1e-9, "covolume {det} != 8√3");
    }

    /// Standard coverage at default parameters (the battery's base
    /// patch (−9,9)²).
    #[test]
    fn hexagram_hexagon_triangle_covers_region() {
        check_covers(
            &spec(),
            "hexagram-hexagon-triangle",
            BBox::new(v2(-9.0, -9.0), v2(9.0, 9.0)),
        );
    }

    /// Shifted-patch coverage: the three battery patches, each with a
    /// tile-count floor (≥127).
    #[test]
    fn hexagram_hexagon_triangle_shifted_patch_coverage() {
        star_testkit::shifted_coverage(
            &spec(),
            "hexagram-hexagon-triangle shifted",
            BBox::new(v2(-9.0, -9.0), v2(9.0, 9.0)),
            &[(0.0, 0.0), (1.3, -2.7), (-4.1, 0.8)],
            127,
        );
    }

    /// Coverage survives a non-axis-aligned scale + rotation.
    #[test]
    fn hexagram_hexagon_triangle_rotated_scaled() {
        check_rotated(
            &spec(),
            "hexagram-hexagon-triangle(rot30,scale0.7)",
            BBox::new(v2(-4.0, -4.0), v2(4.0, 4.0)),
            0.7,
            30.0,
        );
    }

    /// Two renders byte-identical (geometry, proto, seed).
    #[test]
    fn hexagram_hexagon_triangle_deterministic() {
        check_det(
            &spec(),
            "hexagram-hexagon-triangle",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
        );
    }

    /// Vertex-config census over the cell window [-2,2]²: deg4
    /// (60,60,120,120) ×6 + deg2 (120,240) ×6 per domain (the battery's
    /// canonical-key census, mirrored in [`star_testkit`]).
    #[test]
    fn hexagram_hexagon_triangle_vertex_census() {
        let cen = star_testkit::vertex_census(&spec(), 2);
        let mut want: BTreeMap<(usize, Vec<i64>), usize> = BTreeMap::new();
        // keys in millidegrees (the census's integer key form)
        want.insert((4, vec![60_000, 60_000, 120_000, 120_000]), 6);
        want.insert((2, vec![120_000, 240_000]), 6);
        assert_eq!(cen, want, "hexagram-hexagon-triangle vertex census drift");
    }

    /// Wallpaper symmetry: y-mirror (x ↦ −x) and rot60 are orbit-closed
    /// mod the lattice (D6 → p6m), plus the declared metadata.
    #[test]
    fn hexagram_hexagon_triangle_symmetry_and_metadata() {
        let t = spec();
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(-p.x, p.y)),
            "hexagram-hexagon-triangle: y-mirror not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(0.5 * p.x - H3 * p.y, H3 * p.x + 0.5 * p.y)),
            "hexagram-hexagon-triangle: rot60 not orbit-closed mod lattice"
        );
        assert_eq!(t.id, "hexagram-hexagon-triangle");
        assert_eq!(t.name, "{6/2} hexagram, hexagons & triangles");
        // Unit structure: hexagram (seed 0) + 3 hexagons (seed 1) +
        // 2 triangles (seed 2) — 6 cells.
        assert_eq!(t.cells.len(), 6, "unit structure: 6 cells");
        assert_eq!(
            t.cells.iter().map(|c| c.seed).collect::<Vec<_>>(),
            vec![0, 1, 1, 1, 2, 2],
            "unit structure: seed layout [hexagram, 3 hexagons, 2 triangles]"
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