//! AH-5 — "Extreme columns": `ah-col-20-80` (Hankin theta-field).
//!
//! Two-angle contact-angle field on the 6³ (unit flat-top hexagon) substrate:
//! even columns at Kaplan θK = 20°, odd columns at θK = 80° — the extremes of
//! the documented sweep (30–67.5°), on a supercell of two hexagons per lattice
//! cell with the supercell basis [(3, √3), (0, √3)] (= 2a1, a2 with the unit
//! honeycomb basis a1 = (3/2, √3/2), a2 = (0, √3)). Class 0 sits at the local
//! position (0, 0) and class 1 at (3/2, √3/2); the world column order alternates
//! class 0 / class 1 every 1.5 units of x, and column coloring c(m, n) = m mod 2
//! falls out of the construction.
//!
//! Stitch architecture (per .scratch/pane-rebuild/AH-BRIEFS.md) with the
//! ray-only presentation (SUBSTRATE-SUPPRESSION user directive
//! 2026-12-02): the paired rays of both classes at all lattice
//! instances are arranged jointly through
//! [`hankin::build_cells_ray_faces`] — the emitted cells are the merged
//! ray-bounded faces of the global arrangement (the hexagon substrate is
//! construction scaffolding and is not rendered), seeded by congruence
//! cluster (shape colors, classic Hankin presentation). The per-class
//! greedy pairing on the two shifted unit hexagons (in-cell positions
//! baked into the tile coordinates) stays the construction scaffold and
//! is asserted per class. The `tiles()` accessor returns the two shifted
//! unit hexagons (in-cell offsets baked in) for tests and doc pins.
//!
//! Contact-angle conversion: the brief prescribes Kaplan θK (from the edge line).
//! The engine's ray angle is θe = 90 − θK (rays are emitted symmetric about the
//! inward normal). Class 0 (θK = 20°) is therefore built at θe = 70.0; class 1
//! (θK = 80°) at θe = 10.0. δ = 0.0 — single-point contact (no two-point split).
//!
//! Shape the two motif classes take (engine, f64, single tile each, exact
//! partition):
//!   - class 0, θe = 70° (θK = 20°): 12 rays → 6 pairs, 7 faces per cell —
//!     6 quadrilaterals (area 0.075192 each, angles 120/20/200/20) + one 12-gon
//!     core (area 2.146925, alternating 160°/140°). Min face area 7.519187e-2,
//!     min interior angle 20.0°.
//!   - class 1, θe = 10° (θK = 80°): 12 rays → 6 pairs, 7 faces per cell —
//!     6 quadrilaterals (area 0.331707 each, angles 120/80/80/80) + one 12-gon
//!     core (area 0.607834, alternating 20°/280°). Min face area 3.317070e-1,
//!     min interior angle 20.0°. No sliver flags at either angle (min area ≥
//!     1e-3, min angle ≥ 2° — the 280° reflex notches are large, not slivers).
//!
//! Symmetry (probed, tol 1e-6, polygon-set identity): both classes have a 180°
//! rotation about their hexagon center (class 0 at θe = 70°, class 1 at θe = 10°).
//! Neither class has a mirror reflection. The full two-class pattern — two
//! different 180°-symmetric motifs on a 60°-spaced column lattice — is invariant
//! under translations by the supercell basis and under 180° rotations about
//! class-0 and class-1 hexagon centers, with no mirror: wallpaper group P2.
//! The supercell basis [(3, √3), (0, √3)] measures as Rectangular (orthogonal
//! certificate u = (3, 0), v = (0, √3), |u|² = 9 ≠ |v|² = 3; no equal-length
//! 60°/120° basis exists), so the declared lattice kind is Rectangular — the
//! 2-hex rectangular supercell on top of the underlying hexagonal (6³) substrate.
//! P2 (180° rotation, no mirrors) is legal on any lattice kind.
//!
//! Wallpaper group P2 (180° rotation about each hexagon center, no mirrors);
//! rectangular supercell over a hexagonal substrate.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::lattice::{similarity_map, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// Kaplan contact angle for class 0 (even columns), degrees. The tests pin
/// THETA_E_0 == 90 − THETA_K_0.
pub const THETA_K_0: f64 = 20.0;
/// Engine ray angle for class 0: 90° − θK = 70°.
pub(crate) const THETA_E_0: f64 = 70.0;
/// Kaplan contact angle for class 1 (odd columns), degrees. The tests pin
/// THETA_E_1 == 90 − THETA_K_1.
pub const THETA_K_1: f64 = 80.0;
/// Engine ray angle for class 1: 90° − θK = 10°.
pub(crate) const THETA_E_1: f64 = 10.0;

/// Two-point truncation as a fraction of the substrate edge length.
/// δ = 0.0 — single-point contacts.
pub(crate) const DELTA: f64 = 0.0;

/// Substrate tile class 0 ('hex'), CCW, in-cell position (0, 0).
/// Unit flat-top hexagon copied verbatim from hankin_hex.rs (vertices on
/// the unit circle at k·60°).
pub(crate) static TILE_0: [Vec2; 6] = [
    Vec2::new(1.0, 0.0),
    Vec2::new(0.5, 0.8660254037844386),
    Vec2::new(-0.5, 0.8660254037844386),
    Vec2::new(-1.0, 0.0),
    Vec2::new(-0.5, -0.8660254037844386),
    Vec2::new(0.5, -0.8660254037844386),
];

/// Substrate tile class 1 ('hex'), CCW, in-cell position (3/2, √3/2).
/// Unit flat-top hexagon with the class-1 in-cell offset baked into the
/// vertex coordinates (the same tile geometry hankin_3_6_3_6.rs bakes into
/// its per-class tri tiles).
pub(crate) static TILE_1: [Vec2; 6] = [
    Vec2::new(1.0 + 1.5, 0.0 + 0.8660254037844386),
    Vec2::new(0.5 + 1.5, 0.8660254037844386 + 0.8660254037844386),
    Vec2::new(-0.5 + 1.5, 0.8660254037844386 + 0.8660254037844386),
    Vec2::new(-1.0 + 1.5, 0.0 + 0.8660254037844386),
    Vec2::new(-0.5 + 1.5, -0.8660254037844386 + 0.8660254037844386),
    Vec2::new(0.5 + 1.5, -0.8660254037844386 + 0.8660254037844386),
];

/// Template tiles in canonical class order (in-cell offsets baked in).
pub fn tiles() -> Vec<&'static [Vec2]> {
    vec![&TILE_0, &TILE_1]
}

/// Build the supercell cells in the **ray-only presentation**
/// (SUBSTRATE-SUPPRESSION, user directive 2026-12-02): the paired rays
/// of every hexagon instance (class 0 at θe = 70°, class 1 at θe = 10°)
/// are arranged globally over a supercell patch and the emitted cells
/// are the merged ray-bounded faces — no substrate hexagon outlines, no
/// per-hexagon flat class blobs (see [`hankin::build_cells_ray_faces`]).
/// Seeds are congruence-cluster ranks (shape colors); the two-angle
/// column structure stays legible through the polygon populations. The
/// per-class engine pairing and exact per-class partition remain the
/// construction scaffold and are asserted here.
pub fn hankin_hex_field_ah5() -> LatticeTiling {
    let lattice = [Vec2::new(3.0, 1.7320508075688772), Vec2::new(0.0, 1.7320508075688772)];
    let (cells, report) =
        hankin::build_cells_ray_faces(&[&TILE_0, &TILE_1], &[THETA_E_0, THETA_E_1], DELTA, lattice);
    assert!(report.complete, "ah-col-20-80: class pairing incomplete");
    for t in &report.per_tile {
        assert!(
            (t.area_sum - t.tile_area).abs() < 1e-9,
            "ah-col-20-80: class face partition inexact"
        );
    }
    LatticeTiling {
        id: "ah-col-20-80",
        name: "Hankin theta-field extreme columns (6³, 20/80)",
        description: "Two-angle contact-angle field on the regular hexagonal (6³) substrate: even columns at Kaplan contact angle 20° (engine θe = 70°), odd columns at 80° (engine θe = 10°), single-point contacts (δ = 0), supercell ⟨(3, √3), (0, √3)⟩ with two hexagons per unit cell — the extreme-column members of the 6³ two-angle Hankin field, ray-only presentation (the merged faces of the global ray arrangement are the tile set; the hexagon substrate is construction scaffolding and is not rendered). Wallpaper group P2 (180° rotation about each hexagon center, no mirrors); rectangular supercell over a hexagonal substrate (basis measures Rectangular: orthogonal certificate u = (3, 0), v = (0, √3), |u|² = 9 ≠ |v|² = 3, no equal-length 60°/120° basis exists).",
        lattice,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P2,
        lattice_kind: LatticeKind::Rectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}
