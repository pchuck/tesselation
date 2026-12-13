//! `tristar-dodecagonal` — the uniform star tiling `3*π/6` (config
//! `(12.3*π/6)²`, topological 3.6.3.6, wallpaper group p6m): 3-tip
//! tri-stars + regular dodecagons — the hexagonal-lattice member of
//! the McNeill 22-form uniform-star catalogue.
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
//! CONSTRUCTION (exact closed forms; all coordinates in Q(√2,√3)):
//! - lattice ⟨(−t, t√3), (−t, −t√3)⟩ with t = (√6+√2)/2 — HEXAGONAL,
//!   side 2t = √6+√2 (120° between basis vectors), covolume
//!   2√3·t² = 6+4√3;
//! - `3*_{π/6}` tri-star at the origin: tips (3√2+√6)/6 at
//!   30°/150°/270°, notches (3√2−√6)/6 at 90°/210°/330° (tip angle
//!   30°, notch angle 210°, per the G&S star notation 3*_{π/6});
//!   area exactly √3/2 (shoelace over Q(√2,√3) coordinates);
//! - regular dodecagon at (0, (3√2+√6)/3) = (0, 2t/√3): circumradius
//!   t, vertices at 30k; area 3t² = 3(2+√3);
//! - second tri-star at (t, t/√3) = (t, (3√2+√6)/6): the rot-60 image
//!   orbit of the first (tips at 90°/210°/330° — settled by the recon's
//!   radius-aware orientation census); area √3/2;
//! - Σ cell areas = 2·(√3/2) + 3(2+√3) = 6+4√3 = covolume, exact
//!   over Q(√2,√3) — the per-cell area identity.
//!
//! VERIFICATION (battery `.scratch/uniform-star-wave2/verify_gn.py`,
//! green; in-repo mirrors in [`tests`]):
//! - Commons SVG cross-check (recon, `verify_gn.py`): 181/181 dedup
//!   tiles matched (the raw SVG carries 301 polygons — a Flac
//!   duplication artifact, deduped first), worst vertex deviation
//!   3.88e-05 (SVG is the cross-check; the in-repo tests stay
//!   exact-algebra);
//! - vertex census per cell domain: deg2 (150°, 210°) ×6 +
//!   deg4 (30°, 30°, 150°, 150°) ×3 — the catalogue's `(12.3*π/6)²`
//!   reading (150+30+150+30 = 360 at the ≥3-valent vertices);
//! - coverage on shifted patches (≥181 tiles/patch — the catalogue's
//!   dedup window; the region is widened to (−15,15)² because the
//!   dodecagon cell (covolume 6+4√3) needs more area per patch than
//!   the square-lattice cards to reach the same tile floor);
//! - symmetry: the vertical mirror x ↦ −x through the dodecagon center
//!   D (D lies on the y-axis), rot120 about the tri-star center (the
//!   origin) and rot60 through D are orbit-closed mod the lattice
//!   (p6m).
//!
//! WINDING: the seeds here are normalized CCW (the codebase convention
//! — `Polygon::area` is winding-agnostic, but every census/angle
//! routine here assumes CCW input); each tri-star starts at its first
//! notch.

use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

const SQRT_2: f64 = 1.4142135623730951;
const SQRT_3: f64 = 1.7320508075688772;
const SQRT_6: f64 = 2.449489742783178;
/// t = (√6+√2)/2 — the dodecagon circumradius; the lattice side is
/// 2t = √6+√2 and t² = 2+√3.
const T: f64 = (SQRT_6 + SQRT_2) / 2.0;
/// Tri-star tip radius: (3√2+√6)/6.
const TIP: f64 = (3.0 * SQRT_2 + SQRT_6) / 6.0;
/// Tri-star notch radius: (3√2−√6)/6.
const NOTCH: f64 = (3.0 * SQRT_2 - SQRT_6) / 6.0;
/// √3/2 — cos30° = sin60°: the dodecagon vertex tables use it for the
/// 30°+60k directions.
const H: f64 = SQRT_3 / 2.0;
/// (√6−√2)/4 — the tri-star notch x-magnitude: notch radius · √3/2 =
/// (3√2−√6)√3/12 = (3√6−3√2)/12 = (√6−√2)/4 (the 210°/330° notches).
const Q: f64 = (SQRT_6 - SQRT_2) / 4.0;
/// Dodecagon center y-coordinate: (3√2+√6)/3 = 2t/√3.
const DY: f64 = (3.0 * SQRT_2 + SQRT_6) / 3.0;

/// The first `3*_{π/6}` tri-star seed at the origin, CCW from the 90°
/// notch (notch 90°/210°/330°, tip 150°/270°/30°), exact Q(√2,√3)
/// coordinates: tip x-magnitudes are T/2 (TIP·√3/2 = T/2), notch
/// x-magnitudes are Q. Area √3/2.
fn tristar_a() -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(0.0, NOTCH),     // notch 90°
        Vec2::new(-T / 2.0, TIP / 2.0), // tip 150°
        Vec2::new(-Q, -NOTCH / 2.0),    // notch 210°
        Vec2::new(0.0, -TIP),      // tip 270°
        Vec2::new(Q, -NOTCH / 2.0),     // notch 330°
        Vec2::new(T / 2.0, TIP / 2.0),  // tip 30°
    ])
}

/// The second tri-star seed — the rot-60 image orbit of [`tristar_a`],
/// centered at (t, t/√3) = (t, (3√2+√6)/6): CCW from the 30° notch
/// (notch 30°/150°/270°, tip 90°/210°/330°). Area √3/2.
fn tristar_b() -> Polygon {
    let cx = T;
    let cy = TIP; // t/√3 = (3√2+√6)/6 = TIP
    Polygon::from_slice(&[
        Vec2::new(cx + Q, cy + NOTCH / 2.0), // notch 30°
        Vec2::new(cx, cy + TIP),             // tip 90°
        Vec2::new(cx - Q, cy + NOTCH / 2.0), // notch 150°
        Vec2::new(cx - T / 2.0, cy - TIP / 2.0), // tip 210°
        Vec2::new(cx, cy - NOTCH),           // notch 270°
        Vec2::new(cx + T / 2.0, cy - TIP / 2.0), // tip 330°
    ])
}

/// The regular dodecagon seed: circumradius t, center (0, 2t/√3),
/// vertices at 30k, CCW. Area 3t² = 3(2+√3). Exact coordinates: every
/// vertex is a Q(√3) multiple of t added to the center ((cos, sin) at
/// 30k ∈ {0, ±1/2, ±√3/2, ±1} pairs).
fn dodecagon() -> Polygon {
    Polygon::from_slice(&[
        Vec2::new(T, DY),              // 0°
        Vec2::new(T * H, DY + T / 2.0),   // 30°
        Vec2::new(T / 2.0, DY + T * H),   // 60°
        Vec2::new(0.0, DY + T),        // 90°
        Vec2::new(-T / 2.0, DY + T * H),  // 120°
        Vec2::new(-T * H, DY + T / 2.0),  // 150°
        Vec2::new(-T, DY),             // 180°
        Vec2::new(-T * H, DY - T / 2.0),  // 210°
        Vec2::new(-T / 2.0, DY - T * H),  // 240°
        Vec2::new(0.0, DY - T),        // 270°
        Vec2::new(T / 2.0, DY - T * H),   // 300°
        Vec2::new(T * H, DY - T / 2.0),   // 330°
    ])
}

/// Uniform star tiling `3*π/6` ((12.3*π/6)²), p6m — Experimental card.
pub fn spec() -> LatticeTiling {
    LatticeTiling {
        id: "tristar-dodecagonal",
        name: "3*π/6 tri-star & dodecagon",
        description: "Uniform star tiling 3*π/6 (G&S Table 12.3.1 / McNeill 22-form catalogue): 3*_{π/6} tri-stars (tips (3√2+√6)/6, notches (3√2−√6)/6; area √3/2) with regular dodecagons (circumradius (√6+√2)/2; area 3(2+√3)) on the hexagonal lattice of side √6+√2, covolume 6+4√3 = Σ cell areas exact over Q(√2,√3). Vertex census per cell domain: deg2 (150°,210°) ×6 + deg4 (30°,30°,150°,150°) ×3. Wallpaper group p6m; topological 3.6.3.6. Experimental (unproven in this registry).",
        lattice: [
            Vec2::new(-T, T * SQRT_3),
            Vec2::new(-T, -T * SQRT_3),
        ],
        cells: vec![
            Cell { poly: tristar_a(), seed: 0 },
            Cell { poly: tristar_b(), seed: 0 },
            Cell { poly: dodecagon(), seed: 1 },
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

    /// Conjugate a point map by a translation: `about(c, g)(p) = c +
    /// g(p − c)` — the rotation-through-a-center form the battery's
    /// symmetry tests use.
    fn about(c: Vec2, g: impl Fn(Vec2) -> Vec2) -> impl Fn(Vec2) -> Vec2 {
        move |p| {
            let q = g(v2(p.x - c.x, p.y - c.y));
            v2(c.x + q.x, c.y + q.y)
        }
    }

    /// Seed shoelace areas vs the exact closed forms (≤1e-9), and the
    /// per-cell area identity Σ = covolume = 6+4√3.
    #[test]
    fn exact_area_identities() {
        let t = spec();
        for (i, cell) in t.cells.iter().enumerate() {
            let want = if cell.seed == 1 {
                3.0 * (2.0 + SQRT_3) // dodecagon: 3(2+√3)
            } else {
                SQRT_3 / 2.0 // tri-stars: √3/2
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
            "Σ cell areas {sum} != covolume |det| {det} (6+4√3)"
        );
        assert!(
            (det - (6.0 + 4.0 * SQRT_3)).abs() <= 1e-9,
            "covolume {det} != 6+4√3"
        );
    }

    /// Standard coverage at default parameters (the battery's base
    /// patch (−10,10)²).
    #[test]
    fn tristar_dodecagonal_covers_region() {
        check_covers(
            &spec(),
            "tristar-dodecagonal",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// Shifted-patch coverage: the three battery patches on the widened
    /// (−15,15)² window, each with a tile-count floor (≥181 — the
    /// catalogue's dedup window for form n).
    #[test]
    fn tristar_dodecagonal_shifted_patch_coverage() {
        star_testkit::shifted_coverage(
            &spec(),
            "tristar-dodecagonal shifted",
            BBox::new(v2(-15.0, -15.0), v2(15.0, 15.0)),
            &[(0.0, 0.0), (1.3, -2.7), (-4.1, 0.8)],
            181,
        );
    }

    /// Coverage survives a non-axis-aligned scale + rotation.
    #[test]
    fn tristar_dodecagonal_rotated_scaled() {
        check_rotated(
            &spec(),
            "tristar-dodecagonal(rot30,scale0.7)",
            BBox::new(v2(-4.0, -4.0), v2(4.0, 4.0)),
            0.7,
            30.0,
        );
    }

    /// Two renders byte-identical (geometry, proto, seed).
    #[test]
    fn tristar_dodecagonal_deterministic() {
        check_det(
            &spec(),
            "tristar-dodecagonal",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
        );
    }

    /// Vertex-config census over the cell window [-3,3]²: deg2
    /// (150,210) ×6 + deg4 (30,30,150,150) ×3 per domain (the battery's
    /// canonical-key census, mirrored in [`star_testkit`]).
    #[test]
    fn tristar_dodecagonal_vertex_census() {
        let cen = star_testkit::vertex_census(&spec(), 3);
        let mut want: BTreeMap<(usize, Vec<i64>), usize> = BTreeMap::new();
        // keys in millidegrees (the census's integer key form)
        want.insert((2, vec![150_000, 210_000]), 6);
        want.insert((4, vec![30_000, 30_000, 150_000, 150_000]), 3);
        assert_eq!(cen, want, "tristar-dodecagonal vertex census drift");
    }

    /// Wallpaper symmetry: the vertical mirror through the dodecagon
    /// center D (D on the y-axis), rot120 about the tri-star center
    /// (the origin) and rot60 through D are orbit-closed mod the
    /// lattice (p6m), plus the declared metadata.
    #[test]
    fn tristar_dodecagonal_symmetry_and_metadata() {
        let t = spec();
        let d = v2(0.0, DY);
        let r60 = |p: Vec2| v2(0.5 * p.x - H * p.y, H * p.x + 0.5 * p.y);
        let r120 = |p: Vec2| v2(-0.5 * p.x - H * p.y, H * p.x - 0.5 * p.y);
        assert!(
            star_testkit::orbit_closed(&t, |p| v2(-p.x, p.y)),
            "tristar-dodecagonal: y-mirror thru D not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, r120),
            "tristar-dodecagonal: rot120 (tri-star center) not orbit-closed mod lattice"
        );
        assert!(
            star_testkit::orbit_closed(&t, about(d, r60)),
            "tristar-dodecagonal: rot60 thru D not orbit-closed mod lattice"
        );
        assert_eq!(t.id, "tristar-dodecagonal");
        assert_eq!(t.name, "3*π/6 tri-star & dodecagon");
        // Unit structure: two tri-stars (seed 0, the rot-60 image pair)
        // + one dodecagon (seed 1).
        assert_eq!(t.cells.len(), 3, "unit structure: 3 cells");
        assert_eq!(
            t.cells.iter().map(|c| c.seed).collect::<Vec<_>>(),
            vec![0, 0, 1],
            "unit structure: seed layout [tristar, tristar, dodecagon]"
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