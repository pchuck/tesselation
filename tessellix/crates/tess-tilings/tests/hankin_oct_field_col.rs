//! AH-O-COL kit test — the honesty gate for the merged parametric
//! COLUMN-arrangement card `ah-oct-col-50-70` (defaults θe 50°/70°, Kaplan
//! contact θK 40°/20°), module `ah_param` over the measured builders of
//! `hankin_oct_field_col`, engine entry [`hankin::build_cells_ray_lines`].
//!
//! The 2026-12-06 consolidation merged the two column registers into ONE
//! card with both per-class field angles editable (`theta_a`, `theta_b`).
//! The removed `ah-oct-col-45-65` (θe 45°/65°, θK 45°/25°) stays at the
//! ENGINE level (gates (b)–(d) pin its census through the measured
//! builder); the 2026-12-16 slider narrowing (user directive) RETIRED its
//! card-level reachability — the declared range is now the user-confirmed
//! envelope of the measured 1° closing corridor (48..57 × 68..72; 44/50
//! pairs close, the 6 interior refusers take the named honest message),
//! and gate (f)'s 45/65 render digest
//! pin is retired with it (historical values kept in the pin table's doc).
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
//! - **(e) Never-clean @60 gate** (odd-degree Fill refusal at both landed
//!   angle pairs, mirroring the lib.rs NEVER_CLEAN_60 entries: 2832 / 2200
//!   odd-degree vertices, every one degree-1, in the ±5 census region).
//! - **(f) Determinism** — double plain-export renders byte-identical;
//!   byte length + FNV-1a-64 pinned to the landed register's digest,
//!   produced through the card's parameters (measured 2026-12-07:
//!   reproduces exactly). The removed register's 45/65 digest pin is
//!   RETIRED with the 2026-12-16 slider narrowing (historical values in
//!   the pin table's doc).
//! - **(g) Registration + parameter surface** — exact id and name, the
//!   `theta_a`/`theta_b` specs (the 2026-12-16-narrowed corridor bounds
//!   48..57 × 68..72 at step 1, defaults/labels, declared after scale and
//!   rotation), sensitivity, the honest refusal contract LIVE on angle
//!   pairs the closure gate rejects, and refusal-sentinel caching.
//! - **(h) Distinctness** vs the checkerboard sibling `ah-oct-50-70`,
//!   vs each other, and vs `hankin-4-8-8-rosette` — 480×480 raster
//!   per-pixel channel diff; measured 0.85–0.94, floor 0.5. The second
//!   column pair is (57, 68) — the 2026-12-16 re-pairing that retired
//!   the (45, 65) probe with the narrowing.
//! - **(j) The declared envelope of the closing corridor** (2026-12-16,
//!   1°-resolution card-layer measurement, fresh card per pair): the
//!   full declared rectangle 48..57 × 68..72 is walked with its measured
//!   classification — 44 closers / 6 interior refusers ((54..57, 72) and
//!   (56..57, 71); the checkerboard sibling measured the IDENTICAL
//!   rectangle) — every closer closes, every interior refuser
//!   answers with the named honest message, no pair panics. The
//!   2026-12-14 2°-phase sweep table (39 closers over θa odd 25..59 ×
//!   θb even 60..84) is retired at card level with the narrowing — its
//!   record lives in the `COL_PARAMS` doc and docs/tilings/ah-oct-col-50-70.md.
// T-9 feature gate: the kit consumes the islamic family (hankin
// substrate modules + islamic-gated imports/cards) — islamic-only.
#![cfg(feature = "islamic")]

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamKind, ParamSet, ParamValue};
use tess_core::previews::fnv1a64;
use tess_core::strapwork::{Decoration, plan_decoration, walls};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_core::Tiling;
use tess_tilings::families::islamic::hankin_oct_field::L;
use tess_tilings::families::islamic::hankin_oct_field_cb::TILE_B;
use tess_tilings::families::islamic::hankin_oct_field_col::{
    LATTICE_COL, THETA_COL_45_65, THETA_COL_50_70, cells,
};
use tess_tilings::families::islamic::ah_param::{
    self, REFUSAL_MESSAGE, THETA_A_ID, THETA_B_ID,
};
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-O-CB kit).
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

/// The fixed, small fan-out for the scoped parallelism below (brief: 4–6
/// threads).
const PAR_THREADS: usize = 6;

/// Map `items` through `f` on a small scoped thread pool, reassembling the
/// results by original index. Every routed render/raster here is a pure
/// function of its shared immutable inputs (the engine builders keep no
/// shared mutable state), so per-item results are deterministic and the
/// pair loops, pins, and floors below see byte-identical input. A worker
/// panic propagates through `scope` with its original message, exactly like
/// the serial loop's panic would.
fn par_map<T: Sync, R: Send, F>(items: &[T], f: F) -> Vec<R>
where
    F: Fn(&T) -> R + Sync,
{
    if items.len() <= 1 {
        return items.iter().map(|x| f(x)).collect();
    }
    let chunk = (items.len() + PAR_THREADS - 1) / PAR_THREADS;
    let f_ref = &f;
    let mut partials: Vec<Vec<R>> = Vec::new();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for part in items.chunks(chunk) {
            handles.push(scope.spawn(move || {
                part.iter().map(|x| f_ref(x)).collect::<Vec<R>>()
            }));
        }
        for handle in handles {
            partials.push(handle.join().expect("col worker panicked"));
        }
    });
    partials.into_iter().flatten().collect()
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

/// PERF helper: a registered card's tiles over ONE shared registry build
/// (registry construction is the dominant per-call cost — it eagerly builds
/// every eager card's geometry). The values are identical:
/// `tess_tilings::registry()` is deterministic.
fn registry_tiles_in(registry: &tess_core::Registry, id: &str) -> Vec<Tile> {
    let tiling = registry.get(id).expect("card registered");
    tiles_of(tiling)
}

/// The pane's render through the EXACT CLI plain-export route.
/// Tiles of the merged parametric column card at the engine field angles
/// `(theta_a, theta_b)` — the geometry of the removed register of that
/// pair. Gate (f) pins both landed digests through this route.
fn tiles_at(theta_a: f64, theta_b: f64) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    tiles_at_in(&registry, theta_a, theta_b)
}

/// PERF helper: the same route over ONE shared registry build.
fn tiles_at_in(registry: &tess_core::Registry, theta_a: f64, theta_b: f64) -> Vec<Tile> {
    let tiling = registry
        .get("ah-oct-col-50-70")
        .expect("merged parametric column card registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params.set(THETA_A_ID, ParamValue::Float(theta_a));
    params.set(THETA_B_ID, ParamValue::Float(theta_b));
    let res = tiling.generate(&params, &Query { region: region_480() });
    assert!(
        res.message.is_none(),
        "refused at (θa, θb) = ({theta_a}, {theta_b})"
    );
    res.tiles
}

/// The EXACT CLI plain-export route on an explicit tile set.
fn render_plain(tiles: &[Tile]) -> String {
    let r = region_480();
    tess_core::svg::render_svg_with_options(&tiles, &r, ColorMode::Pattern, tess_core::svg::RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: tess_core::svg::AperiodicToggles {
            highlight_reflected: false,
            large_tile_outline: false,
        }, marks: None, insets: None, ..Default::default() })
}

/// The plain-export route of the merged card at `(theta_a, theta_b)`.
fn bare_render_col(theta_a: f64, theta_b: f64) -> String {
    render_plain(&tiles_at(theta_a, theta_b))
}

/// Geometry digest of a tile set (quantized vertices, FNV-1a-64).
fn tiles_digest(tiles: &[Tile]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for t in tiles {
        h ^= tiles.len() as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        for p in &t.poly.pts {
            for v in [p.x, p.y] {
                h ^= (v * 1e9).round() as i64 as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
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
    let registry = tess_tilings::registry();
    let tiling = registry
        .get("ah-oct-col-50-70")
        .expect("merged parametric column card registered");
    // PERF (test-only): the two probes are independent engine runs over the
    // shared card — scoped-pool fan-out; every assert stays inside its
    // worker (a worker panic propagates through `scope` with its original
    // message).
    par_map(
        &[
            ("ah-oct-col-50-70", 50.0f64, 70.0),
            ("ah-oct-col-45-65 (θa/θb = 45/65)", 45.0, 65.0),
        ],
        |&(id, th_a, th_b)| {
            let tiles = {
                let mut params = ParamSet::default_for(tiling.params());
                params.set(THETA_A_ID, ParamValue::Float(th_a));
                params.set(THETA_B_ID, ParamValue::Float(th_b));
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
        },
    );
}

// ---------------------------------------------------------------------------
// (f) Determinism — byte-identical renders; byte/FNV pinned.
// ---------------------------------------------------------------------------

/// (label, θa, θb, byte length, FNV-1a-64) for the plain-export route,
/// 480×480: the landed digests of BOTH former column registers (the removed
/// `ah-oct-col-45-65` included), reproduced on the merged card through its
/// `theta_a`/`theta_b` parameters (measured 2026-12-07: exact; originally
/// measured 2026-12-05 in probe `oct_col_render_probe`).
///
/// 2026-12-16 retirement: the second pin — `("ah-oct-col-45-65
/// (θa/θb = 45/65)", 45.0, 65.0, 207583, 0xfda5b1ea8e1165b2)` — is
/// RETIRED with the slider narrowing (the declared range is now the
/// user-confirmed envelope of the measured corridor 48..57 × 68..72, so the card no longer renders the
/// removed register's pair). Its engine-level census pins (gates (b)–(d))
/// and the historical render digest stay on record here; the determinism
/// gate keeps the landed register's double-render pin.
const RENDER_PINS: [(&str, f64, f64, usize, u64); 1] = [
    ("ah-oct-col-50-70", 50.0, 70.0, 245176, 0x98bcbdeb77e8ac94),
];

#[test]
fn determinism_byte_and_fnv_pins() {
    // PERF (test-only): the 4 renders are 4 INDEPENDENT full runs — each
    // `bare_render_col` rebuilds the registry (fresh card, fresh build, no
    // shared cache between calls), preserving the two-run gate's
    // independence per pin. They fan out on the scoped pool in order
    // [a0, b0, a1, b1]; the comparisons and pins stay on the main thread in
    // RENDER_PINS order, byte-identical to the serial sweep.
    let jobs: Vec<(f64, f64)> = RENDER_PINS
        .iter()
        .flat_map(|(_, a, b, _, _)| [(*a, *b), (*a, *b)])
        .collect();
    let renders = par_map(&jobs, |&(th_a, th_b)| bare_render_col(th_a, th_b));
    for (i, (id, _, _, bytes, fnv)) in RENDER_PINS.iter().enumerate() {
        let svg_a = &renders[2 * i];
        let svg_b = &renders[2 * i + 1];
        assert_eq!(svg_a, svg_b, "{id}: two renders diverge");
        assert_eq!(
            svg_a.len(),
            *bytes,
            "{id}: rendered byte length {} ≠ pinned {}",
            svg_a.len(),
            bytes
        );
        assert_eq!(
            fnv1a64(svg_a.as_bytes()),
            *fnv,
            "{id}: FNV-1a-64 {:#018x} ≠ pinned {:#018x}",
            fnv1a64(svg_a.as_bytes()),
            fnv
        );
    }
}

// ---------------------------------------------------------------------------
// (g) Registration pins.
// ---------------------------------------------------------------------------

/// The merged card's registry name (docs H1 pins the same string).
const COL_CARD_NAME: &str =
    "Extended-ray Hankin θ-field on the octagon columns (parametric θa/θb, defaults 50°/70°)";

#[test]
fn cards_registered_with_exact_names() {
    let registry = tess_tilings::registry();
    let t = registry
        .get("ah-oct-col-50-70")
        .expect("ah-oct-col-50-70 not registered");
    assert_eq!(t.name(), COL_CARD_NAME, "ah-oct-col-50-70: name drifted");
    // The 2026-12-06 consolidation removed `ah-oct-col-45-65`; its geometry
    // stays at the ENGINE level (gate (f) pins its digest through the
    // measured builder), but the 2026-12-16 slider narrowing RETIRED the
    // card-level reachability at (θa, θb) = (45°, 65°) — the card's
    // declared range is now the user-confirmed envelope of the measured
    // corridor 48..57 × 68..72.
    assert!(
        registry.get("ah-oct-col-45-65").is_none(),
        "ah-oct-col-45-65: removed register must not be registered"
    );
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
    // PERF (test-only): the original sweep rebuilt the WHOLE registry per
    // raster (four eager builds — registry construction builds every eager
    // card's geometry). Every raster is a deterministic pure function of
    // its route, so all four fan out on the scoped pool over ONE shared
    // registry build (Send+Sync — the browse.rs precedent); the comparison
    // sections below run unchanged on the main thread in the original order
    // over byte-identical rasters. Build COUNT per route is identical to
    // the serial sweep.
    enum Job {
        Theta(f64, f64),
        Card(&'static str),
    }
    let jobs = [
        Job::Theta(50.0, 70.0),
        // 2026-12-16 re-pairing: the removed `ah-oct-col-45-65` probe
        // (45, 65) is RETIRED at card level with the slider narrowing —
        // its geometry stays pinned at engine level by gate (f). The
        // second column pair is now (57, 68): a confirmed corridor
        // closer INSIDE the declared range (2026-12-14 table; re-measured
        // at 1° on 2026-12-16), maximally distant from the default
        // within [48, 57] × [68, 72].
        Job::Theta(57.0, 68.0),
        Job::Card("ah-oct-50-70"),
        Job::Card("hankin-4-8-8-rosette"),
    ];
    let registry = tess_tilings::registry();
    let rasters: Vec<Vec<u32>> = par_map(&jobs, |job| match job {
        Job::Theta(a, b) => raster_rgb(&tiles_at_in(&registry, *a, *b), &r),
        Job::Card(id) => raster_rgb(&registry_tiles_in(&registry, id), &r),
    });
    let col50 = &rasters[0];
    // The corridor pair (57, 68) — inside the declared range.
    let col57 = &rasters[1];
    let cb = &rasters[2];
    let ros = &rasters[3];

    // Measured 2026-12-05 (probe `oct_col_render_probe`, for the former
    // (45, 65) pair): col50-vs-col45 0.9443 · col50-vs-cb 0.9101 ·
    // col45-vs-cb 0.8513 · col50-vs-rosette 0.9209 · col45-vs-rosette
    // 0.9208. The 2026-12-16 re-pairing to (57, 68) keeps the same
    // distinctness claim over corridor pairs; the floor stays at the
    // ~1.7× margin below the loosest historical measurement.
    let f_cc = diff_fraction(&col50, &col57);
    let f_c_cb = diff_fraction(&col50, &cb);
    let f_c57_cb = diff_fraction(&col57, &cb);
    let f_c_ros = diff_fraction(&col50, &ros);
    let f_c57_ros = diff_fraction(&col57, &ros);
    eprintln!(
        "col50-vs-col57/68 {f_cc:.4}  col50-vs-cb {f_c_cb:.4}  col57/68-vs-cb {f_c57_cb:.4}  \
         col50-vs-ros {f_c_ros:.4}  col57/68-vs-ros {f_c57_ros:.4}"
    );
    for (name, f) in [
        ("col(50,70) vs col(57,68)", f_cc),
        ("col(50,70) vs ah-oct-50-70 (checkerboard)", f_c_cb),
        ("col(57,68) vs ah-oct-50-70 (checkerboard)", f_c57_cb),
        ("col(50,70) vs hankin-4-8-8-rosette", f_c_ros),
        ("col(57,68) vs hankin-4-8-8-rosette", f_c57_ros),
    ] {
        assert!(f > 0.5, "{name} only {f:.4} (floor 0.5)");
    }
}

// ---------------------------------------------------------------------------
// (i) Parameter surface of the merged column card (2026-12-06 consolidation).
// ---------------------------------------------------------------------------

/// A small window: the arrangement is a full-plane build, an 8×8 view
/// exercises the same cells at a fraction of the render cost (the column
/// build is the expensive one: ~3 s closing, ~12 s refusing at 5° grid
/// angles — measured 2026-12-07 with the probe `tmp_ah_timing`).
fn region_small() -> BBox {
    BBox::new(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0))
}

/// One card-level query at `(theta_a, theta_b)` — direct card construction,
/// no registry, so the parameter gates stay cheap.
fn query_col(
    t: &ah_param::AhParamCard,
    theta_a: f64,
    theta_b: f64,
) -> tess_core::TilingResult {
    let mut params = ParamSet::default_for(t.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params.set(THETA_A_ID, ParamValue::Float(theta_a));
    params.set(THETA_B_ID, ParamValue::Float(theta_b));
    t.generate(&params, &Query { region: region_small() })
}

/// The honest refusal shape: zero tiles, the named message, the lattice
/// still reported (the UIs need it to frame the empty view).
fn assert_honest_refusal(res: &tess_core::TilingResult, label: &str) {
    assert_eq!(
        res.message,
        Some(REFUSAL_MESSAGE),
        "{label}: refusal message drifted"
    );
    assert!(res.tiles.is_empty(), "{label}: refusal with tiles");
    let l = res.periodic.expect("{label}: refusal lost the lattice");
    let det = l[0].cross(l[1]).abs();
    assert!(det > 1.0, "{label}: refusal lattice degenerate (det {det})");
}

#[test]
fn theta_pair_spec_is_declared_after_scale_and_rotation() {
    let card = ah_param::ah_oct_col_50_70();
    let ids: Vec<&str> = card.params().iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        ["scale", "rotation", "theta_a", "theta_b"],
        "spec order: scale, rotation, then the two angle parameters"
    );
    // 2026-12-16 narrowing (user directive): the declared bounds are the
    // user-confirmed envelope of the measured 1° closing corridor —
    // θa 48..57, θb 68..72, step 1 (44/50 pairs close; the 6 interior
    // refusers take the named honest refusal).
    for (id, label, default, want_min, want_max) in [
        (THETA_A_ID, "θa (engine field angle, deg)", 50.0f64, 48.0, 57.0),
        (THETA_B_ID, "θb (engine field angle, deg)", 70.0, 68.0, 72.0),
    ] {
        let spec = card.params().iter().find(|s| s.id == id).expect("spec");
        assert_eq!(spec.label, label, "{id}: label drifted");
        match spec.kind {
            ParamKind::Float {
                min,
                max,
                step,
                default: d,
            } => {
                assert!(
                    (min - want_min).abs() < 1e-12 && (max - want_max).abs() < 1e-12,
                    "{id}: range {min}..{max} ≠ {want_min}..{want_max} (the declared \
                     envelope of the 2026-12-16-narrowed measured corridor)"
                );
                assert!((step - 1.0).abs() < 1e-12, "{id}: step {step} ≠ 1");
                assert!(
                    (d - default).abs() < 1e-12,
                    "{id}: default {d} ≠ {default} (the landed register)"
                );
            }
            other => panic!("{id} spec is {other:?}, not Float"),
        }
    }
}

#[test]
fn param_sensitivity_and_refusal() {
    let card = ah_param::ah_oct_col_50_70();

    // The default pair and an off-default in-corridor pair close, with
    // distinct geometry. (2026-12-16 re-pairing: the former second landed
    // pair (45, 65) — the removed `ah-oct-col-45-65` register — is RETIRED
    // at card level with the slider narrowing; its geometry stays pinned
    // at engine level by gates (b)–(d).)
    let a = query_col(&card, 50.0, 70.0);
    let b = query_col(&card, 57.0, 68.0);
    assert!(a.message.is_none(), "(50,70): {:?}", a.message);
    assert!(b.message.is_none(), "(57,68): {:?}", b.message);
    assert_ne!(
        tiles_digest(&a.tiles),
        tiles_digest(&b.tiles),
        "the two in-corridor pairs collapse onto the same geometry"
    );

    // The surface is genuinely editable: another corridor closer (measured
    // 2026-12-07, re-confirmed by the 2026-12-16 1° rect map) closes with
    // its own digest.
    let c = query_col(&card, 55.0, 70.0);
    assert!(c.message.is_none(), "(55,70): {:?}", c.message);
    let dc = tiles_digest(&c.tiles);
    assert_ne!(dc, tiles_digest(&a.tiles), "(55,70) = (50,70)?");
    assert_ne!(dc, tiles_digest(&b.tiles), "(55,70) = (57,68)?");

    // And the closure gate rejects the pairs that do not close — the
    // 2026-12-16 1°-map's INTERIOR refusers of the declared rectangle
    // (54..57 × 72 and 56..57 × 71), pinned live with the honest shape
    // (this is the card where the refusal path is reachable inside the
    // declared range).
    for (ta, tb) in [(54.0f64, 72.0), (56.0, 71.0), (57.0, 72.0)] {
        let res = query_col(&card, ta, tb);
        assert_honest_refusal(&res, &format!("({ta}, {tb})"));
    }
}

/// The measured 2026-12-16 1°-resolution card-layer map of the DECLARED
/// rectangle 48..57 × 68..72 (fresh card per pair; `C` = closes with
/// tiles, `r` = the named honest refusal). Rows = θb descending 72..68,
/// columns = θa ascending 48..57. Both octagon-grid cards measured the
/// IDENTICAL rectangle map (44 closers / 6 refusers each) — the
/// checkerboard's map is enumerated in docs/tilings/ah-oct-50-70.md.
const RECT_MAP: [&str; 5] = [
    "CCCCCCrrrr", // θb 72 — closes 48..53, refuses 54..57
    "CCCCCCCCrr", // θb 71 — closes 48..55, refuses 56..57
    "CCCCCCCCCC", // θb 70 — closes throughout
    "CCCCCCCCCC", // θb 69 — closes throughout
    "CCCCCCCCCC", // θb 68 — closes throughout
];

#[test]
fn declared_rectangle_walk_matches_measured_map() {
    // The full declared rectangle at 1° resolution, walked with its
    // measured classification: every 'C' closes with tiles, every 'r'
    // answers with the named message and the lattice kept, and NO pair
    // panics — the engine's closure panic never escapes the card. A FRESH
    // card per pair (the sentinel-hygiene rule of the retired 2026-12-14
    // corridor walks): a cached refusal sentinel can never fake a result.
    // Replaces `never_panics_over_a_coarse_angle_grid` and the retired
    // 2026-12-14 corridor walks — the declared range is the user-confirmed
    // envelope of the measured corridor, so the rectangle walk is the
    // honest surface (the 2026-12-14 2°-phase tables' pairs mostly lie
    // outside it and would clamp).
    let tha: Vec<f64> = (48..=57).map(|v| v as f64).collect();
    // RECT_MAP row order is θb DESCENDING (row 0 = θb 72, row 4 = θb 68),
    // so the queried θb is 72 − row — the row index and the angle agree
    // by construction (the 2026-12-16 first run paired row 4 with θb 72
    // and failed exactly there; this loop keeps map[row] ↔ θb consistent).
    for (row, _) in RECT_MAP.iter().enumerate() {
        let tb = 72.0 - row as f64;
        for (col, &ta) in tha.iter().enumerate() {
            let card = ah_param::ah_oct_col_50_70();
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                query_col(&card, ta, tb)
            }))
            .unwrap_or_else(|_| panic!("({ta}, {tb}): the card let a panic escape"));
            match RECT_MAP[row].as_bytes()[col] {
                b'C' => {
                    assert!(
                        res.message.is_none(),
                        "({ta}, {tb}): map says CLOSER, card refused: {:?}",
                        res.message
                    );
                    assert!(
                        !res.tiles.is_empty(),
                        "({ta}, {tb}): closer with no tiles in the window"
                    );
                }
                b'r' => assert_honest_refusal(&res, &format!("({ta}, {tb}) — map says refuser")),
                other => unreachable!("RECT_MAP charset violation: {}", other as char),
            }
        }
    }
}

#[test]
fn refusal_is_cached_like_any_other_angle() {
    // Fresh card: a refused pair builds once, its sentinel answers every
    // later query — the refusal is a measured answer, not a retry. The
    // refuser is (57°, 72°), an INTERIOR refuser of the declared rectangle
    // (2026-12-16 1° map; the former (50°, 65°) probe is retired with the
    // narrowing — it would clamp to (50°, 68°), a closer).
    let card = ah_param::ah_oct_col_50_70();
    assert_eq!(card.cache_len(), 0, "fresh card has an empty cache");
    let first = query_col(&card, 57.0, 72.0);
    assert_honest_refusal(&first, "cold (57, 72)");
    assert_eq!(card.cache_len(), 1, "the refusal must cache one sentinel");
    let second = query_col(&card, 57.0, 72.0);
    assert_honest_refusal(&second, "warm (57, 72)");
    assert_eq!(
        card.cache_len(),
        1,
        "a repeated refusal must not rebuild (cache grew)"
    );
    // A closing pair after a refusal still builds normally.
    let ok = query_col(&card, 50.0, 70.0);
    assert!(ok.message.is_none(), "(50,70) after refusal: {:?}", ok.message);
    assert_eq!(card.cache_len(), 2, "one entry per queried angle pair");
}

// ---------------------------------------------------------------------------
// (j) The declared envelope of the closing corridor (2026-12-16 narrowing).
// ---------------------------------------------------------------------------
//
// RETIRED with the narrowing: the 2026-12-14 2°-phase corridor walks
// (`corridor_closers_all_close_at_card_level` / `corridor_refusals_stay_named`
// and their 39-closer / 12-refuser tables) — most of those pairs lie
// OUTSIDE the declared range 48..57 × 68..72 and would silently clamp, so
// the walks no longer pin what they claim. The historical record stands in
// the `COL_PARAMS` doc, docs/tilings/ah-oct-col-50-70.md, and the job's
// checkpoint (.scratch/octslider/corridor-2deg-2026-12-14-retired.txt):
// 234 pairs over θa odd 25..59 × θb even 60..84 → 39 closers / 195
// refusals in two lobes (high band θb 80–84 at θa 25–31 + (33, 45)×(82, 84);
// main corridor θa 45–59 × θb 62–76, densest 47–59 × 68–72). The
// replacement walk above (`declared_rectangle_walk_matches_measured_map`)
// covers the FULL declared rectangle at 1° with its measured
// classification — 44 closers / 6 interior refusers.
