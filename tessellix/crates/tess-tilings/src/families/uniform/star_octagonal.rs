//! `star-octagonal` — the uniform star tiling `4*π/4` (config
//! `(8.4*π/4)²`, wallpaper group p4m): 4-tip stars + regular octagons
//! on a 45°-rotated square lattice.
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
//! NOT the dense {8/3,8} octagram: this is the catalogue's edge-to-edge
//! `4*_{π/4}` star (notch angle 225°); the dense true-star forms
//! {8/3,8}/{12/5,12} have no periodic realization (GMS 1981 / RECON §1)
//! and are not buildable here.
//!
//! CONSTRUCTION (exact closed forms; all coordinates in Q(√2)):
//! - lattice ⟨(−s, s), (−s, −s)⟩ with s = √(2+√2) — SQUARE (the basis
//!   is the standard square basis rotated 45°), side √(4+2√2),
//!   covolume |det| = 2s² = 4+2√2;
//! - `4*_{π/4}` star at the origin: tips √((2+√2)/2) at
//!   45°/135°/225°/315°, notches √((2−√2)/2) at 0°/90°/180°/270°
//!   (notch angle 225°, per the G&S star notation 4*_{π/4}; area
//!   formula n·sin(β/2)·sin(α/2)/sin(π/n) = 4·sin(112.5°)·sin(22.5°)/
//!   sin(45°) = 2 — the area is exactly 2);
//! - regular octagon at (s, 0): circumradius √((2+√2)/2) (the same
//!   value as the star's tip radius), vertices at 45k; area
//!   2√2·R² = 2(1+√2);
//! - Σ cell areas = 2 + 2(1+√2) = 4+2√2 = covolume, exact over
//!   Q(√2) — the per-cell area identity.
//!
//! VERIFICATION (battery `.scratch/uniform-stars/verify_stars.py`,
//! green; in-repo mirrors in [`tests`]):
//! - Commons SVG cross-check (recon, `verify_models.py`): 100/100 tiles
//!   matched, worst vertex deviation 2.92e-05 (SVG is the cross-check;
//!   the in-repo tests stay exact-algebra);
//! - vertex census per cell domain: deg4 (45°, 45°, 135°, 135°) ×2 +
//!   deg2 (135°, 225°) ×4 — the catalogue's `(8.4*π/4)²` reading
//!   (2×(135+45) = 360 at the ≥3-valent vertices);
//! - coverage on shifted patches (≥100 tiles/patch, three shifts);
//! - symmetry: x-mirror and rot90 (x,y) ↦ (−y,x) are orbit-closed mod
//!   the lattice (D4 → p4m).
//!
//! WINDING: the G&S figure winds the star CW from tip 45°; the seeds
//! here are normalized CCW (the codebase convention — `Polygon::area`
//! is winding-agnostic, but every census/angle routine here assumes
//! CCW input).

use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// Lattice scale: s = √(2+√2). Covolume 2s² = 4+2√2. (f64 literal =
/// round-trippable √(2+√2); `f64::sqrt` is not const on this toolchain.)
const S: f64 = 1.8477590650225735;
/// Star tip radius = octagon circumradius: √((2+√2)/2).
const TIP: f64 = 1.3065629648763766;
/// Star notch radius: √((2−√2)/2).
const NOTCH: f64 = 0.5411961001461969;

/// The `4*_{π/4}` star seed, CCW, exact Q(√2) coordinates (the G&S CW
/// winding from tip 45° rotated to CCW starting at tip 45°). Tip
/// coordinates are exact: tip·(√2/2) = √((2+√2)/2)·(√2/2) = s/2.
fn star() -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(S / 2.0, S / 2.0),   // tip 45°
        Vec2::new(0.0, NOTCH),         // notch 90°
        Vec2::new(-S / 2.0, S / 2.0),  // tip 135°
        Vec2::new(-NOTCH, 0.0),        // notch 180°
        Vec2::new(-S / 2.0, -S / 2.0), // tip 225°
        Vec2::new(0.0, -NOTCH),        // notch 270°
        Vec2::new(S / 2.0, -S / 2.0),  // tip 315°
        Vec2::new(NOTCH, 0.0),         // notch 0°
    ])
}

/// The regular octagon seed: circumradius √((2+√2)/2), vertices at 45k
/// (k = 0..7), CCW, centered at (s, 0). Area 2(1+√2).
fn octagon() -> Polygon {
    let center = Vec2::new(S, 0.0);
    let pts: Vec<Vec2> = (0..8)
        .map(|k| {
            let ang = (45.0 * k as f64).to_radians();
            Vec2::new(center.x + TIP * ang.cos(), center.y + TIP * ang.sin())
        })
        .collect();
    Polygon::from_slice(&pts)
}

/// Uniform star tiling `4*π/4` ((8.4*π/4)²), p4m — Experimental card.
pub fn spec() -> LatticeTiling {
    LatticeTiling {
        id: "star-octagonal",
        name: "4*π/4 star & octagon",
        description: "Uniform star tiling 4*π/4 (G&S Table 12.3.1 / McNeill 22-form catalogue): 4*_{π/4} stars (tips √((2+√2)/2), notches √((2−√2)/2); area 2) with regular octagons (same circumradius; area 2(1+√2)) on the 45°-rotated square lattice ⟨(−s,s),(−s,−s)⟩, s = √(2+√2), covolume 4+2√2 = Σ cell areas exact over Q(√2). Vertex census per cell domain: deg4 (45°,45°,135°,135°) ×2 + deg2 (135°,225°) ×4. Wallpaper group p4m. Experimental (unproven in this registry).",
        lattice: [Vec2::new(-S, S), Vec2::new(-S, -S)],
        cells: vec![Cell { poly: star(), seed: 0 }, Cell { poly: octagon(), seed: 1 }],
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
    /// per-cell area identity Σ = covolume = 4+2√2.
    #[test]
    fn exact_area_identities() {
        let t = spec();
        let star_area = t.cells[0].poly.area();
        let oct_area = t.cells[1].poly.area();
        assert!(
            (star_area - 2.0).abs() <= 1e-9,
            "star area {star_area} != 2"
        );
        assert!(
            (oct_area - 2.0 * (1.0 + std::f64::consts::SQRT_2)).abs() <= 1e-9,
            "octagon area {oct_area} != 2(1+√2) = {}",
            2.0 * (1.0 + std::f64::consts::SQRT_2)
        );
        let det = star_testkit::covolume(&t);
        let sum = star_testkit::cell_area_sum(&t);
        assert!(
            (sum - det).abs() <= 1e-9 * det.max(1.0),
            "Σ cell areas {sum} != covolume |det| {det} (4+2√2)"
        );
        assert!(
            (det - (4.0 + 2.0 * std::f64::consts::SQRT_2)).abs() <= 1e-9,
            "covolume {det} != 4+2√2"
        );
    }

    /// Standard coverage at default parameters (the battery's base
    /// patch (−9,9)²).
    #[test]
    fn star_octagonal_covers_region() {
        check_covers(
            &spec(),
            "star-octagonal",
            BBox::new(v2(-9.0, -9.0), v2(9.0, 9.0)),
        );
    }

    /// Shifted-patch coverage: the three battery patches, each with a
    /// tile-count floor (≥100).
    #[test]
    fn star_octagonal_shifted_patch_coverage() {
        star_testkit::shifted_coverage(
            &spec(),
            "star-octagonal shifted",
            BBox::new(v2(-9.0, -9.0), v2(9.0, 9.0)),
            &[(0.0, 0.0), (2.3, -1.7), (-1.1, 3.9)],
            100,
        );
    }

    /// Coverage survives a non-axis-aligned scale + rotation.
    #[test]
    fn star_octagonal_rotated_scaled() {
        check_rotated(
            &spec(),
            "star-octagonal(rot30,scale0.7)",
            BBox::new(v2(-4.0, -4.0), v2(4.0, 4.0)),
            0.7,
            30.0,
        );
    }

    /// Two renders byte-identical (geometry, proto, seed).
    #[test]
    fn star_octagonal_deterministic() {
        check_det(
            &spec(),
            "star-octagonal",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
        );
    }

    /// Vertex-config census over the cell window [-3,3]²: deg4
    /// (45,45,135,135) ×2 + deg2 (135,225) ×4 per domain (the battery's
    /// canonical-key census, mirrored in [`star_testkit`]).
    #[test]
    fn star_octagonal_vertex_census() {
        let cen = star_testkit::vertex_census(&spec(), 3);
        let mut want: BTreeMap<(usize, Vec<i64>), usize> = BTreeMap::new();
        // keys in millidegrees (the census's integer key form)
        want.insert((4, vec![45_000, 45_000, 135_000, 135_000]), 2);
        want.insert((2, vec![135_000, 225_000]), 4);
        assert_eq!(cen, want, "star-octagonal vertex census drift");
    }

    /// Wallpaper symmetry: x-mirror and rot90 are orbit-closed mod the
    /// lattice (D4 → p4m), plus the declared metadata.
    #[test]
    fn star_octagonal_symmetry_and_metadata() {
        let t = spec();
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.x, -p.y)),
            "star-octagonal: x-mirror not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(-p.y, p.x)),
            "star-octagonal: rot90 not orbit-closed mod lattice"
        );
        assert_eq!(t.id, "star-octagonal");
        assert_eq!(t.name, "4*π/4 star & octagon");
        // Unit structure: one star (seed 0) + one octagon (seed 1).
        assert_eq!(t.cells.len(), 2, "unit structure: 2 cells");
        assert_eq!(
            t.cells.iter().map(|c| c.seed).collect::<Vec<_>>(),
            vec![0, 1],
            "unit structure: seed layout [star, octagon]"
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