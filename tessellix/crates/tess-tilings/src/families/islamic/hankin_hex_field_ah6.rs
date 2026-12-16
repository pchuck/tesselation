//! Hankin theta-field mid columns (6³, θK 35°/60°) — AH-6.
//!
//! A column-coloring version of the Hankin theta field on the regular
//! hexagonal (6³) substrate: a 2-column supercell of unit hexagons
//! (`[(3,√3), (0,√3)]` basis) where the two column classes alternate the
//! Kaplan contact angle — class 0 (even column, m even) at θK = 35° and
//! class 1 (odd column, m odd) at θK = 60° — with zero split (δ = 0, the
//! one-point construction). The construction is a STITCH with the
//! ray-only presentation (SUBSTRATE-SUPPRESSION user directive
//! 2026-12-02): the paired rays of both classes at all lattice instances
//! are arranged jointly through
//! [`hankin::build_cells_ray_faces`] — the emitted cells are the merged
//! ray-bounded faces of the global arrangement (the hexagon substrate is
//! construction scaffolding and is not rendered), seeded by congruence
//! cluster (shape colors, classic Hankin presentation). The per-class
//! greedy pairing on the two shifted hexagon copies stays the
//! construction scaffold and is asserted per class.
//!
//! ## Angles (the convention trap)
//!
//! Kaplan's contact angle θK is measured from the edge; the engine's
//! `theta_e_deg` is the ray angle measured from the edge normal's frame,
//! i.e. **θe = 90° − θK**. This card is therefore built at **θe = 55°**
//! (class 0, θK = 35°) and **θe = 30°** (class 1, θK = 60°), δ = 0.
//! Uniform baselines (the kit's comparison renders, NOT registered
//! cards) hold both classes at the same θK — 45° (θe = 45°) and 60°
//! (θe = 30°).
//!
//! ## Supercell coverage
//!
//! The lattice basis `[(3, √3), (0, √3)]` is a basis of the "even/odd
//! column" lattice (3m, √3q) with (m, q) ∈ ℤ² — class 0 (even columns,
//! i = 2m) occupies centers (3p, √3q) and class 1 (odd columns, i = 2m+1)
//! occupies centers (3p+3/2, √3q + √3/2), exactly covering every center of
//! the flat-top hexagonal packing once (each class carries 1/2 the area:
//! 3√3/2 each). The supercell area is |det| = 3√3.
//!
//! ## Symmetry (pmm — argument, not a numerical probe)
//!
//! The 2-class column assignment breaks the substrate's 6-fold symmetry:
//! a 60° rotation (or 120°) about either class centre maps class 0 onto
//! class 1 (the two classes are different θK's — a geometric distinction,
//! not a colouring one, in the same sense as `hankin-hex-motifs`'s
//! rosette/star assignment), so rot60/rot120 are not symmetries, and a
//! 90° rotation fails because it maps the translation lattice onto
//! (0, 3) ∉ {(3, 0), (0, √3)}-spanned lattice vectors. Preserved exactly
//! by the construction: translations (3,0)/(0,√3); vertical mirrors x =
//! 3/2·k (all integer k — preserve even↔even / odd↔odd class parity);
//! horizontal mirrors y = k·√3/2; and rot180 about the class-0 centre
//! and axis crossings (e.g. (0,0), (3/2,0), (0, √3/2)). The preserved
//! group is wallpaper group **pmm**. (Consistent with the declaration in
//! `hankin-hex-motifs`, whose analysis uses the same class-assignment-
//! breaking mechanism; the full torus multiset probe was not re-run here.)
//!
//! ## 35° core regime (recorded by the kit)
//!
//! θK = 35° sits in the UNTESTED 30–45° transition band (plain hexagon
//! core → truncated 12-gon). The kit measures which regime the class-0
//! faces land in (via the sliver census and the core-face vertex
//! count) and records it in `REPORT.md` — NOT asserted here.
//!
//! ## Origin (honest label)
//!
//! Pillar-3 creative composition: two-angle column coloring of a
//! single existing Hankin θ-field substrate (the two-class supercell is
//! a column stitch, not a new engine). Unproven status: no published
//! validation exists for this two-angle column field; the engine's
//! per-class guarantees (pairing completeness, exact face partition)
//! are inherited, but the composition is this card's own — it is a
//! curated pillar-3 entry, not a published construction.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// √3 (nearest double; the toolchain has no `SQRT_3` constant).
pub const SQ3: f64 = 1.7320508075688772;

/// Kaplan contact angle, class 0 (even columns).
pub const THETA_K_CLASS_0: f64 = 35.0;
/// Kaplan contact angle, class 1 (odd columns).
pub const THETA_K_CLASS_1: f64 = 60.0;

/// Engine ray angle for class 0: 90° − θK = 90° − 35°.
pub const THETA_E_CLASS_0: f64 = 55.0;
/// Engine ray angle for class 1: 90° − θK = 90° − 60°.
pub const THETA_E_CLASS_1: f64 = 30.0;

/// Flat-top unit hexagon (edge 1), vertices at k·60°, CCW — copied
/// exactly from `hankin_hex.rs`.
static TILE_0: [Vec2; 6] = [
    Vec2::new(1.0, 0.0),
    Vec2::new(0.5, 0.8660254037844386),
    Vec2::new(-0.5, 0.8660254037844386),
    Vec2::new(-1.0, 0.0),
    Vec2::new(-0.5, -0.8660254037844386),
    Vec2::new(0.5, -0.8660254037844386),
];

/// Class-1 copy: the same hexagon translated to the in-cell position
/// (3/2, √3/2) — in-cell offsets baked into the vertex coordinates.
static TILE_0_SHIFTED_1: [Vec2; 6] = [
    Vec2::new(2.5, 0.8660254037844386),
    Vec2::new(2.0, 1.7320508075688772),
    Vec2::new(1.0, 1.7320508075688772),
    Vec2::new(0.5, 0.8660254037844386),
    Vec2::new(1.0, 0.0),
    Vec2::new(2.0, 0.0),
];

/// Template tiles in canonical class order: class 0 (θK 35°) at the
/// in-cell position (0, 0), class 1 (θK 60°) at (3/2, √3/2).
pub(crate) fn tiles() -> Vec<&'static [Vec2]> {
    vec![&TILE_0, &TILE_0_SHIFTED_1]
}

/// Supercell lattice basis [(3, √3), (0, √3)] (det 3√3).
const LATTICE: [Vec2; 2] = [
    Vec2::new(3.0, SQ3),
    Vec2::new(0.0, SQ3),
];

/// The supercell lattice basis, exposed for the parametric consolidation
/// (2026-12-15 directive): the merged column card's lattice IS this
/// basis — additive accessor, the constant stays private.
pub fn lattice() -> [Vec2; 2] {
    LATTICE
}

/// Build the supercell cells from two Kaplan contact angles (degrees),
/// one per class, in the **ray-only presentation** (SUBSTRATE-SUPPRESSION,
/// user directive 2026-12-02): the paired rays of both classes at all
/// lattice instances are arranged jointly and the emitted cells are the
/// merged ray-bounded faces (the hexagon substrate is scaffolding and is
/// not rendered), seeded by congruence cluster — see
/// [`hankin::build_cells_ray_faces`]. The returned [`HankinReport`]s are
/// per-class scaffold reports (each covers the class's single shifted
/// hexagon: pairing completeness and the exact per-class partition of
/// the substrate tile by its own faces, unchanged from the stitch era).
pub fn cells_for_angles(angles: [f64; 2]) -> (Vec<Cell>, [HankinReport; 2]) {
    let tiles = tiles();
    let theta_e = [90.0 - angles[0], 90.0 - angles[1]];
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

/// The AH-6 card: Hankin theta-field mid columns (6³, θK 35°/60°).
pub fn ah_col_35_60() -> LatticeTiling {
    let (cells, reports) = cells_for_angles([THETA_K_CLASS_0, THETA_K_CLASS_1]);
    for (class, report) in reports.iter().enumerate() {
        debug_assert!(
            report.complete,
            "hankin_hex_field_ah6: pairing incomplete for class {class}"
        );
        debug_assert!(
            report.per_tile.iter().all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
            "hankin_hex_field_ah6: face partition inexact for class {class}"
        );
    }
    LatticeTiling {
        id: "ah-col-35-60",
        name: "Hankin theta-field mid columns (6³, 35/60)",
        description: "Column-alternating Hankin theta field on the regular hexagonal (6³) substrate — the mid-column combo: class 0 (even columns) at Kaplan contact angle θK = 35°, class 1 (odd columns) at θK = 60°, δ = 0 (one-point construction), supercell basis [(3,√3),(0,√3)] (2 hexagons per cell, 3√3 area); ray-only presentation (the merged faces of the global ray arrangement are the tile set, the hexagon substrate is scaffolding and not rendered), seeds = congruence cluster; wallpaper group pmm.",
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

/// Uniform-angle baseline (NOT a registered card): the same supercell
/// stitch with both classes at the same Kaplan contact angle
/// `theta_k_deg`. The kit renders it to `ah-uniform-45.svg` /
/// `ah-uniform-60.svg` as distinctness baselines.
pub fn uniform_baseline(theta_k_deg: f64) -> LatticeTiling {
    let (cells, _reports) = cells_for_angles([theta_k_deg, theta_k_deg]);
    LatticeTiling {
        id: "ah-uniform-baseline",
        name: "Uniform Hankin theta-field mid columns (6³)",
        description: "Uniform-angle variant of the ah-col-35-60 stitch: both column classes at the same Kaplan contact angle — the kit's distinctness baseline, not a registered card.",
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
