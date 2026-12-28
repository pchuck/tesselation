//! UNREGISTERED PROTOTYPE — frontier-tier uniform Hankin
//! gap-grid cards (not in any `TILINGS` table; no registry,
//! census, or docs surface is touched by this module).
//!
//! The frontier uniform member (`.scratch/hankin-gap-grid/frontier/`
//! `REPORT.md`, `candidate_summary.json`), Rust-parity verified
//! through the entry in `FRONTIER-RUST-PARITY.md` /
//! `hankin_frontier_probe.rs`: the single universal tuple
//! `g = 0.5`, `θe = 45°`, `δ = 0`, outward-only continuation,
//! global greedy pairing, on the four natural lattice/tile
//! configs. Regular n-gons of side 1 (CCW, centred at the
//! origin, circumradius `1/(2 sin(π/n))`) on the centre lattice
//! with pitch `P = contact pitch + g` (contact pitch `2·apothem`):
//!
//! | config | tile phase | lattice | P | faces | measured symmetry |
//! |---|---|---|---|---|---|
//! | hex | 30°+60k | triangular `(P,0),(P/2,P√3/2)` | √3+0.5 | 6 | p6m |
//! | oct | 22.5°+45k | square `(P,0),(0,P)` | 1+√2+0.5 | 8 | p4m |
//! | dodec_tri | 15°+30k | triangular | 2+√3+0.5 | 12 | p6m |
//! | dodec_sq | 15°+30k | square | 2+√3+0.5 | 12 | p4m |
//!
//! Every edge fires two outward rays (θe from the outward
//! normal, δ = 0 both from the edge midpoint), paired globally
//! under the Kaplan cost law with the no-re-entry filter of
//! [`hankin::build_cells_outward_gap_grid`] (closes at `k = 3`).
//! The oct config's 168 collinear head-on corridor pairs are
//! handled by the entry's `q_is_ray_start` colinear-endpoint
//! correction (see `FRONTIER-RUST-PARITY.md` §3). Census
//! side counts in the tests are the entry's **raw** rings (base
//! tile carries doubled collinear incidence vertices: hex
//! 12-gon, oct 16-gon, dodec 24-gon); stripping collinear
//! vertices recovers the frontier JSON simplified census.
//!
//! Symmetry is **measured** (centroid-floor-normalised rep-set
//! invariance, modulo the lattice — see the `measured_symmetry_*`
//! tests), not assumed. Each config has its own id and its own
//! `OnceLock`-cached default cells (gates asserted in
//! `get_or_init`); [`hankin_uniform_gap_grid_with_params`]
//! delegates exact universal-member tuples to the cached
//! constructors and computes other rows on demand with the
//! honest `P1` placeholder. `params` expose only the similarity
//! `scale`/`rotation`. A real registry landing would still need
//! `TILINGS` rows, classification arms, `LATTICE_ORDER` entries,
//! census pins, and docs — see `CARD-PROTOTYPE-6.md` in scratch.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin::{self, OutwardGapReport};
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// Universal-member interstitial gap.
pub const GAP: f64 = 0.5;
/// Universal-member ray angle from the outward normal (degrees).
pub const THETA_E_DEG: f64 = 45.0;
/// Universal-member two-point split (δ = 0: single midpoint starts).
pub const DELTA: f64 = 0.0;
/// Closing-patch search ceiling passed to the entry (it scans
/// upward from `k = 3` and returns the first closing `k`; all
/// four configs close at `k = 3`).
pub const KMAX: i64 = 4;
/// Hexagon area `(3√3)/2` (side 1).
pub const HEX_AREA: f64 = 2.598076211353316;
/// Octagon area `2(1+√2)` (side 1).
pub const OCT_AREA: f64 = 4.82842712474619;
/// Dodecagon area `3(2+√3)` (side 1).
pub const DOD_AREA: f64 = 11.196152422706632;

/// The four frontier uniform-member configurations.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UniformTile {
    Hex,
    Oct,
    DodecTri,
    DodecSq,
}

impl UniformTile {
    /// Registry-style id of this (unregistered) config.
    pub fn id(self) -> &'static str {
        match self {
            UniformTile::Hex => "hankin-hex-uniform-gap-grid",
            UniformTile::Oct => "hankin-oct-uniform-gap-grid",
            UniformTile::DodecTri => "hankin-dodec-tri-uniform-gap-grid",
            UniformTile::DodecSq => "hankin-dodec-sq-uniform-gap-grid",
        }
    }

    pub fn n(self) -> usize {
        match self {
            UniformTile::Hex => 6,
            UniformTile::Oct => 8,
            UniformTile::DodecTri | UniformTile::DodecSq => 12,
        }
    }

    /// First vertex angle (degrees); vertices at phase + 360k/n.
    pub fn phase_deg(self) -> f64 {
        match self {
            UniformTile::Hex => 30.0,
            UniformTile::Oct => 22.5,
            UniformTile::DodecTri | UniformTile::DodecSq => 15.0,
        }
    }

    /// Contact pitch `2·apothem` (the touching centre pitch).
    pub fn contact_pitch(self) -> f64 {
        match self {
            UniformTile::Hex => 3f64.sqrt(),
            UniformTile::Oct => 1.0 + 2f64.sqrt(),
            UniformTile::DodecTri | UniformTile::DodecSq => 2.0 + 3f64.sqrt(),
        }
    }

    /// Pitch for gap `g`: `contact_pitch + g` (universal member
    /// `g = 0.5`: 2.232051 / 2.914214 / 4.232051).
    pub fn pitch(self, g: f64) -> f64 {
        self.contact_pitch() + g
    }

    pub fn is_triangular(self) -> bool {
        matches!(self, UniformTile::Hex | UniformTile::DodecTri)
    }

    pub fn lattice_kind(self) -> LatticeKind {
        if self.is_triangular() {
            LatticeKind::Hexagonal
        } else {
            LatticeKind::Square
        }
    }

    /// Measured wallpaper group (see `measured_symmetry_*` tests).
    pub fn group(self) -> WallpaperGroup {
        if self.is_triangular() {
            WallpaperGroup::P6m
        } else {
            WallpaperGroup::P4m
        }
    }

    /// Centre lattice for gap `g`: triangular `(P, 0)`,
    /// `(P/2, P√3/2)` or square `(P, 0)`, `(0, P)`.
    pub fn lattice(self, g: f64) -> [Vec2; 2] {
        let p = self.pitch(g);
        if self.is_triangular() {
            [Vec2::new(p, 0.0), Vec2::new(p / 2.0, p * 3f64.sqrt() / 2.0)]
        } else {
            [Vec2::new(p, 0.0), Vec2::new(0.0, p)]
        }
    }

    /// Determinant `|det lattice|` for gap `g` (universal member:
    /// 4.314582562299425 / 8.492640687119284 / 15.510734985006053
    /// / 17.910254037844382).
    pub fn det(self, g: f64) -> f64 {
        let l = self.lattice(g);
        l[0].cross(l[1]).abs()
    }
}

/// Regular n-gon template: side 1, CCW, centred at the origin,
/// vertices at `phase + 360°k/n` on the circumcircle
/// (frontier `hg.py::reg_tile`).
fn template(tile: UniformTile) -> Vec<Vec2> {
    let n = tile.n();
    let r = 1.0 / (2.0 * (std::f64::consts::PI / n as f64).sin());
    (0..n)
        .map(|k| {
            let a = (tile.phase_deg() + 360.0 * k as f64 / n as f64).to_radians();
            Vec2::new(r * a.cos(), r * a.sin())
        })
        .collect()
}

/// Build the orbit cells for `(tile, g, θ, δ)`. Panics (entry
/// contract) if no `k <= kmax` closes.
pub fn cells(tile: UniformTile, g: f64, theta_e_deg: f64, delta: f64) -> (Vec<Cell>, OutwardGapReport) {
    let tmpl = template(tile);
    hankin::build_cells_outward_gap_grid(&[tmpl.as_slice()], &[theta_e_deg], delta, tile.lattice(g), KMAX)
}

fn assert_gates(report: &OutwardGapReport, tile: UniformTile, g: f64, theta_e_deg: f64, delta: f64) {
    assert!(
        report.complete_interior && report.interior_stranded == 0,
        "{}: outward gap-grid pairing incomplete at (g={g}, theta={theta_e_deg}, delta={delta})",
        tile.id()
    );
    assert!(
        report.area_err_rel <= 1e-12,
        "{}: area witness {area} vs |det| {det} at (g={g}, theta={theta_e_deg}, delta={delta})",
        tile.id(),
        area = report.area_sum,
        det = report.det
    );
}

fn assemble(
    cells: Vec<Cell>,
    tile: UniformTile,
    g: f64,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    LatticeTiling {
        id: tile.id(),
        name,
        description,
        lattice: tile.lattice(g),
        cells,
        offset: Vec2::ZERO,
        group: tile.group(),
        lattice_kind: tile.lattice_kind(),
        category: TilingCategory::Experimental,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

fn cached_pick(tile: UniformTile, name: &'static str, description: &'static str) -> LatticeTiling {
    assemble(pick_cells(tile).to_vec(), tile, GAP, name, description)
}

/// Cached universal-member cells for one config, built once per
/// process (gates asserted in `get_or_init`; arbitrary rows are
/// never cached).
fn pick_cells(tile: UniformTile) -> &'static [Cell] {
    use std::sync::OnceLock;
    static HEX: OnceLock<Vec<Cell>> = OnceLock::new();
    static OCT: OnceLock<Vec<Cell>> = OnceLock::new();
    static DOD_TRI: OnceLock<Vec<Cell>> = OnceLock::new();
    static DOD_SQ: OnceLock<Vec<Cell>> = OnceLock::new();
    let slot = match tile {
        UniformTile::Hex => &HEX,
        UniformTile::Oct => &OCT,
        UniformTile::DodecTri => &DOD_TRI,
        UniformTile::DodecSq => &DOD_SQ,
    };
    slot.get_or_init(|| {
        let (cells, report) = cells(tile, GAP, THETA_E_DEG, DELTA);
        assert_gates(&report, tile, GAP, THETA_E_DEG, DELTA);
        cells
    })
}

/// Hexagon on the triangular lattice: `P = √3 + 0.5`, 6 faces.
/// Symmetry measured `P6m`.
pub fn hankin_hex_uniform_gap_grid() -> LatticeTiling {
    cached_pick(
        UniformTile::Hex,
        "Uniform spaced-hexagon Hankin gap-grid (g=0.5, θ=45°, δ=0)",
        "UNREGISTERED PROTOTYPE: frontier uniform member — regular hexagons (side 1, vertices at 30°+60°k) on the triangular centre lattice with pitch P = √3 + g = 2.232051 (g = 0.5), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (6 orbit faces per cell: one hexagon 12-gon 2.598076, two 12-gons 0.670753, three diamonds 0.125; Σ = |det| = 4.314582562299425). Built with hankin::build_cells_outward_gap_grid (global greedy Kaplan pairing, no-re-entry filter), closing at k = 3. Symmetry measured as p6m on the hexagonal lattice. Experimental category pending evaluation.",
    )
}

/// Octagon on the square lattice: `P = 1+√2 + 0.5`, 8 faces.
/// Symmetry measured `P4m`.
pub fn hankin_oct_uniform_gap_grid() -> LatticeTiling {
    cached_pick(
        UniformTile::Oct,
        "Uniform spaced-octagon Hankin gap-grid (g=0.5, θ=45°, δ=0)",
        "UNREGISTERED PROTOTYPE: frontier uniform member — regular octagons (side 1, vertices at 22.5°+45°k) on the square centre lattice with pitch P = 1+√2 + g = 2.914214 (g = 0.5), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (8 orbit faces per cell: one octagon 16-gon 4.828427, one square 1.457107, four heptagons 0.489277, two diamonds 0.125; Σ = |det| = 8.492640687119284). Built with hankin::build_cells_outward_gap_grid, closing at k = 3; the 168 collinear head-on corridor pairs are handled by the colinear-endpoint correction. Symmetry measured as p4m on the square lattice. Experimental category pending evaluation.",
    )
}

/// Dodecagon on the triangular lattice: `P = 2+√3 + 0.5`, 12 faces.
/// Symmetry measured `P6m`.
pub fn hankin_dodec_tri_uniform_gap_grid() -> LatticeTiling {
    cached_pick(
        UniformTile::DodecTri,
        "Uniform spaced-dodecagon Hankin gap-grid, triangular (g=0.5, θ=45°, δ=0)",
        "UNREGISTERED PROTOTYPE: frontier uniform member — regular dodecagons (side 1, vertices at 15°+30°k) on the triangular centre lattice with pitch P = 2+√3 + g = 4.232051 (g = 0.5), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (12 orbit faces per cell: one dodecagon 24-gon 11.196152, two 6-gons 0.633975, six 8-gons 0.445272, three diamonds 0.125; Σ = |det| = 15.510734985006053). Built with hankin::build_cells_outward_gap_grid (global greedy Kaplan pairing, no-re-entry filter), closing at k = 3. Symmetry measured as p6m on the hexagonal lattice. Experimental category pending evaluation.",
    )
}

/// Dodecagon on the square lattice: `P = 2+√3 + 0.5`, 12 faces.
/// Symmetry measured `P4m`.
pub fn hankin_dodec_sq_uniform_gap_grid() -> LatticeTiling {
    cached_pick(
        UniformTile::DodecSq,
        "Uniform spaced-dodecagon Hankin gap-grid, square (g=0.5, θ=45°, δ=0)",
        "UNREGISTERED PROTOTYPE: frontier uniform member — regular dodecagons (side 1, vertices at 15°+30°k) on the square centre lattice with pitch P = 2+√3 + g = 4.232051 (g = 0.5), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (12 orbit faces per cell: one dodecagon 24-gon 11.196152, one 16-gon 3.316987, four 8-gons 0.445272, four quads 0.341506, two diamonds 0.125; Σ = |det| = 17.910254037844382). Built with hankin::build_cells_outward_gap_grid (global greedy Kaplan pairing, no-re-entry filter), closing at k = 3. Symmetry measured as p4m on the square lattice. Experimental category pending evaluation.",
    )
}

/// Prototype card at other construction parameters. Exact
/// matches to the universal member delegate to that config's
/// cached constructor; other rows compute on demand and declare
/// the honest `P1` placeholder (symmetry unmeasured for that row).
pub fn hankin_uniform_gap_grid_with_params(
    tile: UniformTile,
    g: f64,
    theta_e_deg: f64,
    delta: f64,
) -> LatticeTiling {
    if (g, theta_e_deg, delta) == (GAP, THETA_E_DEG, DELTA) {
        return match tile {
            UniformTile::Hex => hankin_hex_uniform_gap_grid(),
            UniformTile::Oct => hankin_oct_uniform_gap_grid(),
            UniformTile::DodecTri => hankin_dodec_tri_uniform_gap_grid(),
            UniformTile::DodecSq => hankin_dodec_sq_uniform_gap_grid(),
        };
    }
    let (cells, report) = cells(tile, g, theta_e_deg, delta);
    assert_gates(&report, tile, g, theta_e_deg, delta);
    // Unmeasured row: honest P1 placeholder, generic label.
    LatticeTiling {
        id: tile.id(),
        name: "Uniform spaced-tile Hankin gap-grid (unmeasured parameter row)",
        description: "UNREGISTERED PROTOTYPE: frontier uniform-family spaced regular tile on its natural centre lattice, outward-only Hankin rays built with hankin::build_cells_outward_gap_grid. This is an unmeasured parameter row: symmetry is declared as the honest P1 placeholder; only the universal member (g = 0.5, θ = 45°, δ = 0) carries measured symmetry. Experimental category pending evaluation.",
        lattice: tile.lattice(g),
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P1,
        lattice_kind: tile.lattice_kind(),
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
            "side-count multiset (raw rings)"
        );
        for (g, e) in got.iter().zip(exp.iter()) {
            assert!((g.1 - e.1).abs() < 1e-9, "area {g:?} vs frontier {e:?}");
        }
    }

    /// Universal-member census at all four configs (raw rings;
    /// frontier candidate_summary.json simplified counts + areas).
    #[test]
    fn certified_censuses_all_configs() {
        let (built, report) = cells(UniformTile::Hex, GAP, THETA_E_DEG, DELTA);
        assert_eq!(report.k, 3);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 4.314582562299425).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &built,
            &[(12, 1, HEX_AREA), (12, 2, 0.6707531754730578), (4, 3, 0.125)],
        );

        let (built, report) = cells(UniformTile::Oct, GAP, THETA_E_DEG, DELTA);
        assert_eq!(report.k, 3);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 8.492640687119284).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &built,
            &[
                (16, 1, OCT_AREA),
                (4, 1, 1.4571067811865488),
                (7, 4, 0.4892766952966392),
                (4, 2, 0.125),
            ],
        );

        let (built, report) = cells(UniformTile::DodecTri, GAP, THETA_E_DEG, DELTA);
        assert_eq!(report.k, 3);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 15.510734985006053).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &built,
            &[
                (24, 1, DOD_AREA),
                (6, 2, 0.6339745962155625),
                (8, 6, 0.4452722283113886),
                (4, 3, 0.125),
            ],
        );

        let (built, report) = cells(UniformTile::DodecSq, GAP, THETA_E_DEG, DELTA);
        assert_eq!(report.k, 3);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 17.910254037844382).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &built,
            &[
                (24, 1, DOD_AREA),
                (16, 1, 3.316987298107767),
                (8, 4, 0.4452722283113886),
                (4, 4, 0.34150635094611204),
                (4, 2, 0.125),
            ],
        );
    }

    #[test]
    fn uniform_configs_cover_region() {
        for (t, label) in [
            (hankin_hex_uniform_gap_grid(), "uniform-hex"),
            (hankin_oct_uniform_gap_grid(), "uniform-oct"),
            (hankin_dodec_tri_uniform_gap_grid(), "uniform-dodec-tri"),
            (hankin_dodec_sq_uniform_gap_grid(), "uniform-dodec-sq"),
        ] {
            check_covers(&t, label, BBox::new(v2(-8.0, -8.0), v2(8.0, 8.0)));
        }
    }

    #[test]
    fn uniform_rotated_scaled() {
        check_rotated(
            &hankin_hex_uniform_gap_grid(),
            "uniform-hex(rot30,scale2)",
            BBox::new(v2(-12.0, -12.0), v2(12.0, 12.0)),
            2.0,
            30.0,
        );
        check_rotated(
            &hankin_dodec_sq_uniform_gap_grid(),
            "uniform-dodec-sq(rot-17,scale0.5)",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
            0.5,
            -17.0,
        );
    }

    #[test]
    fn uniform_deterministic() {
        for (t, label) in [
            (hankin_hex_uniform_gap_grid(), "uniform-hex"),
            (hankin_oct_uniform_gap_grid(), "uniform-oct"),
            (hankin_dodec_tri_uniform_gap_grid(), "uniform-dodec-tri"),
            (hankin_dodec_sq_uniform_gap_grid(), "uniform-dodec-sq"),
        ] {
            check_det(&t, label, BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)));
        }
    }

    /// Separate (shifted) region windows, default and rotated.
    #[test]
    fn uniform_separate_windows() {
        check_covers(
            &hankin_oct_uniform_gap_grid(),
            "uniform-oct(window+)",
            BBox::new(v2(5.6, -11.2), v2(13.6, -3.2)),
        );
        check_rotated(
            &hankin_dodec_tri_uniform_gap_grid(),
            "uniform-dodec-tri(window-,rot41,scale1.5)",
            BBox::new(v2(-14.3, 4.8), v2(-6.3, 12.8)),
            1.5,
            41.0,
        );
    }

    /// Anchor invariants: the origin tile is the doubled base
    /// ring (12/24-gon) of tile area at scale 1 and 4× at scale 2.
    #[test]
    fn uniform_anchor_tiles() {
        for (t, raw_sides, area) in [
            (hankin_hex_uniform_gap_grid(), 12usize, HEX_AREA),
            (hankin_dodec_tri_uniform_gap_grid(), 24usize, DOD_AREA),
        ] {
            let p = ParamSet::default_for(t.params());
            let r = t.generate(&p, &Query { region: BBox::new(v2(-0.5, -0.5), v2(0.5, 0.5)) });
            let tile: Vec<_> = r.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
            assert_eq!(tile.len(), 1, "origin lies in exactly one tile");
            assert_eq!(tile[0].poly.len(), raw_sides);
            assert!((tile[0].poly.area().abs() - area).abs() < 1e-9);

            let mut p2 = ParamSet::default_for(t.params());
            p2.set(crate::lattice::SCALE_ID, ParamValue::Float(2.0));
            let r2 = t.generate(&p2, &Query { region: BBox::new(v2(-1.0, -1.0), v2(1.0, 1.0)) });
            let tile2: Vec<_> = r2.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
            assert_eq!(tile2.len(), 1);
            assert!((tile2[0].poly.area().abs() - 4.0 * area).abs() < 1e-9);
        }
    }

    /// Metadata / lattice contract for all four configs.
    #[test]
    fn uniform_metadata() {
        for (t, tile, p, ncells, group) in [
            (hankin_hex_uniform_gap_grid(), UniformTile::Hex, 3f64.sqrt() + 0.5, 6, WallpaperGroup::P6m),
            (hankin_oct_uniform_gap_grid(), UniformTile::Oct, 1.0 + 2f64.sqrt() + 0.5, 8, WallpaperGroup::P4m),
            (hankin_dodec_tri_uniform_gap_grid(), UniformTile::DodecTri, 2.0 + 3f64.sqrt() + 0.5, 12, WallpaperGroup::P6m),
            (hankin_dodec_sq_uniform_gap_grid(), UniformTile::DodecSq, 2.0 + 3f64.sqrt() + 0.5, 12, WallpaperGroup::P4m),
        ] {
            assert_eq!(t.id(), tile.id());
            assert_eq!(t.category(), TilingCategory::Experimental);
            assert_eq!(t.params().len(), 2);
            assert_eq!(t.params()[0].id, crate::lattice::SCALE_ID);
            assert_eq!(t.params()[1].id, crate::lattice::ROTATION_ID);
            let basis = t.lattice_basis().unwrap();
            assert!((basis[0].x - p).abs() < 1e-12 && basis[0].y.abs() < 1e-12, "{}", tile.id());
            assert!((basis[0].cross(basis[1]) - tile.det(GAP)).abs() < 1e-12);
            assert_eq!(t.cells.len(), ncells);
            assert_eq!(t.group, group, "{}", tile.id());
        }
    }

    /// `with_params` delegates exact universal tuples to the
    /// cached constructors (byte-identical cells).
    #[test]
    fn with_params_delegates() {
        for (via, direct) in [
            (
                hankin_uniform_gap_grid_with_params(UniformTile::Hex, GAP, THETA_E_DEG, DELTA),
                hankin_hex_uniform_gap_grid(),
            ),
            (
                hankin_uniform_gap_grid_with_params(UniformTile::Oct, GAP, THETA_E_DEG, DELTA),
                hankin_oct_uniform_gap_grid(),
            ),
            (
                hankin_uniform_gap_grid_with_params(UniformTile::DodecTri, GAP, THETA_E_DEG, DELTA),
                hankin_dodec_tri_uniform_gap_grid(),
            ),
            (
                hankin_uniform_gap_grid_with_params(UniformTile::DodecSq, GAP, THETA_E_DEG, DELTA),
                hankin_dodec_sq_uniform_gap_grid(),
            ),
        ] {
            assert_eq!(via.cells.len(), direct.cells.len());
            for (a, b) in via.cells.iter().zip(direct.cells.iter()) {
                assert_eq!(a.poly.pts, b.poly.pts);
                assert_eq!(a.seed, b.seed);
            }
        }
    }

    /// Cache parity: every cached config is byte-identical
    /// (vertex bytes + seeds) to a fresh entry run.
    #[test]
    fn cached_configs_match_fresh() {
        for (fresh, cached) in [
            (cells(UniformTile::Hex, GAP, THETA_E_DEG, DELTA).0, hankin_hex_uniform_gap_grid().cells),
            (cells(UniformTile::Oct, GAP, THETA_E_DEG, DELTA).0, hankin_oct_uniform_gap_grid().cells),
            (cells(UniformTile::DodecTri, GAP, THETA_E_DEG, DELTA).0, hankin_dodec_tri_uniform_gap_grid().cells),
            (cells(UniformTile::DodecSq, GAP, THETA_E_DEG, DELTA).0, hankin_dodec_sq_uniform_gap_grid().cells),
        ] {
            assert_eq!(fresh.len(), cached.len());
            for (a, b) in fresh.iter().zip(cached.iter()) {
                assert_eq!(a.poly.pts, b.poly.pts);
                assert_eq!(a.seed, b.seed);
            }
        }
    }

    // --- symmetry measurement (see `measured_symmetry_*`) ---
    // Same centroid-floor-normalised rep-set invariance as the
    // sibling modules: an isometry preserves the tiling iff
    // every transformed rep, likewise normalised (with a ±1
    // lattice-shift search for boundary centroids), lands on a
    // rep (bijection checked).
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
    fn rot90(p: Vec2) -> Vec2 {
        Vec2::new(-p.y, p.x)
    }
    fn rot180(p: Vec2) -> Vec2 {
        Vec2::new(-p.x, -p.y)
    }
    fn mirror_x(p: Vec2) -> Vec2 {
        Vec2::new(p.x, -p.y)
    }
    fn mirror_diag(p: Vec2) -> Vec2 {
        Vec2::new(p.y, p.x)
    }

    /// Triangular configs: 60°/120° rotations and the x-mirror
    /// preserve the rep set → D6/p6m (frontier: p6m).
    #[test]
    fn measured_symmetry_triangular_p6m() {
        for tile in [UniformTile::Hex, UniformTile::DodecTri] {
            let (cells, _) = cells(tile, GAP, THETA_E_DEG, DELTA);
            let l = tile.lattice(GAP);
            let (r60, r120, mir) = (
                preserves(&cells, l, rot60),
                preserves(&cells, l, rot120),
                preserves(&cells, l, mirror_x),
            );
            eprintln!("uniform {:?} symmetry: rot60={r60} rot120={r120} mirror_x={mir}", tile);
            assert!(r60 && r120 && mir, "{tile:?} expected p6m (rotations + mirror)");
        }
    }

    /// Square configs: 90°/180° rotations and both mirror
    /// families preserve the rep set → D4/p4m (frontier: p4m).
    #[test]
    fn measured_symmetry_square_p4m() {
        for tile in [UniformTile::Oct, UniformTile::DodecSq] {
            let (cells, _) = cells(tile, GAP, THETA_E_DEG, DELTA);
            let l = tile.lattice(GAP);
            let (r90, r180, mx, md) = (
                preserves(&cells, l, rot90),
                preserves(&cells, l, rot180),
                preserves(&cells, l, mirror_x),
                preserves(&cells, l, mirror_diag),
            );
            eprintln!("uniform {:?} symmetry: rot90={r90} rot180={r180} mirror_x={mx} mirror_diag={md}", tile);
            assert!(r90 && r180 && mx && md, "{tile:?} expected p4m (rot90/180 + both mirrors)");
        }
    }
}
