//! Registered spaced-grid Hankin gap-grid cards (Experimental-primary,
//! Islamic family) — the visual-evaluation candidates from the
//! `.scratch/hankin-gap-grid/` experiment, exposed as distinct registry
//! ids so the GUI can render them at full resolution.
//!
//! Sixteen cards: the three spaced-hexagon family/delta rows, the four
//! spaced-dodecagon rows (triangular, square, triangular family row,
//! centred-square two-template), the two spaced-octagon rows, the three
//! oriented spaced-hexagon picks, and the four frontier uniform-member
//! rows (`g = 0.5`, `θ = 45°`, `δ = 0`). All use the additive outward-only
//! gap-grid entry [`hankin::build_cells_outward_gap_grid`] (global greedy
//! Kaplan pairing, no-re-entry filter).
//!
//! Honest status: every card is a pillar-3(b) creative composition using
//! existing Hankin machinery, **unproven** (finite-patch certification in
//! Python and/or Rust, not an infinite-plane proof). Experimental-primary
//! staging in the registry's Experimental tab and Islamic family;
//! `params` expose only the similarity `scale`/`rotation` — the gap `g`,
//! ray angle `θ`, split `δ`, and orientation `φ` are construction-time
//! constants (no parametric carrier is exposed for them).
//!
//! Symmetry declarations: the default/prototype points whose symmetry was
//! measured by the prototype modules' rep-set invariance tests carry that
//! measured group (`p6m`/`p4m`/`p6`); the three parameter-family rows whose
//! symmetry was not battery-measured in Rust are declared with the honest
//! `P1` placeholder (see the prototype module docs and `.scratch` manifests).

use std::sync::OnceLock;

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::hankin_gap_grid;
use super::hankin_gap_grid_dodec;
use super::hankin_gap_grid_oct;
use super::hankin_gap_grid_oriented;
use super::hankin_gap_grid_uniform;

/// Rebuild a constructor result under a registry id/name/description and
/// (where the row is unmeasured) an honest symmetry override.
fn relabel(
    base: LatticeTiling,
    id: &'static str,
    name: &'static str,
    description: &'static str,
    group: Option<WallpaperGroup>,
) -> LatticeTiling {
    LatticeTiling {
        id,
        name,
        description,
        lattice: base.lattice,
        cells: base.cells,
        offset: base.offset,
        group: group.unwrap_or(base.group),
        lattice_kind: base.lattice_kind,
        category: TilingCategory::Experimental,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

fn assemble(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    lattice: [Vec2; 2],
    cells: Vec<Cell>,
    group: WallpaperGroup,
    lattice_kind: LatticeKind,
) -> LatticeTiling {
    LatticeTiling {
        id,
        name,
        description,
        lattice,
        cells,
        offset: Vec2::ZERO,
        group,
        lattice_kind,
        category: TilingCategory::Experimental,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// Cached cells for the spaced-hexagon rows beyond the prototype default.
fn hex_cells(
    slot: &'static OnceLock<Vec<Cell>>,
    g: f64,
    theta_e_deg: f64,
    delta: f64,
) -> &'static [Cell] {
    slot.get_or_init(|| {
        hankin_gap_grid::hankin_hex_gap_grid_with_params(g, theta_e_deg, delta).cells
    })
}

/// Cached cells for the dodecagon triangular family row.
fn dod_tri_g1_cells() -> &'static [Cell] {
    static C: OnceLock<Vec<Cell>> = OnceLock::new();
    C.get_or_init(|| {
        hankin_gap_grid_dodec::hankin_dod_gap_grid_with_params(1.0, 51.6380338003, 0.0).cells
    })
}

/// Cached cells for the octagon `g = 1` family row.
fn oct_g1_cells() -> &'static [Cell] {
    static C: OnceLock<Vec<Cell>> = OnceLock::new();
    C.get_or_init(|| hankin_gap_grid_oct::hankin_oct_gap_grid_with_params(1.0, 45.0, 0.0).cells)
}

/// Spaced hexagons — primary cross-split candidate (`g = 1`, `θ = 45°`,
/// `δ = 0.25` cross). Symmetry measured `P6m`.
pub fn hankin_hex_gap_grid() -> LatticeTiling {
    relabel(
        hankin_gap_grid::hankin_hex_gap_grid(),
        "hankin-hex-gap-grid",
        "Spaced Hexagon Hankin Gap-Grid (g=1, θ=45°, δ=0.25 cross)",
        "Spaced regular hexagons (side 1) on the triangular centre lattice with edge-to-edge gap g = 1.0, outward-only Hankin rays at θ = 45° from the outward normal, cross two-point split δ = 0.25 (12 orbit faces per cell: one hex 18-gon 2.598076, six triangles 0.015625, three quads 0.28125, two octadecagons 1.464263; Σ = |det| = 6.4641016151377535). Built with the additive outward gap-grid entry (global greedy Kaplan pairing, no-re-entry filter), closing at k = 3. Symmetry measured p6m; Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P6m),
    )
}

/// Spaced hexagons at the δ = 0 family row (`g = 1`, `θ = 57.526341°`).
/// Symmetry measured `P6m` by the prototype module.
pub fn hankin_hex_gap_grid_d0() -> LatticeTiling {
    static C: OnceLock<Vec<Cell>> = OnceLock::new();
    assemble(
        "hankin-hex-gap-grid-d0-g1",
        "Spaced Hexagon Hankin Gap-Grid (g=1, δ=0, θ=57.526°)",
        "Spaced regular hexagons (side 1) on the triangular centre lattice with edge-to-edge gap g = 1.0, outward-only Hankin rays at θ = 57.526341° from the outward normal (the θ*(g,δ)−0.1° boundary-defining crossover point, exact value 57.526340873°), δ = 0 (6 orbit faces per cell: one hex 12-gon 2.598076, two 12-gons 0.785640, three diamonds 0.754553; Σ = |det| = 6.4641016151377535). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p6m; Experimental-primary, unproven pending visual evaluation.",
        hankin_gap_grid::lattice(1.0),
        hex_cells(&C, 1.0, 57.526340873, 0.0).to_vec(),
        WallpaperGroup::P6m,
        LatticeKind::Hexagonal,
    )
}

/// Spaced hexagons at a δ-anatomy cross row (`g = 1.5`, `δ = 0.45`,
/// `θ = 56.970432°`). Symmetry declared with the honest `P1` placeholder
/// (the prototype module did not battery-measure mirror closure for this
/// row).
pub fn hankin_hex_gap_grid_g1p5_cross() -> LatticeTiling {
    static C: OnceLock<Vec<Cell>> = OnceLock::new();
    assemble(
        "hankin-hex-gap-grid-g1p5-d0p45-cross",
        "Spaced Hexagon Hankin Gap-Grid (g=1.5, δ=0.45 cross, θ=56.970°)",
        "Spaced regular hexagons (side 1) on the triangular centre lattice with edge-to-edge gap g = 1.5, outward-only Hankin rays at θ = 56.970432° from the outward normal (the θ*(g,δ)−0.1° boundary-defining crossover point), cross two-point split δ = 0.45 (12 orbit faces per cell: one hex 18-gon 2.598076, six triangles 0.032913, three quads 1.121219, two 18-gons 1.443709; Σ = |det| = 9.046633369868303). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry is declared as the honest P1 placeholder (unmeasured in the Rust prototype); Experimental-primary, unproven pending visual evaluation.",
        hankin_gap_grid::lattice(1.5),
        hex_cells(&C, 1.5, 56.97043223996174, 0.45).to_vec(),
        WallpaperGroup::P1,
        LatticeKind::Hexagonal,
    )
}

/// Spaced dodecagons on the triangular lattice (`g = 0.6`, `θ = 45°`,
/// `δ = 0`). Symmetry measured `P6m`.
pub fn hankin_dod_gap_grid() -> LatticeTiling {
    relabel(
        hankin_gap_grid_dodec::hankin_dod_gap_grid(),
        "hankin-dod-gap-grid",
        "Spaced Dodecagon Hankin Gap-Grid, Triangular (g=0.6, θ=45°, δ=0)",
        "Spaced regular dodecagons (side 1) on the triangular centre lattice with edge-to-edge gap g = 0.6 (pitch P = 2a + g = 4.332051), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (12 orbit faces per cell: one dodecagon 24-gon 11.196152, two hexagons 0.767109, six octagons 0.497006, three squares 0.18; Σ = |det| = 16.25240794093612). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p6m; Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P6m),
    )
}

/// Spaced dodecagons on the square lattice (`g = 0.6`, `θ = 45°`,
/// `δ = 0`). Symmetry measured `P4m`.
pub fn hankin_dod_gap_grid_square() -> LatticeTiling {
    relabel(
        hankin_gap_grid_dodec::hankin_dod_gap_grid_square(),
        "hankin-dod-gap-grid-sq",
        "Spaced Dodecagon Hankin Gap-Grid, Square (g=0.6, θ=45°, δ=0)",
        "Spaced regular dodecagons (side 1) on the square centre lattice with edge-to-edge gap g = 0.6 (pitch P = 2a + g = 4.332051), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (12 orbit faces per cell: one dodecagon 24-gon 11.196152, one 16-gon 3.856462, four octagons 0.497006, two squares 0.18, four quads 0.341506; Σ = |det| = 18.766664199358168). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p4m; Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P4m),
    )
}

/// Spaced dodecagons on the triangular lattice at `g = 1` (`θ = 51.638°`,
/// `δ = 0`). Symmetry declared with the honest `P1` placeholder (Rust
/// prototype did not battery-measure mirror closure for this row).
pub fn hankin_dod_gap_grid_tri_g1() -> LatticeTiling {
    assemble(
        "hankin-dod-gap-grid-tri-g1",
        "Spaced Dodecagon Hankin Gap-Grid, Triangular (g=1, θ=51.638°, δ=0)",
        "Spaced regular dodecagons (side 1) on the triangular centre lattice with edge-to-edge gap g = 1.0 (pitch P = 2a + g = 4.732051), outward-only Hankin rays at θ = 51.638034° from the outward normal (the θ_c(g)−0.1° boundary-defining crossover point, exact value 51.6380338003°), δ = 0 (12 orbit faces per cell: one dodecagon 24-gon 11.196152, two hexagons 1.643703, three squares 0.631704, six octagons 0.502272; Σ = |det| = 19.392304845413264). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry declared P1 as an honest placeholder (unmeasured in the Rust prototype); Experimental-primary, unproven pending visual evaluation.",
        hankin_gap_grid_dodec::lattice(1.0),
        dod_tri_g1_cells().to_vec(),
        WallpaperGroup::P1,
        LatticeKind::Hexagonal,
    )
}

/// Spaced dodecagons on the centred-square lattice (`θ = 40°`, `δ = 0`,
/// vertex gap 0.6, two templates, 24 orbits). Symmetry measured `P4m`.
pub fn hankin_dod_gap_grid_centred() -> LatticeTiling {
    relabel(
        hankin_gap_grid_dodec::hankin_dod_gap_grid_centred(),
        "hankin-dod-gap-grid-centred",
        "Spaced Dodecagon Hankin Gap-Grid, Centred-Square (θ=40°, δ=0)",
        "Spaced regular dodecagons (side 1) on the centred-square lattice with vertex gap 0.6 (half-step s = 3.156315, basis (2s,0),(0,2s), two templates at (0,0) and (s,s)), outward-only Hankin rays at θ = 40° from the outward normal, δ = 0 (24 orbit faces per cell: two dodecagons 24-gon 11.196152, two 8-gons 3.038383, eight 8-gons 0.806910, four 8-gons 0.532588, eight squares 0.349323; Σ = |det| = 39.849294392926076). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p4m including the (s,s) centring translation; Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P4m),
    )
}

/// Spaced octagons on the square lattice (`g = 0.25`, `θ = 45°`,
/// `δ = 0`). Symmetry measured `P4m`.
pub fn hankin_oct_gap_grid() -> LatticeTiling {
    relabel(
        hankin_gap_grid_oct::hankin_oct_gap_grid(),
        "hankin-oct-gap-grid",
        "Spaced Octagon Hankin Gap-Grid (g=0.25, θ=45°, δ=0)",
        "Spaced regular octagons (side 1) on the square centre lattice with edge-to-edge gap g = 0.25 (pitch p = 1+√2+g = 2.664214), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (8 orbit faces per cell: one octagon 16-gon 4.828427, one quad 0.916053, four heptagons 0.322763, two small squares 0.03125; Σ = |det| = 7.098033905932737). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p4m; Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P4m),
    )
}

/// Spaced octagons at `g = 1` (`θ = 45°`, `δ = 0`). Symmetry declared
/// with the honest `P1` placeholder (Rust prototype measured only the
/// `g = 0.25` default; Python manifests did not battery-test symmetry).
pub fn hankin_oct_gap_grid_g1() -> LatticeTiling {
    assemble(
        "hankin-oct-gap-grid-g1",
        "Spaced Octagon Hankin Gap-Grid (g=1, θ=45°, δ=0)",
        "Spaced regular octagons (side 1) on the square centre lattice with edge-to-edge gap g = 1.0 (pitch p = 1+√2+g = 3.414214), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (8 orbit faces per cell: one octagon 16-gon 4.828427, one quad 2.914214, four heptagons 0.728553, two small squares 0.5; Σ = |det| = 11.65685424949238). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry declared P1 as an honest placeholder (unmeasured for this row); Experimental-primary, unproven pending visual evaluation.",
        hankin_gap_grid_oct::lattice(1.0),
        oct_g1_cells().to_vec(),
        WallpaperGroup::P1,
        LatticeKind::Square,
    )
}

/// Oriented spaced hexagons, default pick (`φ = 20°`, `g = 1`,
/// `θ = 61.2°`, `δ = 0`). Symmetry measured `P6` (rotations only).
pub fn hankin_hex_oriented_gap_grid() -> LatticeTiling {
    relabel(
        hankin_gap_grid_oriented::hankin_hex_oriented_gap_grid(),
        "hankin-hex-oriented-gap-grid",
        "Oriented Spaced Hexagon Hankin Gap-Grid (φ=20°, g=1, θ=61.2°)",
        "Oriented spaced regular hexagons (side 1, vertices at φ + 60°k, φ = 20°) on the triangular centre lattice with pitch P = 2cos(30°−φ) + g = 2.969616 (g = 1.0), outward-only Hankin rays at θ = 61.2° from the outward normal, δ = 0 (6 orbit faces per cell: one hexagon 12-gon 2.598076, two 6-gons 1.586203, three 8-gons 0.622221; Σ = |det| = 7.637145701862). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p6 (rotations only — reflection sends φ to 60°−φ); Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P6),
    )
}

/// Oriented spaced hexagons, `φ = 25°` pick (`g = 1`, `θ = 60.3°`,
/// `δ = 0`). Symmetry measured `P6`.
pub fn hankin_hex_oriented_gap_grid_phi25() -> LatticeTiling {
    relabel(
        hankin_gap_grid_oriented::hankin_hex_oriented_gap_grid_phi25(),
        "hankin-hex-oriented-gap-grid-phi25",
        "Oriented Spaced Hexagon Hankin Gap-Grid (φ=25°, g=1, θ=60.3°)",
        "Oriented spaced regular hexagons (side 1, vertices at φ + 60°k, φ = 25°) on the triangular centre lattice with pitch P = 2cos(30°−φ) + g = 2.992389 (g = 1.0), outward-only Hankin rays at θ = 60.3° from the outward normal, δ = 0 (6 orbit faces per cell: one hexagon 12-gon 2.598076, two 6-gons 1.853185, three 8-gons 0.483429; Σ = |det| = 7.754732937909). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p6 (rotations only); Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P6),
    )
}

/// Oriented spaced hexagons, `φ = 30°` cross pick (`g = 1`, `δ = 0.25`,
/// `θ = 39.0°`). Symmetry measured `P6m`.
pub fn hankin_hex_oriented_gap_grid_phi30_cross() -> LatticeTiling {
    relabel(
        hankin_gap_grid_oriented::hankin_hex_oriented_gap_grid_phi30_cross(),
        "hankin-hex-oriented-gap-grid-phi30-cross",
        "Oriented Spaced Hexagon Hankin Gap-Grid (φ=30°, g=1, δ=0.25 cross)",
        "Oriented spaced regular hexagons (side 1, vertices at φ + 60°k, φ = 30°) on the triangular centre lattice with pitch P = 2cos(30°−φ) + g = 3.0 (g = 1.0), outward-only Hankin rays at θ = 39.0° from the outward normal, cross two-point split δ = 0.25 (12 orbit faces per cell: one hexagon 18-gon 2.598076, three 12-gons 1.134525, two 6-gons 0.838403, six triangles 0.019295; Σ = |det| = 7.794228634060). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p6m; Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P6m),
    )
}

/// Frontier universal member, hexagon on the triangular lattice
/// (`g = 0.5`, `θ = 45°`, `δ = 0`). Symmetry measured `P6m`.
pub fn hankin_hex_uniform_gap_grid() -> LatticeTiling {
    relabel(
        hankin_gap_grid_uniform::hankin_hex_uniform_gap_grid(),
        "hankin-hex-uniform-gap-grid",
        "Uniform Spaced Hexagon Hankin Gap-Grid (g=0.5, θ=45°, δ=0)",
        "Frontier universal member: spaced regular hexagons (side 1, vertices at 30°+60°k) on the triangular centre lattice with pitch P = √3 + g = 2.232051 (g = 0.5), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (6 orbit faces per cell: one hexagon 12-gon 2.598076, two 12-gons 0.670753, three diamonds 0.125; Σ = |det| = 4.314582562299425). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p6m; Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P6m),
    )
}

/// Frontier universal member, octagon on the square lattice
/// (`g = 0.5`, `θ = 45°`, `δ = 0`). Symmetry measured `P4m`.
pub fn hankin_oct_uniform_gap_grid() -> LatticeTiling {
    relabel(
        hankin_gap_grid_uniform::hankin_oct_uniform_gap_grid(),
        "hankin-oct-uniform-gap-grid",
        "Uniform Spaced Octagon Hankin Gap-Grid (g=0.5, θ=45°, δ=0)",
        "Frontier universal member: spaced regular octagons (side 1, vertices at 22.5°+45°k) on the square centre lattice with pitch P = 1+√2 + g = 2.914214 (g = 0.5), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (8 orbit faces per cell: one octagon 16-gon 4.828427, one square 1.457107, four heptagons 0.489277, two diamonds 0.125; Σ = |det| = 8.492640687119284). Built with the additive outward gap-grid entry, closing at k = 3 (168 collinear head-on corridor pairs handled by the colinear-endpoint correction). Symmetry measured p4m; Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P4m),
    )
}

/// Frontier universal member, dodecagon on the triangular lattice
/// (`g = 0.5`, `θ = 45°`, `δ = 0`). Symmetry measured `P6m`.
pub fn hankin_dodec_tri_uniform_gap_grid() -> LatticeTiling {
    relabel(
        hankin_gap_grid_uniform::hankin_dodec_tri_uniform_gap_grid(),
        "hankin-dodec-tri-uniform-gap-grid",
        "Uniform Spaced Dodecagon Hankin Gap-Grid, Triangular (g=0.5, θ=45°, δ=0)",
        "Frontier universal member: spaced regular dodecagons (side 1, vertices at 15°+30°k) on the triangular centre lattice with pitch P = 2+√3 + g = 4.232051 (g = 0.5), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (12 orbit faces per cell: one dodecagon 24-gon 11.196152, two 6-gons 0.633975, six 8-gons 0.445272, three diamonds 0.125; Σ = |det| = 15.510734985006053). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p6m; Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P6m),
    )
}

/// Frontier universal member, dodecagon on the square lattice
/// (`g = 0.5`, `θ = 45°`, `δ = 0`). Symmetry measured `P4m`.
pub fn hankin_dodec_sq_uniform_gap_grid() -> LatticeTiling {
    relabel(
        hankin_gap_grid_uniform::hankin_dodec_sq_uniform_gap_grid(),
        "hankin-dodec-sq-uniform-gap-grid",
        "Uniform Spaced Dodecagon Hankin Gap-Grid, Square (g=0.5, θ=45°, δ=0)",
        "Frontier universal member: spaced regular dodecagons (side 1, vertices at 15°+30°k) on the square centre lattice with pitch P = 2+√3 + g = 4.232051 (g = 0.5), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (12 orbit faces per cell: one dodecagon 24-gon 11.196152, one 16-gon 3.316987, four 8-gons 0.445272, four quads 0.341506, two diamonds 0.125; Σ = |det| = 17.910254037844382). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p4m; Experimental-primary, unproven pending visual evaluation.",
        Some(WallpaperGroup::P4m),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use tess_core::tiling::Tiling;

    /// The sixteen registered gap-grid cards carry distinct registry ids,
    /// the Experimental category, the similarity parameters only, and the
    /// declared symmetry/lattice pair the per-tiling doc metadata repeats.
    #[test]
    fn sixteen_gap_grid_cards_have_distinct_metadata() {
        let cards = [
            hankin_hex_gap_grid(),
            hankin_hex_gap_grid_d0(),
            hankin_hex_gap_grid_g1p5_cross(),
            hankin_dod_gap_grid(),
            hankin_dod_gap_grid_square(),
            hankin_dod_gap_grid_tri_g1(),
            hankin_dod_gap_grid_centred(),
            hankin_oct_gap_grid(),
            hankin_oct_gap_grid_g1(),
            hankin_hex_oriented_gap_grid(),
            hankin_hex_oriented_gap_grid_phi25(),
            hankin_hex_oriented_gap_grid_phi30_cross(),
            hankin_hex_uniform_gap_grid(),
            hankin_oct_uniform_gap_grid(),
            hankin_dodec_tri_uniform_gap_grid(),
            hankin_dodec_sq_uniform_gap_grid(),
        ];
        let mut ids: Vec<&str> = cards.iter().map(|c| c.id()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 16, "sixteen distinct gap-grid ids");
        for c in &cards {
            assert_eq!(c.category(), TilingCategory::Experimental);
            assert_eq!(c.params().len(), 2, "{}: similarity params only", c.id());
            assert_eq!(c.params()[0].id, crate::lattice::SCALE_ID);
            assert_eq!(c.params()[1].id, crate::lattice::ROTATION_ID);
            assert!(c.lattice_basis().is_some(), "{}: lattice basis", c.id());
            assert_eq!(c.secondary_categories(), &[] as &[TilingCategory]);
            assert!(!c.description().contains("UNREGISTERED"), "{}", c.id());
        }
    }
}
