//! Hankin theta-field tricolor two-tone checkerboard (6³) — AH-7.
//!
//! A checkerboard-arranged version of the Hankin theta field on the regular
//! hexagonal (6³) substrate: a 3-hexagon supercell of the (m+2n) mod 3
//! tricoloring (`[(3,0),(1.5,3√3/2)]` basis) where the tricolor is mapped
//! to TWO contact angles — **class 0 (islands) → θa, classes 1 and 2
//! (alternating-θb hexagons) → θb** — with zero split (δ = 0, the
//! one-point construction). The construction is a STITCH with the
//! ray-only presentation (SUBSTRATE-SUPPRESSION user directive
//! 2026-12-02): the paired rays of all three classes at every lattice
//! instance are arranged jointly through
//! [`hankin::build_cells_ray_faces`] — the emitted cells are the merged
//! ray-bounded faces of the global arrangement (the hexagon substrate is
//! construction scaffolding and is not rendered), seeded by congruence
//! cluster (shape colors, classic Hankin presentation). The per-class
//! greedy pairing on the three shifted hexagon copies stays the
//! construction scaffold and is asserted per class.
//!
//! ## The checkerboard quality (why this is the "checkerboard" arrangement)
//!
//! The substrate coloring (m+2n) mod 3 is PROPER: zero same-class
//! adjacency (every hexagon's ring alternates the two other classes).
//! The two-tone mapping (class 0 → θa; classes 1,2 → θb) makes the
//! visible pattern a two-tone **checkerboard**:
//!
//! - Every class-1/2 hexagon's 6-neighbor ring ALTERNATES θa/θb (three
//!   θa island neighbors at 120° spacing, three θb neighbors between).
//! - Every class-0 hexagon is a θa ISLAND: never adjacent to another
//!   class-0 hexagon; its ring is uniformly θb.
//! - θa density exactly 1/3 (one third of the cells).
//! - Same-θ adjacencies exist ONLY between classes 1 and 2 (both θb) —
//!   the minimum same-tone-adjacency two-tone design on this substrate at
//!   the 1/3–2/3 split (there is no same-θ adjacency involving class 0).
//!
//! ## Angles (the convention trap)
//!
//! Kaplan's contact angle θK is measured from the edge; the engine's
//! `theta_e_deg` is the ray angle measured from the edge normal's frame,
//! i.e. **θe = 90° − θK**. The three cards:
//!
//! | card | θa (class 0) | θb (classes 1,2) | θe_a | θe_b |
//! |---|---|---|---|---|
//! | `ah-check-30-60` | 30° | 60° | 60° | 30° |
//! | `ah-check-45-60` | 45° | 60° | 45° | 30° |
//! | `ah-check-20-80` | 20° | 80° | 70° | 10° |
//!
//! Uniform baselines (the kit's comparison renders, NOT registered cards)
//! hold both classes at the same θK.
//!
//! ## Supercell coverage
//!
//! The lattice basis `[(3,0),(1.5,3√3/2)]` is the class-0 sublattice
//! ⟨2a1 − a2, a1 + a2⟩ of the hexagonal center lattice (a1 = (3/2,√3/2),
//! a2 = (0,√3)) — index 3, |det| = 9√3/2 (3 hexagons per cell). Class 0
//! (islands) occupies center (0,0), class 1 occupies the coset (1.5,√3/2),
//! class 2 occupies the coset (3.0,√3) — the three coset representatives
//! of the tricoloring, each hexagon carrying 1/3 of the supercell area
//! (3√3/2 each). Verified programmatically by the exact-table check (Σ
//! face areas = |det| = 9√3/2 to 1e-15; every interior edge shared by
//! exactly 2 cells; every interior vertex a 3-face 120°/120°/120°
//! multiset; fine-grid coverage with zero overlaps; strict ring
//! alternation; class-0 island property; zero non-1↔2 same-θ adjacency).
//!
//! ## Symmetry (p6m — measured class-tagged D6 probe, not assumed)
//!
//! Because the two-tone mapping collapses class 1 and class 2 into a
//! single θb character, the D6 symmetry that the three-class tricoloring
//! breaks (rot60/180/300, the odd-axis mirrors) no longer distinguishes
//! tiles: the two-tone pattern is preserved by all six rotations
//! (rot0/60/120/180/240/300 about a class-0 center) and all six mirrors
//! (refl0/30/60/90/120/150 through the same center), together with the
//! class-0 sublattice translations (3,0) and (1.5,3√3/2). Verified by
//! exact integer-arithmetic D6 probe (all 12 point elements preserve
//! the two-tone tag; full class is NOT preserved — only rot120/240 and
//! the even mirrors refl30/90/150, which is exactly the AH-1 tricolor
//! subgroup and is deliberately discarded here). Wallpaper group **p6m**
//! (p6m = primitive hexagonal cell + 6-fold rotations + 6 mirrors).
//!
//! ## Origin (honest label)
//!
//! Pillar-3 creative composition: two-tone coloring of the corrected
//! Avenue-B tricolor substrate (the arrangement of the contrasting tiles
//! is a checkerboard — the quality the user preferred over alternating
//! columns). Unproven status: no published validation exists for this
//! two-tone checkerboard field; the engine's per-class guarantees
//! (pairing completeness, exact face partition) are inherited, but the
//! composition is this card's own — a curated pillar-3 entry, not a
//! published construction.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// √3 (nearest double; the toolchain has no `SQRT_3` constant).
pub const SQ3: f64 = 1.7320508075688772;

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

/// Class-1 copy: the same hexagon translated to the in-cell coset position
/// (3/2, √3/2) — in-cell offsets baked into the vertex coordinates.
static TILE_0_SHIFTED_1: [Vec2; 6] = [
    Vec2::new(2.5, 0.8660254037844386),
    Vec2::new(2.0, 1.7320508075688772),
    Vec2::new(1.0, 1.7320508075688772),
    Vec2::new(0.5, 0.8660254037844386),
    Vec2::new(1.0, 0.0),
    Vec2::new(2.0, 0.0),
];

/// Class-2 copy: the same hexagon translated to the in-cell coset position
/// (3.0, √3) — in-cell offset baked into the vertex coordinates.
static TILE_0_SHIFTED_2: [Vec2; 6] = [
    Vec2::new(4.0, 1.7320508075688772),
    Vec2::new(3.5, 2.598076211353316),
    Vec2::new(2.5, 2.598076211353316),
    Vec2::new(2.0, 1.7320508075688772),
    Vec2::new(2.5, 0.8660254037844386),
    Vec2::new(3.5, 0.8660254037844386),
];

/// Template tiles in canonical class order: class 0 (islands, θa) at the
/// in-cell position (0, 0), class 1 (θb) at (3/2, √3/2), class 2 (θb) at
/// (3.0, √3). Classes 1 and 2 run the same engine angle (θb) but produce
/// the in-cell-positioned face sets that place the coset hexagons
/// exactly in their supercell cosets.
pub(crate) fn tiles() -> Vec<&'static [Vec2]> {
    vec![&TILE_0, &TILE_0_SHIFTED_1, &TILE_0_SHIFTED_2]
}

/// Supercell lattice of the tricolor two-tone checkerboard: the class-0
/// sublattice ⟨2a1 − a2, a1 + a2⟩ = ⟨(3,0),(1.5,3√3/2)⟩, |det| = 9√3/2.
pub const LATTICE: [Vec2; 2] = [
    Vec2::new(3.0, 0.0),
    Vec2::new(1.5, 2.598076211353316),
];

/// θa (Kaplan contact angle, degrees) for the class-0 islands.
/// Class 0 = `angles[0]`; classes 1 and 2 = `angles[1]`.
///
/// Build the supercell cells from two Kaplan contact angles (degrees):
/// `angles[0]` for the class-0 islands, `angles[1]` for classes 1 and 2.
/// In the ray-only presentation the paired rays of all three classes at
/// every lattice instance are arranged jointly through
/// [`hankin::build_cells_ray_faces`]; the returned cells are the merged
/// ray-bounded faces of the global arrangement (in-cell positioned —
/// per-class coset offsets are baked in), seeded by congruence cluster.
/// The returned [`HankinReport`]s are per-class scaffold reports (three
/// entries, each covering the class's single shifted hexagon: pairing
/// completeness and the exact per-class partition of the substrate tile
/// by its own faces, unchanged).
pub fn cells_for_angles(angles: [f64; 2]) -> (Vec<Cell>, [HankinReport; 3]) {
    let tiles = tiles();
    let theta_e: [f64; 3] = [90.0 - angles[0], 90.0 - angles[1], 90.0 - angles[1]];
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
        HankinReport {
            complete: report.per_tile[2].complete,
            per_tile: vec![report.per_tile[2]],
        },
    ];
    (cells, reports)
}

/// The three Kaplan contact angles (degrees) for the three cards.
pub const THETA_K_30_60: [f64; 2] = [30.0, 60.0];
pub const THETA_K_45_60: [f64; 2] = [45.0, 60.0];
pub const THETA_K_20_80: [f64; 2] = [20.0, 80.0];

/// The AH-7 card: Hankin theta-field tricolor two-tone checkerboard
/// (6³, θK 30°/60°). Class 0 (islands) θK = 30°, classes 1,2 θK = 60°.
pub fn ah_check_30_60() -> LatticeTiling {
    let (cells, reports) = cells_for_angles(THETA_K_30_60);
    for (class, report) in reports.iter().enumerate() {
        debug_assert!(
            report.complete,
            "hankin_hex_field_ah7: pairing incomplete for class {class}"
        );
        debug_assert!(
            report.per_tile.iter().all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
            "hankin_hex_field_ah7: face partition inexact for class {class}"
        );
    }
    LatticeTiling {
        id: "ah-check-30-60",
        name: "Hankin theta-field tricolor two-tone checkerboard (6³, 30/60)",
        description: "Hankin theta-field on the regular hexagonal (6³) substrate — the checkerboard arrangement of the two contrasting tiles on the corrected (m+2n) mod 3 tricoloring: class 0 (islands) at θK = 30°, classes 1 and 2 at θK = 60° (plain hexagon cores against full {6/2} hexagrams); every class-1/2 ring strictly alternates θa/θb, every class-0 hexagon is a θa island; one-point contacts (δ = 0), three hexagons per supercell ⟨(3,0),(1.5,3√3/2)⟩ (9√3/2 area), wallpaper group p6m (measured class-tagged D6 probe).",
        lattice: LATTICE,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The AH-7 card: Hankin theta-field tricolor two-tone checkerboard
/// (6³, θK 45°/60°). Class 0 (islands) θK = 45°, classes 1,2 θK = 60°.
pub fn ah_check_45_60() -> LatticeTiling {
    let (cells, reports) = cells_for_angles(THETA_K_45_60);
    for (class, report) in reports.iter().enumerate() {
        debug_assert!(
            report.complete,
            "hankin_hex_field_ah7: pairing incomplete for class {class}"
        );
        debug_assert!(
            report.per_tile.iter().all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
            "hankin_hex_field_ah7: face partition inexact for class {class}"
        );
    }
    LatticeTiling {
        id: "ah-check-45-60",
        name: "Hankin theta-field tricolor two-tone checkerboard (6³, 45/60)",
        description: "Hankin theta-field on the regular hexagonal (6³) substrate — the checkerboard arrangement of the two contrasting tiles on the corrected (m+2n) mod 3 tricoloring: class 0 (islands) at θK = 45°, classes 1 and 2 at θK = 60° (truncated-12-gon registers against full {6/2} hexagrams); every class-1/2 ring strictly alternates θa/θb, every class-0 hexagon is a θa island; one-point contacts (δ = 0), three hexagons per supercell ⟨(3,0),(1.5,3√3/2)⟩ (9√3/2 area), wallpaper group p6m (measured class-tagged D6 probe).",
        lattice: LATTICE,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The AH-7 card: Hankin theta-field tricolor two-tone checkerboard
/// (6³, θK 20°/80°). Class 0 (islands) θK = 20°, classes 1,2 θK = 80°.
pub fn ah_check_20_80() -> LatticeTiling {
    let (cells, reports) = cells_for_angles(THETA_K_20_80);
    for (class, report) in reports.iter().enumerate() {
        debug_assert!(
            report.complete,
            "hankin_hex_field_ah7: pairing incomplete for class {class}"
        );
        debug_assert!(
            report.per_tile.iter().all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
            "hankin_hex_field_ah7: face partition inexact for class {class}"
        );
    }
    LatticeTiling {
        id: "ah-check-20-80",
        name: "Hankin theta-field tricolor two-tone checkerboard (6³, 20/80)",
        description: "Hankin theta-field on the regular hexagonal (6³) substrate — the checkerboard arrangement of the two contrasting tiles on the corrected (m+2n) mod 3 tricoloring: class 0 (islands) at θK = 20°, classes 1 and 2 at θK = 80° (deep sliver registers against near-{6/2} hexagrams); every class-1/2 ring strictly alternates θa/θb, every class-0 hexagon is a θa island; one-point contacts (δ = 0), three hexagons per supercell ⟨(3,0),(1.5,3√3/2)⟩ (9√3/2 area), wallpaper group p6m (measured class-tagged D6 probe).",
        lattice: LATTICE,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// Uniform-angle baseline (NOT a registered card): the same supercell
/// stitch with both class groups at the same Kaplan contact angle
/// `theta_k_deg`. The kit renders it as the distinctness baseline.
pub fn uniform_baseline(theta_k_deg: f64) -> LatticeTiling {
    let (cells, _reports) = cells_for_angles([theta_k_deg, theta_k_deg]);
    LatticeTiling {
        id: "ah-check-uniform-baseline",
        name: "Uniform Hankin theta-field tricolor (6³)",
        description: "Uniform-angle variant of the ah-check-* stitch: all three classes at the same Kaplan contact angle — the kit's distinctness baseline, not a registered card.",
        lattice: LATTICE,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}
