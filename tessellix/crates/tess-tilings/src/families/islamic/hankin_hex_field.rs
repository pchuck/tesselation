//! Hankin's method (Kaplan dissertation §3.4) — θ-FIELD variants on the
//! regular hexagonal (6³) substrate: each hexagon class carries its own
//! greedy-inference contact angle, so the strap crosses every shared
//! edge midpoint but BENDS there by |θᵢ − θⱼ| (the kink signature),
//! while continuing straight (the clean X) within a class.
//!
//! Design record: `.scratch/pane-rebuild/ORIGINAL-AVENUES.md` (θ-as-field
//! theorem, corrected coloring math); briefs: AH-1..AH-4 of
//! `.scratch/pane-rebuild/AH-BRIEFS.md`. The engine machinery (pairing,
//! arrangement, canonicalization) is the existing [`hankin`] greedy
//! engine extended by the per-class field entry
//! [`hankin::build_cells_theta_field`]; the composition — colorings +
//! supercells + prescribed angle combos — is the new work.
//!
//! ## Substrate and colorings
//!
//! Unit flat-top hexagons [`hankin_hex::TILE_0`] with centers on the
//! triangular lattice m·a1 + n·a2, a1 = (3/2, √3/2), a2 = (0, √3)
//! (the [`hankin_hex`] lattice). Two colorings, both class-transitive
//! sublattices of the center lattice:
//!
//! * **Tricoloring** `c(m,n) = (m + 2n) mod 3` — all six edge-neighbors
//!   differ and every lattice vertex hosts all three classes (a proper
//!   3-coloring of the dual triangular lattice; a 2-coloring is
//!   impossible because the adjacency graph carries 3-cycles). The
//!   class-0 sublattice is ⟨2a1 − a2, a1 + a2⟩ = ⟨(3,0),(1.5,3√3/2)⟩,
//!   hexagonal, index 3; coset representatives (0,0), a1, 2a1.
//! * **Column coloring** `c(m,n) = m mod 2` — vertical stacks share a
//!   class through the flat top/bottom edges (straight straps run
//!   vertically), slanted inter-column edges kink. The class-0
//!   sublattice is ⟨(3,0),(0,√3)⟩, rectangular, index 2; coset
//!   representatives (0,0), a1.
//!
//! Emission (ray-only presentation, SUBSTRATE-SUPPRESSION user directive
//! 2026-12-02): k copies of TILE_0 at the class coset representatives
//! with the class field angle through [`hankin::build_cells_ray_faces`]
//! — the rendered cells are the faces of the GLOBAL motif arrangement
//! (all paired rays of all instances arranged jointly, substrate hexagon
//! boundary curves dropped), so where two per-tile faces shared a
//! substrate edge they merge into the one polygon the rays bound: the
//! render shows only the polygons the rays produce (classic Hankin
//! presentation, the khatam/weave precedent). Seeds are congruence-cluster
//! ranks (shape colors, like every classic hankin card); the coloring
//! stays legible through the polygon populations of the columns/classes.
//! The per-class greedy pairing and exact per-class partition remain the
//! construction scaffold and are asserted per class. All cards are
//! one-point constructions (δ = 0) at `--decoration outline`.
//!
//! ## Angle law
//!
//! The briefs prescribe Kaplan contact angles θK from the edge; the
//! engine takes θe = 90° − θK from the edge normal's frame (the
//! `hankin_hex` pin THETA_E_DEG == 90 − THETA_K_DEG). The documented
//! hexagon closure sweep (θK = 30°/45°/60°/67.5° complete, 90°
//! degenerate) was measured on the `hankin-3-6-3-6` hexagon class — the
//! same unit hexagon, and the pairing is per-tile, so the field cards
//! inherit it; the AH kit re-proves it per class (gate 1).
//!
//! ## Symmetry (measured, not assumed)
//!
//! The AH kit (`tess-tilings/tests/hankin_hex_field_ah.rs`) runs the
//! class-tagged D6 face-multiset probe (the `hankin-3-6-3-6` ±5-window
//! law, 1e-6 quantization) on each card about a class-0 hexagon center:
//! the tricolorings keep the 6-element subgroup {e, rot120, rot240 and
//! the three mirrors through the class-0 center} on a hexagonal period
//! lattice → **p3m1**; the column colorings keep the 4-element subgroup
//! {e, rot180, mirror-x, mirror-y} on the rectangular period lattice
//! ⟨(3,0),(0,√3)⟩ → **pmm**. The probe output is recorded verbatim in
//! `.scratch/pane-rebuild/ah-field/REPORT.md`.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::hankin_hex;

/// Single-point contacts on every field card (no two-point split).
pub(crate) const DELTA: f64 = 0.0;

/// Coset representatives: class k is placed at REPS[k] inside the
/// supercell — (0,0), a1, 2a1.
const REPS: [Vec2; 3] = [
    Vec2::ZERO,
    Vec2::new(1.5, 0.8660254037844386),
    Vec2::new(3.0, 1.7320508075688772),
];

/// Supercell lattice of the tricolorings: class-0 sublattice
/// ⟨2a1 − a2, a1 + a2⟩ = ⟨(3,0),(1.5,3√3/2)⟩, |det| = 9√3/2 (3 hexagons).
const TRICOLOR_LATTICE: [Vec2; 2] = [
    Vec2::new(3.0, 0.0),
    Vec2::new(1.5, 2.598076211353316),
];

/// Supercell lattice of the column colorings: class-0 sublattice
/// ⟨2a1 − a2, a2⟩ = ⟨(3,0),(0,√3)⟩, det = 3√3 (2 hexagons).
const COLUMN_LATTICE: [Vec2; 2] = [Vec2::new(3.0, 0.0), Vec2::new(0.0, 1.7320508075688772)];

/// The tricoloring supercell lattice, exposed for the parametric
/// consolidation (2026-12-15 directive): additive accessor, the constant
/// stays private.
pub fn tricolor_lattice() -> [Vec2; 2] {
    TRICOLOR_LATTICE
}

/// The column-coloring supercell lattice, exposed for the parametric
/// consolidation (2026-12-15 directive): additive accessor, the constant
/// stays private.
pub fn column_lattice() -> [Vec2; 2] {
    COLUMN_LATTICE
}

/// Build the supercell cells for one field in the **ray-only
/// presentation** (SUBSTRATE-SUPPRESSION, user directive 2026-12-02):
/// k copies of TILE_0 at their coset representatives with the per-class
/// angle, emitted through [`hankin::build_cells_ray_faces`] — the faces
/// of the global motif arrangement (substrate hexagons merged away), so
/// the render shows only the polygons the rays produce. Completeness of
/// the prescribed combo is asserted per class from the engine report: an
/// incomplete combo is a named refusal, never a silent angle swap. The
/// exact partition is the ray-face orbit identity asserted inside the
/// engine (Σ representative areas = |det lattice|).
pub(crate) fn field_cells(theta_e: &[f64], lattice: [Vec2; 2]) -> Vec<Cell> {
    let k = theta_e.len();
    assert!((1..=3).contains(&k), "field classes are 2 (columns) or 3 (tricolor)");
    // Class templates: TILE_0 at each class's in-cell offset, so patch
    // translates of the basis reproduce the coloring exactly.
    let placed: Vec<Vec<Vec2>> = (0..k)
        .map(|class| hankin_hex::TILE_0.iter().map(|p| *p + REPS[class]).collect())
        .collect();
    let tiles: Vec<&[Vec2]> = placed.iter().map(|t| &t[..]).collect();
    let (cells, report) = hankin::build_cells_ray_faces(&tiles, theta_e, DELTA, lattice);
    for class in 0..k {
        let t = &report.per_tile[class];
        assert!(t.complete, "hankin theta-field class {class} pairing incomplete at θe = {}°", theta_e[class]);
        assert!(
            (t.area_sum - t.tile_area).abs() < 1e-9,
            "hankin theta-field class {class} partition inexact at θe = {}°", theta_e[class]
        );
    }
    cells
}

/// One field card.
fn field_tiling(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    theta_e: &'static [f64],
    lattice: [Vec2; 2],
    group: WallpaperGroup,
    lattice_kind: LatticeKind,
) -> LatticeTiling {
    LatticeTiling {
        id,
        name,
        description,
        lattice,
        cells: field_cells(theta_e, lattice),
        offset: Vec2::ZERO,
        group,
        lattice_kind,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// AH-1 "Tricolor sweep": tricoloring, θK = 30°/45°/60° (engine θe =
/// 60°/45°/30°) — plain hexagon cores, truncated-12-gon registers and
/// full {6/2} hexagrams, every vertex hosting all three characters;
/// kink spectrum 15°/30°/15°.
pub fn ah_3col_30_45_60() -> LatticeTiling {
    field_tiling(
        "ah-3col-30-45-60",
        "Hankin theta-field tricolor sweep (6³, 30/45/60)",
        "Hankin theta-field on the regular hexagonal (6³) substrate — a per-class greedy-inference contact angle over the (m+2n) mod 3 tricoloring: class angles θK 30°/45°/60° (plain hexagon cores, truncated-12-gon registers, full {6/2} hexagrams) meet at every lattice vertex; straps bend 15°/30°/15° at every inter-class midpoint and run straight within a class; one-point contacts (δ = 0), three hexagons per supercell ⟨(3,0),(1.5,3√3/2)⟩, wallpaper group p3m1 (measured class-tagged D6 probe).",
        &[60.0, 45.0, 30.0],
        TRICOLOR_LATTICE,
        WallpaperGroup::P3m1,
        LatticeKind::Hexagonal,
    )
}

/// AH-2 "Tricolor stars": tricoloring, θK = 45°/60°/67.5° (engine θe =
/// 45°/30°/22.5°) — three star registers of increasing sharpness;
/// gentlest kink spectrum of the round, 7.5°/15°/22.5°.
pub fn ah_3col_45_60_67p5() -> LatticeTiling {
    field_tiling(
        "ah-3col-45-60-67p5",
        "Hankin theta-field tricolor stars (6³, 45/60/67.5)",
        "Hankin theta-field on the regular hexagonal (6³) substrate — a per-class greedy-inference contact angle over the (m+2n) mod 3 tricoloring: class angles θK 45°/60°/67.5° (truncated-12-gon registers, {6/2} hexagrams, 45°-notch stars); the gentlest kink spectrum of the round, 7.5°/15°/22.5° at the inter-class midpoints; one-point contacts (δ = 0), three hexagons per supercell ⟨(3,0),(1.5,3√3/2)⟩, wallpaper group p3m1 (measured class-tagged D6 probe).",
        &[45.0, 30.0, 22.5],
        TRICOLOR_LATTICE,
        WallpaperGroup::P3m1,
        LatticeKind::Hexagonal,
    )
}

/// AH-3 "Duotone columns": column coloring, θK = 45°/60° (engine θe =
/// 45°/30°) — two registers in vertical columns, 15° kinks at every
/// slanted inter-column edge; the 1D-field control.
pub fn ah_col_45_60() -> LatticeTiling {
    field_tiling(
        "ah-col-45-60",
        "Hankin theta-field duotone columns (6³, 45/60)",
        "Hankin theta-field on the regular hexagonal (6³) substrate — a per-class greedy-inference contact angle over the m mod 2 column coloring: class angles θK 45°/60° in alternating vertical columns; straps run straight up the shared flat vertical edges and kink 15° at every slanted inter-column midpoint; one-point contacts (δ = 0), two hexagons per rectangular supercell ⟨(3,0),(0,√3)⟩, wallpaper group pmm (measured class-tagged D6 probe).",
        &[45.0, 30.0],
        COLUMN_LATTICE,
        WallpaperGroup::Pmm,
        LatticeKind::Rectangular,
    )
}

/// AH-4 "Contrast columns": column coloring, θK = 30°/60° (engine θe =
/// 60°/30°) — plain hexagon-core columns against full hexagram columns,
/// 30° kinks at every column boundary; the extreme case of the round.
pub fn ah_col_30_60() -> LatticeTiling {
    field_tiling(
        "ah-col-30-60",
        "Hankin theta-field contrast columns (6³, 30/60)",
        "Hankin theta-field on the regular hexagonal (6³) substrate — a per-class greedy-inference contact angle over the m mod 2 column coloring: class angles θK 30°/60° (plain hexagon-core columns against full {6/2} hexagram columns); 30° kinks at every column-boundary midpoint; one-point contacts (δ = 0), two hexagons per rectangular supercell ⟨(3,0),(0,√3)⟩, wallpaper group pmm (measured class-tagged D6 probe).",
        &[60.0, 30.0],
        COLUMN_LATTICE,
        WallpaperGroup::Pmm,
        LatticeKind::Rectangular,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_cards_close_and_partition_exactly() {
        // Construction-time asserts already run for every registered
        // card; this names the failure from the test side too, and pins
        // the ray-face orbit identity: Σ representative areas = |det|.
        for (t, lattice) in [
            (ah_3col_30_45_60(), TRICOLOR_LATTICE),
            (ah_3col_45_60_67p5(), TRICOLOR_LATTICE),
            (ah_col_45_60(), COLUMN_LATTICE),
            (ah_col_30_60(), COLUMN_LATTICE),
        ] {
            assert!(!t.cells.is_empty(), "{}: empty supercell", t.id);
            let det = lattice[0].cross(lattice[1]).abs();
            let area: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
            assert!(
                (area - det).abs() < 1e-12 * det,
                "{}: ray-face orbits sum {area} vs |det| {det}",
                t.id
            );
        }
    }

    #[test]
    fn field_cards_show_multiple_shape_classes() {
        // Ray-only emission seeds by congruence cluster (shape), not by
        // class id: the polygon populations carry the coloring. Every
        // field card must show at least two distinct shape colors.
        for t in [ah_3col_30_45_60(), ah_3col_45_60_67p5(), ah_col_45_60(), ah_col_30_60()] {
            let mut seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
            seeds.sort_unstable();
            seeds.dedup();
            assert!(seeds.len() >= 2, "{}: single shape color", t.id);
            assert_eq!(seeds, (0..seeds.len() as u32).collect::<Vec<_>>(), "{}: seeds are cluster ranks 0..k-1", t.id);
        }
    }
}
