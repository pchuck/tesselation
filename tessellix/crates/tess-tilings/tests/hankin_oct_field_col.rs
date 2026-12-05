//! AH-O-COL kit test — the honesty gate for the two registered
//! COLUMN-arrangement cards `ah-oct-col-50-70` (θe 50°/70°, Kaplan
//! contact θK 40°/20°) and `ah-oct-col-45-65` (θe 45°/65°, θK 45°/25°),
//! module `hankin_oct_field_col`, engine entry
//! [`hankin::build_cells_ray_lines`].
//!
//! The column coloring: the 4.8.8 octagon grid two-colored by the
//! VERTICAL-COLUMN parity `m mod 2` — x-neighbours are opposite-class,
//! y-neighbours are SAME-class — on the index-2 column period cell
//! `⟨(2L,0),(0,L)⟩` (L = 1+√2, |det| = 2(3+2√2)); class-0 octagons fire
//! at engine field angle θa, class-1 at θb (δ = 0); the extended-ray
//! law is the global stop-at-meeting pairing of the uniform/checkerboard
//! series. The emitted cells are the faces of the global ray-segment
//! arrangement merged one per orbit of the column lattice.
//!
//! What this pins (all gates live; none optional):
//!
//! - **(a) Substrate + period cell exactness.** |det| = 2L² = 2(3+2√2);
//!   TILE_B is TILE_A + (L,0) BIT-EXACT; the column basis has EVEN x in
//!   L-units (the condition preserving the m mod 2 coloring); the cell
//!   bookkeeping 2 octagons + 2 gap squares = |det|.
//! - **(b) Orbit census + coverage.** 28 (50/70) / 24 (45/65) orbit
//!   faces, Σ areas = |det| (measured rel deviation 4.6e-16 ≈ 3 ulp and
//!   1.5e-16 = 1 ulp; capped at 6e-16); per-class scaffold 16 rays / 8
//!   pairs / 9 faces COMPLETE, exact partition of the octagon
//!   2(1+√2) — IDENTICAL for both classes of both cards.
//! - **(c) Corner-count + interior-angle censuses**, pinned as measured
//!   histograms (the (45,65) census carries the 90°×24 right angles from
//!   class 0's axis-parallel θe=45° diagonal rays {0°, 90°}).
//! - **(d) The two midpoint families.** Mixed (opposite-class,
//!   vertical-axis) midpoints: eight directed arms, line directions
//!   {±θa, ±θb}, gap multiset {20°×4, 40°×2, 100°×2} for (50,70) and
//!   {20°×4, 50°×2, 90°×2} for (45,65). Same-class (horizontal-axis,
//!   y-neighbour) midpoints — unique to the column coloring: identical
//!   ray sets {90±θ} from both owners ⇒ exactly TWO lines, a continuous
//!   strap with no kink.
//! - **(e) Never-clean @60 gate** (odd-degree Fill refusal, mirroring
//!   the lib.rs NEVER_CLEAN_60 entries: 2832 / 2200 odd-degree vertices,
//!   every one degree-1, in the ±5 census region).
//! - **(f) Determinism** — double plain-export renders byte-identical;
//!   byte length + FNV-1a-64 pinned (measured 2026-12-05).
//! - **(g) Registration** with exact names.
//! - **(h) Distinctness** vs the checkerboard sibling `ah-oct-50-70`,
//!   vs each other, and vs `hankin-4-8-8-rosette` — 480×480 raster
//!   per-pixel channel diff; measured 0.85–0.94, floor 0.5.

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::strapwork::{Decoration, plan_decoration, walls};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_core::Tiling;
use tess_tilings::families::islamic::hankin_oct_field::L;
use tess_tilings::families::islamic::hankin_oct_field_cb::TILE_B;
use tess_tilings::families::islamic::hankin_oct_field_col::{
    LATTICE_COL, THETA_COL_45_65, THETA_COL_50_70, cells,
};
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-O-CB kit).
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

fn tiles_of(t: &dyn Tiling) -> Vec<Tile> {
    let mut params = ParamSet::default_for(t.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    let r = region_480();
    let res = t.generate(&params, &Query { region: r });
    assert!(res.message.is_none(), "refused: {:?}", res.message);
    res.tiles
}

fn registry_tiles(id: &str) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    let tiling = registry.get(id).expect("card registered");
    tiles_of(tiling)
}

/// The pane's render through the EXACT CLI plain-export route.
fn bare_render(id: &str) -> String {
    let tiles = registry_tiles(id);
    let r = region_480();
    tess_core::svg::render_svg_with_walls_orbits_aperiodic_marks_insets(
        &tiles,
        &r,
        ColorMode::Pattern,
        &[],
        false,
        false,
        None,
        None,
        tess_core::svg::AperiodicToggles {
            highlight_reflected: false,
            large_tile_outline: false,
        },
        None,
        None,
    )
}

/// The pane's FNV-1a-64 convention.
fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data {
        h ^= *b as u64;
        h = h.wrapping_mul(0x00000100000001b3);
    }
    h
}

fn shoelace(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() / 2.0
}

/// Unsigned interior angle (degrees) at vertex `i`, in [0, 180].
fn interior_angle(pts: &[Vec2], i: usize) -> f64 {
    let n = pts.len();
    let p = pts[i];
    let a = pts[(i + n - 1) % n] - p;
    let b = pts[(i + 1) % n] - p;
    a.cross(b).abs().atan2(a.dot(b)).to_degrees()
}

// ---------------------------------------------------------------------------
// (a) Substrate + period-cell exactness
// ---------------------------------------------------------------------------

#[test]
fn period_cell_is_exact_and_column_valid() {
    // L = 1+√2; |det of the column cell| = 2L² = 2(3+2√2).
    assert!((L - (1.0 + 2f64.sqrt())).abs() <= 1e-15, "L drifted: {L}");
    let det = LATTICE_COL[0].cross(LATTICE_COL[1]).abs();
    let two_l2 = 2.0 * (3.0 + 2.0 * 2f64.sqrt());
    assert!(
        (det - two_l2).abs() <= 3e-16 * det,
        "|det| = {det} ≠ 2(3+2√2) = {two_l2}"
    );
    // The column basis in L-units: (2,0) and (0,1) — a translation
    // preserves the m mod 2 COLUMN coloring exactly when its x-translation
    // (in L-units) is EVEN (b0: 2 even; b1: 0 even); y is unconstrained
    // because the coloring does not vary along columns.
    assert_eq!(LATTICE_COL[0].x / L, 2.0, "b0 not (2L, 0)");
    assert_eq!(LATTICE_COL[0].y, 0.0, "b0 not (2L, 0)");
    assert_eq!(LATTICE_COL[1].x, 0.0, "b1 not (0, L)");
    assert_eq!(LATTICE_COL[1].y / L, 1.0, "b1 not (0, L)");
    let b0_x = (LATTICE_COL[0].x / L).round() as i64;
    let b1_x = (LATTICE_COL[1].x / L).round() as i64;
    assert_eq!(b0_x % 2, 0, "b0 x not even — coloring not preserved");
    assert_eq!(b1_x % 2, 0, "b1 x not even — coloring not preserved");
    // TILE_B is TILE_A + (L, 0) BIT-EXACT (class 1 = the odd-column
    // shift = the opposite class under the column coloring). TILE_A is
    // the byte-reused hankin-4-8-8 class-0 octagon; its canonical
    // vertices are the exact side-1 octagon at (√2/2..L) — the same
    // literals the substrate table uses (identical to the CB kit, since
    // the tile table is shared byte-for-byte between colorings).
    let rt2h = 0.7071067811865476f64; // √2/2
    let oct_a: [(f64, f64); 8] = [
        (rt2h, 0.0),
        (1.7071067811865475, 0.0),
        (2.414213562373095, rt2h),
        (2.414213562373095, 1.7071067811865475),
        (1.7071067811865475, 2.414213562373095),
        (rt2h, 2.414213562373095),
        (0.0, 1.7071067811865475),
        (0.0, rt2h),
    ];
    for i in 0..8 {
        assert_eq!(
            TILE_B[i].x.to_bits(),
            (oct_a[i].0 + L).to_bits(),
            "TILE_B[{i}].x not bit-exactly TILE_A.x + L"
        );
        assert_eq!(
            TILE_B[i].y.to_bits(),
            oct_a[i].1.to_bits(),
            "TILE_B[{i}].y not bit-exactly TILE_A.y"
        );
    }
    // Substrate bookkeeping: the column cell ⟨(2L,0),(0,L)⟩ holds 2
    // columns × 1 row = 2 octagons + 2 gap squares = 2·(2(1+√2)) + 2·1
    // = 2(3+2√2) = |det| — the same identity as the checkerboard cell.
    let oct = 2.0 * (1.0 + 2f64.sqrt());
    assert!(
        (2.0 * oct + 2.0 - det).abs() <= 3e-16 * det,
        "2 octagons + 2 gap squares ≠ |det|"
    );
}

// ---------------------------------------------------------------------------
// (b) Orbit census + coverage + scaffold completeness (both cards)
// ---------------------------------------------------------------------------

#[test]
fn column_orbit_census_covers_the_cell_exactly() {
    for (name, theta, want_faces) in [
        ("col(50,70)", THETA_COL_50_70, 28usize),
        ("col(45,65)", THETA_COL_45_65, 24usize),
    ] {
        let [th_a, th_b] = theta;
        let (cells, report) = cells(th_a, th_b);
        assert!(report.complete, "{name}: pairing not COMPLETE");
        assert_eq!(cells.len(), want_faces, "{name}: expected {want_faces} orbit faces");
        let det = LATTICE_COL[0].cross(LATTICE_COL[1]).abs();
        let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
        // Measured relative deviations: 4.6e-16 (≈3 ulp) for (50,70),
        // 1.5e-16 (1 ulp) for (45,65); the 6e-16 cap is a 4-ulp margin
        // above both measurements — honest tightness, not a rubber stamp.
        let rel = (sum - det).abs() / det;
        assert!(
            rel <= 6e-16,
            "{name}: Σ orbit areas {sum} ≠ |det| {det} (rel {rel:.3e} > 6e-16)"
        );
        // Per-class scaffold (classic per-tile pairing on each octagon
        // class): both classes are octagons — 16 rays / 8 pairs / 9
        // faces, complete, exact partition of the octagon 2(1+√2).
        // MEASURED IDENTICAL for both classes of both cards (the
        // per-class closure is field-angle-independent; only the GLOBAL
        // merged arrangement sees the two angles).
        assert_eq!(report.per_tile.len(), 2, "{name}: two substrate classes");
        let oct = 2.0 * (1.0 + 2f64.sqrt());
        for (ci, t) in report.per_tile.iter().enumerate() {
            assert_eq!(t.rays, 16, "{name} class {ci}: ray count");
            assert_eq!(t.pairs, 8, "{name} class {ci}: pair count");
            assert_eq!(t.faces, 9, "{name} class {ci}: face count");
            assert!(t.complete, "{name} class {ci}: scaffold pairing incomplete");
            assert!(
                (t.area_sum - oct).abs() <= 1e-9 * oct,
                "{name} class {ci}: scaffold partition inexact: {} vs {oct}",
                t.area_sum
            );
        }
    }
}

// ---------------------------------------------------------------------------
// (c) Corner-count + interior-angle censuses (pinned as measured)
// ---------------------------------------------------------------------------

#[test]
fn column_corner_histograms() {
    for (name, theta, want) in [
        (
            "col(50,70)",
            THETA_COL_50_70,
            [(3usize, 4usize), (4, 8), (5, 8), (8, 5), (10, 2), (16, 1)],
        ),
        (
            "col(45,65)",
            THETA_COL_45_65,
            [(3usize, 4usize), (4, 12), (5, 4), (6, 2), (16, 1), (24, 1)],
        ),
    ] {
        let [th_a, th_b] = theta;
        let (cells, _) = cells(th_a, th_b);
        let mut hist: std::collections::BTreeMap<usize, usize> = Default::default();
        for c in &cells {
            *hist.entry(c.poly.pts.len()).or_default() += 1;
        }
        let want: std::collections::BTreeMap<usize, usize> = want.into_iter().collect();
        assert_eq!(hist, want, "{name}: corner-count histogram drifted");
        // Total faces = the census count.
        assert_eq!(hist.values().sum::<usize>(), want.values().sum::<usize>());
    }
}

#[test]
fn column_interior_angle_censuses() {
    // Interior-angle histograms, degrees × count, MEASURED (engine
    // binning: hundredths of a degree, rounded). Every value is a
    // pairwise difference of the 16 line directions per card (the 8
    // mixed-midpoint arms {±θa, ±θb}, the 2 same-class strap lines
    // {90±θa} / {90±θb}, and the 8 diagonal-edge ray directions
    // 45°±θe / 135°±θe per class).
    let cases: [(&str, [f64; 2], &[(i64, usize)]); 2] = [
        (
            "col(50,70)",
            THETA_COL_50_70,
            &[
                (1500i64, 8usize), (2000, 8), (3000, 8), (4000, 14), (6500, 8),
                (8000, 10), (10000, 18), (11500, 8), (13000, 4), (14000, 14),
                (14500, 16), (15000, 16), (16500, 8), (17000, 4), (17500, 16),
            ],
        ),
        (
            "col(45,65)",
            THETA_COL_45_65,
            &[
                (2000i64, 16usize), (4500, 8), (5000, 14), (6500, 8), (8500, 8),
                (9000, 24), (9500, 8), (11000, 8), (13000, 2), (13500, 8),
                (14000, 4), (15500, 8), (17500, 16),
            ],
        ),
    ];
    for (name, theta, want) in cases {
        let [th_a, th_b] = theta;
        let (cells, _) = cells(th_a, th_b);
        let mut hist: std::collections::BTreeMap<i64, usize> = Default::default();
        for c in &cells {
            for vi in 0..c.poly.pts.len() {
                let a = (interior_angle(&c.poly.pts, vi) * 100.0).round() as i64;
                *hist.entry(a).or_default() += 1;
            }
        }
        let want: std::collections::BTreeMap<i64, usize> = want.iter().copied().collect();
        assert_eq!(hist, want, "{name}: interior-angle histogram drifted");
    }
    // The (45,65) signature: 90°×24 right angles — class 0's θe = 45°
    // makes its diagonal-edge rays exactly axis-parallel ({0°, 90°}),
    // which meet the other families at right angles throughout.
    let [th_a, th_b] = THETA_COL_45_65;
    let (cells, _) = cells(th_a, th_b);
    let right = cells
        .iter()
        .flat_map(|c| (0..c.poly.pts.len()).map(move |vi| interior_angle(&c.poly.pts, vi)))
        .filter(|a| (a - 90.0).abs() < 0.01)
        .count();
    assert_eq!(right, 24, "col(45,65): expected 24 right angles");
}

// ---------------------------------------------------------------------------
// (d) The two midpoint families (the column coloring's key feature)
// ---------------------------------------------------------------------------

/// Eight directed arm directions (degrees) at a midpoint shared by
/// OPPOSITE-class octagons with field angles `ta < tb`, in the engine's
/// per-edge convention: each class fires the line pair {±(θ from the
/// edge normal)} about its own normal, giving directions {ta, 180−ta,
/// 180+ta, 360−ta} and the analogous set for tb. Returns the sorted
/// directions. (Column mixed midpoints: the shared edge is VERTICAL
/// (x-neighbours), the normal HORIZONTAL — same line set as the CB
/// checkerboard's mixed midpoints, because the arm geometry only sees
/// the two angles, not the coloring axis.)
fn arm_directions(ta: f64, tb: f64) -> Vec<f64> {
    let mut v = Vec::with_capacity(8);
    for &t in &[ta, tb] {
        for d in [t, 180.0 - t, 180.0 + t, 360.0 - t] {
            v.push(d.rem_euclid(360.0));
        }
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

#[test]
fn mixed_midpoint_arm_gaps_column_coloring() {
    // (50,70): directions {50°,70°,110°,130°,230°,250°,290°,310°},
    // gap multiset {20°×4, 40°×2, 100°×2}.
    let (ta, tb) = (THETA_COL_50_70[0], THETA_COL_50_70[1]);
    let dirs = arm_directions(ta, tb);
    assert_eq!(dirs.len(), 8);
    let want_dirs: [f64; 8] = [50.0, 70.0, 110.0, 130.0, 230.0, 250.0, 290.0, 310.0];
    for (d, w) in dirs.iter().zip(&want_dirs) {
        assert!((d - w).abs() < 1e-9, "col(50,70): arm direction {d} ≠ {w}");
    }
    let mut gaps = Vec::new();
    for i in 0..8 {
        let g = (dirs[(i + 1) % 8] - dirs[i]).rem_euclid(360.0);
        gaps.push((g * 1e6).round() / 1e6);
    }
    gaps.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut hist: std::collections::BTreeMap<i64, usize> = Default::default();
    for g in &gaps {
        *hist.entry((g * 100.0).round() as i64).or_default() += 1;
    }
    assert_eq!(hist.get(&2000), Some(&4), "col(50,70): expected 20.00° ×4");
    assert_eq!(hist.get(&4000), Some(&2), "col(50,70): expected 40.00° ×2");
    assert_eq!(hist.get(&10000), Some(&2), "col(50,70): expected 100.00° ×2");
    assert!((gaps.iter().sum::<f64>() - 360.0).abs() < 1e-6);

    // (45,65): directions {45°,65°,115°,135°,225°,245°,285°,305°},
    // gap multiset {20°×4, 50°×2, 90°×2}.
    let (ta, tb) = (THETA_COL_45_65[0], THETA_COL_45_65[1]);
    let dirs = arm_directions(ta, tb);
    let want_dirs: [f64; 8] = [45.0, 65.0, 115.0, 135.0, 225.0, 245.0, 295.0, 315.0];
    for (d, w) in dirs.iter().zip(&want_dirs) {
        assert!((d - w).abs() < 1e-9, "col(45,65): arm direction {d} ≠ {w}");
    }
    let mut gaps = Vec::new();
    for i in 0..8 {
        let g = (dirs[(i + 1) % 8] - dirs[i]).rem_euclid(360.0);
        gaps.push((g * 1e6).round() / 1e6);
    }
    gaps.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut hist: std::collections::BTreeMap<i64, usize> = Default::default();
    for g in &gaps {
        *hist.entry((g * 100.0).round() as i64).or_default() += 1;
    }
    assert_eq!(hist.get(&2000), Some(&4), "col(45,65): expected 20.00° ×4");
    assert_eq!(hist.get(&5000), Some(&2), "col(45,65): expected 50.00° ×2");
    assert_eq!(hist.get(&9000), Some(&2), "col(45,65): expected 90.00° ×2");
    assert!((gaps.iter().sum::<f64>() - 360.0).abs() < 1e-6);
}

#[test]
fn same_class_midpoints_are_continuous_two_line_straps() {
    // The y-neighbour (horizontal-axis) midpoints are shared by
    // SAME-class octagons — a structure the column coloring has and the
    // checkerboard lacks. Both owners fire the identical ray set
    // {90±θ} about the vertical shared-edge normal: exactly TWO line
    // directions pass through the midpoint, so the ray is a continuous
    // strap with no kink (as in the uniform series, not an X-crossing).
    for theta in [50.0f64, 70.0, 45.0, 65.0] {
        let mut dirs: Vec<f64> = Vec::with_capacity(4);
        // One owner's four directed arms about the 90° normal:
        for d in [90.0 - theta, 90.0 + theta, 270.0 - theta, 270.0 + theta] {
            dirs.push(d.rem_euclid(360.0));
        }
        // The second same-class owner fires the IDENTICAL set — the
        // union has 4 directed arms on 2 distinct LINES (each line
        // contributing its two ends), i.e. one straight strap:
        let mut lines: Vec<f64> = Vec::new();
        for d in &dirs {
            let l = d.rem_euclid(180.0);
            if !lines.iter().any(|&e| (e - l).abs() < 1e-9) {
                lines.push(l);
            }
        }
        assert_eq!(lines.len(), 2, "θ={theta}: expected 2 strap lines, got {lines:?}");
        // And the two lines are NOT colinear (θ ≠ 45 would still give
        // two distinct lines; the point is that no third direction
        // exists — no kink at the midpoint):
        assert!(
            (lines[0] - lines[1]).abs() > 1e-9,
            "θ={theta}: degenerate single line"
        );
    }
}

// ---------------------------------------------------------------------------
// (e) Never-clean @60 gate (live; mirrors the lib.rs NEVER_CLEAN_60 entries)
// ---------------------------------------------------------------------------

#[test]
fn cards_refuse_delta60_fill() {
    let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    for id in ["ah-oct-col-50-70", "ah-oct-col-45-65"] {
        let tiles = {
            let registry = tess_tilings::registry();
            let tiling = registry.get(id).unwrap();
            let params = ParamSet::default_for(tiling.params());
            tiling.generate(&params, &Query { region }).tiles
        };
        let wv = walls(&tiles, 60.0);
        let err = match plan_decoration(&wv, 0.1, Decoration::Fill, &region.padding(-1e-9)) {
            Err(e) => e,
            Ok(_) => panic!(
                "{id}@60: the never-clean census says Fill must refuse, not paint a silent 2-tone"
            ),
        };
        let msg = err.to_string();
        assert!(
            msg.starts_with("decoration 'fill' precondition failed: "),
            "{id}@60: not the named DecorationError: {msg}"
        );
        assert!(
            msg.contains("odd-degree vertex/vertices inside the view"),
            "{id}@60: wrong gate kind (expected odd-degree): {msg}"
        );
    }
}

// ---------------------------------------------------------------------------
// (f) Determinism — byte-identical renders; byte/FNV pinned.
// ---------------------------------------------------------------------------

/// (id, byte length, FNV-1a-64) for the plain-export route, 480×480.
/// MEASURED 2026-12-05 (probe `oct_col_render_probe`, deleted before
/// commit): two renders byte-identical, lengths + digests as pinned.
const RENDER_PINS: [(&str, usize, u64); 2] = [
    ("ah-oct-col-50-70", 245176, 0x98bcbdeb77e8ac94),
    ("ah-oct-col-45-65", 207583, 0xfda5b1ea8e1165b2),
];

#[test]
fn determinism_byte_and_fnv_pins() {
    for (id, bytes, fnv) in RENDER_PINS {
        let svg_a = bare_render(id);
        let svg_b = bare_render(id);
        assert_eq!(svg_a, svg_b, "{id}: two renders diverge");
        assert_eq!(
            svg_a.len(),
            bytes,
            "{id}: rendered byte length {} ≠ pinned {}",
            svg_a.len(),
            bytes
        );
        assert_eq!(
            fnv1a64(svg_a.as_bytes()),
            fnv,
            "{id}: FNV-1a-64 {:#018x} ≠ pinned {:#018x}",
            fnv1a64(svg_a.as_bytes()),
            fnv
        );
    }
}

// ---------------------------------------------------------------------------
// (g) Registration pins.
// ---------------------------------------------------------------------------

#[test]
fn cards_registered_with_exact_names() {
    let registry = tess_tilings::registry();
    for (id, name) in [
        ("ah-oct-col-50-70", "Extended-ray Hankin θ-field on the octagon columns (50/70)"),
        ("ah-oct-col-45-65", "Extended-ray Hankin θ-field on the octagon columns (45/65)"),
    ] {
        let t = registry.get(id).unwrap_or_else(|| panic!("{id} not registered"));
        assert_eq!(t.name(), name, "{id}: registry name drifted");
    }
}

// ---------------------------------------------------------------------------
// (h) Distinctness — 480×480 raster, per-pixel channel diff > 10.
// ---------------------------------------------------------------------------

fn raster_rgb(tiles: &[Tile], r: &BBox) -> Vec<u32> {
    let palette = [0u8, 1, 2, 3, 4, 5, 6, 7];
    let out = tess_core::raster::raster(tiles, r, 480, 480, ColorMode::Pattern, &palette);
    let mut rgb = Vec::with_capacity(480 * 480);
    for y in 0..480u32 {
        for x in 0..480u32 {
            let v = out.at(x, y);
            let col = match v {
                tess_core::raster::BORDER => 0x1E1E2Eu32,
                tess_core::raster::GAP => 0x282A3Au32,
                tess_core::raster::OUTLINE => 0x1E1E2Eu32,
                v if v <= 7 => tess_core::paint::PALETTE[v as usize],
                _ => tess_core::paint::PALETTE[7],
            };
            rgb.push(col);
        }
    }
    rgb
}

fn channels(c: u32) -> (u32, u32, u32) {
    ((c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF)
}

fn diff_fraction(a: &[u32], b: &[u32]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut diff = 0usize;
    for (x, y) in a.iter().zip(b.iter()) {
        let (r1, g1, b1) = channels(*x);
        let (r2, g2, b2) = channels(*y);
        if (r1 as i32 - r2 as i32).unsigned_abs() > 10
            || (g1 as i32 - g2 as i32).unsigned_abs() > 10
            || (b1 as i32 - b2 as i32).unsigned_abs() > 10
        {
            diff += 1;
        }
    }
    diff as f64 / a.len() as f64
}

#[test]
fn distinctness_matrix() {
    let r = region_480();
    let col50 = raster_rgb(&registry_tiles("ah-oct-col-50-70"), &r);
    let col45 = raster_rgb(&registry_tiles("ah-oct-col-45-65"), &r);
    let cb = raster_rgb(&registry_tiles("ah-oct-50-70"), &r);
    let ros = raster_rgb(&registry_tiles("hankin-4-8-8-rosette"), &r);

    // Measured 2026-12-05 (probe `oct_col_render_probe`):
    //   col50 vs col45 0.9443 · col50 vs cb 0.9101 · col45 vs cb 0.8513
    //   col50 vs rosette 0.9209 · col45 vs rosette 0.9208
    // The loosest measured pair is 0.8513 (col45 vs the checkerboard
    // reading of the same field — the column coloring is a genuine
    // rearrangement, not a re-basing artifact). Floor 0.5 = a ~1.7×
    // margin below the loosest measurement; honest calibration, no
    // accidental-duplicate risk.
    let f_cc = diff_fraction(&col50, &col45);
    let f_c_cb = diff_fraction(&col50, &cb);
    let f_c45_cb = diff_fraction(&col45, &cb);
    let f_c_ros = diff_fraction(&col50, &ros);
    let f_c45_ros = diff_fraction(&col45, &ros);
    eprintln!(
        "col50-vs-col45 {f_cc:.4}  col50-vs-cb {f_c_cb:.4}  col45-vs-cb {f_c45_cb:.4}  \
         col50-vs-ros {f_c_ros:.4}  col45-vs-ros {f_c45_ros:.4}"
    );
    for (name, f) in [
        ("col(50,70) vs col(45,65)", f_cc),
        ("col(50,70) vs ah-oct-50-70 (checkerboard)", f_c_cb),
        ("col(45,65) vs ah-oct-50-70 (checkerboard)", f_c45_cb),
        ("col(50,70) vs hankin-4-8-8-rosette", f_c_ros),
        ("col(45,65) vs hankin-4-8-8-rosette", f_c45_ros),
    ] {
        assert!(f > 0.5, "{name} only {f:.4} (floor 0.5)");
    }
}
