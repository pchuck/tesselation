//! AH-DOD-RESCUE kit test — the honesty gate for the six interior-gated
//! dodecagon cards: the shallow uniforms `ah-dod-5` / `ah-dod-b-5`, the
//! parity two-class fields `ah-dod-25-45` / `ah-dod-b-25-45` and the
//! proper-tricolor three-class fields `ah-dod-tri-25-45-65` /
//! `ah-dod-b-tri-20-30-45` (extended-ray Hankin θ-fields on the uniform
//! regular-dodecagon substrates 3.12.12 / 4.6.12, module
//! `hankin_dod_rescue`, engine entry
//! [`hankin::build_cells_ray_lines_interior`] at the first permitted
//! closing patch k = 3).
//!
//! What this pins (all gates live; none optional):
//!
//! - **(a) Substrate bit-identity + closed forms.** `LAT_A` / `LAT_B`
//!   are BIT-IDENTICAL to the registered substrate cards
//!   `hankin-3-12-12` / `hankin-4-6-12` (the basis vectors); `TILE_DOD`
//!   is BIT-IDENTICAL, at identical vertex index, to the unit dodecagon
//!   cell of the landed uniform cards `truncated-hexagonal` (3.12.12)
//!   and `truncated-trihexagonal` (4.6.12) — the substrate cards' own
//!   `cells` are strapwork faces, their prototile tables are crate-
//!   private — has the exact area 3(2+√3), unit edges and circumradius
//!   (1/2) csc 15°, and closes each grid's gap budget on |det| (A: + 2
//!   unit triangles; B: + 3 squares + 2 hexagons); the (A) basis vectors
//!   are edge-sharing translations (one shared edge each, |a| = 2+√3)
//!   while the (B) basis vectors never touch (|b| = 3+√3, across a unit
//!   square); the parity / tricolor supercell bases are the exact
//!   integer combinations ⟨2a₁, a₂−a₁⟩ / ⟨3a₁, a₁+a₂⟩ and their |det|
//!   values are BIT-EXACTLY 6+7√3/2, 9+6√3, 2·(A), 2·(B), 3·(A), 3·(B).
//! - **(b) Orbit census + coverage.** 9 / 12 / 32 / 38 / 63 / 42 orbit
//!   faces; Σ orbit areas = |det| at the SIGNED ulp distance measured by
//!   the battery (+2 / −8 / −5 / +1 / +12 / 0 — all inside the engine's
//!   1e-12·|det| witness; B-TRI is EXACTLY 0 ulp; stated, not smoothed).
//!   Per-class scaffold COMPLETE everywhere at 24 rays / 12 pairs / 13
//!   faces with an exact per-tile partition of the dodecagon.
//! - **(c) Face tables.** Corner histograms + the per-card orbit-face
//!   signature tables in [`faces`]: every face re-measured with the
//!   SIGNED interior-angle convention (180° − signed turn), every angle
//!   an exact multiple of 5° within 1e-6, every face summing to
//!   (n−2)·180°, and the cleaned (n, area, run) multiset matching the
//!   table exactly.
//! - **(d) The rescue's premise.** The DEFAULT whole-box entry AND its
//!   budget-k≤8 variant PANIC on all six fields with the verbatim
//!   message `hankin: extended-ray pairing incomplete at closing patch
//!   k = 3` — the interior gate is what closes them.
//! - **(e) Never-clean @60, measured honestly.** δ=60 Fill must REFUSE
//!   all six cards with the odd-degree gate; the parsed odd-degree
//!   count is pinned at the measured value (±5 census region): 1180 /
//!   960 / 1654 / 1152 / 1972 / 770.
//! - **(f) Determinism.** Two renders byte-identical; SVG byte length
//!   and FNV-1a-64 pinned per card (the pane's digest convention).
//! - **(g) Registry names.** All six registered under their exact names.
//! - **(h) Distinctness.** 480×480 raster, paint::PALETTE RGB, per-pixel
//!   channel difference > 10 counts: the 15 mutual pairs plus each card
//!   vs both substrate cards and the nearest cross-family θ-field
//!   neighbours. Measured values recorded beside every floor. Tightest
//!   mutual pair: ah-dod-25-45 vs ah-dod-tri-25-45-65 (0.7234 — class-0
//!   of both is θe 25° on the same substrate). NOTE: cross-batch
//!   distinctness vs the sibling registers ah-dod-16/45/72/b-16/b-45 is
//!   out of this kit's scope; since the 2026-12-15 wave-2 consolidation
//!   those registers are delivered through the two θe carriers
//!   (`ah-dod-45`, `ah-dod-b-45`) at their former θ values, and the
//!   cross-batch matrix is a follow-up item (routable via the carriers'
//!   θ overrides).
//! - **(i) Coloring witnesses (exact integer arithmetic).** The parity
//!   supercell is EXACTLY the kernel of (m+n) mod 2 and the tricolor
//!   supercell EXACTLY the kernel of (m+2n) mod 3, the templates carry
//!   the classes 0/1 and 0/1/2, and along the six dodecagon edge-steps
//!   the tricolor shift is never 0 mod 3 (PROPER) while parity leaves
//!   the triangle (0,0),(1,0),(0,1) with a same-class edge — the honest
//!   improper split, pinned as a negative.
//! - **(j) Budget-stability.** kmax = 8 reproduces the kmax = 3 orbit
//!   census BIT-IDENTICALLY for all six fields: the k = 3 close is the
//!   geometry, not a shallow-budget artifact.
//!
//! The kit writes no files and touches no code — it only verifies.
// T-9 feature gate: hankin substrate (islamic) plus the uniform archimedean
// off-state comparisons — honest union islamic+uniform.
#![cfg(all(feature = "islamic", feature = "uniform"))]

use std::collections::BTreeMap;
use std::panic::catch_unwind;

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::previews::fnv1a64;
use tess_core::strapwork::{Decoration, plan_decoration, walls};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_core::Tiling;
use tess_tilings::families::islamic::hankin;
use tess_tilings::families::islamic::hankin_3_12_12::hankin_3_12_12;
use tess_tilings::families::islamic::hankin_4_6_12::hankin_4_6_12;
use tess_tilings::families::islamic::hankin_dod_rescue as resc;
use tess_tilings::families::uniform::archimedean::{
    truncated_hexagonal, truncated_trihexagonal,
};
use tess_tilings::lattice::{Cell, ROTATION_ID, SCALE_ID};

#[path = "hankin_dod_rescue/faces.rs"]
mod faces;
use faces::{
    A_PAR_FACES, A_TRI_FACES, A_U5_FACES, B_PAR_FACES, B_TRI_FACES, B_U5_FACES,
};

// ---------------------------------------------------------------------------
// The six fields (registration order), with the battery's measured pins.
// ---------------------------------------------------------------------------

const SQ3: f64 = 1.7320508075688772;

/// Closed form |det| of substrate (A): 6 + 7√3/2.
fn det_a() -> f64 {
    6.0 + 7.0 * SQ3 / 2.0
}
/// Closed form |det| of substrate (B): 9 + 6√3.
fn det_b() -> f64 {
    9.0 + 6.0 * SQ3
}

struct Field {
    tag: &'static str,
    card: &'static str,
    lattice: [Vec2; 2],
    templates: Vec<Vec<Vec2>>,
    theta: Vec<f64>,
    /// Closed-form |det| computed in the battery's exact float order —
    /// the basis determinant is pinned BIT-EQUAL to this value.
    closed: f64,
    closed_form: &'static str,
    /// Measured orbit-face count at k = 3.
    want_cells: usize,
    /// Measured SIGNED ulp distance Σ − |det| (sum of shoelace areas in
    /// cell order minus the closed form).
    want_ulp: i64,
    /// Corner histogram (vertex count → orbit count), measured.
    hist: &'static [(usize, usize)],
    faces: &'static [faces::Face],
}

fn fields() -> Vec<Field> {
    let a = resc::LAT_A;
    let b = resc::LAT_B;
    vec![
        Field {
            tag: "A-U5",
            card: "ah-dod-5",
            lattice: a,
            templates: vec![resc::TILE_DOD.to_vec()],
            theta: vec![resc::THETA_U5],
            closed: det_a(),
            closed_form: "6+7√3/2",
            want_cells: 9,
            want_ulp: 2,
            hist: &[(6, 8), (24, 1)],
            faces: &A_U5_FACES,
        },
        Field {
            tag: "B-U5",
            card: "ah-dod-b-5",
            lattice: b,
            templates: vec![resc::TILE_DOD.to_vec()],
            theta: vec![resc::THETA_U5],
            closed: det_b(),
            closed_form: "9+6√3",
            want_cells: 12,
            want_ulp: -8,
            hist: &[(4, 3), (6, 2), (8, 6), (24, 1)],
            faces: &B_U5_FACES,
        },
        Field {
            tag: "A-PAR",
            card: "ah-dod-25-45",
            lattice: resc::parity_basis(a),
            templates: resc::parity_templates(a),
            theta: resc::THETA_PARITY.to_vec(),
            closed: 2.0 * det_a(),
            closed_form: "12+7√3",
            want_cells: 32,
            want_ulp: -5,
            hist: &[(3, 4), (4, 12), (6, 4), (7, 4), (8, 1), (10, 4), (12, 1), (14, 2)],
            faces: &A_PAR_FACES,
        },
        Field {
            tag: "B-PAR",
            card: "ah-dod-b-25-45",
            lattice: resc::parity_basis(b),
            templates: resc::parity_templates(b),
            theta: resc::THETA_PARITY.to_vec(),
            closed: 2.0 * det_b(),
            closed_form: "18+12√3",
            want_cells: 38,
            want_ulp: 1,
            hist: &[(4, 24), (7, 4), (8, 4), (9, 4), (28, 2)],
            faces: &B_PAR_FACES,
        },
        Field {
            tag: "A-TRI",
            card: "ah-dod-tri-25-45-65",
            lattice: resc::tricolor_basis(a),
            templates: resc::tricolor_templates(a),
            theta: resc::THETA_TRI_A.to_vec(),
            closed: 3.0 * det_a(),
            closed_form: "18+21√3/2",
            want_cells: 63,
            want_ulp: 12,
            hist: &[(3, 6), (4, 21), (5, 6), (6, 13), (8, 12), (10, 3), (12, 2)],
            faces: &A_TRI_FACES,
        },
        Field {
            tag: "B-TRI",
            card: "ah-dod-b-tri-20-30-45",
            lattice: resc::tricolor_basis(b),
            templates: resc::tricolor_templates(b),
            theta: resc::THETA_TRI_B.to_vec(),
            closed: 3.0 * det_b(),
            closed_form: "27+18√3",
            want_cells: 42,
            want_ulp: 0,
            hist: &[(3, 6), (4, 15), (7, 6), (8, 6), (10, 6), (24, 3)],
            faces: &B_TRI_FACES,
        },
    ]
}

fn refs_of(t: &[Vec<Vec2>]) -> Vec<&[Vec2]> {
    t.iter().map(|x| x.as_slice()).collect()
}

fn cells3(f: &Field) -> Vec<Cell> {
    let r = refs_of(&f.templates);
    let (cells, report) =
        hankin::build_cells_ray_lines_interior(&r, &f.theta, 0.0, f.lattice, resc::K_CLOSE);
    assert!(report.complete, "{}: interior pairing not COMPLETE", f.tag);
    cells
}

// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-OCT / AH-DEC sibling kits).
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

thread_local! {
    /// Per-thread registry cache: `tess_tilings::registry()` rebuilds every
    /// registered card (the six rescue fields cost seconds each) and this kit
    /// needs registry lookups in five gates plus ~14 card generations in the
    /// distinctness matrix — minutes of duplicated work under ambient load,
    /// so each test thread builds the registry at most once.
    static REG: std::cell::OnceCell<tess_core::Registry> = const {
        std::cell::OnceCell::new()
    };
}

/// Runs `f` against this thread's cached registry.
fn with_reg<R>(f: impl FnOnce(&tess_core::Registry) -> R) -> R {
    REG.with(|cell| f(cell.get_or_init(tess_tilings::registry)))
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
            partials.push(handle.join().expect("dod_rescue worker panicked"));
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

fn registry_tiles(id: &str) -> Vec<Tile> {
    with_reg(|registry| {
        let tiling = registry.get(id).expect("card registered");
        tiles_of(tiling)
    })
}

/// The pane's render through the EXACT CLI plain-export route.
fn bare_render(id: &str) -> String {
    let tiles = registry_tiles(id);
    let r = region_480();
    tess_core::svg::render_svg_with_options(&tiles, &r, ColorMode::Pattern, tess_core::svg::RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: tess_core::svg::AperiodicToggles {
            highlight_reflected: false,
            large_tile_outline: false,
        }, marks: None, insets: None, ..Default::default() })
}

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

/// Signed shoelace (the battery's Σ convention: the engine's cells come
/// out CCW, so this equals |area|; p1 measured Σ_poly − Σ_shoelace = 0).
fn shoelace(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut a = 0.0;
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        a += p.x * q.y - q.x * p.y;
    }
    a * 0.5
}

fn det(l: [Vec2; 2]) -> f64 {
    (l[0].x * l[1].y - l[1].x * l[0].y).abs()
}

/// SIGNED interior angles: 180° − signed turn, so reflex vertices read
/// > 180° and every simple face's angles sum to (n−2)·180°.
fn interior_angles(pts: &[Vec2]) -> Vec<f64> {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let a = pts[(i + n - 1) % n];
            let b = pts[i];
            let c = pts[(i + 1) % n];
            let u = b - a;
            let v = c - b;
            180.0 - (u.x * v.y - u.y * v.x).atan2(u.dot(v)).to_degrees()
        })
        .collect()
}

/// Sorted angle runs (merge tolerance 0.01° — the battery's convention),
/// each angle cleaned to the nearest multiple of 5° and audited to be
/// within 1e-6 of it.
fn angle_run(pts: &[Vec2]) -> Vec<(f64, usize)> {
    let mut v = interior_angles(pts);
    v.sort_by(|a, b| a.total_cmp(b));
    let mut out: Vec<(f64, usize)> = Vec::new();
    for a in v {
        if out.last().is_some_and(|(p, _)| (p - a).abs() < 0.01) {
            if let Some((_, n)) = out.last_mut() {
                *n += 1;
            }
        } else {
            out.push((a, 1));
        }
    }
    for (a, _) in out.iter_mut() {
        let q = (*a / 5.0).round() * 5.0;
        assert!(
            (*a - q).abs() < 1e-6,
            "interior angle {a} is not a multiple of 5° within 1e-6"
        );
        *a = q;
    }
    out
}

/// One measured face's table key: (vertex count, 9-dp area bucket,
/// cleaned angle run rendered canonically).
fn face_key(pts: &[Vec2]) -> (usize, i64, String) {
    let run = angle_run(pts);
    let area = shoelace(pts);
    (
        pts.len(),
        (area * 1e9).round() as i64,
        format!("{run:?}"),
    )
}

fn face_table(pts_list: &[&[Vec2]]) -> BTreeMap<(usize, i64, String), usize> {
    let mut m: BTreeMap<(usize, i64, String), usize> = BTreeMap::new();
    for pts in pts_list {
        *m.entry(face_key(pts)).or_default() += 1;
    }
    m
}

fn bits_eq(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

fn vec_bits_eq(p: Vec2, q: Vec2) -> bool {
    bits_eq(p.x, q.x) && bits_eq(p.y, q.y)
}

fn panic_of(f: impl FnOnce() + std::panic::UnwindSafe) -> Result<(), String> {
    match catch_unwind(f) {
        Ok(()) => Ok(()),
        Err(e) => Err(e
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_else(|| "?".to_string())),
    }
}

// ---------------------------------------------------------------------------
// (a) Substrate bit-identity + closed forms
// ---------------------------------------------------------------------------

#[test]
fn substrate_is_bit_identical_and_exact() {
    let sub_a = hankin_3_12_12();
    let sub_b = hankin_4_6_12();

    // LAT_A / LAT_B bit-identical to the registered substrate bases.
    for i in 0..2 {
        assert!(
            vec_bits_eq(resc::LAT_A[i], sub_a.lattice[i]),
            "LAT_A[{i}] not bit-identical to hankin-3-12-12's basis"
        );
        assert!(
            vec_bits_eq(resc::LAT_B[i], sub_b.lattice[i]),
            "LAT_B[{i}] not bit-identical to hankin-4-6-12's basis"
        );
    }

    // Closed forms: |det LAT_A| = 6 + 7√3/2 and |det LAT_B| = 9 + 6√3,
    // BIT-EXACTLY in the battery's float order (measured 2026-12-05).
    assert!(
        bits_eq(det(resc::LAT_A), det_a()),
        "|det LAT_A| {} ≠ 6+7√3/2 {}",
        det(resc::LAT_A),
        det_a()
    );
    assert!(
        bits_eq(det(resc::LAT_B), det_b()),
        "|det LAT_B| {} ≠ 9+6√3 {}",
        det(resc::LAT_B),
        det_b()
    );

    // TILE_DOD is the exact side-1 regular dodecagon: area 3(2+√3),
    // bit-equal to the battery's measured 11.19615242270663202.
    let area = shoelace(&resc::TILE_DOD);
    let exact = 3.0 * (2.0 + SQ3);
    assert!(
        (area - exact).abs() <= 1e-12 * exact,
        "dodecagon area {area} ≠ 3(2+√3) {exact}"
    );
    assert!(
        (area - 11.196152422706632).abs() <= 1e-12,
        "dodecagon area drifted from the measured pin"
    );

    // The dodecagon template IS the landed grids' prototile. The substrate
    // cards' `cells` are their own strapwork faces (21 and 30 per lattice
    // cell — the dodecagon interior is a 24-gon core plus petals), and
    // their prototile tables are crate-private, so the pin runs through the
    // two landed UNIFORM cards that carry this dodecagon as a literal cell:
    // `truncated-hexagonal` (3.12.12) and `truncated-trihexagonal` (4.6.12).
    // The match is BIT-LEVEL at identical vertex index — no rotation needed.
    for sub in [truncated_hexagonal(), truncated_trihexagonal()] {
        let dod = sub
            .cells
            .iter()
            .find(|c| c.poly.pts.len() == 12)
            .unwrap_or_else(|| panic!("{}: no 12-gon cell", sub.id()));
        assert_eq!(
            dod.poly.pts.len(),
            12,
            "{}: dodecagon cell arity",
            sub.id()
        );
        for i in 0..12 {
            assert!(
                vec_bits_eq(resc::TILE_DOD[i], dod.poly.pts[i]),
                "{}: dodecagon vertex {i} ({}, {}) ≠ TILE_DOD ({}, {})",
                sub.id(),
                dod.poly.pts[i].x,
                dod.poly.pts[i].y,
                resc::TILE_DOD[i].x,
                resc::TILE_DOD[i].y
            );
        }
    }

    // Exact regularity: unit edges, circumradius (1/2) csc 15°.
    let r_exact = 0.5 / 15f64.to_radians().sin();
    for i in 0..12 {
        let p = resc::TILE_DOD[i];
        let q = resc::TILE_DOD[(i + 1) % 12];
        let len = ((q.x - p.x).powi(2) + (q.y - p.y).powi(2)).sqrt();
        assert!((len - 1.0).abs() < 1e-15, "dodecagon edge {i} = {len} ≠ 1");
        let r = (p.x * p.x + p.y * p.y).sqrt();
        assert!(
            (r - r_exact).abs() < 1e-12,
            "dodecagon vertex {i} circumradius {r} ≠ (1/2) csc 15° {r_exact}"
        );
    }

    // Gap budget per lattice cell — the identities that make LAT_A / LAT_B
    // the dodecagon-CENTRE lattices of the two registered grids:
    // (A) 3.12.12 → 1 dodecagon + 2 unit triangles; (B) 4.6.12 → 1 dodecagon
    // + 3 unit squares + 2 unit hexagons.
    let tri = SQ3 / 4.0;
    let hex = 3.0 * SQ3 / 2.0;
    assert!(
        (area + 2.0 * tri - det(resc::LAT_A)).abs() <= 1e-12 * det_a(),
        "(A) budget {area} + 2 triangles ≠ |det LAT_A| {}",
        det(resc::LAT_A)
    );
    assert!(
        (area + 3.0 + 2.0 * hex - det(resc::LAT_B)).abs() <= 1e-12 * det_b(),
        "(B) budget {area} + 3 squares + 2 hexagons ≠ |det LAT_B| {}",
        det(resc::LAT_B)
    );

    // Site structure. On (A) both basis translations are EDGE-SHARING:
    // |a| = 2 apothems = 2 + √3 and the translated dodecagon overlaps the
    // origin one in exactly one edge — two consecutive vertices on each
    // side. On (B) the basis translations run ACROSS A SQUARE: |b| = 2
    // apothems + 1 = 3 + √3 and the translated dodecagon shares NO vertex
    // with the origin one — the geometric content of the (B) cards' claim
    // that dodecagons never touch (propriety vocabulary vacuous).
    let apothem = (2.0 + SQ3) / 2.0;
    let shared = |v: Vec2| -> Vec<usize> {
        (0..12)
            .filter(|i| {
                let p = resc::TILE_DOD[*i];
                (0..12).any(|j| {
                    let q = resc::TILE_DOD[j];
                    (p.x - v.x - q.x).abs() <= 1e-12 && (p.y - v.y - q.y).abs() <= 1e-12
                })
            })
            .collect()
    };
    for v in resc::LAT_A {
        let n = (v.x * v.x + v.y * v.y).sqrt();
        assert!(
            (n - 2.0 * apothem).abs() < 1e-12,
            "(A) |basis| {n} ≠ 2 apothems {}",
            2.0 * apothem
        );
        let s = shared(v);
        assert_eq!(s.len(), 2, "(A) {v:?}: dodecagons share {s:?}, not one edge");
        let d = (s[0] + 12 - s[1]).rem_euclid(12);
        assert!(
            d == 1 || d == 11,
            "(A) {v:?}: shared vertices {s:?} are not an edge"
        );
    }
    for v in resc::LAT_B {
        let n = (v.x * v.x + v.y * v.y).sqrt();
        assert!(
            (n - (2.0 * apothem + 1.0)).abs() < 1e-12,
            "(B) |basis| {n} ≠ 2 apothems + 1 {}",
            2.0 * apothem + 1.0
        );
        assert!(
            shared(v).is_empty(),
            "(B) {v:?}: dodecagons share {:?} — they must never touch",
            shared(v)
        );
    }

    // Supercell bases are the exact integer combinations, bit-for-bit,
    // and their |det| closed forms are BIT-EXACT (×2, ×2, ×3, ×3 of the
    // substrate determinants — the integer matrices are unimodular times
    // 2 / 3, so the float products are exact scalings of the basis ops).
    for a in [resc::LAT_A, resc::LAT_B] {
        let p = resc::parity_basis(a);
        assert!(
            vec_bits_eq(p[0], Vec2::new(2.0 * a[0].x, 2.0 * a[0].y))
                && vec_bits_eq(p[1], Vec2::new(a[1].x - a[0].x, a[1].y - a[0].y)),
            "parity basis drifted from ⟨2a₁, a₂−a₁⟩"
        );
        let t = resc::tricolor_basis(a);
        assert!(
            vec_bits_eq(t[0], Vec2::new(3.0 * a[0].x, 3.0 * a[0].y))
                && vec_bits_eq(t[1], Vec2::new(a[0].x + a[1].x, a[0].y + a[1].y)),
            "tricolor basis drifted from ⟨3a₁, a₁+a₂⟩"
        );
    }
    let d0 = det(resc::LAT_A);
    for (basis, want, form) in [
        (resc::parity_basis(resc::LAT_A), 2.0 * det_a(), "12+7√3"),
        (resc::parity_basis(resc::LAT_B), 2.0 * det_b(), "18+12√3"),
        (resc::tricolor_basis(resc::LAT_A), 3.0 * det_a(), "18+21√3/2"),
        (resc::tricolor_basis(resc::LAT_B), 3.0 * det_b(), "27+18√3"),
    ] {
        let got = det(basis);
        assert!(
            bits_eq(got, want),
            "|det {form}| {got} ≠ the battery's closed form {want} (bit-exact pin)"
        );
    }
    assert!(bits_eq(2.0 * d0, det(resc::parity_basis(resc::LAT_A))));

    // Card lattices: each registered card's basis IS its field's period.
    for f in fields() {
        let basis = with_reg(|registry| {
            registry
                .get(f.card)
                .unwrap_or_else(|| panic!("{} registered", f.card))
                .lattice_basis()
                .unwrap_or_else(|| panic!("{}: no lattice basis", f.card))
        });
        for i in 0..2 {
            assert!(
                vec_bits_eq(basis[i], f.lattice[i]),
                "{}: card lattice {i} ≠ the {} field period",
                f.card,
                f.closed_form
            );
        }
    }
}

// ---------------------------------------------------------------------------
// (b) Orbit census + coverage + scaffold completeness
// ---------------------------------------------------------------------------

#[test]
fn orbit_census_covers_the_supercell() {
    let tile_area = 11.196152422706632; // side-1 dodecagon, pinned in (a)
    // PERF (test-only): the six field builds are independent engine runs —
    // scoped-pool fan-out; every census assert stays inside its worker (a
    // worker panic propagates through `scope` with its original message).
    par_map(&fields(), |f| {
        let cells = cells3(f);
        assert_eq!(cells.len(), f.want_cells, "{}: orbit-face count", f.tag);

        // Σ orbit areas = |det| at the MEASURED signed ulp distance.
        let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
        let ulp = sum.to_bits() as i64 - f.closed.to_bits() as i64;
        assert_eq!(
            ulp, f.want_ulp,
            "{}: Σ = {sum} vs |det| {} {} drifted from the measured ulp pin",
            f.tag, f.closed, f.closed_form
        );
        if f.want_ulp == 0 {
            assert!(sum == f.closed, "{}: 0 ulp measured — Σ must be EXACT", f.tag);
        }
        assert!(
            (sum - f.closed).abs() <= 1e-12 * f.closed,
            "{}: Σ outside the engine's own 1e-12·|det| coverage witness",
            f.tag
        );
        // The engine's own area sum agrees face for face.
        let poly_sum: f64 = cells.iter().map(|c| c.poly.area()).sum();
        assert!((poly_sum - sum).abs() <= 4e-13, "{}: Σ area drift", f.tag);

        // Per-class scaffold: dodecagon class fires 12 edges × 2 rays =
        // 24 rays, 12 pairs, 13 faces; the per-tile partition is exact.
        let r = refs_of(&f.templates);
        let (_, report) = hankin::build_cells_ray_lines_interior(
            &r,
            &f.theta,
            0.0,
            f.lattice,
            resc::K_CLOSE,
        );
        let want_classes = match f.tag {
            "A-U5" | "B-U5" => 1,
            "A-PAR" | "B-PAR" => 2,
            _ => 3,
        };
        assert_eq!(
            report.per_tile.len(),
            want_classes,
            "{}: substrate class count",
            f.tag
        );
        for (ci, t) in report.per_tile.iter().enumerate() {
            assert_eq!(t.rays, 24, "{}: class {ci} ray count", f.tag);
            assert_eq!(t.pairs, 12, "{}: class {ci} pair count", f.tag);
            assert_eq!(t.faces, 13, "{}: class {ci} face count", f.tag);
            assert!(t.complete, "{}: class {ci} scaffold incomplete", f.tag);
            assert!(
                (t.area_sum - tile_area).abs() <= 1e-9 * tile_area,
                "{}: class {ci} scaffold partition inexact: {} vs {tile_area}",
                f.tag,
                t.area_sum
            );
        }
    });
}

// ---------------------------------------------------------------------------
// (j) Deeper budget reproduces the closing exactly
// ---------------------------------------------------------------------------

#[test]
fn deeper_budget_reproduces_the_closing_bit_exactly() {
    // PERF (test-only): the six field builds are independent engine runs —
    // scoped-pool fan-out; every assert stays inside its worker.
    par_map(&fields(), |f| {
        let cells = cells3(f);
        let r = refs_of(&f.templates);
        let (cells8, rep8) = hankin::build_cells_ray_lines_interior(
            &r,
            &f.theta,
            0.0,
            f.lattice,
            8,
        );
        assert!(rep8.complete, "{}: kmax 8 not complete", f.tag);
        let same = cells8.len() == cells.len()
            && cells8.iter().zip(cells.iter()).all(|(x, y)| {
                x.poly.pts.len() == y.poly.pts.len()
                    && x.poly
                        .pts
                        .iter()
                        .zip(y.poly.pts.iter())
                        .all(|(p, q)| vec_bits_eq(*p, *q))
            });
        assert!(
            same,
            "{}: kmax 8 orbit census is not bit-identical to kmax {}",
            f.tag,
            resc::K_CLOSE
        );
    });
}

// ---------------------------------------------------------------------------
// (c) Face tables: histograms, signed angle sums, multiples of 5,
//     and the exact (n, area, run) signature multiset per card.
// ---------------------------------------------------------------------------

#[test]
fn face_tables_match_measured_anatomy() {
    // PERF (test-only): the six field builds are independent engine runs —
    // scoped-pool fan-out; every table assert stays inside its worker.
    par_map(&fields(), |f| {
        let cells = cells3(f);

        // Corner histogram (measured 2026-12-05).
        let mut hist: BTreeMap<usize, usize> = BTreeMap::new();
        for c in &cells {
            *hist.entry(c.poly.pts.len()).or_default() += 1;
        }
        let got: Vec<(usize, usize)> = hist.into_iter().collect();
        assert_eq!(got.as_slice(), f.hist, "{}: corner histogram drifted", f.tag);

        // Signed angle sums, run lengths, multiples of 5 (checked inside
        // angle_run), and the table multiset match.
        let mut measured: Vec<&[Vec2]> = Vec::with_capacity(cells.len());
        for c in &cells {
            let pts = &c.poly.pts;
            let run = angle_run(pts);
            assert_eq!(
                run.iter().map(|(_, k)| k).sum::<usize>(),
                pts.len(),
                "{}: angle run lengths do not sum to n",
                f.tag
            );
            let sum: f64 = run.iter().map(|(a, k)| a * (*k as f64)).sum();
            let want = (pts.len() - 2) as f64 * 180.0;
            assert_eq!(sum, want, "{}: face angles must sum to (n−2)·180°", f.tag);
            measured.push(pts);
        }
        let got = face_table(&measured);

        // The table's rows, expanded by multiplicity into the same keys.
        let mut want: BTreeMap<(usize, i64, String), usize> = BTreeMap::new();
        for (n, area, run, mult) in f.faces {
            let key = (
                *n,
                (*area * 1e9).round() as i64,
                format!("{run:?}"),
            );
            *want.entry(key).or_default() += mult;
        }
        assert_eq!(got, want, "{}: orbit-face signature multiset drifted", f.tag);
        let total: usize = f.faces.iter().map(|(_, _, _, m)| m).sum();
        assert_eq!(total, f.want_cells, "{}: table multiplicities", f.tag);
    });
}

// ---------------------------------------------------------------------------
// (d) The default whole-box entry refuses all six fields, verbatim.
// ---------------------------------------------------------------------------

const REFUSAL: &str = "hankin: extended-ray pairing incomplete at closing patch k = 3";

#[test]
fn default_entry_refuses_all_six_fields_verbatim() {
    // PERF (test-only): the six refusal probes are independent engine runs
    // (default + budget-8 entry per field) — scoped-pool fan-out; every
    // assert stays inside its worker.
    par_map(&fields(), |f| {
        let lt = f.lattice;
        let th = f.theta.clone();
        let tp = f.templates.clone();
        let res = panic_of(move || {
            let rr = refs_of(&tp);
            let _ = hankin::build_cells_ray_lines(&rr, &th, 0.0, lt);
        });
        match res {
            Ok(()) => panic!("{}: the DEFAULT whole-box entry CLOSED — the rescue premise is dead", f.tag),
            Err(m) => assert_eq!(
                m, REFUSAL,
                "{}: DEFAULT entry refusal is not the measured verbatim message",
                f.tag
            ),
        }
        // The refusal persists with the deeper budget: k ≤ 8.
        let th2 = f.theta.clone();
        let tp2 = f.templates.clone();
        let res = panic_of(move || {
            let rr = refs_of(&tp2);
            let _ = hankin::build_cells_ray_lines_with_budget(&rr, &th2, 0.0, lt, 8);
        });
        match res {
            Ok(()) => panic!("{}: DEFAULT budget-8 entry CLOSED — the rescue premise is dead", f.tag),
            Err(m) => assert_eq!(
                m, REFUSAL,
                "{}: DEFAULT budget-8 refusal is not the measured verbatim message",
                f.tag
            ),
        }
    });
}

// ---------------------------------------------------------------------------
// (e) Never-clean @60 — refusal kind AND measured odd-degree count.
// ---------------------------------------------------------------------------

#[test]
fn all_six_cards_refuse_delta60_fill_with_measured_counts() {
    // Measured 2026-12-05 in this worktree (±5 census region, default
    // params): odd-degree vertex counts.
    let expected = [
        ("ah-dod-5", 1180u32),
        ("ah-dod-b-5", 960),
        ("ah-dod-25-45", 1654),
        ("ah-dod-b-25-45", 1152),
        ("ah-dod-tri-25-45-65", 1972),
        ("ah-dod-b-tri-20-30-45", 770),
    ];
    let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    // PERF (test-only): the six probes are independent engine runs over ONE
    // shared registry build (the serial sweep built the registry once per
    // test thread anyway; the probes themselves are pure) — scoped-pool
    // fan-out; every pin assert stays inside its worker.
    let registry = tess_tilings::registry();
    par_map(&expected, |&(id, want)| {
        let res = {
            let tiling = registry.get(id).unwrap();
            tiling.generate(
                &ParamSet::default_for(tiling.params()),
                &Query { region },
            )
        };
        assert!(res.message.is_none(), "{id}: generate refused: {:?}", res.message);
        let wv = walls(&res.tiles, 60.0);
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
        // Parse the measured odd-degree count out of the refusal and
        // pin it: the honest verdict, digit for digit.
        let tokens: Vec<&str> = msg.split_whitespace().collect();
        let at = tokens
            .iter()
            .position(|t| *t == "odd-degree")
            .unwrap_or_else(|| panic!("{id}@60: no odd-degree token: {msg}"));
        let got: u32 = tokens[at - 1]
            .parse()
            .unwrap_or_else(|e| panic!("{id}@60: odd count parse: {e}"));
        assert_eq!(got, want, "{id}@60: odd-degree count drifted from the measured pin");
    });
}

// ---------------------------------------------------------------------------
// (f) Determinism — byte-identical renders; byte/FNV pinned.
// ---------------------------------------------------------------------------

const NAMES: [(&str, &str); 6] = [
    // Wave-2 (2026-12-15): ah-dod-5 was CONVERTED to a parametric
    // carrier (id unchanged, θ editable over the measured interior-gate
    // closing range, default 5°) — the registry name carries the
    // parametric suffix; the other five ids/names are untouched.
    (
        "ah-dod-5",
        "Interior-gated Hankin θ-field on the truncated-hexagonal dodecagon grid (parametric θ, default 5°)",
    ),
    (
        "ah-dod-b-5",
        "Interior-gated Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (5)",
    ),
    (
        "ah-dod-25-45",
        "Parity two-class Hankin θ-field on the truncated-hexagonal dodecagon grid",
    ),
    (
        "ah-dod-b-25-45",
        "Parity two-class Hankin θ-field on the great-rhombitrihexagonal dodecagon grid",
    ),
    (
        "ah-dod-tri-25-45-65",
        "Tricolor three-class Hankin θ-field on the truncated-hexagonal dodecagon grid",
    ),
    (
        "ah-dod-b-tri-20-30-45",
        "Tricolor three-class Hankin θ-field on the great-rhombitrihexagonal dodecagon grid",
    ),
];

// Registration order: ah-dod-5, ah-dod-b-5, ah-dod-25-45, ah-dod-b-25-45,
// ah-dod-tri-25-45-65, ah-dod-b-tri-20-30-45.
const EXPECTED_SVG_BYTES: [usize; 6] = [105265, 95319, 141122, 114887, 165961, 93556];
const EXPECTED_FNV: [u64; 6] = [
    0x0047b611f060d54a,
    0x85c03ea31172a4c7,
    0x8cd85b63e65e5302,
    0xdc61de770899651a,
    0xfd3240d3b300c1f8,
    0xb6025c64b8d0d1b9,
];

#[test]
fn determinism_byte_and_fnv_pins() {
    // PERF (test-only): each card's two renders stay a two-run pair INSIDE
    // one worker — the pair shares that worker's registry cache exactly
    // like the serial sweep's two same-thread renders did, while each card
    // still gets a FULL independent second `generate` + SVG run. The six
    // cards fan out on the scoped pool; the byte/FNV pins stay per card in
    // registration order, byte-identical to the serial sweep.
    let jobs: Vec<(usize, &'static str)> =
        NAMES.iter().enumerate().map(|(i, (id, _))| (i, *id)).collect();
    par_map(&jobs, |&(i, id)| {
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
    });
}

// ---------------------------------------------------------------------------
// (g) Registry registration pins.
// ---------------------------------------------------------------------------

#[test]
fn cards_registered_with_exact_names() {
    with_reg(|registry| {
        for (id, name) in NAMES {
            let t = registry.get(id).unwrap_or_else(|| panic!("{id} not registered"));
            assert_eq!(t.name(), name, "{id}: registry name drifted");
        }
    });
}

// ---------------------------------------------------------------------------
// (h) Distinctness — 480×480 raster, paint::PALETTE RGB, per-pixel
// channel difference > 10 counts. Measured values recorded beside every
// floor. Cross-batch vs the sibling registers ah-dod-16/45/72/b-16/b-45:
// follow-up item (since wave-2 those registers ride the two θe carriers
// `ah-dod-45` / `ah-dod-b-45` at their former θ values).
// ---------------------------------------------------------------------------

/// (a, b, floor, MEASURED 2026-12-05) — floor = measured truncated to
/// two decimals, so every floor sits at or below the measurement. The
/// `ah-oct-k80` rows (6) were dropped 2026-12-06 when the register
/// merged into the parametric `ah-oct-k70` card; the `ah-oct-k70` rows
/// stand unchanged (the merged card's default θK = 70° renders the
/// landed register's exact geometry).
const DISTINCT_PAIRS: [(&str, &str, f64, f64); 39] = [
    ("ah-dod-25-45", "ah-dod-b-25-45", 0.92, 0.9222),
    ("ah-dod-25-45", "ah-dod-b-tri-20-30-45", 0.91, 0.9190),
    ("ah-dod-25-45", "ah-dod-tri-25-45-65", 0.72, 0.7234),
    ("ah-dod-25-45", "ah-oct-k70", 0.91, 0.9161),
    ("ah-dod-25-45", "dodecagon-hexagram-honeycomb", 0.88, 0.8863),
    ("ah-dod-25-45", "hankin-3-12-12", 0.72, 0.7290),
    ("ah-dod-25-45", "hankin-4-6-12", 0.82, 0.8295),
    ("ah-dod-5", "ah-dod-25-45", 0.90, 0.9096),
    ("ah-dod-5", "ah-dod-b-25-45", 0.94, 0.9487),
    ("ah-dod-5", "ah-dod-b-5", 0.84, 0.8435),
    ("ah-dod-5", "ah-dod-b-tri-20-30-45", 0.84, 0.8479),
    ("ah-dod-5", "ah-dod-tri-25-45-65", 0.96, 0.9607),
    ("ah-dod-5", "ah-oct-k70", 0.57, 0.5751),
    ("ah-dod-5", "dodecagon-hexagram-honeycomb", 0.75, 0.7535),
    ("ah-dod-5", "hankin-3-12-12", 0.84, 0.8493),
    ("ah-dod-5", "hankin-4-6-12", 0.86, 0.8634),
    ("ah-dod-b-25-45", "ah-dod-b-tri-20-30-45", 0.89, 0.8911),
    ("ah-dod-b-25-45", "ah-dod-tri-25-45-65", 0.91, 0.9117),
    ("ah-dod-b-25-45", "ah-oct-k70", 0.93, 0.9349),
    ("ah-dod-b-25-45", "dodecagon-hexagram-honeycomb", 0.93, 0.9361),
    ("ah-dod-b-25-45", "hankin-3-12-12", 0.94, 0.9473),
    ("ah-dod-b-25-45", "hankin-4-6-12", 0.92, 0.9278),
    ("ah-dod-b-5", "ah-dod-25-45", 0.92, 0.9232),
    ("ah-dod-b-5", "ah-dod-b-25-45", 0.88, 0.8878),
    ("ah-dod-b-5", "ah-dod-b-tri-20-30-45", 0.90, 0.9060),
    ("ah-dod-b-5", "ah-dod-tri-25-45-65", 0.92, 0.9221),
    ("ah-dod-b-5", "ah-oct-k70", 0.72, 0.7244),
    ("ah-dod-b-5", "dodecagon-hexagram-honeycomb", 0.74, 0.7486),
    ("ah-dod-b-5", "hankin-3-12-12", 0.95, 0.9545),
    ("ah-dod-b-5", "hankin-4-6-12", 0.92, 0.9254),
    ("ah-dod-b-tri-20-30-45", "ah-oct-k70", 0.86, 0.8656),
    ("ah-dod-b-tri-20-30-45", "dodecagon-hexagram-honeycomb", 0.86, 0.8614),
    ("ah-dod-b-tri-20-30-45", "hankin-3-12-12", 0.85, 0.8581),
    ("ah-dod-b-tri-20-30-45", "hankin-4-6-12", 0.82, 0.8206),
    ("ah-dod-tri-25-45-65", "ah-dod-b-tri-20-30-45", 0.93, 0.9307),
    ("ah-dod-tri-25-45-65", "ah-oct-k70", 0.91, 0.9100),
    ("ah-dod-tri-25-45-65", "dodecagon-hexagram-honeycomb", 0.91, 0.9113),
    ("ah-dod-tri-25-45-65", "hankin-3-12-12", 0.92, 0.9282),
    ("ah-dod-tri-25-45-65", "hankin-4-6-12", 0.88, 0.8872),
];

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
    // PERF (test-only): the original sweep built the registry once per test
    // thread (thread_local cache) and rasterized the ten unique ids SERIALLY
    // through `registry_tiles`. The build happens once here on the main
    // thread (Send+Sync — the browse.rs precedent); the ten rasters are
    // deterministic pure functions of their route, so they fan out on the
    // scoped pool over the ONE shared registry build. The pair loop below
    // runs unchanged on the main thread over byte-identical rasters; the
    // build COUNT per id is identical to the serial sweep.
    let registry = tess_tilings::registry();
    let mut unique: Vec<&str> = Vec::new();
    for (a, b, _, _) in DISTINCT_PAIRS {
        for id in [a, b] {
            if !unique.contains(&id) {
                unique.push(id);
            }
        }
    }
    let rasters: Vec<Vec<u32>> = par_map(&unique, |id| {
        let tiling = registry.get(id).expect("card registered");
        raster_rgb(&tiles_of(tiling), &r)
    });
    let mut raster_map: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for (id, raster) in unique.iter().zip(rasters) {
        raster_map.insert(id, raster);
    }
    let rasters = &raster_map;
    for (a, b, floor, measured) in DISTINCT_PAIRS {
        let got = diff_fraction(&rasters[a], &rasters[b]);
        assert!(
            got >= floor,
            "{a} vs {b}: raster difference {got:.4} below the pinned floor {floor:.2} \
             (measured {measured:.4})"
        );
        // Floors are honest: at or below the measurement.
        assert!(floor <= measured + 1e-12, "{a} vs {b}: floor above measurement");
    }
}

// ---------------------------------------------------------------------------
// (i) Coloring witnesses — exact integer arithmetic.
// ---------------------------------------------------------------------------

fn mod3(x: i64) -> i64 {
    ((x % 3) + 3) % 3
}

#[test]
fn coloring_witnesses_are_exact() {
    // The six dodecagon edge-steps in (m, n) coordinates.
    const STEPS: [(i64, i64); 6] =
        [(1, 0), (0, 1), (1, -1), (-1, 0), (0, -1), (-1, 1)];

    // TRICOLOR: c(m, n) = (m + 2n) mod 3 is PROPER on the (A) contact
    // graph — every edge-step shifts c by a NONZERO residue.
    for (dm, dn) in STEPS {
        let d = mod3(dm + 2 * dn);
        assert_ne!(d, 0, "tricolor step ({dm}, {dn}) preserves the class — improper");
    }
    // The tricolor supercell basis is EXACTLY the kernel lattice: both
    // generators shift c by 0, and their integer determinant is the
    // index 3.
    assert_eq!(mod3(3 + 2 * 0), 0);
    assert_eq!(mod3(1 + 2 * 1), 0);
    assert_eq!((3i64 * 1 - 0 * 1).abs(), 3);
    // The three class-representative templates carry classes 0, 1, 2:
    // (0,0), (1,0), (0,1) — matching tricolor_templates' bit-exact
    // translations by 0, a₁, a₂.
    assert_eq!([mod3(0), mod3(1), mod3(2)], [0, 1, 2]);
    for a in [resc::LAT_A, resc::LAT_B] {
        let t = resc::tricolor_templates(a);
        assert_eq!(t.len(), 3);
        for i in 0..12 {
            assert!(vec_bits_eq(t[1][i], Vec2::new(resc::TILE_DOD[i].x + a[0].x, resc::TILE_DOD[i].y + a[0].y)));
            assert!(vec_bits_eq(t[2][i], Vec2::new(resc::TILE_DOD[i].x + a[1].x, resc::TILE_DOD[i].y + a[1].y)));
        }
    }

    // PARITY: p(m, n) = (m + n) mod 2 — the supercell ⟨2a₁, a₂−a₁⟩ is
    // EXACTLY its kernel (both generators have even m+n; determinant 2),
    // and the templates (0,0), (1,0) carry the classes 0, 1.
    assert_eq!((2 + 0) % 2, 0);
    assert_eq!(((-1) + 1) % 2, 0);
    assert_eq!((2i64 * 1 - 0 * (-1)).abs(), 2);
    for a in [resc::LAT_A, resc::LAT_B] {
        let t = resc::parity_templates(a);
        assert_eq!(t.len(), 2);
        for i in 0..12 {
            assert!(vec_bits_eq(t[1][i], Vec2::new(resc::TILE_DOD[i].x + a[0].x, resc::TILE_DOD[i].y + a[0].y)));
        }
    }
    // THE HONEST NEGATIVE: parity is an IMPROPER split of the (A)
    // contact graph — the triangle of dodecagons (0,0), (1,0), (0,1) is
    // pairwise edge-adjacent ((1,0)−(0,1) = (1,−1) is an edge-step) and
    // (1,0), (0,1) share the parity class 1. No 2-coloring resolves the
    // triangles; the register never claims otherwise.
    let p = |m: i64, n: i64| (m + n).abs() % 2;
    assert_eq!(p(0, 0), 0);
    assert_eq!(p(1, 0), 1);
    assert_eq!(p(0, 1), 1); // same class, adjacent edge — improper.
    assert!(STEPS.contains(&(1 - 0, 0 - 1))); // (1,0) ~ (0,1) are edge-neighbours.
}
