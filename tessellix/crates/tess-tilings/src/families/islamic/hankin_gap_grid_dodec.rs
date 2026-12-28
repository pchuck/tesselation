//! UNREGISTERED PROTOTYPE — spaced-dodecagon Hankin gap-grid card
//! `hankin-dod-gap-grid` (not in any `TILINGS` table; no registry,
//! census, or docs surface is touched by this module).
//!
//! Companion to [`super::hankin_gap_grid`] for the certified
//! spaced-dodecagon candidate (`.scratch/hankin-gap-grid/strong-dodec/
//! CELLS.md`, cross-checked against the Rust entry in
//! `examples/hankin_family_probe.rs`): a regular dodecagon of side 1
//! (vertices at `15° + 30°k`, CCW, the landed `hankin_dod_field::
//! TILE_DOD`), replicated on the triangular centre lattice
//! `a1 = (P, 0)`, `a2 = (P/2, P√3/2)` with pitch `P = 2a + g` and
//! apothem `a = 1/(2 tan15°) = (2+√3)/2`, so facing edges keep a
//! `g`-wide gap. Every edge fires two outward rays (δ = 0: both from
//! the edge midpoint, leans `±θ` from the outward normal) and the
//! rays are paired globally under the Kaplan cost law with the
//! no-re-entry filter of [`hankin::build_cells_outward_gap_grid`].
//!
//! Certified default point: `g = 0.6`, `θ = 45°`, `δ = 0`.
//! Orbit census (12 representatives, Σ areas = `|det|` =
//! `16.252407940936120`): 1 dodecagon 24-gon `11.196152422706632`
//! (`3(2+√3)`, the template split at the 12 ray starts), 2 hexagons
//! `0.767109261420829` (`(363 − 121√3)/200`), 6 octagons
//! `0.497006165897972` (`(103√3 − 79)/200`), 3 squares `0.18`
//! (`g²/2`, side `g/√2`). The entry closes at `k = 3` with
//! `interior_stranded = 0`.
//!
//! Symmetry is **measured** (rep-set invariance under 60°/120°
//! rotations and the x-axis mirror, modulo the lattice — see
//! `measured_symmetry_p6m` in the tests) → `P6m` on the hexagonal
//! lattice. `params` expose only the similarity `scale`/`rotation`;
//! `g`, `θ`, `δ` are construction-time constants, settable through
//! [`hankin_dod_gap_grid_with_params`] (triangular lattice) or
//! [`hankin_dod_gap_grid_square`] (square lattice). A real registry
//! landing would still need a `TILINGS` row, classification arm,
//! `LATTICE_ORDER` entry, census pins, and docs — see
//! `CARD-PROTOTYPE-2.md` in scratch.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin::{self, OutwardGapReport};
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::hankin_dod_field::TILE_DOD;

/// Certified default interstitial gap (edge-to-edge clearance).
pub const GAP: f64 = 0.6;
/// Certified default ray angle from the outward normal (degrees).
pub const THETA_E_DEG: f64 = 45.0;
/// Certified default two-point split (δ = 0: single midpoint starts).
pub const DELTA: f64 = 0.0;
/// Closing-patch search ceiling passed to the entry (it scans upward
/// from `k = 3` and returns the first closing `k`; the certified
/// point closes at `k = 3`).
pub const KMAX: i64 = 4;
/// Registry-style id of the (unregistered) prototype card.
pub const ID: &str = "hankin-dod-gap-grid";

/// Apothem of the side-1 dodecagon: `1/(2 tan15°) = (2+√3)/2`
/// (decimal literal, byte-equal to `TILE_DOD`'s coordinates).
pub const APOTHEM: f64 = 1.8660254037844386;
/// Dodecagon area `3(2+√3)` (side 1).
pub const DOD_AREA: f64 = 11.196152422706632;

/// Pitch for gap `g`: `P = 2a + g` (flat-to-flat neighbour distance).
pub fn pitch(g: f64) -> f64 {
    2.0 * APOTHEM + g
}

/// Triangular centre lattice for gap `g`: `a1 = (P, 0)`,
/// `a2 = (P/2, P√3/2)`. At `g = 0.6`: `P = 4.332050807568877`,
/// `|det| = P²√3/2 = 16.252407940936120`.
pub fn lattice(g: f64) -> [Vec2; 2] {
    let p = pitch(g);
    [Vec2::new(p, 0.0), Vec2::new(p / 2.0, p * 3f64.sqrt() / 2.0)]
}

/// Square centre lattice for gap `g`: `a1 = (P, 0)`, `a2 = (0, P)`.
pub fn lattice_square(g: f64) -> [Vec2; 2] {
    let p = pitch(g);
    [Vec2::new(p, 0.0), Vec2::new(0.0, p)]
}

/// Build the orbit cells for `(g, θ, δ)` on the triangular lattice.
/// Panics (entry contract) if no `k <= kmax` closes.
pub fn cells(g: f64, theta_e_deg: f64, delta: f64) -> (Vec<Cell>, OutwardGapReport) {
    hankin::build_cells_outward_gap_grid(&[&TILE_DOD], &[theta_e_deg], delta, lattice(g), KMAX)
}

/// Build the orbit cells for `(g, θ, δ)` on the square lattice.
pub fn cells_square(g: f64, theta_e_deg: f64, delta: f64) -> (Vec<Cell>, OutwardGapReport) {
    hankin::build_cells_outward_gap_grid(&[&TILE_DOD], &[theta_e_deg], delta, lattice_square(g), KMAX)
}

fn assert_gates(report: &OutwardGapReport, g: f64, theta_e_deg: f64, delta: f64) {
    assert!(
        report.complete_interior && report.interior_stranded == 0,
        "{ID}: outward gap-grid pairing incomplete at (g={g}, theta={theta_e_deg}, delta={delta})"
    );
    assert!(
        report.area_err_rel <= 1e-12,
        "{ID}: area witness {area} vs |det| {det} at (g={g}, theta={theta_e_deg}, delta={delta})",
        area = report.area_sum,
        det = report.det
    );
}

fn card(
    cells: Vec<Cell>,
    report: &OutwardGapReport,
    lat: [Vec2; 2],
    g: f64,
    theta_e_deg: f64,
    delta: f64,
    group: WallpaperGroup,
    lattice_kind: LatticeKind,
) -> LatticeTiling {
    assert_gates(report, g, theta_e_deg, delta);
    assemble(cells, lat, group, lattice_kind)
}

fn assemble(
    cells: Vec<Cell>,
    lat: [Vec2; 2],
    group: WallpaperGroup,
    lattice_kind: LatticeKind,
) -> LatticeTiling {
    LatticeTiling {
        id: ID,
        name: "Spaced-dodecagon Hankin gap-grid (g=0.6, θ=45°, δ=0)",
        description: "UNREGISTERED PROTOTYPE: spaced regular dodecagons (side 1) on the triangular centre lattice with edge-to-edge gap g = 0.6 (pitch P = 2a + g = 4.332051, apothem a = (2+√3)/2), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (12 orbit faces per cell: one dodecagon 24-gon 11.196152, two hexagons 0.767109, six octagons 0.497006, three squares 0.18; Σ = |det| = 16.25240794093612). Built with hankin::build_cells_outward_gap_grid (global greedy Kaplan pairing, no-re-entry filter), closing at k = 3 with no interior stranded rays. Symmetry measured as p6m on the hexagonal lattice (60°/120° rotation + x-mirror rep-set invariance). Experimental category pending evaluation.",
        lattice: lat,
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

/// Cached default-point cells: built (with the construction gates
/// asserted) once per process; subsequent default constructions
/// are a small `Vec<Cell>` clone instead of a ~0.41 s entry
/// re-run (see PERF-PROTOTYPE.md). Parameterised variants are
/// never cached.
fn default_cells() -> &'static [Cell] {
    use std::sync::OnceLock;
    static DEFAULT: OnceLock<Vec<Cell>> = OnceLock::new();
    DEFAULT.get_or_init(|| {
        let (cells, report) = cells(GAP, THETA_E_DEG, DELTA);
        assert_gates(&report, GAP, THETA_E_DEG, DELTA);
        cells
    })
}

/// The certified default card: triangular lattice, `g = 0.6`,
/// `θ = 45°`, `δ = 0`.
pub fn hankin_dod_gap_grid() -> LatticeTiling {
    assemble(
        default_cells().to_vec(),
        lattice(GAP),
        WallpaperGroup::P6m,
        LatticeKind::Hexagonal,
    )
}

/// Prototype card at other construction parameters on the triangular
/// lattice (e.g. the certified `θ = 20°, δ = 0.6` row). Same id.
pub fn hankin_dod_gap_grid_with_params(g: f64, theta_e_deg: f64, delta: f64) -> LatticeTiling {
    let (cells, report) = cells(g, theta_e_deg, delta);
    card(cells, &report, lattice(g), g, theta_e_deg, delta, WallpaperGroup::P6m, LatticeKind::Hexagonal)
}

// Cached square-lattice cells (certified default point only).
fn square_cells() -> &'static [Cell] {
    use std::sync::OnceLock;
    static SQ: OnceLock<Vec<Cell>> = OnceLock::new();
    SQ.get_or_init(|| {
        let (cells, report) = cells_square(GAP, THETA_E_DEG, DELTA);
        assert_gates(&report, GAP, THETA_E_DEG, DELTA);
        cells
    })
}

/// Certified square-lattice card: `g = 0.6`, `θ = 45°`, `δ = 0`
/// (12 orbits, incl. the 16-gon corner interstice `3.856461709`).
/// Symmetry measured as `P4m` (90° rotation + both mirror families
/// preserve the rep set modulo the square lattice — see
/// `measured_symmetry_square`). Cells are cached (see
/// `default_cells`).
pub fn hankin_dod_gap_grid_square() -> LatticeTiling {
    assemble(
        square_cells().to_vec(),
        lattice_square(GAP),
        WallpaperGroup::P4m,
        LatticeKind::Square,
    )
}

/// Centred-square lattice half-step for vertex gap `v`: the nearest
/// centres are diagonal at distance `√2·s = 2R + v` (circumradius
/// `R = 1/(2 sin15°)`), so `s = (2R + v)/√2`. At `v = 0.6`:
/// `s = 3.1563148762808058`, basis `a = 2s = 6.3126297525616115`.
pub fn centred_half_step(vertex_gap: f64) -> f64 {
    (2.0 * 1.9318516525781368 + vertex_gap) / 2f64.sqrt()
}

/// Centred-square lattice for vertex gap `v`: basis `(2s, 0)`,
/// `(0, 2s)`, two templates at offsets `(0, 0)` and `(s, s)`.
/// `|det| = 4s² = 39.849294392926076` at `v = 0.6`.
pub fn lattice_centred() -> [Vec2; 2] {
    let a = 2.0 * centred_half_step(0.6);
    [Vec2::new(a, 0.0), Vec2::new(0.0, a)]
}

/// The two centred-square templates: `TILE_DOD` and its translate
/// by `(s, s)` (the centring offset).
fn templates_centred() -> Vec<&'static [Vec2]> {
    use std::sync::OnceLock;
    static T: OnceLock<Vec<Vec<Vec2>>> = OnceLock::new();
    T.get_or_init(|| {
        let s = centred_half_step(0.6);
        vec![
            TILE_DOD.to_vec(),
            TILE_DOD.iter().map(|v| Vec2::new(v.x + s, v.y + s)).collect(),
        ]
    })
    .iter()
    .map(|v| v.as_slice())
    .collect()
}

/// Build the orbit cells for the certified centred-square row
/// (θ = 40°, δ = 0, vertex gap 0.6): two templates, one field angle
/// each, on the centred lattice. Anchor-mod-1 semantics: each
/// representative is emitted once per lattice translate of its
/// template anchor.
pub fn cells_centred() -> (Vec<Cell>, OutwardGapReport) {
    hankin::build_cells_outward_gap_grid(
        &templates_centred(),
        &[40.0, 40.0],
        0.0,
        lattice_centred(),
        KMAX,
    )
}

// Cached centred-square cells (certified row only).
fn centred_cells() -> &'static [Cell] {
    use std::sync::OnceLock;
    static CT: OnceLock<Vec<Cell>> = OnceLock::new();
    CT.get_or_init(|| {
        let (cells, report) = cells_centred();
        assert_gates(&report, 0.6, 40.0, 0.0);
        cells
    })
}

/// Certified centred-square card: θ = 40°, δ = 0, vertex gap 0.6
/// (24 orbits: 2× 24-gon, 2× 8-gon 3.038383, 8× 8-gon 0.806910,
/// 4× 8-gon 0.532588, 8× 4-gon 0.349323). Symmetry measured as
/// `P4m` (90° rotation + both mirror families, plus the (s,s)
/// centring translation — see `measured_symmetry_centred`): the
/// centre set is the rotated square lattice with primitive basis
/// `(s, s)`, `(s, −s)`, so the kind is `Square` even though the
/// culling basis stays `(2s, 0)`, `(0, 2s)` with two templates.
/// Cells are cached (see `default_cells`).
pub fn hankin_dod_gap_grid_centred() -> LatticeTiling {
    assemble(
        centred_cells().to_vec(),
        lattice_centred(),
        WallpaperGroup::P4m,
        LatticeKind::Square,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::geometry::BBox;
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::{Query, Tiling};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn sorted_census(cells: &[Cell]) -> Vec<(usize, f64)> {
        let mut v: Vec<(usize, f64)> = cells
            .iter()
            .map(|c| (c.poly.len(), c.poly.area().abs()))
            .collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        v
    }

    fn assert_census(cells: &[Cell], expected: &[(usize, usize, f64)]) {
        let mut exp: Vec<(usize, f64)> = expected
            .iter()
            .flat_map(|&(sides, n, area)| std::iter::repeat((sides, area)).take(n))
            .collect();
        exp.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        let got = sorted_census(cells);
        assert_eq!(got.len(), exp.len(), "orbit count");
        assert_eq!(
            got.iter().map(|&(s, _)| s).collect::<Vec<_>>(),
            exp.iter().map(|&(s, _)| s).collect::<Vec<_>>(),
            "side-count multiset"
        );
        for (g, e) in got.iter().zip(exp.iter()) {
            assert!((g.1 - e.1).abs() < 1e-9, "area {g:?} vs certified {e:?}");
        }
    }

    /// Full certified census at the default point, from strong-dodec
    /// `CELLS.md` (hexagon `(363 − 121√3)/200`, octagon
    /// `(103√3 − 79)/200`).
    #[test]
    fn certified_census_matches_python() {
        let (cells, report) = cells(GAP, THETA_E_DEG, DELTA);
        assert_eq!(report.k, 3, "certified point closes at k = 3");
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 16.252407940936120).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &cells,
            &[
                (24, 1, DOD_AREA),
                (6, 2, 0.767109261420829),
                (8, 6, 0.497006165897972),
                (4, 3, 0.18),
            ],
        );
    }

    #[test]
    fn hankin_dod_gap_grid_covers_region() {
        check_covers(
            &hankin_dod_gap_grid(),
            "hankin-dod-gap-grid",
            BBox::new(v2(-8.0, -8.0), v2(8.0, 8.0)),
        );
    }

    #[test]
    fn hankin_dod_gap_grid_rotated_scaled() {
        check_rotated(
            &hankin_dod_gap_grid(),
            "hankin-dod-gap-grid(rot30,scale2)",
            BBox::new(v2(-12.0, -12.0), v2(12.0, 12.0)),
            2.0,
            30.0,
        );
        check_rotated(
            &hankin_dod_gap_grid(),
            "hankin-dod-gap-grid(rot-23,scale0.5)",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
            0.5,
            -23.0,
        );
    }

    #[test]
    fn hankin_dod_gap_grid_deterministic() {
        check_det(
            &hankin_dod_gap_grid(),
            "hankin-dod-gap-grid",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// Separate (shifted) region windows, default and rotated.
    #[test]
    fn hankin_dod_gap_grid_separate_windows() {
        check_covers(
            &hankin_dod_gap_grid(),
            "hankin-dod-gap-grid(window+)",
            BBox::new(v2(6.4, -11.3), v2(14.4, -3.3)),
        );
        check_rotated(
            &hankin_dod_gap_grid(),
            "hankin-dod-gap-grid(window-,rot41,scale1.5)",
            BBox::new(v2(-15.1, 4.6), v2(-7.1, 12.6)),
            1.5,
            41.0,
        );
    }

    /// Anchor invariants: the origin dodecagon is the 24-gon of area
    /// `DOD_AREA` at scale 1 and `4·DOD_AREA` at scale 2.
    #[test]
    fn hankin_dod_gap_grid_anchor_dodecagon() {
        let t = hankin_dod_gap_grid();
        let p = ParamSet::default_for(t.params());
        let r = t.generate(&p, &Query { region: BBox::new(v2(-0.5, -0.5), v2(0.5, 0.5)) });
        let dod: Vec<_> = r.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
        assert_eq!(dod.len(), 1, "origin lies in exactly one tile");
        assert_eq!(dod[0].poly.len(), 24);
        assert!((dod[0].poly.area().abs() - DOD_AREA).abs() < 1e-9);

        let mut p2 = ParamSet::default_for(t.params());
        p2.set(crate::lattice::SCALE_ID, ParamValue::Float(2.0));
        let r2 = t.generate(&p2, &Query { region: BBox::new(v2(-1.0, -1.0), v2(1.0, 1.0)) });
        let dod2: Vec<_> = r2.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
        assert_eq!(dod2.len(), 1);
        assert!((dod2[0].poly.area().abs() - 4.0 * DOD_AREA).abs() < 1e-9);
    }

    /// Metadata / lattice contract: id, category, similarity params,
    /// and the exact triangular basis at `g = 0.6`.
    #[test]
    fn hankin_dod_gap_grid_metadata() {
        let t = hankin_dod_gap_grid();
        assert_eq!(t.id(), ID);
        assert_eq!(t.category(), TilingCategory::Experimental);
        assert_eq!(t.params().len(), 2);
        assert_eq!(t.params()[0].id, crate::lattice::SCALE_ID);
        assert_eq!(t.params()[1].id, crate::lattice::ROTATION_ID);
        let basis = t.lattice_basis().unwrap();
        assert!((basis[0].x - 4.332050807568877).abs() < 1e-12);
        assert!(basis[0].y.abs() < 1e-12);
        assert!((basis[1].x - 2.166025403784439).abs() < 1e-12);
        assert!((basis[1].y - 3.751666049839540).abs() < 1e-12);
        assert!((basis[0].cross(basis[1]) - 16.252407940936120).abs() < 1e-12);
        assert_eq!(t.cells.len(), 12);
    }

    /// Cache parity: every cached default construction is
    /// byte-identical (vertex bytes + seeds) to a fresh entry run.
    #[test]
    fn cached_defaults_match_fresh() {
        let check = |fresh: Vec<Cell>, cached: Vec<Cell>| {
            assert_eq!(fresh.len(), cached.len());
            for (a, b) in fresh.iter().zip(cached.iter()) {
                assert_eq!(a.poly.pts, b.poly.pts);
                assert_eq!(a.seed, b.seed);
            }
        };
        check(cells(GAP, THETA_E_DEG, DELTA).0, hankin_dod_gap_grid().cells);
        check(cells_square(GAP, THETA_E_DEG, DELTA).0, hankin_dod_gap_grid_square().cells);
        check(cells_centred().0, hankin_dod_gap_grid_centred().cells);
    }

    /// Alternate certified rows: the square-lattice variant
    /// (θ = 45°, δ = 0; 12 orbits incl. 16-gon) and the triangular
    /// two-point row (θ = 20°, δ = 0.6; 36-gon base tile).
    #[test]
    fn hankin_dod_gap_grid_alternate_rows() {
        let (csq, report) = cells_square(GAP, THETA_E_DEG, DELTA);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &csq,
            &[
                (24, 1, DOD_AREA),
                (16, 1, 3.8564617092751945),
                (8, 4, 0.497006165897972),
                (4, 4, 0.341506350946112),
                (4, 2, 0.18),
            ],
        );
        check_covers(
            &hankin_dod_gap_grid_square(),
            "hankin-dod-gap-grid(square)",
            BBox::new(v2(-8.0, -8.0), v2(8.0, 8.0)),
        );

        let (ctri, report) = cells(GAP, 20.0, 0.6);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &ctri,
            &[
                (36, 1, DOD_AREA),
                (9, 2, 0.6923553650800685),
                (8, 6, 0.46468145242885583),
                (6, 3, 0.2944853578320874),
            ],
        );
    }

    /// Certified centred-square census (θ = 40°, δ = 0, vertex
    /// gap 0.6), from strong-dodec
    /// `hankin-gap-dodec-centred-th40-vgap0.6.json`: 24 orbits.
    #[test]
    fn centred_census_matches_python() {
        let (cells, report) = cells_centred();
        assert_eq!(report.k, 3, "certified point closes at k = 3");
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 39.849294392926076).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &cells,
            &[
                (24, 2, DOD_AREA),
                (8, 2, 3.0383833811617507),
                (8, 8, 0.8069102645767146),
                (8, 4, 0.5325881905675587),
                (4, 8, 0.34932348828817084),
            ],
        );
    }

    #[test]
    fn centred_covers_region() {
        check_covers(
            &hankin_dod_gap_grid_centred(),
            "hankin-dod-gap-grid(centred)",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
        check_rotated(
            &hankin_dod_gap_grid_centred(),
            "hankin-dod-gap-grid(centred,rot30,scale2)",
            BBox::new(v2(-14.0, -14.0), v2(14.0, 14.0)),
            2.0,
            30.0,
        );
        check_rotated(
            &hankin_dod_gap_grid_centred(),
            "hankin-dod-gap-grid(centred,rot-23,scale0.5)",
            BBox::new(v2(-12.0, -12.0), v2(12.0, 12.0)),
            0.5,
            -23.0,
        );
        check_covers(
            &hankin_dod_gap_grid_centred(),
            "hankin-dod-gap-grid(centred,window+)",
            BBox::new(v2(7.1, -12.4), v2(15.1, -4.4)),
        );
        check_det(
            &hankin_dod_gap_grid_centred(),
            "hankin-dod-gap-grid(centred)",
            BBox::new(v2(-12.0, -12.0), v2(12.0, 12.0)),
        );
    }

    /// Metadata: centred basis `a = 6.3126297525616115`, det, 24
    /// cells; anchor dodecagon at the origin.
    #[test]
    fn centred_metadata_and_anchor() {
        let t = hankin_dod_gap_grid_centred();
        assert_eq!(t.id(), ID);
        let basis = t.lattice_basis().unwrap();
        assert!((basis[0].x - 6.3126297525616115).abs() < 1e-12);
        assert!(basis[0].y.abs() < 1e-12);
        assert!(basis[1].x.abs() < 1e-12);
        assert!((basis[1].y - 6.3126297525616115).abs() < 1e-12);
        assert!((basis[0].cross(basis[1]) - 39.849294392926076).abs() < 1e-12);
        assert_eq!(t.cells.len(), 24);
        let p = ParamSet::default_for(t.params());
        let r = t.generate(&p, &Query { region: BBox::new(v2(-0.5, -0.5), v2(0.5, 0.5)) });
        let dod: Vec<_> = r.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
        assert_eq!(dod.len(), 1);
        assert_eq!(dod[0].poly.len(), 24);
        assert!((dod[0].poly.area().abs() - DOD_AREA).abs() < 1e-9);
    }

    // --- symmetry measurement (see `measured_symmetry_p6m`) ---
    // Same centroid-floor-normalised rep-set invariance as the hex
    // prototype: an isometry preserves the tiling iff every
    // transformed rep, likewise normalised, lands on a rep
    // (bijection checked).
    fn u_coords(p: Vec2, l: [Vec2; 2]) -> Vec2 {
        let det = l[0].cross(l[1]);
        Vec2::new(p.cross(l[1]) / det, l[0].cross(p) / det)
    }

    fn normalised_key(pts: &[Vec2], l: [Vec2; 2]) -> Vec<(i64, i64)> {
        let cen = pts.iter().fold(Vec2::ZERO, |a, &p| a + p) / pts.len() as f64;
        let u = u_coords(cen, l);
        let shift = l[0] * u.x.floor() + l[1] * u.y.floor();
        let mut v: Vec<(i64, i64)> = pts
            .iter()
            .map(|p| (( (p.x - shift.x) * 1e6).round() as i64, ((p.y - shift.y) * 1e6).round() as i64))
            .collect();
        v.sort();
        v
    }

    /// Key of `pts` shifted by the lattice vector (base + (di, dj)).
    fn key_at(pts: &[Vec2], l: [Vec2; 2], base: (i64, i64), di: i64, dj: i64) -> Vec<(i64, i64)> {
        let shift = l[0] * (base.0 + di) as f64 + l[1] * (base.1 + dj) as f64;
        let mut v: Vec<(i64, i64)> = pts
            .iter()
            .map(|p| (((p.x - shift.x) * 1e6).round() as i64, ((p.y - shift.y) * 1e6).round() as i64))
            .collect();
        v.sort();
        v
    }

    fn preserves(cells: &[Cell], l: [Vec2; 2], f: fn(Vec2) -> Vec2) -> bool {
        let reps: Vec<Vec<(i64, i64)>> = cells.iter().map(|c| normalised_key(&c.poly.pts, l)).collect();
        let mut seen = std::collections::HashSet::new();
        for c in cells {
            let moved: Vec<Vec2> = c.poly.pts.iter().map(|&p| f(p)).collect();
            // Try the floor shift and its neighbours: a centroid
            // sitting on a cell boundary (or a 1-ulp floor flip under
            // the isometry) must still find its representative.
            let cen = moved.iter().fold(Vec2::ZERO, |a, &p| a + p) / moved.len() as f64;
            let u = u_coords(cen, l);
            let base = (u.x.floor() as i64, u.y.floor() as i64);
            let mut hit = None;
            'outer: for di in -1..=1 {
                for dj in -1..=1 {
                    let k = key_at(&moved, l, base, di, dj);
                    if reps.contains(&k) {
                        hit = Some(k);
                        break 'outer;
                    }
                }
            }
            let Some(k) = hit else { return false };
            seen.insert(k);
        }
        seen.len() == cells.len()
    }

    fn rot60(p: Vec2) -> Vec2 {
        Vec2::new(0.5 * p.x - 3f64.sqrt() / 2.0 * p.y, 3f64.sqrt() / 2.0 * p.x + 0.5 * p.y)
    }
    fn rot120(p: Vec2) -> Vec2 {
        Vec2::new(-0.5 * p.x - 3f64.sqrt() / 2.0 * p.y, 3f64.sqrt() / 2.0 * p.x - 0.5 * p.y)
    }
    fn mirror_x(p: Vec2) -> Vec2 {
        Vec2::new(p.x, -p.y)
    }
    fn rot90(p: Vec2) -> Vec2 {
        Vec2::new(-p.y, p.x)
    }
    fn rot180(p: Vec2) -> Vec2 {
        Vec2::new(-p.x, -p.y)
    }
    fn mirror_diag(p: Vec2) -> Vec2 {
        Vec2::new(p.y, p.x)
    }

    /// Measured symmetry at the certified point: 60°/120° rotations
    /// and the x-axis mirror all preserve the rep set modulo the
    /// triangular lattice (rotation automorphism a1→a2, a2→a2−a1;
    /// mirror a1→a1, a2→a1−a2). Rotation + one mirror generate D6
    /// on the hexagonal lattice → p6m.
    #[test]
    fn measured_symmetry_p6m() {
        let (cells, _) = cells(GAP, THETA_E_DEG, DELTA);
        let l = lattice(GAP);
        let (r60, r120, mir) = (preserves(&cells, l, rot60), preserves(&cells, l, rot120), preserves(&cells, l, mirror_x));
        eprintln!("dod gap-grid symmetry: rot60={r60} rot120={r120} mirror_x={mir}");
        assert!(r60 && r120 && mir, "expected p6m (rot60 && rot120 && mirror)");
    }

    /// Diagnostic symmetry scan for the square-lattice variant
    /// (θ = 45°, δ = 0): 90° rotation and both mirror families of
    /// the square lattice, modulo the lattice.
    #[test]
    fn measured_symmetry_square() {
        let (cells, _) = cells_square(GAP, THETA_E_DEG, DELTA);
        let l = lattice_square(GAP);
        let (r90, r180, mx, md) = (
            preserves(&cells, l, rot90),
            preserves(&cells, l, rot180),
            preserves(&cells, l, mirror_x),
            preserves(&cells, l, mirror_diag),
        );
        eprintln!("dod square symmetry: rot90={r90} rot180={r180} mirror_x={mx} mirror_diag={md}");
        assert!(r90 && r180 && mx && md, "expected p4m (rot90 && rot180 && both mirrors)");
    }

    /// Symmetry of the triangular two-point row (θ = 20°, δ = 0.6):
    /// same D6 candidates as the default point.
    #[test]
    fn measured_symmetry_tri_20_06() {
        let (cells, _) = cells(GAP, 20.0, 0.6);
        let l = lattice(GAP);
        let (r60, r120, mir) = (preserves(&cells, l, rot60), preserves(&cells, l, rot120), preserves(&cells, l, mirror_x));
        eprintln!("dod tri th20 d0.6 symmetry: rot60={r60} rot120={r120} mirror_x={mir}");
        assert!(r60 && r120 && mir, "expected p6m (rot60 && rot120 && mirror)");
    }

    /// Diagnostic symmetry scan for the centred-square variant
    /// (θ = 40°, δ = 0): square-lattice candidates, modulo the
    /// (2s,0),(0,2s) lattice (offsets (0,0),(s,s) are invariant
    /// under these isometries up to lattice translates).
    #[test]
    fn measured_symmetry_centred() {
        let (cells, _) = cells_centred();
        let l = lattice_centred();
        let (r90, r180, mx, md) = (
            preserves(&cells, l, rot90),
            preserves(&cells, l, rot180),
            preserves(&cells, l, mirror_x),
            preserves(&cells, l, mirror_diag),
        );
        eprintln!("dod centred symmetry: rot90={r90} rot180={r180} mirror_x={mx} mirror_diag={md}");
        assert!(r90 && r180 && mx && md, "expected p4m (rot90 && rot180 && both mirrors)");
        // The (s, s) centring translation also preserves the rep
        // set (both templates fire θ = 40°): the centre set is a
        // primitive square lattice, justifying LatticeKind::Square.
        // (Checked through `preserves` so the ±1 floor search
        // applies — base-tile centroids sit exactly on cell
        // boundaries in u-coordinates.)
        fn shift_centring(p: Vec2) -> Vec2 {
            Vec2::new(p.x + 3.1563148762808058, p.y + 3.1563148762808058)
        }
        assert!(
            preserves(&cells, l, shift_centring),
            "centring translation (s, s) must preserve the rep set"
        );
    }
}
