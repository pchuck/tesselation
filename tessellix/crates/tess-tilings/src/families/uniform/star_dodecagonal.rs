//! `star-dodecagonal` — the uniform star tiling `4*π/3` (config
//! `12.12.4*π/3`, wallpaper group p4m): 4-tip stars + regular
//! dodecagons, the smallest patch of the whole uniform-star catalogue.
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
//! - lattice ⟨(2+√3, 0), (0, −(2+√3))⟩ — SQUARE, side 2+√3, covolume
//!   (2+√3)² = 7+4√3;
//! - `4*_{π/3}` star at the origin: tips (1+√3)/2 at 0°/90°/180°/270°,
//!   notches √2/2 at 45°/135°/225°/315° (notch angle 210°, per the
//!   G&S star notation 4*_{π/3}); area exactly 1+√3 (shoelace over
//!   Q(√3) coordinates);
//! - regular dodecagon at (−(2+√3)/2, (2+√3)/2): circumradius
//!   √(2+√3), vertices at 15°+30k; area 3(2+√3) (regular 12-gon,
//!   R² = 2+√3);
//! - Σ cell areas = (1+√3) + 3(2+√3) = 7+4√3 = covolume, exact over
//!   Q(√3) — the per-cell area identity.
//!
//! VERIFICATION (battery `.scratch/uniform-stars/verify_stars.py`,
//! green; in-repo mirrors in [`tests`]):
//! - Commons SVG cross-check (recon, `verify_models.py`): 50/50 tiles
//!   matched, worst vertex deviation 1.59e-05 (SVG is the cross-check;
//!   the in-repo tests stay exact-algebra);
//! - vertex census per cell domain: deg3 (60°, 150°, 150°) ×4 +
//!   deg2 (150°, 210°) ×4 — the catalogue's `12.12.4*π/3` reading
//!   (150+150+60 = 360 at the ≥3-valent vertices);
//! - coverage on shifted patches (≥50 tiles/patch, three shifts);
//! - symmetry: x-mirror, diagonal mirror (x,y) ↦ (y,x) and rot90
//!   (x,y) ↦ (−y,x) are orbit-closed mod the lattice (full D4 → p4m).
//!
//! WINDING: the G&S figure winds the star CW from tip 180°; the seeds
//! here are normalized CCW (the codebase convention — `Polygon::area`
//! is winding-agnostic, but every census/angle routine here assumes
//! CCW input).

use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

const SQRT_3: f64 = 1.7320508075688772;
/// Lattice side: 2+√3. Covolume (2+√3)² = 7+4√3.
const A: f64 = 2.0 + SQRT_3;
/// Star tip radius: (1+√3)/2 (tips lie on the axes, so the tip
/// coordinates are exactly ±TIP / 0).
const TIP: f64 = (1.0 + SQRT_3) / 2.0;
/// Notch vertex coordinate: the notches sit at 45°+90k at notch RADIUS
/// √2/2, i.e. at (±1/2, ±1/2) — radius √2/2 along a diagonal direction
/// has coordinates (√2/2·cos45°, √2/2·sin45°) = (±1/2, ±1/2).
const NOTCH: f64 = 0.5;

/// The `4*_{π/3}` star seed, CCW, exact Q(√3) coordinates (the G&S CW
/// winding from tip 180° rotated to CCW starting at the 225° notch).
fn star() -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(-NOTCH, -NOTCH), // notch 225°
        Vec2::new(0.0, -TIP),      // tip 270°
        Vec2::new(NOTCH, -NOTCH),  // notch 315°
        Vec2::new(TIP, 0.0),       // tip 0°
        Vec2::new(NOTCH, NOTCH),   // notch 45°
        Vec2::new(0.0, TIP),       // tip 90°
        Vec2::new(-NOTCH, NOTCH),  // notch 135°
        Vec2::new(-TIP, 0.0),      // tip 180°
    ])
}

/// The regular dodecagon seed: circumradius √(2+√3), vertices at
/// 15°+30k (k = 0..11), CCW. Area 3(2+√3).
fn dodecagon() -> Polygon {
    let center = Vec2::new(-A / 2.0, A / 2.0);
    let circum = A.sqrt();
    let pts: Vec<Vec2> = (0..12)
        .map(|k| {
            let ang = (15.0 + 30.0 * k as f64).to_radians();
            Vec2::new(center.x + circum * ang.cos(), center.y + circum * ang.sin())
        })
        .collect();
    Polygon::from_slice(&pts)
}

/// Uniform star tiling `4*π/3` (12.12.4*π/3), p4m — Experimental card.
pub fn spec() -> LatticeTiling {
    LatticeTiling {
        id: "star-dodecagonal",
        name: "4*π/3 star & dodecagon",
        description: "Uniform star tiling 4*π/3 (G&S Table 12.3.1 / McNeill 22-form catalogue): 4*_{π/3} stars (tips (1+√3)/2, notches √2/2; area 1+√3) with regular dodecagons (circumradius √(2+√3); area 3(2+√3)) on the square lattice ⟨(2+√3,0),(0,−(2+√3))⟩, covolume 7+4√3 = Σ cell areas exact over Q(√3). Vertex census per cell domain: deg3 (60°,150°,150°) ×4 + deg2 (150°,210°) ×4. Wallpaper group p4m; the catalogue's smallest patch (~50 tiles). Experimental (unproven in this registry).",
        lattice: [Vec2::new(A, 0.0), Vec2::new(0.0, -A)],
        cells: vec![Cell { poly: star(), seed: 0 }, Cell { poly: dodecagon(), seed: 1 }],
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
    /// per-cell area identity Σ = covolume = 7+4√3.
    #[test]
    fn exact_area_identities() {
        let t = spec();
        let star_area = t.cells[0].poly.area();
        let dod_area = t.cells[1].poly.area();
        assert!(
            (star_area - (1.0 + SQRT_3)).abs() <= 1e-9,
            "star area {star_area} != 1+√3 = {}",
            1.0 + SQRT_3
        );
        assert!(
            (dod_area - 3.0 * (2.0 + SQRT_3)).abs() <= 1e-9,
            "dodecagon area {dod_area} != 3(2+√3) = {}",
            3.0 * (2.0 + SQRT_3)
        );
        let det = star_testkit::covolume(&t);
        let sum = star_testkit::cell_area_sum(&t);
        assert!(
            (sum - det).abs() <= 1e-9 * det.max(1.0),
            "Σ cell areas {sum} != covolume |det| {det} (7+4√3)"
        );
        assert!(
            (det - (7.0 + 4.0 * SQRT_3)).abs() <= 1e-9,
            "covolume {det} != 7+4√3"
        );
    }

    /// Standard coverage at default parameters (the battery's base
    /// patch (−10,10)²).
    #[test]
    fn star_dodecagonal_covers_region() {
        check_covers(
            &spec(),
            "star-dodecagonal",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// Shifted-patch coverage: the three battery patches, each with a
    /// tile-count floor (≥50 — the catalogue's smallest patch).
    #[test]
    fn star_dodecagonal_shifted_patch_coverage() {
        star_testkit::shifted_coverage(
            &spec(),
            "star-dodecagonal shifted",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
            &[(0.0, 0.0), (1.7, -0.9), (-3.3, 2.1)],
            50,
        );
    }

    /// Coverage survives a non-axis-aligned scale + rotation.
    #[test]
    fn star_dodecagonal_rotated_scaled() {
        check_rotated(
            &spec(),
            "star-dodecagonal(rot30,scale0.7)",
            BBox::new(v2(-4.0, -4.0), v2(4.0, 4.0)),
            0.7,
            30.0,
        );
    }

    /// Two renders byte-identical (geometry, proto, seed).
    #[test]
    fn star_dodecagonal_deterministic() {
        check_det(
            &spec(),
            "star-dodecagonal",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
        );
    }

    /// Vertex-config census over the cell window [-3,3]²: deg3
    /// (60,150,150) ×4 + deg2 (150,210) ×4 per domain (the battery's
    /// canonical-key census, mirrored in [`star_testkit`]).
    #[test]
    fn star_dodecagonal_vertex_census() {
        let cen = star_testkit::vertex_census(&spec(), 3);
        let mut want: BTreeMap<(usize, Vec<i64>), usize> = BTreeMap::new();
        // keys in millidegrees (the census's integer key form)
        want.insert((3, vec![60_000, 150_000, 150_000]), 4);
        want.insert((2, vec![150_000, 210_000]), 4);
        assert_eq!(cen, want, "star-dodecagonal vertex census drift");
    }

    /// Wallpaper symmetry: x-mirror, diagonal mirror and rot90 are
    /// orbit-closed mod the lattice (full D4 → p4m), plus the declared
    /// metadata.
    #[test]
    fn star_dodecagonal_symmetry_and_metadata() {
        let t = spec();
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.x, -p.y)),
            "star-dodecagonal: x-mirror not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(p.y, p.x)),
            "star-dodecagonal: diagonal mirror not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(-p.y, p.x)),
            "star-dodecagonal: rot90 not orbit-closed mod lattice"
        );
        assert_eq!(t.id, "star-dodecagonal");
        assert_eq!(t.name, "4*π/3 star & dodecagon");
        // Unit structure: one star (seed 0) + one dodecagon (seed 1).
        assert_eq!(t.cells.len(), 2, "unit structure: 2 cells");
        assert_eq!(
            t.cells.iter().map(|c| c.seed).collect::<Vec<_>>(),
            vec![0, 1],
            "unit structure: seed layout [star, dodecagon]"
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