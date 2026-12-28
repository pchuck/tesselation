//! UNREGISTERED PROTOTYPE — oriented spaced-hexagon Hankin
//! gap-grid card `hankin-hex-oriented-gap-grid` (not in any
//! `TILINGS` table; no registry, census, or docs surface is
//! touched by this module).
//!
//! Companion to [`super::hankin_gap_grid`] for the oriented
//! spaced-hexagon candidates certified in
//! `.scratch/hankin-gap-grid/strong-hex/orientation/` (sweep +
//! `ORIENTATION-PICKS.md` / `CELLS.md`, independently battery-
//! verified by `verify_picks.py`): a regular hexagon of side 1
//! rotated by `φ` (vertices at `φ + 60°k`, CCW, circumradius 1)
//! on the triangular centre lattice
//! `a1 = P·(√3/2, ½)`, `a2 = (0, P)` (nearest-neighbour
//! directions 30° + 60°k), with pitch `P = P_min(φ) + g` and
//! `P_min(φ) = 2·cos(30° − φ)` — the touching pitch for that
//! orientation. `g` is the excess centre pitch along
//! nearest-neighbour lines (a perpendicular edge-to-edge
//! distance only at `φ = 0`). Every edge fires two outward rays
//! (θ from the outward normal; δ = 0 both from the edge
//! midpoint, δ > 0 cross two-point split) paired globally under
//! the Kaplan cost law with the no-re-entry filter of
//! [`hankin::build_cells_outward_gap_grid`].
//!
//! Certified picks:
//!
//! | pick | φ | g | θ | δ | census (orbits) | \|det\| | measured symmetry |
//! |---|---|---|---|---|---|---|---|\
//! | default | 20° | 1.0 | 61.2° | 0 | 12-gon, 2× 6-gon, 3× 8-gon | 7.637145701862 | C6 → `P6` |\
//! | φ=25° | 25° | 1.0 | 60.3° | 0 | 12-gon, 2× 6-gon, 3× 8-gon | 7.754732937909 | C6 → `P6` |\
//! | φ=30° cross | 30° | 1.0 | 39.0° | 0.25 | 18-gon, 6× 3-gon, 2× 6-gon, 3× 12-gon | 7.794228634060 | D6 → `P6m` |\
//!
//! Symmetry is **measured** (centroid-floor-normalised rep-set
//! invariance, modulo the lattice — see the `measured_symmetry_*`
//! tests): for `0 < φ < 30°` reflection sends `φ → 60° − φ`, so
//! no mirror can close and `P6` is the honest ceiling; `φ = 30°`
//! is the mirror-symmetric limit. `params` expose only the
//! similarity `scale`/`rotation`. Pick cells are cached behind
//! `OnceLock` (see `PERF-CACHING.md`); arbitrary parameter rows
//! compute on demand via [`hankin_hex_oriented_gap_grid_with_params`]
//! (delegating to the cached pick when the parameters match one
//! exactly, otherwise declaring the honest `P1` placeholder).
//! A real registry landing would still need a `TILINGS` row,
//! classification arm, `LATTICE_ORDER` entry, census pins, and
//! docs — see `CARD-PROTOTYPE-5.md` in scratch.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin::{self, OutwardGapReport};
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// Default pick orientation (degrees).
pub const PHI_DEG: f64 = 20.0;
/// Default pick interstitial gap (excess centre pitch).
pub const GAP: f64 = 1.0;
/// Default pick ray angle from the outward normal (degrees).
pub const THETA_E_DEG: f64 = 61.2;
/// Default pick two-point split (δ = 0: single midpoint starts).
pub const DELTA: f64 = 0.0;
/// Closing-patch search ceiling passed to the entry (it scans
/// upward from `k = 3` and returns the first closing `k`; the
/// picks close at `k = 3`).
pub const KMAX: i64 = 4;
/// Registry-style id of the (unregistered) prototype card.
pub const ID: &str = "hankin-hex-oriented-gap-grid";
/// Hexagon area `(3√3)/2` (side 1).
pub const HEX_AREA: f64 = 2.598076211353316;

/// Touching pitch for orientation `φ` (degrees):
/// `P_min(φ) = 2·cos(30° − φ)`.
pub fn p_min(phi_deg: f64) -> f64 {
    2.0 * (30.0 - phi_deg).to_radians().cos()
}

/// Pitch for orientation `φ` and gap `g`: `P = P_min(φ) + g`.
pub fn pitch(phi_deg: f64, g: f64) -> f64 {
    p_min(phi_deg) + g
}

/// Triangular centre lattice for orientation `φ` and gap `g`:
/// `a1 = P·(√3/2, ½)`, `a2 = (0, P)`.
pub fn lattice(phi_deg: f64, g: f64) -> [Vec2; 2] {
    let p = pitch(phi_deg, g);
    [Vec2::new(p * 3f64.sqrt() / 2.0, p / 2.0), Vec2::new(0.0, p)]
}

/// Rotated side-1 hexagon template: vertices at `φ + 60°k` on
/// the unit circle, CCW (strong-hex `rotated_template`).
fn template(phi_deg: f64) -> Vec<Vec2> {
    (0..6)
        .map(|k| {
            let a = (phi_deg + 60.0 * k as f64).to_radians();
            Vec2::new(a.cos(), a.sin())
        })
        .collect()
}

/// Build the orbit cells for `(φ, g, θ, δ)`. Panics (entry
/// contract) if no `k <= kmax` closes.
pub fn cells(phi_deg: f64, g: f64, theta_e_deg: f64, delta: f64) -> (Vec<Cell>, OutwardGapReport) {
    let tmpl = template(phi_deg);
    hankin::build_cells_outward_gap_grid(&[tmpl.as_slice()], &[theta_e_deg], delta, lattice(phi_deg, g), KMAX)
}

fn assert_gates(report: &OutwardGapReport, phi_deg: f64, g: f64, theta_e_deg: f64, delta: f64) {
    assert!(
        report.complete_interior && report.interior_stranded == 0,
        "{ID}: outward gap-grid pairing incomplete at (phi={phi_deg}, g={g}, theta={theta_e_deg}, delta={delta})"
    );
    assert!(
        report.area_err_rel <= 1e-12,
        "{ID}: area witness {area} vs |det| {det} at (phi={phi_deg}, g={g}, theta={theta_e_deg}, delta={delta})",
        area = report.area_sum,
        det = report.det
    );
}

fn card(
    cells: Vec<Cell>,
    report: &OutwardGapReport,
    phi_deg: f64,
    g: f64,
    theta_e_deg: f64,
    delta: f64,
    group: WallpaperGroup,
) -> LatticeTiling {
    assert_gates(report, phi_deg, g, theta_e_deg, delta);
    // Arbitrary rows are unmeasured: honest P1 placeholder, generic label.
    assemble(
        cells,
        phi_deg,
        g,
        group,
        "Oriented spaced-hexagon Hankin gap-grid (unmeasured parameter row)",
        "UNREGISTERED PROTOTYPE: oriented spaced regular hexagons (side 1) on the triangular centre lattice with pitch P = 2·cos(30°−φ) + g, outward-only Hankin rays (θ from the outward normal, δ split) built with hankin::build_cells_outward_gap_grid. This is an unmeasured parameter row: symmetry is declared as the honest P1 placeholder; only the three certified picks (φ = 20°/25°/30°) carry measured symmetry. Experimental category pending evaluation.",
    )
}

fn assemble(
    cells: Vec<Cell>,
    phi_deg: f64,
    g: f64,
    group: WallpaperGroup,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    LatticeTiling {
        id: ID,
        name,
        description,
        lattice: lattice(phi_deg, g),
        cells,
        offset: Vec2::ZERO,
        group,
        lattice_kind: LatticeKind::Hexagonal,
        category: TilingCategory::Experimental,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

fn cached_pick(
    phi_deg: f64,
    g: f64,
    theta_e_deg: f64,
    delta: f64,
    group: WallpaperGroup,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    assemble(
        pick_cells(phi_deg, g, theta_e_deg, delta).to_vec(),
        phi_deg,
        g,
        group,
        name,
        description,
    )
}

/// Cached cells for one certified pick, keyed by its exact
/// parameter tuple (built once per process, gates asserted in
/// `get_or_init`; arbitrary rows are never cached).
fn pick_cells(phi_deg: f64, g: f64, theta_e_deg: f64, delta: f64) -> &'static [Cell] {
    use std::sync::OnceLock;
    static P20: OnceLock<Vec<Cell>> = OnceLock::new();
    static P25: OnceLock<Vec<Cell>> = OnceLock::new();
    static P30: OnceLock<Vec<Cell>> = OnceLock::new();
    let slot = if (phi_deg, g, theta_e_deg, delta) == (PHI_DEG, GAP, THETA_E_DEG, DELTA) {
        &P20
    } else if (phi_deg, g, theta_e_deg, delta) == (25.0, 1.0, 60.3, 0.0) {
        &P25
    } else if (phi_deg, g, theta_e_deg, delta) == (30.0, 1.0, 39.0, 0.25) {
        &P30
    } else {
        // Unreachable: callers guard on the pick tuples.
        unreachable!("pick_cells called with non-pick parameters")
    };
    slot.get_or_init(|| {
        let (cells, report) = cells(phi_deg, g, theta_e_deg, delta);
        assert_gates(&report, phi_deg, g, theta_e_deg, delta);
        cells
    })
}

/// The certified default pick: `φ = 20°`, `g = 1.0`, `θ = 61.2°`,
/// `δ = 0`. Measured symmetry `P6` (rotations only).
pub fn hankin_hex_oriented_gap_grid() -> LatticeTiling {
    cached_pick(
        PHI_DEG,
        GAP,
        THETA_E_DEG,
        DELTA,
        WallpaperGroup::P6,
        "Oriented spaced-hexagon Hankin gap-grid (φ=20°, g=1.0, θ=61.2°, δ=0)",
        "UNREGISTERED PROTOTYPE: regular hexagons (side 1) rotated by φ = 20° on the triangular centre lattice with pitch P = 2·cos(30°−φ) + g = 2.969616 (g = 1.0 excess centre pitch), outward-only Hankin rays at θ = 61.2° from the outward normal, δ = 0 (6 orbit faces per cell: one hexagon 12-gon 2.598076, two 6-gons 1.586203, three 8-gons 0.622221; Σ = |det| = 7.637145701862). Built with hankin::build_cells_outward_gap_grid (global greedy Kaplan pairing, no-re-entry filter), closing at k = 3 with no interior stranded rays. Symmetry measured as p6 (rotations only — reflection sends φ to 60°−φ, so no mirror closes) on the hexagonal lattice. Experimental category pending evaluation.",
    )
}

/// Certified alternate pick: `φ = 25°`, `g = 1.0`, `θ = 60.3°`,
/// `δ = 0`. Measured symmetry `P6` (rotations only).
pub fn hankin_hex_oriented_gap_grid_phi25() -> LatticeTiling {
    cached_pick(
        25.0,
        1.0,
        60.3,
        0.0,
        WallpaperGroup::P6,
        "Oriented spaced-hexagon Hankin gap-grid (φ=25°, g=1.0, θ=60.3°, δ=0)",
        "UNREGISTERED PROTOTYPE: regular hexagons (side 1) rotated by φ = 25° on the triangular centre lattice with pitch P = 2·cos(30°−φ) + g = 2.992389 (g = 1.0 excess centre pitch), outward-only Hankin rays at θ = 60.3° from the outward normal, δ = 0 (6 orbit faces per cell: one hexagon 12-gon 2.598076, two 6-gons 1.853185, three 8-gons 0.483429; Σ = |det| = 7.754732937909). Built with hankin::build_cells_outward_gap_grid (global greedy Kaplan pairing, no-re-entry filter), closing at k = 3 with no interior stranded rays. Symmetry measured as p6 (rotations only — reflection sends φ to 60°−φ, so no mirror closes) on the hexagonal lattice. Experimental category pending evaluation.",
    )
}

/// Certified alternate pick: `φ = 30°`, `g = 1.0`, `θ = 39.0°`,
/// `δ = 0.25` (cross, refined interior θ). Measured symmetry
/// `P6m`.
pub fn hankin_hex_oriented_gap_grid_phi30_cross() -> LatticeTiling {
    cached_pick(
        30.0,
        1.0,
        39.0,
        0.25,
        WallpaperGroup::P6m,
        "Oriented spaced-hexagon Hankin gap-grid (φ=30°, g=1.0, θ=39.0°, δ=0.25 cross)",
        "UNREGISTERED PROTOTYPE: regular hexagons (side 1) rotated by φ = 30° on the triangular centre lattice with pitch P = 2·cos(30°−φ) + g = 3.0 (g = 1.0 excess centre pitch), outward-only Hankin rays at θ = 39.0° (refined interior θ) from the outward normal, δ = 0.25 cross two-point split (12 orbit faces per cell: one hexagon 18-gon 2.598076, three 12-gons 1.134525, two 6-gons 0.838403, six triangles 0.019295; Σ = |det| = 7.794228634060). Built with hankin::build_cells_outward_gap_grid (global greedy Kaplan pairing, no-re-entry filter), closing at k = 3 with no interior stranded rays. Symmetry measured as p6m (rotations + mirror) on the hexagonal lattice. Experimental category pending evaluation.",
    )
}

/// Prototype card at other construction parameters. Exact
/// matches to a certified pick delegate to that pick's cached
/// constructor; other rows compute on demand and declare the
/// honest `P1` placeholder (symmetry unmeasured for that row).
pub fn hankin_hex_oriented_gap_grid_with_params(
    phi_deg: f64,
    g: f64,
    theta_e_deg: f64,
    delta: f64,
) -> LatticeTiling {
    match (phi_deg, g, theta_e_deg, delta) {
        (PHI_DEG, GAP, THETA_E_DEG, DELTA) => hankin_hex_oriented_gap_grid(),
        (25.0, 1.0, 60.3, 0.0) => hankin_hex_oriented_gap_grid_phi25(),
        (30.0, 1.0, 39.0, 0.25) => hankin_hex_oriented_gap_grid_phi30_cross(),
        _ => {
            let (cells, report) = cells(phi_deg, g, theta_e_deg, delta);
            card(cells, &report, phi_deg, g, theta_e_deg, delta, WallpaperGroup::P1)
        }
    }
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

    /// Full certified census at the default pick (φ=20°), from
    /// strong-hex `orientation/CELLS.md`.
    #[test]
    fn certified_census_phi20() {
        let (cells, report) = cells(PHI_DEG, GAP, THETA_E_DEG, DELTA);
        assert_eq!(report.k, 3, "pick closes at k = 3");
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 7.637145701862).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &cells,
            &[
                (12, 1, HEX_AREA),
                (6, 2, 1.586203078449),
                (8, 3, 0.622221111204),
            ],
        );
    }

    /// Alternate pick censuses: φ=25° (δ=0) and φ=30° cross
    /// (δ=0.25), from `orientation/CELLS.md`.
    #[test]
    fn alternate_pick_censuses() {
        let (c25, report25) = cells(25.0, 1.0, 60.3, 0.0);
        assert_eq!(report25.k, 3);
        assert!(report25.complete_interior && report25.interior_stranded == 0);
        assert!((report25.det - 7.754732937909).abs() < 1e-12);
        assert!(report25.area_err_rel <= 1e-12);
        assert_census(
            &c25,
            &[
                (12, 1, HEX_AREA),
                (6, 2, 1.853184943845),
                (8, 3, 0.483428946289),
            ],
        );

        let (c30, report30) = cells(30.0, 1.0, 39.0, 0.25);
        assert_eq!(report30.k, 3);
        assert!(report30.complete_interior && report30.interior_stranded == 0);
        assert!((report30.det - 7.794228634060).abs() < 1e-12);
        assert!(report30.area_err_rel <= 1e-12);
        assert_census(
            &c30,
            &[
                (18, 1, HEX_AREA),
                (12, 3, 1.134524899434),
                (6, 2, 0.838403057989),
                (3, 6, 0.019295268071),
            ],
        );
    }

    #[test]
    fn hankin_hex_oriented_gap_grid_covers_region() {
        check_covers(
            &hankin_hex_oriented_gap_grid(),
            "hankin-hex-oriented-gap-grid",
            BBox::new(v2(-8.0, -8.0), v2(8.0, 8.0)),
        );
    }

    #[test]
    fn hankin_hex_oriented_gap_grid_rotated_scaled() {
        check_rotated(
            &hankin_hex_oriented_gap_grid(),
            "hankin-hex-oriented-gap-grid(rot30,scale2)",
            BBox::new(v2(-12.0, -12.0), v2(12.0, 12.0)),
            2.0,
            30.0,
        );
        check_rotated(
            &hankin_hex_oriented_gap_grid(),
            "hankin-hex-oriented-gap-grid(rot-17,scale0.5)",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
            0.5,
            -17.0,
        );
    }

    #[test]
    fn hankin_hex_oriented_gap_grid_deterministic() {
        check_det(
            &hankin_hex_oriented_gap_grid(),
            "hankin-hex-oriented-gap-grid",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// Separate (shifted) region windows, default and rotated.
    #[test]
    fn hankin_hex_oriented_gap_grid_separate_windows() {
        check_covers(
            &hankin_hex_oriented_gap_grid(),
            "hankin-hex-oriented-gap-grid(window+)",
            BBox::new(v2(5.6, -11.2), v2(13.6, -3.2)),
        );
        check_rotated(
            &hankin_hex_oriented_gap_grid(),
            "hankin-hex-oriented-gap-grid(window-,rot41,scale1.5)",
            BBox::new(v2(-14.3, 4.8), v2(-6.3, 12.8)),
            1.5,
            41.0,
        );
    }

    /// Anchor invariants: the origin hexagon is the 12-gon of
    /// area `HEX_AREA` at scale 1 and `4·HEX_AREA` at scale 2.
    #[test]
    fn hankin_hex_oriented_gap_grid_anchor_hexagon() {
        let t = hankin_hex_oriented_gap_grid();
        let p = ParamSet::default_for(t.params());
        let r = t.generate(&p, &Query { region: BBox::new(v2(-0.5, -0.5), v2(0.5, 0.5)) });
        let hex: Vec<_> = r.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
        assert_eq!(hex.len(), 1, "origin lies in exactly one tile");
        assert_eq!(hex[0].poly.len(), 12);
        assert!((hex[0].poly.area().abs() - HEX_AREA).abs() < 1e-9);

        let mut p2 = ParamSet::default_for(t.params());
        p2.set(crate::lattice::SCALE_ID, ParamValue::Float(2.0));
        let r2 = t.generate(&p2, &Query { region: BBox::new(v2(-1.0, -1.0), v2(1.0, 1.0)) });
        let hex2: Vec<_> = r2.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
        assert_eq!(hex2.len(), 1);
        assert!((hex2[0].poly.area().abs() - 4.0 * HEX_AREA).abs() < 1e-9);
    }

    /// Metadata / lattice contract: id, category, similarity
    /// params, and the exact basis at the default pick.
    #[test]
    fn hankin_hex_oriented_gap_grid_metadata() {
        let t = hankin_hex_oriented_gap_grid();
        assert_eq!(t.id(), ID);
        assert_eq!(t.category(), TilingCategory::Experimental);
        assert_eq!(t.params().len(), 2);
        assert_eq!(t.params()[0].id, crate::lattice::SCALE_ID);
        assert_eq!(t.params()[1].id, crate::lattice::ROTATION_ID);
        let basis = t.lattice_basis().unwrap();
        assert!((basis[0].x - 2.571762467689325).abs() < 1e-12);
        assert!((basis[0].y - 1.4848077530122081).abs() < 1e-12);
        assert!(basis[1].x.abs() < 1e-12);
        assert!((basis[1].y - 2.9696155060244163).abs() < 1e-12);
        assert!((basis[0].cross(basis[1]) - 7.637145701862).abs() < 1e-12);
        assert_eq!(t.cells.len(), 6);
    }

    /// Alternate pick constructors cover and are gated; the
    /// `with_params` pick-delegation returns identical cells.
    #[test]
    fn alternate_picks_cover_and_delegate() {
        check_covers(
            &hankin_hex_oriented_gap_grid_phi25(),
            "hankin-hex-oriented-gap-grid(phi25)",
            BBox::new(v2(-8.0, -8.0), v2(8.0, 8.0)),
        );
        check_rotated(
            &hankin_hex_oriented_gap_grid_phi30_cross(),
            "hankin-hex-oriented-gap-grid(phi30,rot30,scale2)",
            BBox::new(v2(-12.0, -12.0), v2(12.0, 12.0)),
            2.0,
            30.0,
        );
        assert!(hankin_hex_oriented_gap_grid().name().contains("φ=20°"));
        assert!(hankin_hex_oriented_gap_grid_phi25().name().contains("φ=25°"));
        assert!(hankin_hex_oriented_gap_grid_phi30_cross().name().contains("φ=30°"));
        let via_params = hankin_hex_oriented_gap_grid_with_params(25.0, 1.0, 60.3, 0.0);
        let direct = hankin_hex_oriented_gap_grid_phi25();
        assert_eq!(via_params.cells.len(), direct.cells.len());
        for (a, b) in via_params.cells.iter().zip(direct.cells.iter()) {
            assert_eq!(a.poly.pts, b.poly.pts);
            assert_eq!(a.seed, b.seed);
        }
    }

    /// Cache parity: every cached pick is byte-identical
    /// (vertex bytes + seeds) to a fresh entry run.
    #[test]
    fn cached_picks_match_fresh() {
        let check = |fresh: Vec<Cell>, cached: Vec<Cell>| {
            assert_eq!(fresh.len(), cached.len());
            for (a, b) in fresh.iter().zip(cached.iter()) {
                assert_eq!(a.poly.pts, b.poly.pts);
                assert_eq!(a.seed, b.seed);
            }
        };
        check(cells(PHI_DEG, GAP, THETA_E_DEG, DELTA).0, hankin_hex_oriented_gap_grid().cells);
        check(cells(25.0, 1.0, 60.3, 0.0).0, hankin_hex_oriented_gap_grid_phi25().cells);
        check(cells(30.0, 1.0, 39.0, 0.25).0, hankin_hex_oriented_gap_grid_phi30_cross().cells);
    }

    // --- symmetry measurement (see `measured_symmetry_*`) ---
    // Same centroid-floor-normalised rep-set invariance as the
    // hex/dodec/oct modules: an isometry preserves the tiling
    // iff every transformed rep, likewise normalised (with a
    // ±1 lattice-shift search for boundary centroids), lands on
    // a rep (bijection checked). Lattice automorphisms:
    // rotation a1→a2, a2→a2−a1; mirror a1→a1, a2→a1−a2.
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
            .map(|p| (((p.x - shift.x) * 1e6).round() as i64, ((p.y - shift.y) * 1e6).round() as i64))
            .collect();
        v.sort();
        v
    }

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

    /// φ=20° pick: 60°/120° rotations preserve the rep set, the
    /// x-mirror does not (reflection sends φ → 60°−φ) → C6/p6,
    /// matching the Python D6 scan (all 6 mirror families
    /// unmatched, all rotations closed).
    #[test]
    fn measured_symmetry_phi20_p6() {
        let (cells, _) = cells(PHI_DEG, GAP, THETA_E_DEG, DELTA);
        let l = lattice(PHI_DEG, GAP);
        let (r60, r120, mir) = (
            preserves(&cells, l, rot60),
            preserves(&cells, l, rot120),
            preserves(&cells, l, mirror_x),
        );
        eprintln!("oriented phi20 symmetry: rot60={r60} rot120={r120} mirror_x={mir}");
        assert!(r60 && r120 && !mir, "expected p6 (rotations only, no mirror)");
    }

    /// φ=25° pick: same C6/p6 measurement.
    #[test]
    fn measured_symmetry_phi25_p6() {
        let (cells, _) = cells(25.0, 1.0, 60.3, 0.0);
        let l = lattice(25.0, 1.0);
        let (r60, r120, mir) = (
            preserves(&cells, l, rot60),
            preserves(&cells, l, rot120),
            preserves(&cells, l, mirror_x),
        );
        eprintln!("oriented phi25 symmetry: rot60={r60} rot120={r120} mirror_x={mir}");
        assert!(r60 && r120 && !mir, "expected p6 (rotations only, no mirror)");
    }

    /// φ=30° cross pick: rotations and the x-mirror all
    /// preserve the rep set → D6/p6m.
    #[test]
    fn measured_symmetry_phi30_p6m() {
        let (cells, _) = cells(30.0, 1.0, 39.0, 0.25);
        let l = lattice(30.0, 1.0);
        let (r60, r120, mir) = (
            preserves(&cells, l, rot60),
            preserves(&cells, l, rot120),
            preserves(&cells, l, mirror_x),
        );
        eprintln!("oriented phi30 symmetry: rot60={r60} rot120={r120} mirror_x={mir}");
        assert!(r60 && r120 && mir, "expected p6m (rotations + mirror)");
    }
}
