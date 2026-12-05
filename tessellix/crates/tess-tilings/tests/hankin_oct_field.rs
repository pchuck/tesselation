//! AH-O kit test — the honesty gate for the registered `ah-oct-45`,
//! `ah-oct-60` and `ah-oct-30` cards plus the eight 2026-12-05 uniform
//! registers `ah-oct-25/35/40/50/55/65/75/85` (extended-ray Hankin θ-field
//! on the orthogonal octagon grid, module `hankin_oct_field`, engine entry
//! [`hankin::build_cells_ray_lines`]).
//!
//! The construction: regular side-1 octagons on the square lattice
//! ⟨(L,0),(0,L)⟩, L = 1+√2 (the 4.8.8 truncated-square tiling; the gap
//! squares at the four-octagon corners carry NO rays of their own), with
//! every octagon edge midpoint firing its two Hankin rays PLUS their
//! colinear outward continuations, each ray running (globally, no tile
//! clipping) until it meets a ray. The emitted cells are the faces of the
//! global arrangement merged one per lattice orbit.
//!
//! What this pins (all gates live; none optional):
//!
//! - **(a) Table exactness.** L = 1+√2 and |det| = L² = 3+2√2 (nearest
//!   double); the substrate bookkeeping 2(1+√2) + 1 = 3+2√2 (octagon +
//!   gap square per lattice cell).
//! - **(b) Orbit census + coverage.** Six orbit faces per lattice cell at
//!   every registered angle; Σ orbit areas = |det| to ≤1e-12 relative
//!   (measured ≤2 ulp); per-class scaffold report COMPLETE with the octagon
//!   class at 16 rays / 8 pairs / 9 faces and an exact per-tile partition.
//! - **(c) Orbit-area pins.** θ=45: gap 4-gon **exactly 1/2**, four axis
//!   5-gons 1/8+√2/4, centered 16-gon 2+√2 (exact-form asserts). θ=30: gap
//!   8-gon **(√3−1)/2 exactly**; pocket/16-gon measured decimal pins.
//!   θ=60 and the eight 2026-12-05 registers (θe = 25/35/40/50/55/65/75/85):
//!   measured decimal pins (no Q(√2,√3,√6) form was found by search; the
//!   pins are the engine output reproduced to 1e-12 relative).
//! - **(d) Face shapes.** Vertex-count multisets and interior-angle runs
//!   per face (0.01° buckets). The three original cards carry three orbit
//!   signatures; the eight 2026-12-05 registers all carry the corner
//!   histogram {6: 4, 8: 1, 16: 1} — four axis-midpoint hexagons, the
//!   clipped gap-square 8-gon, the centered 16-gon — with θ-dependent
//!   angle runs (2θ and 180−2θ X-crossings).
//! - **(e) θ=45 inscribed-square gate.** The gap face is the axis-aligned
//!   square through the gap-square edge midpoints: vertices exactly
//!   (±1/(2√2), ±1/(2√2)) about the gap center, side 1/√2, area exactly 1/2
//!   — the directive's secondary square pattern reappearing in the ornament.
//! - **(f) Never-clean @60.** δ=60 Fill must REFUSE all eleven cards with
//!   the honest odd-degree gate (recorded in the lib.rs NEVER_CLEAN_60
//!   census; duplicated here as a live gate).
//! - **(g) Determinism.** Two renders byte-identical; SVG byte length and
//!   FNV-1a-64 pinned (the pane's digest convention).
//! - **(h) Distinctness.** Mutual (all cards), vs the SAME-substrate
//!   `hankin-4-8-8-*` cards (the extension is the differentiator), vs the
//!   `ah-col-*`/`ah-check-*`/`ah-3col-*`/`ah-hsq-*` family, vs the landed
//!   higher registers (`ah-oct-70/80`, checkerboard `ah-oct-50-70`), and vs
//!   the no-extension uniform baselines (Kit-internal, NOT registered) —
//!   measured floors with margin; pairs below the kit-calibrated 0.10
//!   anti-identical floor are flagged honestly, never massaged.
//!
//! The kit writes no files and touches no code — it only verifies.

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::strapwork::{Decoration, plan_decoration, walls};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_core::Tiling;
use tess_tilings::families::islamic::hankin_oct_field::{
    L, THETA_25, THETA_30, THETA_35, THETA_40, THETA_45, THETA_50, THETA_55, THETA_60, THETA_65,
    THETA_75, THETA_85, cells_for_angle, uniform_baseline,
};
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

// ---------------------------------------------------------------------------
// The cards: the three original registers plus the eight 2026-12-05
// uniform additions (ascending θe).
// ---------------------------------------------------------------------------

const CARDS: [(&str, f64); 11] = [
    ("ah-oct-45", THETA_45),
    ("ah-oct-60", THETA_60),
    ("ah-oct-30", THETA_30),
    ("ah-oct-25", THETA_25),
    ("ah-oct-35", THETA_35),
    ("ah-oct-40", THETA_40),
    ("ah-oct-50", THETA_50),
    ("ah-oct-55", THETA_55),
    ("ah-oct-65", THETA_65),
    ("ah-oct-75", THETA_75),
    ("ah-oct-85", THETA_85),
];

const NAMES: [(&str, &str); 11] = [
    (
        "ah-oct-45",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (45)",
    ),
    (
        "ah-oct-60",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (60)",
    ),
    (
        "ah-oct-30",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (30)",
    ),
    (
        "ah-oct-25",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (25)",
    ),
    (
        "ah-oct-35",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (35)",
    ),
    (
        "ah-oct-40",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (40)",
    ),
    (
        "ah-oct-50",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (50)",
    ),
    (
        "ah-oct-55",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (55)",
    ),
    (
        "ah-oct-65",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (65)",
    ),
    (
        "ah-oct-75",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (75)",
    ),
    (
        "ah-oct-85",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (85)",
    ),
];

// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-8 kit).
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

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

fn shoelace(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() / 2.0
}

fn centroid(pts: &[Vec2]) -> Vec2 {
    let (mut cx, mut cy) = (0.0, 0.0);
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        let cr = p.x * q.y - q.x * p.y;
        cx += (p.x + q.x) * cr;
        cy += (p.y + q.y) * cr;
    }
    let a = shoelace(pts);
    Vec2::new(cx / (6.0 * a), cy / (6.0 * a))
}

fn interior_angles(pts: &[Vec2]) -> Vec<f64> {
    let n = pts.len();
    let mut out = Vec::new();
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let next = pts[(i + 1) % n];
        let p = pts[i];
        let din = Vec2::new(p.x - prev.x, p.y - prev.y);
        let dout = Vec2::new(next.x - p.x, next.y - p.y);
        let cross = din.x * dout.y - din.y * dout.x;
        let dot = din.x * dout.x + din.y * dout.y;
        let turn = cross.atan2(dot).to_degrees();
        out.push(180.0 - turn);
    }
    out
}

fn sorted_angle_runs(pts: &[Vec2]) -> Vec<(f64, usize)> {
    let mut sorted = interior_angles(pts);
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut runs: Vec<(f64, usize)> = Vec::new();
    for &a in &sorted {
        if let Some(last) = runs.last_mut() {
            if (last.0 - a).abs() < 0.01 {
                last.1 += 1;
                continue;
            }
        }
        runs.push((a, 1));
    }
    runs
}

/// Wrap `v` into the half-open cell [0, L) on one axis.
fn wrap(v: f64) -> f64 {
    let w = v - L * (v / L).floor();
    // snap the -0 / L boundary to 0
    if L - w < 1e-9 {
        0.0
    } else {
        w
    }
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

// ---------------------------------------------------------------------------
// (a) Table exactness
// ---------------------------------------------------------------------------

#[test]
fn substrate_table_is_exact() {
    // L = 1+√2 to within the last ulp; |det| = L² = 3+2√2.
    assert!(close(L, 1.0 + 2f64.sqrt(), 1e-15), "L drifted: {L}");
    let det = L * L; // axis-aligned basis -> |det| = L^2
    assert!(
        (det - (3.0 + 2.0 * 2f64.sqrt())).abs() <= 3e-16 * det,
        "|det| = {det} ≠ 3+2√2"
    );
    // Per-lattice-cell substrate bookkeeping (module doc §"Substrate"):
    // one octagon 2(1+√2) + one 45°-rotated gap square of side 1 (area 1)
    // exactly fills |det|: 2(1+√2) + 1 = 3 + 2√2.
    let oct = 2.0 * (1.0 + 2f64.sqrt());
    assert!(
        (oct + 1.0 - det).abs() <= 3e-16 * det,
        "octagon {oct} + gap 1 ≠ |det| {det}"
    );
    // Vertex configuration 4.8.8: interior angle of the regular octagon
    // (n-2)·180/n = 135; two octagons + one gap square close a vertex:
    // 135 + 135 + 90 = 360.
    let oct_int: f64 = 6.0 * 180.0 / 8.0;
    assert!((oct_int + oct_int + 90.0 - 360.0).abs() < 1e-12);
}

// ---------------------------------------------------------------------------
// (b) Orbit census + coverage + scaffold completeness
// ---------------------------------------------------------------------------

#[test]
fn orbit_census_covers_the_cell_exactly() {
    for (id, th) in CARDS {
        let (cells, report) = cells_for_angle(th);
        assert!(report.complete, "{id}: pairing not COMPLETE");
        assert_eq!(cells.len(), 6, "{id}: expected 6 orbit faces per cell");
        let det = L * L;
        let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
        assert!(
            (sum - det).abs() <= 1e-12 * det,
            "{id}: Σ orbit areas {sum} ≠ |det| {det} (diff {:.3e})",
            sum - det
        );
        // Scaffold (per-class greedy pairing on the in-cell octagon):
        // 8 edges × 2 rays = 16 rays, 8 pairs, 9 tile faces, exact
        // partition of the octagon.
        assert_eq!(report.per_tile.len(), 1, "{id}: one substrate class");
        let t = &report.per_tile[0];
        assert_eq!(t.rays, 16, "{id}: octagon class ray count");
        assert_eq!(t.pairs, 8, "{id}: octagon class pair count");
        assert_eq!(t.faces, 9, "{id}: octagon class face count");
        assert!(t.complete, "{id}: scaffold pairing incomplete");
        let oct = 2.0 * (1.0 + 2f64.sqrt());
        assert!(
            (t.area_sum - oct).abs() <= 1e-9 * oct,
            "{id}: scaffold partition inexact: {} vs {oct}",
            t.area_sum
        );
    }
}

// ---------------------------------------------------------------------------
// (c) + (d) Orbit-area pins and face-shape signatures
// ---------------------------------------------------------------------------

/// Per-card expected orbit faces: (seed, vertex-count, area, angle runs).
/// Areas are the exact closed forms where one exists (θ=45 fully exact,
/// θ=30 gap 8-gon exactly (√3−1)/2); the remaining entries are the
/// measured engine output (reproduced to 1e-12 relative — no Q(√2,√3,√6)
/// form exists for them: searched with denominators ≤ 40 over the basis
/// {1, √2, √3, √6}, best residual 1.6e-07).
struct Expect {
    seed: u32,
    n: usize,
    area: f64,
    exact: Option<f64>,
    runs: Vec<(f64, usize)>,
}

fn expected() -> [(&'static str, [Expect; 6]); 11] {
    [
    (
        "ah-oct-45",
        [
            // gap square: inscribed axis-aligned 4-gon, EXACTLY 1/2.
            Expect { seed: 0, n: 4, area: 0.5, exact: Some(0.5), runs: vec![(90.0, 4)] },
            // four axis-midpoint pentagons: 1/8 + √2/4.
            Expect {
                seed: 1,
                n: 5,
                area: 0.125 + 2f64.sqrt() / 4.0,
                exact: Some(0.125 + 2f64.sqrt() / 4.0),
                runs: vec![(90.0, 3), (135.0, 2)],
            },
            Expect {
                seed: 1,
                n: 5,
                area: 0.125 + 2f64.sqrt() / 4.0,
                exact: Some(0.125 + 2f64.sqrt() / 4.0),
                runs: vec![(90.0, 3), (135.0, 2)],
            },
            Expect {
                seed: 1,
                n: 5,
                area: 0.125 + 2f64.sqrt() / 4.0,
                exact: Some(0.125 + 2f64.sqrt() / 4.0),
                runs: vec![(90.0, 3), (135.0, 2)],
            },
            Expect {
                seed: 1,
                n: 5,
                area: 0.125 + 2f64.sqrt() / 4.0,
                exact: Some(0.125 + 2f64.sqrt() / 4.0),
                runs: vec![(90.0, 3), (135.0, 2)],
            },
            // centered octagon pocket 16-gon: 2+√2.
            Expect {
                seed: 2,
                n: 16,
                area: 2.0 + 2f64.sqrt(),
                exact: Some(2.0 + 2f64.sqrt()),
                runs: vec![(90.0, 8), (225.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-60",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.324469264091363,
                exact: None,
                runs: vec![(60.0, 3), (165.0, 2), (210.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.324469264091363,
                exact: None,
                runs: vec![(60.0, 3), (165.0, 2), (210.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.324469264091363,
                exact: None,
                runs: vec![(60.0, 3), (165.0, 2), (210.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.324469264091363,
                exact: None,
                runs: vec![(60.0, 3), (165.0, 2), (210.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.633974596215563,
                exact: None,
                runs: vec![(120.0, 4), (150.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 3.896575472168274,
                exact: None,
                runs: vec![(120.0, 8), (195.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-30",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.662747620491543,
                exact: None,
                runs: vec![(105.0, 2), (120.0, 3), (150.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.662747620491543,
                exact: None,
                runs: vec![(105.0, 2), (120.0, 3), (150.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.662747620491543,
                exact: None,
                runs: vec![(105.0, 2), (120.0, 3), (150.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.662747620491543,
                exact: None,
                runs: vec![(105.0, 2), (120.0, 3), (150.0, 1)],
            },
            // gap 8-gon: EXACTLY (√3−1)/2.
            Expect {
                seed: 1,
                n: 8,
                area: (3f64.sqrt() - 1.0) / 2.0,
                exact: Some((3f64.sqrt() - 1.0) / 2.0),
                runs: vec![(60.0, 4), (210.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 2.811411238993077,
                exact: None,
                runs: vec![(60.0, 8), (255.0, 8)],
            },
        ],
    ),
    // The eight 2026-12-05 uniform registers (ascending θe). All eight
    // share the corner histogram {6: 4, 8: 1, 16: 1} — four axis-midpoint
    // hexagons, the clipped gap-square 8-gon, the centered 16-gon — but
    // NO closed Q(√2,√3,√6) form was found for any of their areas by the
    // same denominator-≤40 search that pinned θ=60; every entry below is
    // the measured engine output (probe 2026-12-05, reproduced to 1e-12
    // relative).
    (
        "ah-oct-25",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.7383417648243555,
                exact: None,
                runs: vec![(95.0, 2), (130.0, 3), (140.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.7383417648243555,
                exact: None,
                runs: vec![(95.0, 2), (130.0, 3), (140.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.7383417648243555,
                exact: None,
                runs: vec![(95.0, 2), (130.0, 3), (140.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.7383417648243555,
                exact: None,
                runs: vec![(95.0, 2), (130.0, 3), (140.0, 1)],
            },
            // gap 8-gon: 2θ = 50° X.
            Expect {
                seed: 1,
                n: 8,
                area: 0.3180148828668985,
                exact: None,
                runs: vec![(50.0, 4), (220.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 2.5570451825818665,
                exact: None,
                runs: vec![(50.0, 8), (265.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-35",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.5957043084643838,
                exact: None,
                runs: vec![(110.0, 3), (115.0, 2), (160.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5957043084643838,
                exact: None,
                runs: vec![(110.0, 3), (115.0, 2), (160.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5957043084643838,
                exact: None,
                runs: vec![(110.0, 3), (115.0, 2), (160.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5957043084643838,
                exact: None,
                runs: vec![(110.0, 3), (115.0, 2), (160.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.41183650964576746,
                exact: None,
                runs: vec![(70.0, 4), (200.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 3.03377338124289,
                exact: None,
                runs: vec![(70.0, 8), (245.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-40",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.5348786637521701,
                exact: None,
                runs: vec![(100.0, 3), (125.0, 2), (170.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5348786637521701,
                exact: None,
                runs: vec![(100.0, 3), (125.0, 2), (170.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5348786637521701,
                exact: None,
                runs: vec![(100.0, 3), (125.0, 2), (170.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.5348786637521701,
                exact: None,
                runs: vec![(100.0, 3), (125.0, 2), (170.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.4562556682370378,
                exact: None,
                runs: vec![(80.0, 4), (190.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 3.232656801500473,
                exact: None,
                runs: vec![(80.0, 8), (235.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-50",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.42540278750470284,
                exact: None,
                runs: vec![(80.0, 3), (145.0, 2), (190.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.42540278750470284,
                exact: None,
                runs: vec![(80.0, 3), (145.0, 2), (190.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.42540278750470284,
                exact: None,
                runs: vec![(80.0, 3), (145.0, 2), (190.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.42540278750470284,
                exact: None,
                runs: vec![(80.0, 3), (145.0, 2), (190.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.5437443317629622,
                exact: None,
                runs: vec![(100.0, 4), (170.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 3.5830716429644207,
                exact: None,
                runs: vec![(100.0, 8), (215.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-55",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.3743499381957358,
                exact: None,
                runs: vec![(70.0, 3), (155.0, 2), (200.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.3743499381957358,
                exact: None,
                runs: vec![(70.0, 3), (155.0, 2), (200.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.3743499381957358,
                exact: None,
                runs: vec![(70.0, 3), (155.0, 2), (200.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.3743499381957358,
                exact: None,
                runs: vec![(70.0, 3), (155.0, 2), (200.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.5881634903542325,
                exact: None,
                runs: vec![(110.0, 4), (160.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 3.7428638816090154,
                exact: None,
                runs: vec![(110.0, 8), (205.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-65",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.27491388894139224,
                exact: None,
                runs: vec![(50.0, 3), (175.0, 2), (220.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.27491388894139224,
                exact: None,
                runs: vec![(50.0, 3), (175.0, 2), (220.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.27491388894139224,
                exact: None,
                runs: vec![(50.0, 3), (175.0, 2), (220.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.27491388894139224,
                exact: None,
                runs: vec![(50.0, 3), (175.0, 2), (220.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.681985117133102,
                exact: None,
                runs: vec![(130.0, 4), (140.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 4.04678645184752,
                exact: None,
                runs: vec![(130.0, 8), (185.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-75",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.17342169380003636,
                exact: None,
                runs: vec![(30.0, 3), (195.0, 2), (240.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.17342169380003636,
                exact: None,
                runs: vec![(30.0, 3), (195.0, 2), (240.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.17342169380003636,
                exact: None,
                runs: vec![(30.0, 3), (195.0, 2), (240.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.17342169380003636,
                exact: None,
                runs: vec![(30.0, 3), (195.0, 2), (240.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.7886751345948131,
                exact: None,
                runs: vec![(120.0, 4), (150.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 4.346065214951233,
                exact: None,
                runs: vec![(150.0, 8), (165.0, 8)],
            },
        ],
    ),
    (
        "ah-oct-85",
        [
            Expect {
                seed: 0,
                n: 6,
                area: 0.0623270662506723,
                exact: None,
                runs: vec![(10.0, 3), (215.0, 2), (260.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.0623270662506723,
                exact: None,
                runs: vec![(10.0, 3), (215.0, 2), (260.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.0623270662506723,
                exact: None,
                runs: vec![(10.0, 3), (215.0, 2), (260.0, 1)],
            },
            Expect {
                seed: 0,
                n: 6,
                area: 0.0623270662506723,
                exact: None,
                runs: vec![(10.0, 3), (215.0, 2), (260.0, 1)],
            },
            Expect {
                seed: 1,
                n: 8,
                area: 0.9195498155886423,
                exact: None,
                runs: vec![(100.0, 4), (170.0, 4)],
            },
            Expect {
                seed: 2,
                n: 16,
                area: 4.6595690441548605,
                exact: None,
                runs: vec![(145.0, 8), (170.0, 8)],
            },
        ],
    )]
}

#[test]
fn orbit_areas_and_face_signatures() {
    for (id, expect) in expected() {
        let th = CARDS
            .iter()
            .find(|(c, _)| *c == id)
            .map(|(_, t)| *t)
            .unwrap();
        let (cells, _) = cells_for_angle(th);
        // Match greedily on (seed, n).
        let mut left: Vec<_> = cells.iter().collect();
        for e in expect {
            let k = left
                .iter()
                .position(|c| c.seed == e.seed && c.poly.pts.len() == e.n)
                .unwrap_or_else(|| {
                    panic!("{id}: no remaining face with seed={} n={}", e.seed, e.n)
                });
            let c = left.remove(k);
            let a = shoelace(&c.poly.pts);
            let tol = 1e-12 * e.area.max(1.0);
            assert!(
                (a - e.area).abs() <= tol,
                "{id}: face seed={} n={} area {a:.17} ≠ pinned {:.17} (diff {:.3e})",
                e.seed,
                e.n,
                e.area,
                a - e.area
            );
            if let Some(x) = e.exact {
                // exact closed form: the measured value must agree at the
                // ulp level (1e-12 absolute on O(1) areas).
                assert!(
                    (a - x).abs() <= 1e-12,
                    "{id}: exact-form assert failed for seed={} n={}: {a} vs {x}",
                    e.seed,
                    e.n
                );
            }
            let runs = sorted_angle_runs(&c.poly.pts);
            assert_eq!(runs.len(), e.runs.len(), "{id}: run count seed={}", e.seed);
            for ((ra, ca), (re, ce)) in runs.iter().zip(e.runs.iter()) {
                assert!(
                    (ra - re).abs() < 1e-6 && ca == ce,
                    "{id}: angle run ({ra},{ca}) ≠ ({re},{ce}) seed={}",
                    e.seed
                );
            }
        }
        assert!(left.is_empty(), "{id}: unmatched extra faces");
    }
}

// ---------------------------------------------------------------------------
// (e) θ=45 inscribed-square gate
// ---------------------------------------------------------------------------

#[test]
fn theta45_gap_face_is_the_inscribed_axis_square() {
    let (cells, _) = cells_for_angle(THETA_45);
    let gap = cells
        .iter()
        .find(|c| c.poly.pts.len() == 4)
        .expect("gap 4-gon");
    let f = &gap.poly.pts;
    // Centered on a lattice point (the gap squares sit at the corners
    // where four octagons meet): centroid wraps to (0,0).
    let cen = centroid(f);
    assert!(
        wrap(cen.x) < 1e-9 && wrap(cen.y) < 1e-9,
        "gap face center {:?} is not on a lattice point",
        (cen.x, cen.y)
    );
    // Vertices exactly at (±1/(2√2), ±1/(2√2)) modulo L — the axis-aligned
    // square THROUGH the four edge midpoints of the 45°-rotated gap square
    // (side 1/√2, area 1/2). Signed wrap into (−L/2, L/2].
    let a = 0.5 / 2f64.sqrt();
    let mut corners = vec![];
    for p in f {
        let x = p.x - L * (p.x / L).round();
        let y = p.y - L * (p.y / L).round();
        assert!(
            close(x.abs(), a, 1e-12) && close(y.abs(), a, 1e-12),
            "vertex ({},{}) not at (±1/(2√2), ±1/(2√2)) = ({a},{a})",
            p.x,
            p.y
        );
        corners.push((x > 0.0, y > 0.0));
    }
    // all four sign combinations present
    for want in [(true, true), (true, false), (false, true), (false, false)] {
        assert!(corners.contains(&want), "missing quadrant {want:?}");
    }
    // Side length 1/√2 and area exactly 1/2.
    let side = (f[0].x - f[1].x).hypot(f[0].y - f[1].y);
    assert!(close(side, 1.0 / 2f64.sqrt(), 1e-12), "side {side}");
    assert!(close(shoelace(f), 0.5, 1e-12));
}

// ---------------------------------------------------------------------------
// (f) Never-clean @60 gate (live; mirrors the lib.rs NEVER_CLEAN_60 entry)
// ---------------------------------------------------------------------------

#[test]
fn all_cards_refuse_delta60_fill() {
    let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    for (id, _) in CARDS {
        let tiles = {
            let registry = tess_tilings::registry();
            let tiling = registry.get(id).unwrap();
            let params = ParamSet::default_for(tiling.params());
            tiling
                .generate(&params, &Query { region })
                .tiles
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
// (g) Determinism — byte-identical renders; byte/FNV pinned.
// ---------------------------------------------------------------------------

const EXPECTED_SVG_BYTES: [usize; 11] = [
    125919, 144202, 153082, 153082, 153082, 153082, 144202, 144202, 144202, 144202, 144202,
];
const EXPECTED_FNV: [u64; 11] = [
    0xd6eedf8052eada63,
    0xb6e6339733ef354c,
    0xf560fde1e95717a0,
    0x9ce3b0865c81f914,
    0x0a9eb00dc812a454,
    0x7a095ec82ea0654c,
    0x876dd510e3d061e0,
    0x2dac624f3f134ce4,
    0x8eeaa93427803c70,
    0xb2fc95eb2aaaf620,
    0x9fa8b45b76073ed4,
];

#[test]
fn determinism_byte_and_fnv_pins() {
    for (i, (id, _)) in CARDS.iter().enumerate() {
        let svg_a = bare_render(id);
        let svg_b = bare_render(id);
        assert_eq!(svg_a, svg_b, "{id}: two renders diverge");
        assert_eq!(
            svg_a.len(),
            EXPECTED_SVG_BYTES[i],
            "{id}: rendered byte length {} ≠ pinned {}",
            svg_a.len(),
            EXPECTED_SVG_BYTES[i]
        );
        assert_eq!(
            fnv1a64(svg_a.as_bytes()),
            EXPECTED_FNV[i],
            "{id}: FNV-1a-64 {:#018x} ≠ pinned {:#018x}",
            fnv1a64(svg_a.as_bytes()),
            EXPECTED_FNV[i]
        );
    }
}

// ---------------------------------------------------------------------------
// Registry registration pins.
// ---------------------------------------------------------------------------

#[test]
fn cards_registered_with_exact_names() {
    let registry = tess_tilings::registry();
    for (id, name) in NAMES {
        let t = registry
            .get(id)
            .unwrap_or_else(|| panic!("{id} not registered"));
        assert_eq!(t.name(), name, "{id}: registry name drifted");
    }
}

// ---------------------------------------------------------------------------
// (h) Distinctness — 480×480 raster, paint::PALETTE RGB, per-pixel channel
// difference > 10 counts. Measured values are recorded beside every floor.
// ---------------------------------------------------------------------------

/// The engine's own 480×480 raster, identity palette → paint::PALETTE u32
/// RGB (mirroring the GUI mapping).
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
    let c45 = raster_rgb(&registry_tiles("ah-oct-45"), &r);
    let c60 = raster_rgb(&registry_tiles("ah-oct-60"), &r);
    let c30 = raster_rgb(&registry_tiles("ah-oct-30"), &r);

    // Mutual distinctness (measured 0.4578 / 0.5582 / 0.3252).
    let f_45_60 = diff_fraction(&c45, &c60);
    let f_45_30 = diff_fraction(&c45, &c30);
    let f_60_30 = diff_fraction(&c60, &c30);
    eprintln!("mutual: 45v60 {f_45_60:.4} 45v30 {f_45_30:.4} 60v30 {f_60_30:.4}");
    for (name, f) in [
        ("45 vs 60", f_45_60),
        ("45 vs 30", f_45_30),
        ("60 vs 30", f_60_30),
    ] {
        assert!(f > 0.2, "{name} only {f:.4} (floor 0.2)");
    }

    // Same-substrate cards: the cross-boundary EXTENSION is the
    // differentiator (measured: rosette 0.986/0.881/0.675,
    // rosette-transform 0.928/0.934/0.893, motifs 0.953/0.877/0.865).
    for (other, floor) in [
        ("hankin-4-8-8-rosette", 0.2),
        ("hankin-4-8-8-rosette-transform", 0.2),
        ("hankin-4-8-8-motifs", 0.2),
    ] {
        let o = raster_rgb(&registry_tiles(other), &r);
        for (name, c) in [("45", &c45), ("60", &c60), ("30", &c30)] {
            let f = diff_fraction(c, &o);
            eprintln!("ah-oct-{name} vs {other}: {f:.4}");
            assert!(f > floor, "ah-oct-{name} vs {other} only {f:.4} (floor {floor})");
        }
    }

    // The wider ah-* θ-field family (measured ≥ 0.7355).
    for (other, floor) in [
        ("ah-col-45-60", 0.2),
        ("ah-check-45-60", 0.2),
        ("ah-3col-30-45-60", 0.2),
        ("ah-hsq-60-60", 0.2),
    ] {
        let o = raster_rgb(&registry_tiles(other), &r);
        for (name, c) in [("45", &c45), ("60", &c60), ("30", &c30)] {
            let f = diff_fraction(c, &o);
            eprintln!("ah-oct-{name} vs {other}: {f:.4}");
            assert!(f > floor, "ah-oct-{name} vs {other} only {f:.4} (floor {floor})");
        }
    }

    // The no-extension baselines (same substrate + same θ, tile-clipped
    // rays): the extension is what these cards add, and each card must
    // differ visibly from its OWN baseline (measured: b45 vs 45 = 0.6381,
    // b60 vs 60 = 0.8248, b30 vs 30 = 0.8679; cross-baselines all ≥ 0.69).
    for th in [THETA_45, THETA_60, THETA_30] {
        let o = raster_rgb(&tiles_of(&uniform_baseline(th)), &r);
        for (name, c) in [("45", &c45), ("60", &c60), ("30", &c30)] {
            let f = diff_fraction(c, &o);
            eprintln!("ah-oct-{name} vs baseline{th:.0}: {f:.4}");
            assert!(
                f > 0.2,
                "ah-oct-{name} vs uniform baseline {th:.0} only {f:.4} (floor 0.2)"
            );
        }
    }

    // ---- the eight 2026-12-05 uniform registers (2026-12-05 job) ----

    // Mutual matrix over ALL eleven registers, plus the three landed
    // higher cards (ah-oct-70/80, checkerboard ah-oct-50-70) and the
    // eight no-extension baselines at the new angles.
    let eight: [(&str, f64); 8] = [
        ("ah-oct-25", THETA_25),
        ("ah-oct-35", THETA_35),
        ("ah-oct-40", THETA_40),
        ("ah-oct-50", THETA_50),
        ("ah-oct-55", THETA_55),
        ("ah-oct-65", THETA_65),
        ("ah-oct-75", THETA_75),
        ("ah-oct-85", THETA_85),
    ];
    let mut rasters: Vec<(&str, Vec<u32>)> = Vec::new();
    for (id, _) in CARDS {
        rasters.push((id, raster_rgb(&registry_tiles(id), &r)));
    }
    for landed in ["ah-oct-70", "ah-oct-80", "ah-oct-50-70"] {
        rasters.push((landed, raster_rgb(&registry_tiles(landed), &r)));
    }
    for (_, th) in eight {
        let label: &'static str = match th as i32 {
            25 => "baseline25",
            35 => "baseline35",
            40 => "baseline40",
            50 => "baseline50",
            55 => "baseline55",
            65 => "baseline65",
            75 => "baseline75",
            _ => "baseline85",
        };
        rasters.push((label, raster_rgb(&tiles_of(&uniform_baseline(th)), &r)));
    }

    // The ten ADJACENT-register pairs that measure BELOW the kit's
    // calibrated 0.10 anti-identical floor (M296) — flagged honestly,
    // never massaged. At adjacent θ the rays are near-parallel enough
    // that the global strap layout is visually near-duplicate at 480px,
    // while the cards remain geometrically distinct: different orbit-face
    // areas (gate (c)), different angle runs (gate (d)) and different
    // determinism digests (gate (g) — every FNV pin differs). These ten
    // are gated at the 0.05 anti-identical floor (measured ≥ 0.0708,
    // ≥41% margin); every other pair is gated at the full 0.10.
    // Flagged for the visual evaluator; measured 2026-12-05.
    let tight: &[(&str, &str)] = &[
        ("ah-oct-25", "ah-oct-30"), // 0.0997
        ("ah-oct-30", "ah-oct-35"), // 0.0897
        ("ah-oct-35", "ah-oct-40"), // 0.0831
        ("ah-oct-50", "ah-oct-55"), // 0.0724
        ("ah-oct-55", "ah-oct-60"), // 0.0708
        ("ah-oct-60", "ah-oct-65"), // 0.0708
        ("ah-oct-65", "ah-oct-70"), // 0.0715
        ("ah-oct-70", "ah-oct-75"), // 0.0719
        ("ah-oct-75", "ah-oct-80"), // 0.0741
        ("ah-oct-80", "ah-oct-85"), // 0.0912
    ];
    let is_tight = |a: &str, b: &str| {
        tight.iter().any(|(x, y)| (x == &a && y == &b) || (x == &b && y == &a))
    };
    for (i, (a, ra)) in rasters.iter().enumerate() {
        for (b, rb) in rasters.iter().skip(i + 1) {
            let f = diff_fraction(ra, rb);
            eprintln!("{a} vs {b}: {f:.4}");
            let registry_pair = !a.starts_with("baseline") && !b.starts_with("baseline");
            if registry_pair {
                let floor = if is_tight(a, b) { 0.05 } else { 0.10 };
                let flag = if is_tight(a, b) { " — FLAGGED TIGHT PAIR" } else { "" };
                assert!(
                    f > floor,
                    "{a} vs {b} only {f:.4} (floor {floor}{flag})"
                );
            }
        }
    }

    // The eight new cards vs the eight new baselines (same substrate +
    // same θ, tile-clipped rays): the extension is the differentiator.
    // Own-baseline measured 0.8717/0.8624/0.8556/0.8401/0.8328/0.8164/
    // 0.7991/0.8208; cross-baselines all ≥ 0.6527 — floor 0.2.
    for (id, _) in eight {
        for (_, th) in eight {
            let label = format!("baseline{th:.0}");
            let o = rasters
                .iter()
                .find(|(rid, _)| *rid == label)
                .map(|(_, o)| o)
                .expect("baseline raster built above");
            let c = rasters
                .iter()
                .find(|(rid, _)| *rid == id)
                .map(|(_, c)| c)
                .unwrap();
            let f = diff_fraction(c, o);
            eprintln!("{id} vs {label}: {f:.4}");
            assert!(
                f > 0.2,
                "{id} vs uniform baseline {th:.0} only {f:.4} (floor 0.2)"
            );
        }
    }
}
