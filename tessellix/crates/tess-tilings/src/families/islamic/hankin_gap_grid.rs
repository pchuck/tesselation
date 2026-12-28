//! UNREGISTERED PROTOTYPE — spaced-hexagon Hankin gap-grid card
//! `hankin-hex-gap-grid` (not in any `TILINGS` table; no registry,
//! census, or docs surface is touched by this module).
//!
//! Turns the Python-certified outward-only hex candidate
//! (`.scratch/hankin-gap-grid/strong-hex/CELLS.md`, cross-checked
//! against the Rust entry in `examples/hankin_family_probe.rs`) into a
//! `Tiling` implementation on the outward gap-grid engine
//! [`hankin::build_cells_outward_gap_grid`]: a flat-top regular
//! hexagon of side 1 at the origin, replicated on the triangular
//! centre lattice `a1 = s·(3/2, √3/2)`, `a2 = s·(0, √3)` with
//! `s = 1 + g/√3`, so facing edges keep a `g`-wide gap. Every edge
//! fires two outward rays (cross two-point mode: starts
//! `midpoint ± (δ/2)·t`, leans `±θ` from the outward normal) and the
//! rays are paired globally under the Kaplan cost law with the
//! no-re-entry filter.
//!
//! Certified default point: `g = 1.0`, `θ = 45°`, `δ = 0.25`.
//! Orbit census (12 representatives, Σ areas = `|det|` =
//! `6.4641016151377535`): 1 hex 18-gon `2.598076211353316`
//! (`3√3/2`, the template split at the 12 ray starts), 6 triangles
//! `0.015625` (`δ²·cotθ/4`), 3 quads `0.28125`
//! (`(g − δ·cotθ)(g·tanθ − δ)/2`), 2 octadecagons
//! `1.464262701892…` (the pocket remainder). The entry closes at
//! `k = 3` with `interior_stranded = 0` and area witness ≤ 1e-15.
//!
//! Symmetry is **measured** (centroid-floor-normalised rep-set
//! invariance under 60°/120° rotations and the x-axis mirror, modulo
//! the lattice — see `measured_symmetry_p6m` in the tests) →
//! `P6m` on the hexagonal lattice, extending the Python
//! `FAMILY.md` 60°-rotation p6 closure test with the mirror.
//! Category is `Experimental` (the M254 staging category for
//! unproven/unconventional cards), and `params` expose only the
//! similarity `scale`/`rotation` — `g`, `θ`, `δ` are construction-time
//! constants, settable through [`hankin_hex_gap_grid_with_params`]
//! for prototyping other certified family rows. A real registry
//! landing would still need a `TILINGS` row, classification arm,
//! `LATTICE_ORDER` entry, census pins, family/per-tiling docs, and
//! the symmetry measurement — see `CARD-PROTOTYPE.md` in scratch.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin::{self, OutwardGapReport};
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::hankin_hex::TILE_0;

/// Certified default interstitial gap (edge-to-edge clearance).
pub const GAP: f64 = 1.0;
/// Certified default ray angle from the outward normal (degrees).
pub const THETA_E_DEG: f64 = 45.0;
/// Certified default two-point split (absolute length along edge).
pub const DELTA: f64 = 0.25;
/// Closing-patch search ceiling passed to the entry (it scans upward
/// from `k = 3` and returns the first closing `k`; the certified
/// point closes at `k = 3`).
pub const KMAX: i64 = 4;
/// Registry-style id of the (unregistered) prototype card.
pub const ID: &str = "hankin-hex-gap-grid";

/// Hexagon area `3√3/2` (side 1).
pub const HEX_AREA: f64 = 3.0 * 1.7320508075688772 / 2.0;

/// Spaced-hex centre lattice for gap `g`: `s = 1 + g/√3`,
/// `a1 = s·(3/2, √3/2)`, `a2 = s·(0, √3)`. At `g = 1`:
/// `a1 = (2.366025403784438, 1.366025403784439)`,
/// `a2 = (0, 2.732050807568877)`, `|det| = 6.4641016151377535`.
pub fn lattice(g: f64) -> [Vec2; 2] {
    let s = 1.0 + g / 3f64.sqrt();
    [
        Vec2::new(1.5 * s, 3f64.sqrt() / 2.0 * s),
        Vec2::new(0.0, 3f64.sqrt() * s),
    ]
}

/// Build the orbit cells for `(g, θ, δ)` via the outward gap-grid
/// entry. Panics (entry contract) if no `k <= kmax` closes.
pub fn cells(g: f64, theta_e_deg: f64, delta: f64) -> (Vec<Cell>, OutwardGapReport) {
    hankin::build_cells_outward_gap_grid(&[&TILE_0], &[theta_e_deg], delta, lattice(g), KMAX)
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
        name: "Spaced-hexagon Hankin gap-grid (g=1, θ=45°, δ=0.25)",
        description: "UNREGISTERED PROTOTYPE: spaced regular hexagons (side 1) on the triangular centre lattice with edge-to-edge gap g = 1.0, outward-only Hankin rays at θ = 45° from the outward normal, cross two-point split δ = 0.25 (12 orbit faces per cell: one hex 18-gon 2.598076, six triangles 0.015625, three quads 0.28125, two octadecagons 1.464263; Σ = |det| = 6.4641016151377535). Built with hankin::build_cells_outward_gap_grid (global greedy Kaplan pairing, no-re-entry filter), closing at k = 3 with no interior stranded rays. Symmetry measured as p6m on the hexagonal lattice (60°/120° rotation + x-mirror rep-set invariance); Experimental category pending evaluation.",
        lattice: lattice(g),
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        category: TilingCategory::Experimental,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// Cached default-point cells: built (with the construction
/// gates asserted) once per process; subsequent default
/// constructions are a small `Vec<Cell>` clone instead of a
/// ~0.12 s entry re-run (see PERF-PROTOTYPE.md). Parameterised
/// variants are never cached.
fn default_cells() -> &'static [Cell] {
    use std::sync::OnceLock;
    static DEFAULT: OnceLock<Vec<Cell>> = OnceLock::new();
    DEFAULT.get_or_init(|| {
        let (cells, report) = cells(GAP, THETA_E_DEG, DELTA);
        assert_gates(&report, GAP, THETA_E_DEG, DELTA);
        cells
    })
}

/// The certified default card: `g = 1.0`, `θ = 45°`, `δ = 0.25`.
pub fn hankin_hex_gap_grid() -> LatticeTiling {
    assemble(default_cells().to_vec(), GAP)
}

/// Prototype card at other construction parameters (e.g. other
/// Python-certified family/delta rows). Same id — distinct registry
/// ids would be assigned at a real landing.
pub fn hankin_hex_gap_grid_with_params(g: f64, theta_e_deg: f64, delta: f64) -> LatticeTiling {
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

    // --- symmetry measurement (see `measured_symmetry_p6m`) ---
    // Centroid-floor-normalised rep-set invariance: shift every rep
    // by the lattice vector bringing its vertex-mean centroid into
    // the fundamental parallelogram, key by rounded sorted vertices;
    // an isometry preserves the tiling iff every transformed rep,
    // likewise normalised, lands on a rep (bijection checked).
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

    /// Measured symmetry at the certified point: 60°/120° rotations
    /// and the x-axis mirror all preserve the rep set modulo the
    /// lattice (rotation lattice automorphism a1→a2, a2→a2−a1;
    /// mirror a1→a1−a2, a2→−a2). Rotation + one mirror generate
    /// D6 on the hexagonal lattice → p6m. This extends the Python
    /// FAMILY.md 60°-rotation closure test with the mirror.
    #[test]
    fn measured_symmetry_p6m() {
        let (cells, _) = cells(GAP, THETA_E_DEG, DELTA);
        let l = lattice(GAP);
        let (r60, r120, mir) = (preserves(&cells, l, rot60), preserves(&cells, l, rot120), preserves(&cells, l, mirror_x));
        eprintln!("hex gap-grid symmetry: rot60={r60} rot120={r120} mirror_x={mir}");
        assert!(r60 && r120 && mir, "expected p6m (rot60 && rot120 && mirror)");
    }

    /// Symmetry of the δ = 0 family row (g = 1.0, θ = 57.526340873°,
    /// diamond census, 6 orbits): same D6 candidates as the default.
    #[test]
    fn measured_symmetry_delta_zero() {
        let (cells, _) = cells(1.0, 57.526340873, 0.0);
        let l = lattice(1.0);
        let (r60, r120, mir) = (preserves(&cells, l, rot60), preserves(&cells, l, rot120), preserves(&cells, l, mirror_x));
        eprintln!("hex delta=0 symmetry: rot60={r60} rot120={r120} mirror_x={mir}");
        assert!(r60 && r120 && mir, "expected p6m (rot60 && rot120 && mirror)");
    }

    /// The full certified census at the default point, from
    /// `strong-hex/CELLS.md` §1–2 (areas to full precision; the
    /// octadecagon is `(det − A_hex − 6·A_tri − 3·A_quad)/2`).
    #[test]
    fn certified_census_matches_python() {
        let (cells, report) = cells(GAP, THETA_E_DEG, DELTA);
        assert_eq!(report.k, 3, "certified point closes at k = 3");
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!((report.det - 6.4641016151377535).abs() < 1e-12);
        assert!(report.area_err_rel <= 1e-12);
        let octadecagon = (report.det - HEX_AREA - 6.0 * 0.015625 - 3.0 * 0.28125) / 2.0;
        assert!((octadecagon - 1.464262701892).abs() < 1e-12);
        // Three 18-gons: the split hex itself plus the two pocket
        // octadecagons (CELLS.md counts the hex separately from the
        // pockets; the side-count census merges them).
        let mut expected: Vec<(usize, f64)> =
            vec![(18, HEX_AREA), (18, octadecagon), (18, octadecagon)];
        expected.extend(std::iter::repeat((4, 0.28125)).take(3));
        expected.extend(std::iter::repeat((3, 0.015625)).take(6));
        expected.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        let got = sorted_census(&cells);
        assert_eq!(got.len(), 12, "12 orbit representatives per cell");
        assert_eq!(
            got.iter().map(|&(s, _)| s).collect::<Vec<_>>(),
            expected.iter().map(|&(s, _)| s).collect::<Vec<_>>(),
            "side-count multiset"
        );
        for (g, e) in got.iter().zip(expected.iter()) {
            assert!((g.1 - e.1).abs() < 1e-9, "area {g:?} vs certified {e:?}");
        }
    }

    #[test]
    fn hankin_hex_gap_grid_covers_region() {
        check_covers(
            &hankin_hex_gap_grid(),
            "hankin-hex-gap-grid",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
        );
    }

    #[test]
    fn hankin_hex_gap_grid_rotated_scaled() {
        check_rotated(
            &hankin_hex_gap_grid(),
            "hankin-hex-gap-grid(rot30,scale2)",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
            2.0,
            30.0,
        );
        check_rotated(
            &hankin_hex_gap_grid(),
            "hankin-hex-gap-grid(rot-17,scale0.5)",
            BBox::new(v2(-8.0, -8.0), v2(8.0, 8.0)),
            0.5,
            -17.0,
        );
    }

    #[test]
    fn hankin_hex_gap_grid_deterministic() {
        check_det(
            &hankin_hex_gap_grid(),
            "hankin-hex-gap-grid",
            BBox::new(v2(-8.0, -8.0), v2(8.0, 8.0)),
        );
    }

    /// Separate (shifted) region windows, default and rotated:
    /// coverage must not depend on the window being centred.
    #[test]
    fn hankin_hex_gap_grid_separate_windows() {
        check_covers(
            &hankin_hex_gap_grid(),
            "hankin-hex-gap-grid(window+)",
            BBox::new(v2(5.3, -9.1), v2(13.3, -1.1)),
        );
        check_rotated(
            &hankin_hex_gap_grid(),
            "hankin-hex-gap-grid(window-,rot53,scale1.5)",
            BBox::new(v2(-14.7, 3.2), v2(-6.7, 11.2)),
            1.5,
            53.0,
        );
    }

    /// Anchor invariants: the origin hex is the 18-gon of area
    /// `A_hex` at scale 1 and `4·A_hex` at scale 2 (world placement
    /// is scale-then-rotate from the origin template).
    #[test]
    fn hankin_hex_gap_grid_anchor_hex() {
        let t = hankin_hex_gap_grid();
        let p = ParamSet::default_for(t.params());
        let r = t.generate(&p, &Query { region: BBox::new(v2(-0.5, -0.5), v2(0.5, 0.5)) });
        let hex: Vec<_> = r.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
        assert_eq!(hex.len(), 1, "origin lies in exactly one tile");
        assert_eq!(hex[0].poly.len(), 18);
        assert!((hex[0].poly.area().abs() - HEX_AREA).abs() < 1e-9);

        let mut p2 = ParamSet::default_for(t.params());
        p2.set(crate::lattice::SCALE_ID, ParamValue::Float(2.0));
        let r2 = t.generate(&p2, &Query { region: BBox::new(v2(-1.0, -1.0), v2(1.0, 1.0)) });
        let hex2: Vec<_> = r2.tiles.iter().filter(|tl| tl.poly.contains(Vec2::ZERO)).collect();
        assert_eq!(hex2.len(), 1);
        assert!((hex2[0].poly.area().abs() - 4.0 * HEX_AREA).abs() < 1e-9);
    }

    /// Cache parity: the cached default construction is
    /// byte-identical (vertex bytes + seeds) to a fresh entry run.
    #[test]
    fn cached_default_matches_fresh() {
        let (fresh, _) = cells(GAP, THETA_E_DEG, DELTA);
        let cached = hankin_hex_gap_grid().cells;
        assert_eq!(fresh.len(), cached.len());
        for (a, b) in fresh.iter().zip(cached.iter()) {
            assert_eq!(a.poly.pts, b.poly.pts);
            assert_eq!(a.seed, b.seed);
        }
    }

    /// Metadata / lattice contract: id, category, similarity params,
    /// and the exact spaced-hex basis at `g = 1`.
    #[test]
    fn hankin_hex_gap_grid_metadata() {
        let t = hankin_hex_gap_grid();
        assert_eq!(t.id(), ID);
        assert_eq!(t.category(), TilingCategory::Experimental);
        assert_eq!(t.params().len(), 2);
        assert_eq!(t.params()[0].id, crate::lattice::SCALE_ID);
        assert_eq!(t.params()[1].id, crate::lattice::ROTATION_ID);
        let basis = t.lattice_basis().unwrap();
        assert!((basis[0].x - 2.366025403784438).abs() < 1e-12);
        assert!((basis[0].y - 1.366025403784439).abs() < 1e-12);
        assert!(basis[1].x.abs() < 1e-12);
        assert!((basis[1].y - 2.732050807568877).abs() < 1e-12);
        assert!((basis[0].cross(basis[1]) - 6.4641016151377535).abs() < 1e-12);
        assert!(t.cells.len() == 12);
    }

    /// Parameterization beyond the default point: two other
    /// Python-certified rows (family δ=0.25 at `g = 0.5`, and
    /// δ=0 at `g = 1.0` — cross ≡ negate at δ=0) build through the
    /// same entry and pass the same gates.
    #[test]
    fn hankin_hex_gap_grid_parameterized_rows() {
        let (cells, report) = cells(0.5, 71.8981764256, 0.25);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!(report.area_err_rel <= 1e-12);
        assert_eq!(cells.len(), 12);

        let t = hankin_hex_gap_grid_with_params(1.0, 57.526340873, 0.0);
        assert_eq!(t.cells.len(), 6);
        check_covers(&t, "hankin-hex-gap-grid(g1,d0)", BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)));
    }
}
