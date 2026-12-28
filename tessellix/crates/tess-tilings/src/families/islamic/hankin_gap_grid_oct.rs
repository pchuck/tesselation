//! UNREGISTERED PROTOTYPE — spaced-octagon Hankin gap-grid card
//! `hankin-oct-gap-grid` (not in any `TILINGS` table; no registry,
//! census, or docs surface is touched by this module).
//!
//! Companion to [`super::hankin_gap_grid`] and
//! [`super::hankin_gap_grid_dodec`] for the certified spaced-octagon
//! candidate (`.scratch/hankin-gap-grid/alt-oct/REPORT.md`,
//! re-certified through the Rust entry in `OCT-PROBE.md`): an
//! axis-aligned regular octagon of side 1 (the landed
//! `hankin_4_8_8::TILE_0`, translated to centre at the origin),
//! replicated on the square centre lattice `(p, 0)`, `(0, p)` with
//! pitch `p = 1 + √2 + g`, so facing edges keep a `g`-wide gap.
//! Every edge fires two outward rays (δ = 0: both from the edge
//! midpoint, leans `±θ` from the outward normal) and the rays are
//! paired globally under the Kaplan cost law with the no-re-entry
//! filter of [`hankin::build_cells_outward_gap_grid`].
//!
//! Certified default point: `g = 0.25`, `θ = 45°`, `δ = 0`.
//! Orbit census (8 representatives, Σ areas = `|det| = p²` =
//! `7.098033905932737`): 1 octagon 16-gon `4.82842712474619`
//! (`2(1+√2)`, the template untouched in outward mode), 1 quad
//! `0.9160533905932704`, 4 heptagons `0.32276334764831915`,
//! 2 small squares `g²/2 = 0.03125` (two distinct centroid classes
//! mod lattice, `(½,0)` and `(0,½)` — the alt-oct inventory's
//! one-square count undercounts by exactly one orbit; see
//! `OCT-PROBE.md` §4). The entry closes at `k = 3` with
//! `interior_stranded = 0`.
//!
//! Symmetry is **measured** (centroid-floor-normalised rep-set
//! invariance under 90°/180° rotations and both mirror families,
//! modulo the lattice — see `measured_symmetry_p4m` in the tests)
//! → `P4m` on the square lattice. `params` expose only the
//! similarity `scale`/`rotation`; `g`, `θ`, `δ` are
//! construction-time constants, settable through
//! [`hankin_oct_gap_grid_with_params`]. The default-point cells
//! are cached behind `OnceLock` (see `PERF-CACHING.md`); a real
//! registry landing would still need a `TILINGS` row,
//! classification arm, `LATTICE_ORDER` entry, census pins, and
//! docs — see `CARD-PROTOTYPE-4.md` in scratch.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin::{self, OutwardGapReport};
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::hankin_4_8_8::TILE_0;

/// Certified default interstitial gap (edge-to-edge clearance).
pub const GAP: f64 = 0.25;
/// Certified default ray angle from the outward normal (degrees).
pub const THETA_E_DEG: f64 = 45.0;
/// Certified default two-point split (δ = 0: single midpoint starts).
pub const DELTA: f64 = 0.0;
/// Closing-patch search ceiling passed to the entry (it scans upward
/// from `k = 3` and returns the first closing `k`; the certified
/// point closes at `k = 3`).
pub const KMAX: i64 = 4;
/// Registry-style id of the (unregistered) prototype card.
pub const ID: &str = "hankin-oct-gap-grid";
/// Octagon area `2(1+√2)` (side 1).
pub const OCT_AREA: f64 = 4.82842712474619;

/// Pitch for gap `g`: `p = 1 + √2 + g` (diameter + gap).
pub fn pitch(g: f64) -> f64 {
    1.0 + 2f64.sqrt() + g
}

/// Square centre lattice for gap `g`: `(p, 0)`, `(0, p)`. At
/// `g = 0.25`: `p = 2.664213562373095`, `|det| = 7.098033905932737`.
pub fn lattice(g: f64) -> [Vec2; 2] {
    let p = pitch(g);
    [Vec2::new(p, 0.0), Vec2::new(0.0, p)]
}

/// The octagon template, centred at the origin: the landed
/// `hankin_4_8_8::TILE_0` (which spans `[0, L]²`) translated by
/// `−(L/2, L/2)`, `L = 1 + √2`. Centring is a pure translation
/// (census, areas, and det are invariant), and it makes the
/// origin-based symmetry measurement well-defined.
fn template() -> &'static [Vec2] {
    use std::sync::OnceLock;
    static T: OnceLock<Vec<Vec2>> = OnceLock::new();
    T.get_or_init(|| {
        let h = (1.0 + 2f64.sqrt()) / 2.0;
        TILE_0.iter().map(|v| Vec2::new(v.x - h, v.y - h)).collect()
    })
}

/// Build the orbit cells for `(g, θ, δ)` on the square lattice.
/// Panics (entry contract) if no `k <= kmax` closes.
pub fn cells(g: f64, theta_e_deg: f64, delta: f64) -> (Vec<Cell>, OutwardGapReport) {
    hankin::build_cells_outward_gap_grid(&[template()], &[theta_e_deg], delta, lattice(g), KMAX)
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

fn card(cells: Vec<Cell>, report: &OutwardGapReport, g: f64, theta_e_deg: f64, delta: f64) -> LatticeTiling {
    assert_gates(report, g, theta_e_deg, delta);
    assemble(cells, g)
}

fn assemble(cells: Vec<Cell>, g: f64) -> LatticeTiling {
    LatticeTiling {
        id: ID,
        name: "Spaced-octagon Hankin gap-grid (g=0.25, θ=45°, δ=0)",
        description: "UNREGISTERED PROTOTYPE: spaced regular octagons (side 1) on the square centre lattice with edge-to-edge gap g = 0.25 (pitch p = 1+√2+g = 2.664214), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (8 orbit faces per cell: one octagon 16-gon 4.828427, one quad 0.916053, four heptagons 0.322763, two small squares 0.03125; Σ = |det| = 7.098033905932737). Built with hankin::build_cells_outward_gap_grid (global greedy Kaplan pairing, no-re-entry filter), closing at k = 3 with no interior stranded rays. Symmetry measured as p4m on the square lattice (90°/180° rotation + both mirror families rep-set invariance). Experimental category pending evaluation.",
        lattice: lattice(g),
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P4m,
        lattice_kind: LatticeKind::Square,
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
/// are a small `Vec<Cell>` clone instead of an entry re-run (see
/// `PERF-CACHING.md`). Parameterised variants are never cached.
fn default_cells() -> &'static [Cell] {
    use std::sync::OnceLock;
    static DEFAULT: OnceLock<Vec<Cell>> = OnceLock::new();
    DEFAULT.get_or_init(|| {
        let (cells, report) = cells(GAP, THETA_E_DEG, DELTA);
        assert_gates(&report, GAP, THETA_E_DEG, DELTA);
        cells
    })
}

/// The certified default card: `g = 0.25`, `θ = 45°`, `δ = 0`.
pub fn hankin_oct_gap_grid() -> LatticeTiling {
    assemble(default_cells().to_vec(), GAP)
}

/// Prototype card at other construction parameters (e.g. the
/// certified `g = 0.5` / `g = 1.0` family rows). Same id.
pub fn hankin_oct_gap_grid_with_params(g: f64, theta_e_deg: f64, delta: f64) -> LatticeTiling {
    let (cells, report) = cells(g, theta_e_deg, delta);
    card(cells, &report, g, theta_e_deg, delta)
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

    /// Full certified census at the default point, from
    /// `OCT-PROBE.md` / alt-oct `REPORT.md` (8 orbits — two
    /// distinct small-square orbits, not one).
    #[test]
    fn certified_census_matches_probe() {
        let (cells, report) = cells(GAP, THETA_E_DEG, DELTA);
        assert_eq!(report.k, 3, "certified point closes at k = 3");
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 7.098033905932737).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &cells,
            &[
                (16, 1, OCT_AREA),
                (4, 1, 0.9160533905932704),
                (7, 4, 0.32276334764831915),
                (4, 2, 0.03125),
            ],
        );
    }

    #[test]
    fn hankin_oct_gap_grid_covers_region() {
        check_covers(
            &hankin_oct_gap_grid(),
            "hankin-oct-gap-grid",
            BBox::new(v2(-8.0, -8.0), v2(8.0, 8.0)),
        );
    }

    #[test]
    fn hankin_oct_gap_grid_rotated_scaled() {
        check_rotated(
            &hankin_oct_gap_grid(),
            "hankin-oct-gap-grid(rot30,scale2)",
            BBox::new(v2(-12.0, -12.0), v2(12.0, 12.0)),
            2.0,
            30.0,
        );
        check_rotated(
            &hankin_oct_gap_grid(),
            "hankin-oct-gap-grid(rot-17,scale0.5)",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
            0.5,
            -17.0,
        );
    }

    #[test]
    fn hankin_oct_gap_grid_deterministic() {
        check_det(
            &hankin_oct_gap_grid(),
            "hankin-oct-gap-grid",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// Separate (shifted) region windows, default and rotated.
    #[test]
    fn hankin_oct_gap_grid_separate_windows() {
        check_covers(
            &hankin_oct_gap_grid(),
            "hankin-oct-gap-grid(window+)",
            BBox::new(v2(5.6, -11.2), v2(13.6, -3.2)),
        );
        check_rotated(
            &hankin_oct_gap_grid(),
            "hankin-oct-gap-grid(window-,rot41,scale1.5)",
            BBox::new(v2(-14.3, 4.8), v2(-6.3, 12.8)),
            1.5,
            41.0,
        );
    }

    /// Anchor invariants: the origin octagon is the 16-gon of
    /// area `OCT_AREA` at scale 1 and `4·OCT_AREA` at scale 2.
    #[test]
    fn hankin_oct_gap_grid_anchor_octagon() {
        let t = hankin_oct_gap_grid();
        let p = ParamSet::default_for(t.params());
        let r = t.generate(&p, &Query { region: BBox::new(v2(-0.5, -0.5), v2(0.5, 0.5)) });
        let oct: Vec<_> = r.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
        assert_eq!(oct.len(), 1, "origin lies in exactly one tile");
        assert_eq!(oct[0].poly.len(), 16);
        assert!((oct[0].poly.area().abs() - OCT_AREA).abs() < 1e-9);

        let mut p2 = ParamSet::default_for(t.params());
        p2.set(crate::lattice::SCALE_ID, ParamValue::Float(2.0));
        let r2 = t.generate(&p2, &Query { region: BBox::new(v2(-1.0, -1.0), v2(1.0, 1.0)) });
        let oct2: Vec<_> = r2.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
        assert_eq!(oct2.len(), 1);
        assert!((oct2[0].poly.area().abs() - 4.0 * OCT_AREA).abs() < 1e-9);
    }

    /// Metadata / lattice contract: id, category, similarity
    /// params, and the exact square basis at `g = 0.25`.
    #[test]
    fn hankin_oct_gap_grid_metadata() {
        let t = hankin_oct_gap_grid();
        assert_eq!(t.id(), ID);
        assert_eq!(t.category(), TilingCategory::Experimental);
        assert_eq!(t.params().len(), 2);
        assert_eq!(t.params()[0].id, crate::lattice::SCALE_ID);
        assert_eq!(t.params()[1].id, crate::lattice::ROTATION_ID);
        let basis = t.lattice_basis().unwrap();
        assert!((basis[0].x - 2.664213562373095).abs() < 1e-12);
        assert!(basis[0].y.abs() < 1e-12);
        assert!(basis[1].x.abs() < 1e-12);
        assert!((basis[1].y - 2.664213562373095).abs() < 1e-12);
        assert!((basis[0].cross(basis[1]) - 7.098033905932737).abs() < 1e-12);
        assert_eq!(t.cells.len(), 8);
    }

    /// Alternate certified family rows: `g = 0.5` and `g = 1.0`
    /// (θ = 45°, δ = 0; full-precision areas from the Rust entry,
    /// agreeing with alt-oct `REPORT.md` to its 9 digits).
    #[test]
    fn hankin_oct_gap_grid_alternate_gaps() {
        let (c05, report) = cells(0.5, THETA_E_DEG, DELTA);
        assert_eq!(report.k, 3);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 8.492640687119284).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &c05,
            &[
                (16, 1, OCT_AREA),
                (4, 1, 1.4571067811865461),
                (7, 4, 0.4892766952966374),
                (4, 2, 0.125),
            ],
        );
        check_covers(
            &hankin_oct_gap_grid_with_params(0.5, THETA_E_DEG, DELTA),
            "hankin-oct-gap-grid(g0.5)",
            BBox::new(v2(-8.0, -8.0), v2(8.0, 8.0)),
        );

        let (cells, report) = cells(1.0, THETA_E_DEG, DELTA);
        assert_eq!(report.k, 3);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 11.65685424949238).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        assert_census(
            &cells,
            &[
                (16, 1, OCT_AREA),
                (4, 1, 2.9142135623730994),
                (7, 4, 0.728553390593274),
                (4, 2, 0.5),
            ],
        );
        check_covers(
            &hankin_oct_gap_grid_with_params(1.0, THETA_E_DEG, DELTA),
            "hankin-oct-gap-grid(g1.0)",
            BBox::new(v2(-8.0, -8.0), v2(8.0, 8.0)),
        );
    }

    /// Cache parity: the cached default construction is
    /// byte-identical (vertex bytes + seeds) to a fresh entry run.
    #[test]
    fn cached_default_matches_fresh() {
        let (fresh, _) = cells(GAP, THETA_E_DEG, DELTA);
        let cached = hankin_oct_gap_grid().cells;
        assert_eq!(fresh.len(), cached.len());
        for (a, b) in fresh.iter().zip(cached.iter()) {
            assert_eq!(a.poly.pts, b.poly.pts);
            assert_eq!(a.seed, b.seed);
        }
    }

    // --- symmetry measurement (see `measured_symmetry_p4m`) ---
    // Centroid-floor-normalised rep-set invariance: shift every
    // rep by the lattice vector bringing its vertex-mean centroid
    // into the fundamental parallelogram, key by rounded sorted
    // vertices; an isometry preserves the tiling iff every
    // transformed rep, likewise normalised (with a ±1 lattice
    // shift search for boundary centroids), lands on a rep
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

    /// Measured symmetry at the certified point: 90°/180°
    /// rotations and both mirror families all preserve the rep
    /// set modulo the square lattice. Rotation + one mirror
    /// generate D4 on the square lattice → p4m (declared
    /// `P4m` / `LatticeKind::Square`).
    #[test]
    fn measured_symmetry_p4m() {
        let (cells, _) = cells(GAP, THETA_E_DEG, DELTA);
        let l = lattice(GAP);
        let (r90, r180, mx, md) = (
            preserves(&cells, l, rot90),
            preserves(&cells, l, rot180),
            preserves(&cells, l, mirror_x),
            preserves(&cells, l, mirror_diag),
        );
        eprintln!("oct gap-grid symmetry: rot90={r90} rot180={r180} mirror_x={mx} mirror_diag={md}");
        assert!(r90 && r180 && mx && md, "expected p4m (rot90 && rot180 && both mirrors)");
    }
}
