//! AH-7 kit test — the "accuracy" / honesty gate for the three registered
//! checkerboard cards (`ah-check-30-60`, `ah-check-45-60`, `ah-check-20-80`)
//! (Hankin theta-field tricolor two-tone checkerboard, 6³, the (m+2n) mod 3
//! tricoloring with class 0 → θa islands, classes 1,2 → θb, δ = 0).
//!
//! What this pins (all gates are live; none is optional). The presentation is
//! the RAY-ONLY one (substrate suppression, user directive 2026-12-02): the
//! emitted cells are the merged faces of the global ray arrangement, seeded
//! by congruence cluster.
//!
//! - **(a) Table exactness.** The exact supercell table is re-derived: the
//!   three in-cell coset representatives, the lattice determinant
//!   (|det| = 9√3/2), the per-class tile centroids/areas, and the supercell
//!   area sum (3 hexagons). A drift here is a named refusal.
//! - **(b) Per-class scaffold completeness + merged partition exactness.**
//!   `cells_for_angles` is re-run per card; each of the three returned
//!   [`HankinReport`]s must report `complete == true` with per-class Σ face
//!   areas within 1e-9 of the hexagon area 3√3/2. The **merged** ray-face
//!   cell list then carries the render contract: Σ orbit-representative
//!   areas = |det| (the orbits fill the supercell exactly once) AND
//!   torus edge parity — every edge, modulo the supercell lattice, is
//!   shared by exactly two cells (a closed quotient — the pattern's edges
//!   come in pairs on the torus, so the pattern covers the plane exactly
//!   once). A failure is a named refusal, never a silent pass.
//! - **(c) Checkerboard censuses per card.** Programmatic over a ±3 patch of
//!   (m,n) centers (integer arithmetic, no floats): every class-1/2 center's
//!   6-neighbor ring STRICTLY alternates θa/θb (three θa neighbors, three θb
//!   neighbors at 120° spacing), every class-0 center is a θa island (zero
//!   class-0 neighbors, uniformly θb ring), θa density ≈ 1/3, and same-θ
//!   adjacencies exist only between classes 1 and 2 (zero same-class or
//!   island-involving same-θ adjacencies). Structural facts + the merged
//!   cell census (faces per card, min area/angle, core-face vertex counts)
//!   are recorded.
//! - **(d) Determinism.** Two renders through the exact CLI plain-export
//!   route (`main.rs`
//!   `render_svg_with_walls_orbits_aperiodic_marks_insets`, region 480×480 @
//!   scale 1.0) are byte-identical, and the byte length and FNV-1a-64 (the
//!   pane's digest convention) are pinned.
//! - **(e) Distinctness matrix.** Biggest-pairwise-difference of the 480×480
//!   engine rasters: the 3 checkerboard cards mutually (3 pairs), vs the
//!   `ah-col-*` column cards (ah-col-20-80, ah-col-35-60, ah-col-45-60,
//!   ah-col-30-60), vs the `ah-3col-*` tricolor cards (ah-3col-30-45-60,
//!   ah-3col-45-60-67p5), and vs the uniform baselines (θK = 30°/45°/60°/80°).
//!   A floor fraction of any-channel |diff|>10 pixels proves the two-tone
//!   stitch and the uniform/column/tricolor substrates are visibly distinct.

use tess_core::Tiling;
use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};
use tess_tilings::families::islamic::hankin_hex_field_ah7::{
    cells_for_angles, uniform_baseline, SQ3, THETA_K_20_80, THETA_K_30_60, THETA_K_45_60, LATTICE,
};

const CARRIER_IDS: [&str; 3] = ["ah-check-30-60", "ah-check-45-60", "ah-check-20-80"];
const THETA_K_OF_CARD: [(&str, [f64; 2]); 3] = [
    ("ah-check-30-60", THETA_K_30_60),
    ("ah-check-45-60", THETA_K_45_60),
    ("ah-check-20-80", THETA_K_20_80),
];

// The pinned actuals from the ray-only measurement pass (re-banked
// 2026-12-03 after the M290 ray-only rewire; the REPORT records the
// actuals — bytes/FNV re-pinned only if the engine legitimately moves).
const EXPECTED_SVG_BYTES: [usize; 3] = [0x211ac, 0x26a93, 0x26a93];
const EXPECTED_FNV: [u64; 3] = [
    0x5171c68470bdb8ce,
    0x3e45d90944ce2b7e,
    0xc5edfd7ffddb63ee,
];

// ---------------------------------------------------------------------------
// The 480×480 export region: 20×20 world units centered on the origin.
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

fn params_default(id: &str) -> ParamSet {
    let registry = tess_tilings::registry();
    let tiling = registry.get(id).expect("checkerboard card registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params
}

fn tiles_480(id: &str) -> tess_core::TilingResult {
    let registry = tess_tilings::registry();
    let tiling = registry.get(id).expect("checkerboard card registered");
    let params = params_default(id);
    let r = region_480();
    let res = tiling.generate(&params, &Query { region: r });
    assert!(
        res.message.is_none(),
        "{id} generation refused: {:?}",
        res.message
    );
    res
}

/// The pane's render through the EXACT CLI plain-export route.
fn bare_render(id: &str) -> String {
    let res = tiles_480(id);
    let r = region_480();
    tess_core::svg::render_svg_with_walls_orbits_aperiodic_marks_insets(
        &res.tiles,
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
// Geometry helpers (measured, never asserted-within-a-binary of each other)
// ---------------------------------------------------------------------------

fn poly_area(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() * 0.5
}

/// Minimum interior (apex) angle over the polygon's vertices, degrees.
fn min_interior_angle(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut m: f64 = 1e9;
    for i in 0..n {
        let a = pts[(i + n - 1) % n];
        let b = pts[i];
        let c = pts[(i + 1) % n];
        let u = a - b;
        let v = c - b;
        let l = u.length() * v.length();
        if l == 0.0 {
            continue;
        }
        let ang = (u.dot(v).clamp(-l, l) / l).acos().to_degrees();
        m = m.min(ang);
    }
    m
}

/// Quantize a real to the 1e-6 grid.
fn q6(v: f64) -> i64 {
    (v * 1e6).round() as i64
}

/// Fractional part on the 1e-6 grid with wrap.
fn fr6(v: f64) -> i64 {
    (((v.fract() + 1.0) % 1.0) * 1e6).round() as i64 % 1_000_000
}

/// Lattice coordinates w.r.t. the supercell basis [(3,0),(1.5,3√3/2)]
/// (p = u.x·l1 + u.y·l2, det = 9√3/2).
fn lat_u(p: Vec2) -> (f64, f64) {
    let det = 9.0 * SQ3 / 2.0;
    let l2 = Vec2::new(1.5, 3.0 * SQ3 / 2.0);
    let cross_p_l2 = p.x * l2.y - p.y * l2.x;
    let cross_l1_p = LATTICE[0].x * p.y - LATTICE[0].y * p.x; // (3,0) × p
    (cross_p_l2 / det, cross_l1_p / det)
}

// ---------------------------------------------------------------------------
// (a) Table exactness — the exact supercell table.
// ---------------------------------------------------------------------------

#[test]
fn table_exactness() {
    // The three in-cell coset representatives (centers of the three
    // hexagons the supercell covers): class 0 at (0,0), class 1 at
    // (3/2, √3/2), class 2 at (3.0, √3).
    let reps = [
        Vec2::new(0.0, 0.0),
        Vec2::new(1.5, SQ3 / 2.0),
        Vec2::new(3.0, SQ3),
    ];
    // The lattice determinant |det| = 3 × 3√3/2 = 9√3/2.
    let det = (LATTICE[0].x * LATTICE[1].y - LATTICE[0].y * LATTICE[1].x).abs();
    assert!(
        (det - 9.0 * SQ3 / 2.0).abs() < 1e-15,
        "lattice |det| {det:.15} ≠ 9√3/2 ({:.15})",
        9.0 * SQ3 / 2.0
    );
    // Each class covers exactly one hexagon: its tile must carry 3√3/2 of
    // area, and its vertex centroid must equal the coset representative.
    for (class, rep) in reps.iter().enumerate() {
        // Independently re-derive the flat-top unit hexagon (vertices at
        // k·60°, CCW) at the coset position — the module bakes the same
        // in-cell offset into TILE_0_SHIFTED_*.
        let tile: Vec<Vec2> = (0..6)
            .map(|k| {
                let a = k as f64 * 60.0f64.to_radians();
                Vec2::new(rep.x + a.cos(), rep.y + a.sin())
            })
            .collect();
        let cx = tile.iter().map(|p| p.x).sum::<f64>() / tile.len() as f64;
        let cy = tile.iter().map(|p| p.y).sum::<f64>() / tile.len() as f64;
        let area = poly_area(&tile);
        assert!(
            (cx - rep.x).abs() < 1e-12 && (cy - rep.y).abs() < 1e-12,
            "class {class}: tile centroid ({cx:.10}, {cy:.10}) ≠ coset rep ({:.10}, {:.10})",
            rep.x, rep.y
        );
        assert!(
            (area - 3.0 * SQ3 / 2.0).abs() < 1e-12,
            "class {class}: tile area {area:.15} ≠ 3√3/2 ({:.15})",
            3.0 * SQ3 / 2.0
        );
    }
    // Supercell total = det = 3 hexagons.
    let total = reps.len() as f64 * (3.0 * SQ3 / 2.0);
    assert!(
        (total - det).abs() < 1e-15,
        "supercell area sum {total:.15} ≠ |det| {det:.15}"
    );
}

// ---------------------------------------------------------------------------
// (b) Per-class scaffold completeness + merged partition exactness.
// ---------------------------------------------------------------------------

#[test]
fn per_class_completeness_and_merged_partition() {
    for (id, angles) in &THETA_K_OF_CARD {
        let (cells, reports) = cells_for_angles(*angles);
        assert_eq!(reports.len(), 3, "{id}: expected 3 per-class reports");
        for (class, report) in reports.iter().enumerate() {
            let theta_k = if class == 0 { angles[0] } else { angles[1] };
            assert!(
                report.complete,
                "{id} class {class} (θK={theta_k}°): engine reported incomplete pairing — refusing (named class, named θK)"
            );
            for tile in report.per_tile.iter() {
                let diff = (tile.area_sum - tile.tile_area).abs();
                assert!(
                    diff < 1e-9,
                    "{id} class {class} (θK={theta_k}°): scaffold face partition inexact — Σ faces − tile area = {diff:.2e}"
                );
                assert!(
                    (tile.tile_area - 3.0 * SQ3 / 2.0).abs() < 1e-9,
                    "{id} class {class} (θK={theta_k}°): tile area {:.15} ≠ 3√3/2",
                    tile.tile_area
                );
                eprintln!(
                    "{id} class {class} (θK={theta_k}°): scaffold complete, {} rays, {} pairs, {} faces",
                    tile.rays, tile.pairs, tile.faces
                );
            }
        }
        // Merged ray-face partition, witness 1: the orbit representatives
        // fill the supercell exactly once.
        let total: f64 = cells.iter().map(|c| poly_area(&c.poly.pts)).sum();
        assert!(
            (total - 9.0 * SQ3 / 2.0).abs() < 1e-9,
            "{id}: merged orbit areas {total:.12} ≠ 9√3/2 ({:.12})",
            9.0 * SQ3 / 2.0
        );
        // Witness 2: torus edge parity. Canonicalize every cell edge by
        // (lattice delta, fractional anchor) — translation-invariant keys —
        // and require each class to appear exactly twice (both sides).
        let mut edges: std::collections::BTreeMap<(i64, i64, i64, i64), usize> =
            std::collections::BTreeMap::new();
        for c in &cells {
            let pts = &c.poly.pts;
            for i in 0..pts.len() {
                let (a, b) = (lat_u(pts[i]), lat_u(pts[(i + 1) % pts.len()]));
                let (a, b) = if (fr6(a.0), fr6(a.1)) <= (fr6(b.0), fr6(b.1)) {
                    (a, b)
                } else {
                    (b, a)
                };
                let key = (q6(b.0 - a.0), q6(b.1 - a.1), fr6(a.0), fr6(a.1));
                *edges.entry(key).or_default() += 1;
            }
        }
        let bad: Vec<_> = edges.iter().filter(|(_, n)| **n != 2).collect();
        assert!(
            bad.is_empty(),
            "{id}: torus edge parity broken — {} of {} edge classes not shared by exactly 2 cells: {:?}",
            bad.len(),
            edges.len(),
            bad.iter().take(4).collect::<Vec<_>>()
        );
        eprintln!(
            "{id}: merged partition — {} orbit faces, Σ area = {total:.12}, {} edge classes all paired exactly twice",
            cells.len(),
            edges.len()
        );
    }
}

// ---------------------------------------------------------------------------
// (c) Checkerboard censuses per card — programmatic, integer arithmetic
// over a ±3 patch of (m,n) centers (no float classification).
// ---------------------------------------------------------------------------

fn classify(m: i32, n: i32) -> u8 {
    (m + 2 * n).rem_euclid(3) as u8
}

#[test]
fn checkerboard_censuses_per_card() {
    const PATCH: i32 = 3;
    // The six neighbor offsets in geometric order (clockwise from 30°):
    // (1,0)@30°, (0,1)@90°, (-1,1)@150°, (-1,0)@210°, (0,-1)@270°, (1,-1)@330°.
    let neighbors = [(1i32, 0i32), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

    for (id, angles) in &THETA_K_OF_CARD {
        let mut class_counts = [0usize; 3];
        let mut ring_alternation_ok = 0usize;
        let mut ring_island_ok = 0usize;
        let mut same_theta_12 = 0usize; // class 1↔2 same-θ edge-endpoints
        let mut same_theta_island = 0usize; // same-θ edge involving class 0
        let mut same_class_adj = 0usize;
        for m in -PATCH..=PATCH {
            for n in -PATCH..=PATCH {
                let me = classify(m, n);
                class_counts[me as usize] += 1;
                let neigh_class: Vec<u8> = neighbors
                    .iter()
                    .map(|&(dm, dn)| classify(m + dm, n + dn))
                    .collect();
                if me == 0 {
                    // Is a θa island: never adjacent to another class-0
                    // hexagon, ring uniformly θb.
                    assert!(
                        neigh_class.iter().all(|&c| c != 0),
                        "{id}: class 0 center ({m},{n}) has a class-0 neighbor — island broken: {neigh_class:?}"
                    );
                    ring_island_ok += 1;
                } else {
                    // Class-1/2 center: the ring must STRICTLY alternate
                    // θa/θb (three θa neighbors, three θb neighbors).
                    let thetas: Vec<&'static str> = neigh_class
                        .iter()
                        .map(|&c| if c == 0 { "a" } else { "b" })
                        .collect();
                    let alternating = thetas.windows(2).all(|w| w[0] != w[1])
                        && thetas[0] != thetas[5];
                    assert!(
                        alternating,
                        "{id}: class {me} center ({m},{n}): ring not strictly alternating θa/θb — classes {neigh_class:?}, thetas {thetas:?}"
                    );
                    ring_alternation_ok += 1;
                }
                // Same-θ adjacencies: edge (center, neighbor) with equal θ.
                // θa iff class 0, else θb — so only class-1↔class-2 edges
                // are same-θ.
                let me_theta = if me == 0 { "a" } else { "b" };
                for &(dm, dn) in &neighbors {
                    let nc = classify(m + dm, n + dn);
                    let nc_theta = if nc == 0 { "a" } else { "b" };
                    if me_theta == nc_theta {
                        if me == 0 || nc == 0 {
                            same_theta_island += 1; // must never happen
                        } else {
                            same_theta_12 += 1;
                        }
                    }
                    if me == nc {
                        same_class_adj += 1; // must never happen
                    }
                }
            }
        }
        // Structural census: 17 class-0 islands, 32 class-1/2 centers,
        // zero same-class adjacencies, zero island-involving same-θ.
        assert_eq!(same_class_adj, 0, "{id}: same-class adjacencies exist — coloring is not proper");
        assert_eq!(same_theta_island, 0, "{id}: same-θ adjacency involving class 0 (island broken)");
        assert_eq!(ring_island_ok, 17, "{id}: expected 17 class-0 islands in the ±3 patch");
        assert_eq!(ring_alternation_ok, 32, "{id}: expected 32 class-1/2 centers (all ring-alternating)");
        assert_eq!(class_counts, [17usize, 16usize, 16usize], "{id}: patch class counts drifted — {:?}", class_counts);
        let total = class_counts.iter().sum::<usize>();
        let theta_a_density = class_counts[0] as f64 / total as f64;
        assert!(
            (theta_a_density - 1.0 / 3.0).abs() < 0.03,
            "{id}: θa density {theta_a_density:.4} ≠ 1/3"
        );
        eprintln!(
            "{id}: patch (7×7) — class counts [θa={} θb={} θb={}], θa density {theta_a_density:.4}, ring-alternation ok {ring_alternation_ok}, class-0 islands ok {ring_island_ok}, same-θ 1↔2 adjacency endpoints {same_theta_12}",
            class_counts[0], class_counts[1], class_counts[2]
        );
        // Merged-face census (the engine's actual output): record the
        // merged face count, minimum face area/angle, and core face
        // vertex counts — recorded in REPORT.md.
        let (cells, _reports) = cells_for_angles(*angles);
        let min_area = cells.iter().map(|c| poly_area(&c.poly.pts)).fold(1e9, f64::min);
        let min_angle = cells.iter().map(|c| min_interior_angle(&c.poly.pts)).fold(1e9, f64::min);
        let core_vertices: Vec<usize> = cells.iter().map(|c| c.poly.pts.len()).collect();
        let mut areas: Vec<f64> = cells.iter().map(|c| poly_area(&c.poly.pts)).collect();
        areas.sort_by(|a, b| b.partial_cmp(a).unwrap());
        eprintln!(
            "{id}: merged census — {} faces, min area={min_area:.10}, min interior={min_angle:.3}°, vertex counts [{}], orbit areas [{}]",
            cells.len(),
            core_vertices.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(","),
            areas.iter().map(|a| format!("{a:.6}")).collect::<Vec<_>>().join(",")
        );
    }
}

// ---------------------------------------------------------------------------
// (d) Determinism — double render byte-identical; byte/FNV/size pinned (the
// pane's digest convention). Re-measured after the M290 ray-only rewrite.
// ---------------------------------------------------------------------------

#[test]
fn determinism_byte_and_fnv_pins() {
    for (i, id) in CARRIER_IDS.iter().enumerate() {
        let svg_a = bare_render(id);
        let svg_b = bare_render(id);
        assert_eq!(svg_a.len(), svg_b.len(), "{id}: two renders have different byte lengths");
        assert!(
            svg_a == svg_b,
            "{id}: two renders diverge ({:#x} vs {:#x})",
            fnv1a64(svg_a.as_bytes()),
            fnv1a64(svg_b.as_bytes())
        );
        assert_eq!(
            svg_a.len(),
            EXPECTED_SVG_BYTES[i],
            "{id}: rendered byte length {:#x} ≠ pinned {:#x}",
            svg_a.len(),
            EXPECTED_SVG_BYTES[i]
        );
        assert_eq!(
            fnv1a64(svg_a.as_bytes()),
            EXPECTED_FNV[i],
            "{id}: FNV-1a-64 0x{:016x} ≠ pinned 0x{:016x}",
            fnv1a64(svg_a.as_bytes()),
            EXPECTED_FNV[i]
        );
        eprintln!(
            "{id}: RENDER BYTES {:#x} FNV-1a-64 0x{:016x} (pinned)",
            svg_a.len(),
            fnv1a64(svg_a.as_bytes())
        );
    }
}

// ---------------------------------------------------------------------------
// (e) Distinctness matrix — 3 cards mutual + vs ah-col-* / ah-3col-* +
// vs uniform baselines.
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

fn baseline_tiles(theta_k: f64) -> Vec<Tile> {
    let baseline = uniform_baseline(theta_k);
    let mut params = ParamSet::default_for(baseline.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    let r = region_480();
    let res = baseline.generate(&params, &Query { region: r });
    assert!(
        res.message.is_none(),
        "uniform baseline (θK={theta_k}°) generation refused: {:?}",
        res.message
    );
    res.tiles
}

fn raster_of_registry(id: &str) -> Vec<u32> {
    let res = tiles_480(id);
    let r = region_480();
    raster_rgb(&res.tiles, &r)
}

#[test]
fn distinctness_matrix() {
    let r = region_480();
    let card_rasters: Vec<(&str, Vec<u32>)> = CARRIER_IDS
        .iter()
        .map(|id| (*id, raster_of_registry(id)))
        .collect();

    // (i) Mutual among the 3 cards — 3 pairs.
    let mut mutual_min = 1.0f64;
    for i in 0..card_rasters.len() {
        for j in (i + 1)..card_rasters.len() {
            let frac = diff_fraction(&card_rasters[i].1, &card_rasters[j].1);
            mutual_min = mutual_min.min(frac);
            eprintln!(
                "mutual {} vs {}: {frac:.4} ({:.0} px)",
                card_rasters[i].0, card_rasters[j].0, frac * 480.0 * 480.0
            );
        }
    }
    assert!(mutual_min > 0.25, "mutual min {mutual_min:.4} below 0.25 floor");

    // (ii) vs ah-col-* (column coloring) and ah-3col-* (tricolor sweep).
    let mut col_min = 1.0f64;
    let mut col_min_cmp = "";
    let mut sweep_min = 1.0f64;
    let mut sweep_min_cmp = "";
    let comparators = [
        "ah-col-20-80", "ah-col-35-60", "ah-col-45-60", "ah-col-30-60",
        "ah-3col-30-45-60", "ah-3col-45-60-67p5",
    ];
    for id in CARRIER_IDS {
        let card = raster_of_registry(id);
        for cmp in comparators {
            let cr = raster_of_registry(cmp);
            let frac = diff_fraction(&card, &cr);
            eprintln!("{id} vs {cmp}: {frac:.4} ({:.0} px)", frac * 480.0 * 480.0);
            if cmp.starts_with("ah-col-") {
                if frac < col_min { col_min = frac; col_min_cmp = cmp; }
                assert!(frac > 0.45, "{id} vs {cmp}: {frac:.4} below 0.45 floor");
            } else {
                if frac < sweep_min { sweep_min = frac; sweep_min_cmp = cmp; }
                assert!(frac > 0.15, "{id} vs {cmp}: {frac:.4} below 0.15 floor");
            }
        }
    }
    eprintln!("col-pair min {col_min:.4} ({col_min_cmp}); sweep-pair min {sweep_min:.4} ({sweep_min_cmp})");

    // (iii) vs uniform baselines (both classes at the same angle).
    let mut uni_min = 1.0f64;
    let mut uni_min_cmp = "";
    for theta_k in [30.0, 45.0, 60.0, 80.0] {
        let baseline = raster_rgb(&baseline_tiles(theta_k), &r);
        for id in CARRIER_IDS {
            let card = raster_of_registry(id);
            let frac = diff_fraction(&card, &baseline);
            eprintln!("{id} vs uniform {theta_k}° baseline: {frac:.4} ({:.0} px)", frac * 480.0 * 480.0);
            if frac < uni_min { uni_min = frac; uni_min_cmp = "uniform"; }
            assert!(
                frac > 0.15,
                "{id} not distinct enough from uniform {theta_k}° baseline: {:.4} of pixels differ (floor 0.15)",
                frac
            );
        }
    }
    eprintln!("uniform-pair min {uni_min:.4} ({uni_min_cmp})");
}
