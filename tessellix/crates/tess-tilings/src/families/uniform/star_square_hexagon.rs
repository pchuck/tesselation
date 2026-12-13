//! `star-square-hexagon` — the uniform star tiling `4*π/6` (config
//! `4.6.4*π/6.6`, topological 4.4.4.4, wallpaper group p4m): 4-tip
//! stars + unit squares + unit hexagons — the square-lattice 4-star
//! member of the McNeill 22-form uniform-star catalogue.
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
//! CONSTRUCTION (exact closed forms; all coordinates in Q(√3)):
//! - lattice ⟨(1+√3, 0), (0, −(1+√3))⟩ — SQUARE, side 1+√3, covolume
//!   (1+√3)² = 4+2√3;
//! - `4*_{π/6}` star at the origin: tips √6/2 at 45°/135°/225°/315°
//!   (coordinates (±√3/2, ±√3/2)), notches (√3−1)/2 at 0°/90°/180°/270°
//!   (tip angle 30°, notch angle 240°, per the G&S star notation
//!   4*_{π/6}); area exactly 3−√3 (shoelace over Q(√3) coordinates);
//! - hexagon A at ((1+√3)/2, 0): circumradius 1, vertices at 60k;
//!   area 3√3/2;
//! - unit square at ((1+√3)/2, (1+√3)/2): side 1, vertices ±1/2 about
//!   the center; area 1;
//! - hexagon B at (0, −(1+√3)/2): circumradius 1, vertices at
//!   30°+60k — hexB is rotated 30° relative to hexA (the two hexagon
//!   orbits of the p4m cell, settled by the recon's radius-aware
//!   orientation census); area 3√3/2;
//! - Σ cell areas = (3−√3) + 2·(3√3/2) + 1 = 4+2√3 = covolume, exact
//!   over Q(√3) — the per-cell area identity.
//!
//! VERIFICATION (battery `.scratch/uniform-star-wave2/verify_gn.py`,
//! green; in-repo mirrors in [`tests`]):
//! - Commons SVG cross-check (recon, `verify_gn.py`): 121/121 tiles
//!   matched, worst vertex deviation 1.71e-05 (SVG is the cross-check;
//!   the in-repo tests stay exact-algebra);
//! - vertex census per cell domain: deg2 (120°, 240°) ×4 +
//!   deg4 (30°, 90°, 120°, 120°) ×4 — the catalogue's `4.6.4*π/6.6`
//!   reading (30+90+120+120 = 360 at the ≥3-valent vertices);
//! - coverage on shifted patches (≥121 tiles/patch, three shifts);
//! - symmetry: x-mirror, diagonal mirror (x,y) ↦ (y,x) and rot90
//!   (x,y) ↦ (−y,x) are orbit-closed mod the lattice (full D4 → p4m),
//!   all anchored at the star center (the origin).
//!
//! WINDING: the seeds here are normalized CCW (the codebase convention
//! — `Polygon::area` is winding-agnostic, but every census/angle
//! routine here assumes CCW input); the star starts at the 0° notch.

use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

const SQRT_3: f64 = 1.7320508075688772;
/// Lattice side: 1+√3. Covolume (1+√3)² = 4+2√3.
const A: f64 = 1.0 + SQRT_3;
/// Star notch radius: (√3−1)/2 (the notches lie on the axes, so the
/// notch coordinates are exactly ±NOTCH / 0).
const NOTCH: f64 = (SQRT_3 - 1.0) / 2.0;
/// Star tip coordinate: the tips sit at 45°+90k at tip RADIUS √6/2,
/// i.e. at (±√3/2, ±√3/2) — radius √6/2 along a diagonal direction has
/// coordinates (√6/2·cos45°, √6/2·sin45°) = (±√3/2, ±√3/2). Also
/// sin60° = cos30° — the hexagon vertex tables below share this
/// constant.
const TIP: f64 = SQRT_3 / 2.0;

/// Hexagon A vertex directions (unit circle, CCW from 0°): the
/// hexagon at 60k.
const HEX_A_DIRS: [(f64, f64); 6] = [
    (1.0, 0.0),
    (0.5, TIP),
    (-0.5, TIP),
    (-1.0, 0.0),
    (-0.5, -TIP),
    (0.5, -TIP),
];

/// Hexagon B vertex directions (unit circle, CCW from 30°): the
/// hexagon rotated 30° relative to hexA, at 30°+60k.
const HEX_B_DIRS: [(f64, f64); 6] = [
    (TIP, 0.5),
    (0.0, 1.0),
    (-TIP, 0.5),
    (-TIP, -0.5),
    (0.0, -1.0),
    (TIP, -0.5),
];

/// The `4*_{π/6}` star seed at the origin, CCW from the 0° notch,
/// exact Q(√3) coordinates. Area 3−√3.
fn star() -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(NOTCH, 0.0), // notch 0°
        Vec2::new(TIP, TIP),   // tip 45°
        Vec2::new(0.0, NOTCH), // notch 90°
        Vec2::new(-TIP, TIP),  // tip 135°
        Vec2::new(-NOTCH, 0.0), // notch 180°
        Vec2::new(-TIP, -TIP), // tip 225°
        Vec2::new(0.0, -NOTCH), // notch 270°
        Vec2::new(TIP, -TIP),  // tip 315°
    ])
}

/// One unit hexagon (circumradius 1, area 3√3/2), centered at `c`,
/// vertices at `c + (cos_k, sin_k)` for the CCW direction table
/// `dirs`.
fn hexagon(c: Vec2, dirs: &[(f64, f64)]) -> Polygon {
    let pts: Vec<Vec2> = dirs
        .iter()
        .map(|&(dx, dy)| Vec2::new(c.x + dx, c.y + dy))
        .collect();
    Polygon::from_slice(&pts)
}

/// The unit square at ((1+√3)/2, (1+√3)/2): side 1, vertices ±1/2
/// about the center, CCW. Area 1.
fn square() -> Polygon {
    let c = A / 2.0;
    let h = 0.5;
    Polygon::from_slice(&[
        Vec2::new(c - h, c - h),
        Vec2::new(c + h, c - h),
        Vec2::new(c + h, c + h),
        Vec2::new(c - h, c + h),
    ])
}

/// Uniform star tiling `4*π/6` (4.6.4*π/6.6), p4m — Experimental card.
pub fn spec() -> LatticeTiling {
    LatticeTiling {
        id: "star-square-hexagon",
        name: "4*π/6 star, squares & hexagons",
        description: "Uniform star tiling 4*π/6 (G&S Table 12.3.1 / McNeill 22-form catalogue): 4*_{π/6} stars (tips √6/2, notches (√3−1)/2; area 3−√3) with unit squares (area 1) and unit hexagons (area 3√3/2, the two 30°-rotated orbits of the cell) on the square lattice ⟨(1+√3,0),(0,−(1+√3))⟩, covolume 4+2√3 = Σ cell areas exact over Q(√3). Vertex census per cell domain: deg2 (120°,240°) ×4 + deg4 (30°,90°,120°,120°) ×4. Wallpaper group p4m; topological 4.4.4.4. Experimental (unproven in this registry).",
        lattice: [Vec2::new(A, 0.0), Vec2::new(0.0, -A)],
        cells: vec![
            Cell { poly: star(), seed: 0 },
            Cell { poly: hexagon(Vec2::new(A / 2.0, 0.0), &HEX_A_DIRS), seed: 1 },
            Cell { poly: hexagon(Vec2::new(0.0, -A / 2.0), &HEX_B_DIRS), seed: 1 },
            Cell { poly: square(), seed: 2 },
        ],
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
    /// per-cell area identity Σ = covolume = 4+2√3.
    #[test]
    fn exact_area_identities() {
        let t = spec();
        let star_area = t.cells[0].poly.area();
        assert!(
            (star_area - (3.0 - SQRT_3)).abs() <= 1e-9,
            "star area {star_area} != 3−√3 = {}",
            3.0 - SQRT_3
        );
        for (i, cell) in t.cells.iter().enumerate().skip(1) {
            let want = if cell.seed == 2 {
                1.0 // square: side 1
            } else {
                1.5 * SQRT_3 // hexagons: 3√3/2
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
            "Σ cell areas {sum} != covolume |det| {det} (4+2√3)"
        );
        assert!(
            (det - (4.0 + 2.0 * SQRT_3)).abs() <= 1e-9,
            "covolume {det} != 4+2√3"
        );
    }

    /// Standard coverage at default parameters (the battery's base
    /// patch (−10,10)²).
    #[test]
    fn star_square_hexagon_covers_region() {
        check_covers(
            &spec(),
            "star-square-hexagon",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// Shifted-patch coverage: the three battery patches, each with a
    /// tile-count floor (≥121 — the catalogue's patch for form g).
    #[test]
    fn star_square_hexagon_shifted_patch_coverage() {
        star_testkit::shifted_coverage(
            &spec(),
            "star-square-hexagon shifted",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
            &[(0.0, 0.0), (1.7, -0.9), (-3.3, 2.1)],
            121,
        );
    }

    /// Coverage survives a non-axis-aligned scale + rotation.
    #[test]
    fn star_square_hexagon_rotated_scaled() {
        check_rotated(
            &spec(),
            "star-square-hexagon(rot30,scale0.7)",
            BBox::new(v2(-4.0, -4.0), v2(4.0, 4.0)),
            0.7,
            30.0,
        );
    }

    /// Two renders byte-identical (geometry, proto, seed).
    #[test]
    fn star_square_hexagon_deterministic() {
        check_det(
            &spec(),
            "star-square-hexagon",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
        );
    }

    /// Vertex-config census over the cell window [-3,3]²: deg2
    /// (120,240) ×4 + deg4 (30,90,120,120) ×4 per domain (the battery's
    /// canonical-key census, mirrored in [`star_testkit`]).
    #[test]
    fn star_square_hexagon_vertex_census() {
        let cen = star_testkit::vertex_census(&spec(), 3);
        let mut want: BTreeMap<(usize, Vec<i64>), usize> = BTreeMap::new();
        // keys in millidegrees (the census's integer key form)
        want.insert((2, vec![120_000, 240_000]), 4);
        want.insert((4, vec![30_000, 90_000, 120_000, 120_000]), 4);
        assert_eq!(cen, want, "star-square-hexagon vertex census drift");
    }

    /// Wallpaper symmetry: x-mirror, diagonal mirror and rot90 are
    /// orbit-closed mod the lattice (full D4 → p4m), all anchored at
    /// the star center (the origin), plus the declared metadata.
    #[test]
    fn star_square_hexagon_symmetry_and_metadata() {
        let t = spec();
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.x, -p.y)),
            "star-square-hexagon: x-mirror not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.y, p.x)),
            "star-square-hexagon: diagonal mirror not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(-p.y, p.x)),
            "star-square-hexagon: rot90 not orbit-closed mod lattice"
        );
        assert_eq!(t.id, "star-square-hexagon");
        assert_eq!(t.name, "4*π/6 star, squares & hexagons");
        // Unit structure: one star (seed 0) + two hexagons (seed 1, the
        // two 30°-rotated orbits) + one square (seed 2).
        assert_eq!(t.cells.len(), 4, "unit structure: 4 cells");
        assert_eq!(
            t.cells.iter().map(|c| c.seed).collect::<Vec<_>>(),
            vec![0, 1, 1, 2],
            "unit structure: seed layout [star, hexA, hexB, square]"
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