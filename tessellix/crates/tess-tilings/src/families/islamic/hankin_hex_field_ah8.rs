//! AH-8 — "Orthogonal hexagons + complementary squares": `ah-hsq-60-60` and
//! `ah-hsq-60-90` (Hankin theta-field).
//!
//! Orthogonal-grid hexagon substrate: hexagons in a rectangular grid, with the
//! complementary rotated-45° squares filling the corners between them. The
//! two classes alternate the Kaplan contact angle at the per-class level —
//! the hexagons and the squares each carry their own θK field — on a supercell
//! of one hexagon + one square per lattice cell with the supercell basis
//! `[(3, 0), (0, √3)]` (rectangular lattice, det 3√3). The construction is a
//! STITCH with the ray-only presentation (SUBSTRATE-SUPPRESSION, user directive
//! 2026-12-02): the paired rays of both classes at every lattice instance are
//! arranged jointly through [`hankin::build_cells_ray_faces`] — the emitted
//! cells are the merged ray-bounded faces of the global arrangement (the
//! hexagon/square substrates are construction scaffolding and are not
//! rendered), seeded by congruence cluster (shape colors, classic Hankin
//! presentation). The per-class greedy pairing on the two in-cell tiles
//! stays the construction scaffold and is asserted per class.
//!
//! ## Substrate geometry (fully derived — see the kit pins)
//!
//! Hexagon (stretched flat-top, 6 verts CCW): (1.5, 0), (c, h), (−c, h),
//! (−1.5, 0), (−c, −h), (c, −h) with h = √3/2, c = (3−√3)/2 ≈ 0.634.
//! Interior angles 90° at the (±1.5, 0) vertices, 135° at the four (±c, ±h)
//! vertices. Slant edge length √(3/2), horizontal edge length 2c = 3−√3.
//! Square (rotated 45°, 4 verts CCW, bottom→right→top→left): (1.5, 0),
//! (3−c, h), (1.5, √3), (c, h) — center (1.5, √3/2). All slant edges at 45°,
//! side √(3/2), diagonal √3.
//!
//! - Hexagons chain vertically, sharing horizontal edges (length 2c).
//! - Every slant edge is shared by exactly one hexagon and one square.
//! - Horizontal hexagon neighbors touch at points (1.5+3i, √3j).
//! - Vertex configs: (hex,hex,sq) = 135°+135°+90° = 360° at (c, h)-type
//!   points; (hex,hex,sq,sq) = 4×90° = 360° at (1.5, 0)-type points.
//! - Per lattice cell: 1 hexagon + 1 square. Hexagon area 3√3 − 3/2, square
//!   area 3/2, sum 3√3 = |det| EXACT.
//!
//! ## Angles (the convention trap)
//!
//! Kaplan's contact angle θK is measured from the edge; the engine's
//! `theta_e_deg` is the ray angle measured from the edge normal's frame, i.e.
//! **θe = 90° − θK**. The two cards trade θK per class:
//!
//! - `ah-hsq-60-60`: θK = 60° for BOTH classes (θe = 30° each) — one
//!   continuous strap system flowing through hexagons AND squares;
//! - `ah-hsq-60-90`: hexagons θK = 60° (θe = 30°), squares θK = 90° (θe = 0°) —
//!   each square quarters into 4 congruent mini-diamonds (perpendicular side
//!   bisection), with kinks at slant-edge contacts.
//!
//! ## Square at θe = 0° (verified, not assumed)
//!
//! At θK = 90° the two rays per edge coincide (same start, same direction —
//! δ = 0). The greedy pairing still completes: the adjacent-edge candidates
//! (all tied at cost |centroid − edge midpoint| × 2) are picked before the
//! opposing-edge colinear-head-on candidates, yielding 4 segments from the
//! edge midpoints to the center — each midpoint→center segment is pushed
//! twice (once per duplicated ray pair) and the arrangement's edge dedup
//! collapses them into 4 quadrilateral faces, the square quartered into 4
//! mini-diamonds. The kit pins exactly this shape (4 quads, area 3/8 each).
//!
//! ## Symmetry (pmm — argument, not a numerical probe)
//!
//! The construction preserves translations (3, 0)/(0, √3); vertical mirrors
//! x = 1.5 + 3k (the hexagon centred at 0 maps to the one at 3, the square
//! about its own horizontal centerline); horizontal mirrors y = √3/2·m (the
//! hexagon at 0 maps to the one at √3, the square to itself). Composed with
//! the translations these give the rectangle/ray lattice group pmm. The two
//! substrate classes have disjoint shapes (6-gon vs 4-gon), so no symmetry
//! exchanges them. The declared lattice kind is Rectangular (basis
//! (3,0)/(0,√3) is orthogonal with unequal lengths), consistent with the
//! AH-5/AH-6 cards.
//!
//! ## Origin (honest label)
//!
//! Pillar-3 creative composition: a NEW substrate (orthogonal hexagon grid +
//! complementary rotated-45° squares) driven by the existing Hankin θ-field
//! engine via the stitch pattern (per-class scaffold tiles arranged jointly
//! through the public `build_cells_ray_faces` over the lattice). The substrate
//! derivation, the two θK assignments and the kink convention are this
//! card's own — it is a curated pillar-3 entry, not a published construction.
//! Unproven: no published validation exists for this card; the engine's
//! per-class guarantees (pairing completeness, exact face partition) are
//! inherited.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// √3 (nearest double; the toolchain has no `SQRT_3` constant).
pub const SQ3: f64 = 1.7320508075688772;

/// Kaplan contact angle, class 0 (hexagons).
pub const THETA_K_HEX: f64 = 60.0;
/// Kaplan contact angle, class 1 (squares) — card `ah-hsq-60-90`; the
/// `ah-hsq-60-60` card holds this at 60.0.
pub const THETA_K_SQ: f64 = 90.0;

/// h = √3/2.
const H: f64 = 0.8660254037844386;
/// c = (3−√3)/2 ≈ 0.634.
const C: f64 = 0.6339745962155614;

/// Stretched flat-top hexagon (edge layout per the derived table), vertices
/// CCW, at in-cell position (0, 0). Interior angles 90° at (±1.5, 0), 135°
/// at the four (±c, ±h) vertices.
static TILE_HEX: [Vec2; 6] = [
    Vec2::new(1.5, 0.0),
    Vec2::new(C, H),
    Vec2::new(-C, H),
    Vec2::new(-1.5, 0.0),
    Vec2::new(-C, -H),
    Vec2::new(C, -H),
];

/// Rotated-45° square (center (1.5, √3/2)), vertices CCW: bottom→right→top→left.
/// Side √(3/2), diagonal √3, all slant edges at 45°.
static TILE_SQ: [Vec2; 4] = [
    Vec2::new(1.5, 0.0),
    Vec2::new(3.0 - C, H),
    Vec2::new(1.5, SQ3),
    Vec2::new(C, H),
];

/// Template tiles in canonical class order: class 0 (hexagon) at the origin,
/// class 1 (square) at its in-cell position (1.5, √3/2).
pub(crate) fn tiles() -> Vec<&'static [Vec2]> {
    vec![&TILE_HEX, &TILE_SQ]
}

/// Supercell lattice basis [(3, 0), (0, √3)] (det 3√3).
const LATTICE: [Vec2; 2] = [Vec2::new(3.0, 0.0), Vec2::new(0.0, SQ3)];

/// Build the supercell cells from two Kaplan contact angles (degrees), one
/// per class (hexagon, square). In the ray-only presentation the paired
/// rays of both classes at every lattice instance are arranged jointly
/// through [`hankin::build_cells_ray_faces`]; the returned cells are the
/// merged ray-bounded faces of the global arrangement (in-cell positioned —
/// per-class in-cell offsets are baked in), seeded by congruence cluster.
/// The returned [`HankinReport`]s are per-class scaffold reports (two
/// entries, each covering the class's single tile: pairing completeness and
/// the exact per-class partition of the substrate tile by its own faces,
/// unchanged).
pub fn cells_for_angles(angles: [f64; 2]) -> (Vec<Cell>, [HankinReport; 2]) {
    let tiles = tiles();
    let theta_e: [f64; 2] = [90.0 - angles[0], 90.0 - angles[1]];
    let (cells, report) = hankin::build_cells_ray_faces(&tiles, &theta_e, 0.0, LATTICE);
    let reports = [
        HankinReport {
            complete: report.per_tile[0].complete,
            per_tile: vec![report.per_tile[0]],
        },
        HankinReport {
            complete: report.per_tile[1].complete,
            per_tile: vec![report.per_tile[1]],
        },
    ];
    (cells, reports)
}

/// The AH-8 card `ah-hsq-60-60`: one continuous strap system — both classes at
/// θK = 60°, δ = 0 (one-point construction), supercell basis [(3, 0), (0, √3)]
/// (1 hexagon + 1 square per cell, 3√3 area), seeds = congruence cluster.
pub fn ah_hsq_60_60() -> LatticeTiling {
    let (cells, reports) = cells_for_angles([THETA_K_HEX, THETA_K_HEX]);
    for (class, report) in reports.iter().enumerate() {
        debug_assert!(
            report.complete,
            "hankin_hex_field_ah8: pairing incomplete for class {class}"
        );
        debug_assert!(
            report.per_tile.iter().all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
            "hankin_hex_field_ah8: face partition inexact for class {class}"
        );
    }
    LatticeTiling {
        id: "ah-hsq-60-60",
        name: "Hankin theta-field orthogonal hexagons (60/60)",
        description: "Orthogonal-grid Hankin theta field: stretched hexagons in a rectangular grid with complementary rotated-45° squares in the corners, both classes at Kaplan contact angle θK = 60° (δ = 0), supercell basis [(3,0),(0,√3)] (1 hexagon + 1 square per cell, 3√3 area), seeds = congruence cluster; one continuous strap system flowing through hexagons and squares alike.",
        lattice: LATTICE,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::Pmm,
        lattice_kind: LatticeKind::Rectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The AH-8 card `ah-hsq-60-90`: hexagons θK = 60°, squares θK = 90°
/// (perpendicular side bisection — each square quarters into 4 mini-diamonds),
/// δ = 0, supercell basis [(3, 0), (0, √3)].
pub fn ah_hsq_60_90() -> LatticeTiling {
    let (cells, reports) = cells_for_angles([THETA_K_HEX, THETA_K_SQ]);
    for (class, report) in reports.iter().enumerate() {
        debug_assert!(
            report.complete,
            "hankin_hex_field_ah8: pairing incomplete for class {class}"
        );
        debug_assert!(
            report.per_tile.iter().all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
            "hankin_hex_field_ah8: face partition inexact for class {class}"
        );
    }
    LatticeTiling {
        id: "ah-hsq-60-90",
        name: "Hankin theta-field orthogonal hexagons (60/90)",
        description: "Orthogonal-grid Hankin theta field: stretched hexagons in a rectangular grid with complementary rotated-45° squares in the corners — hexagons at Kaplan contact angle θK = 60°, squares at θK = 90° (perpendicular side bisection, quartering each square into 4 mini-diamonds, kinks at the slant-edge contacts), δ = 0, supercell basis [(3,0),(0,√3)] (1 hexagon + 1 square per cell, 3√3 area), seeds = congruence cluster.",
        lattice: LATTICE,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::Pmm,
        lattice_kind: LatticeKind::Rectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// Uniform-angle baseline (NOT a registered card): the same substrate stitch with
/// both classes at the same Kaplan contact angle `theta_k_deg`. The kit renders
/// it to `ah-hsq-uniform-*.svg` as the distinctness baseline.
pub fn uniform_baseline(theta_k_deg: f64) -> LatticeTiling {
    let (cells, _reports) = cells_for_angles([theta_k_deg, theta_k_deg]);
    LatticeTiling {
        id: "ah-hsq-uniform-baseline",
        name: "Uniform Hankin theta-field orthogonal hexagons",
        description: "Uniform-angle variant of the ah-hsq stitch: hexagons and squares both at the same Kaplan contact angle — the kit's distinctness baseline, not a registered card.",
        lattice: LATTICE,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::Pmm,
        lattice_kind: LatticeKind::Rectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}
