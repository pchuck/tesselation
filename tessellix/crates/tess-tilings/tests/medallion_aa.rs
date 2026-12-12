//! Kepler's Aa (diss. §3.10.2) — the figure-only five-overlap rosette
//! motif layer on the Penrose carrier.
//!
//! This battery pins the wiring shape (the `aa` row is the only Aa
//! row; carriers = penrose), the off-state byte identity (the `aa`
//! row never fires without `--motif aa`), the named refusals, the raw
//! emitter census (110 walls = 5×4 rhomb + 10 guides + 5 star chords +
//! 5×5 ring-pentagon + 5×10 monster chords), the rosette geometry
//! (C5 set-equality under 72° about the rosette origin — by
//! construction, NOT figure-measured evidence — edge-direction
//! disjointness of adjacent placements, O-inside-all-5 overlap
//! membership, the mutual obtuse tips at radius √(ρ²+S²)), the fused
//! wall census at the classic 36°, the honest gate truth (outline
//! passes; fill / interlace / outline-interlace fail NAMED — the
//! M228 inherited shape), the SVG line census, and determinism.
//!
//! The pentacle-ring is a figure-only chord layer: the existence
//! question (diss. L1966–1968) stays OPEN — no test here claims it
//! closed.
// T-9 feature gate: consumes `medallion::weave` (islamic-gated at
// compile time) and generates the penrose (quasiperiodic) + square
// (uniform) carrier cards at runtime — the honest union of the
// families it consumes.
#![cfg(all(feature = "islamic", feature = "quasiperiodic", feature = "uniform"))]

use std::collections::BTreeSet;

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::ParamSet;
use tess_core::strapwork::{
    plan_decoration, plan_decoration_medallion, validity_stats, walls, walls_layered, Decoration,
    Wall,
};
use tess_core::svg::render_svg_with_options;
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_tilings::medallion::motif_aa;
use tess_tilings::medallion::weave;

/// cos 18° = sin 72° — the rhomb long semidiagonal ratio H = e·cos18°.
const COS18: f64 = 0.951_056_516_295_157_6;
/// sin 18° — the rhomb short semidiagonal ratio S = e·sin18°.
const SIN18: f64 = 0.309_016_994_374_947_45;
/// sin 36° — the {5/2} tip circumradius factor R = s/(2 sin36°).
const SIN36: f64 = 0.587_785_252_292_473_1;
/// φ = (1 + √5)/2.
const PHI: f64 = 1.618_033_988_749_894_9;
/// 72° in radians — the C5 step (2π/5).
const STEP: f64 = 1.256_637_061_435_917_3;
/// The obtuse-tip radius in units of e: √(ρ² + sin18°²) with
/// ρ = AA_CENTER_OFFSET = 0.0516 → 0.31329548… — the figure's 245.9 px
/// at e = 785 px (0.31325) lies inside the ±0.0026 error bar of ρ.
/// Analytic from the pinned ρ; the figure value motivates it, the
/// arithmetic confirms it.
const TIP_RADIUS: f64 = 0.313_295_488_018_142_83;

fn region_s() -> BBox {
    BBox::new(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0))
}

fn tiles_of(id: &str, r: BBox) -> Vec<Tile> {
    let reg = tess_tilings::registry();
    let t = reg.get(id).expect("carrier registered");
    let p = ParamSet::default_for(t.params());
    let res = t.generate(&p, &Query { region: r });
    assert!(res.message.is_none(), "{id}: {:?}", res.message);
    res.tiles
}

/// The uniform substrate edge, measured as in the emitter (max over
/// the 4-gon carriers' first edges).
fn substrate_edge(tiles: &[Tile]) -> f64 {
    let mut e = 0.0f64;
    for t in tiles {
        if t.poly.len() == 4 {
            let l = (t.poly.pts[1] - t.poly.pts[0]).length();
            if l > e {
                e = l;
            }
        }
    }
    e
}

fn key(p: Vec2) -> (i64, i64) {
    ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64)
}

/// Endpoint-canonical wall key on the 1e-6 grid (the engine's
/// `SegKey` idiom).
fn wkey(w: &Wall) -> ((i64, i64), (i64, i64)) {
    let (ka, kb) = (key(w.a), key(w.b));
    if ka <= kb { (ka, kb) } else { (kb, ka) }
}


/// The rosette frame as the emitter computes it: O = the bbox center
/// of all tile vertices (emission-time decision (a)) and the measured
/// substrate edge.
fn frame(tiles: &[Tile]) -> (Vec2, f64) {
    let e = substrate_edge(tiles);
    let mut min = Vec2::new(f64::INFINITY, f64::INFINITY);
    let mut max = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    for t in tiles {
        for p in &t.poly.pts {
            min = Vec2::new(min.x.min(p.x), min.y.min(p.y));
            max = Vec2::new(max.x.max(p.x), max.y.max(p.y));
        }
    }
    ((min + max) * 0.5, e)
}

// ---- table shape ------------------------------------------------------------

#[test]
fn table_shape_and_aa_row() {
    let specs = weave::medallion_layer_specs();
    assert_eq!(specs.len(), 5, "M172 + two 22e rows + the Aa row + the P1 girih row");
    assert_eq!(weave::motif_carriers("aa"), vec!["penrose"]);
    assert!(weave::motif_carriers("nope").is_empty());
    let aa = weave::motif_layer_spec("penrose", "aa").expect("Aa row");
    assert_eq!(aa.record, "22e Kepler Aa five-overlap rosette (figure-only)");
    assert_eq!(aa.absorption, "BoundaryInference");
    assert_eq!(aa.suppressed, &[], "the rosette is a figure layer");
    assert!(weave::motif_layer_spec("square", "aa").is_none(), "square is not a carrier");
    // The two 22e rows and the M172 row are untouched by the Aa row.
    assert_eq!(weave::motif_carriers("22e"), vec!["ammann-beenker", "penrose"]);
    assert_eq!(weave::medallion_layer_specs()[0].motif, None);
}

// ---- off state + named refusals ---------------------------------------------

#[test]
fn off_state_stays_on_the_plain_pipeline() {
    let reg = tess_tilings::registry();
    let r = region_s();
    for id in ["square", "penrose"] {
        let t = reg.get(id).unwrap();
        let tiles = tiles_of(id, r);
        // No motif flag: the aa row is motif-gated and never fires.
        assert!(weave::medallion_wiring(t, &tiles, &r).is_none(), "{id}: ungated wiring");
        let wv = weave::fused_weave(t, &tiles, &r, 45.0);
        assert!(wv.med.is_none(), "{id}: plain weave must not see the aa row");
        assert_eq!(wv.walls, walls(&tiles, 45.0), "{id}: off-state byte identity");
    }
}

#[test]
fn aa_refusals_are_named_by_none() {
    let reg = tess_tilings::registry();
    let r = region_s();
    let pen = reg.get("penrose").unwrap();
    let tiles = tiles_of("penrose", r);
    assert!(
        weave::fused_weave_motif(pen, &tiles, &r, 36.0, "aa").is_some(),
        "penrose carries aa"
    );
    let sq = reg.get("square").unwrap();
    let sq_tiles = tiles_of("square", r);
    assert!(
        weave::fused_weave_motif(sq, &sq_tiles, &r, 36.0, "aa").is_none(),
        "square is not an aa carrier"
    );
    assert!(
        weave::fused_weave_motif(pen, &tiles, &r, 36.0, "24x").is_none(),
        "unknown motif names are refused"
    );
}

// ---- raw emitter census (no fuse) --------------------------------------------

#[test]
fn aa_raw_census_counts_and_lengths() {
    let tiles = tiles_of("penrose", region_s());
    let (_, e) = frame(&tiles);
    let s = e * motif_aa::AA_PENTACLE_EDGE_RATIO;
    let rosette = motif_aa::aa_rosette_walls(&tiles);
    let guides = motif_aa::aa_guide_walls(&tiles);
    let pentacle = motif_aa::aa_pentacle_ring_walls(&tiles);
    let monster = motif_aa::aa_monster_walls(&tiles);
    let raw = motif_aa::aa_extra_walls(&tiles);
    assert_eq!(rosette.len(), 20, "5 rhombs × 4 edges");
    assert_eq!(guides.len(), 10, "5 full diagonals + 5 one-sided");
    assert_eq!(pentacle.len(), 30, "5 star chords + 5 pentagons × 5 edges");
    assert_eq!(monster.len(), 50, "5 placements × 10 {{10/4}} chords");
    assert_eq!(raw.len(), 110, "fixed emission order");
    // Rhomb edges: exactly e.
    for w in &rosette {
        assert!(((w.b - w.a).length() - e).abs() < 1e-12, "rhomb edge {}", (w.b - w.a).length());
    }
    // Monster chords: 2·(e/2)·sin72° = e·cos18° (apothem-e/2 decagon).
    for w in &monster {
        assert!(((w.b - w.a).length() - e * COS18).abs() < 1e-12, "monster chord {}", (w.b - w.a).length());
    }
    // Star chords: φs. Ring-pentagon edges: s.
    for w in pentacle.iter().take(5) {
        assert!(((w.b - w.a).length() - PHI * s).abs() < 1e-12, "star chord {}", (w.b - w.a).length());
    }
    for w in pentacle.iter().skip(5) {
        assert!(((w.b - w.a).length() - s).abs() < 1e-12, "ring edge {}", (w.b - w.a).length());
    }
    // Star tips at R = s/(2 sin36°) from O.
    let (o, _) = frame(&tiles);
    let r = s / (2.0 * SIN36);
    for w in pentacle.iter().take(5) {
        for p in [w.a, w.b] {
            assert!(((p - o).length() - r).abs() < 1e-12, "tip radius {}", (p - o).length());
        }
    }
}

/// C5: rotating the full 110-wall set by 72° about the rosette
/// origin permutes it (endpoint-canonical 1e-6 keys). By
/// construction — this catches axis/sign errors in the five-fold
/// replication; it is NOT figure-measured evidence (spike rec. 7).
#[test]
fn aa_c5_set_equality_under_72_rotation() {
    let tiles = tiles_of("penrose", region_s());
    let (o, _) = frame(&tiles);
    let raw = motif_aa::aa_extra_walls(&tiles);
    assert_eq!(raw.len(), 110);
    let base: BTreeSet<((i64, i64), (i64, i64))> = raw.iter().map(wkey).collect();
    let rotated: BTreeSet<((i64, i64), (i64, i64))> = raw
        .iter()
        .map(|w| {
            let a = o + (w.a - o).rotated(STEP);
            let b = o + (w.b - o).rotated(STEP);
            wkey(&Wall { a, b })
        })
        .collect();
    assert_eq!(base, rotated, "the Aa wall set is not 72°-invariant about O");
}

/// Adjacent rhomb placements have disjoint edge-direction classes
/// mod 180° (rhomb k = {72k, 36+72k}); non-adjacent pairs share
/// classes, which is why the rhomb grouping is by shared-vertex
/// connectivity, not by direction.
#[test]
fn aa_adjacent_rhomb_directions_disjoint() {
    let tiles = tiles_of("penrose", region_s());
    let rosette = motif_aa::aa_rosette_walls(&tiles);
    let classes: Vec<Vec<f64>> = rosette
        .chunks(4)
        .map(|rh| {
            rh.iter()
                .map(|w| {
                    let d = w.b - w.a;
                    let mut th = d.y.atan2(d.x) % std::f64::consts::PI;
                    if th < 0.0 {
                        th += std::f64::consts::PI;
                    }
                    th
                })
                .collect()
        })
        .collect();
    for k in 0..5 {
        let k2 = (k + 1) % 5;
        for a in &classes[k] {
            for b in &classes[k2] {
                let mut d = (a - b).abs() % std::f64::consts::PI;
                if d > std::f64::consts::PI / 2.0 {
                    d = std::f64::consts::PI - d;
                }
                assert!(
                    d > 1e-9,
                    "rhomb {k} and {k2} share an edge direction ({a:.6} vs {b:.6})"
                );
            }
        }
    }
}

/// The five-overlap core: O is strictly inside all five rhombs, and
/// each adjacent pair's mutual obtuse tips (C_k + S·v_k and
/// C_{k+1} − S·v_{k+1}) lie strictly inside the pair overlap at
/// radius √(ρ² + S²) from O.
#[test]
fn aa_overlap_membership_and_tip_radii() {
    let tiles = tiles_of("penrose", region_s());
    let (o, e) = frame(&tiles);
    let rho = motif_aa::AA_CENTER_OFFSET * e;
    let (h, s) = (e * COS18, e * SIN18);
    let axis = |k: usize| {
        let th = (18.0 + 72.0 * k as f64) * std::f64::consts::PI / 180.0;
        Vec2::new(th.cos(), th.sin())
    };
    let center = |k: usize| o + axis(k) * rho;
    // The point-in-rhomb-k LHS (≤ 1 inside).
    let in_lhs = |p: Vec2, k: usize| {
        let u = axis(k);
        let v = u.rotated(std::f64::consts::FRAC_PI_2);
        let rel = p - center(k);
        rel.dot(u).abs() / h + rel.dot(v).abs() / s
    };
    for k in 0..5 {
        assert!(in_lhs(o, k) < 1.0 - 1e-9, "O not strictly inside rhomb {k}");
    }
    let tip = (rho * rho + s * s).sqrt();
    assert!((tip - e * TIP_RADIUS).abs() < 1e-12, "tip radius {tip} vs e·{TIP_RADIUS}");
    for k in 0..5 {
        let k2 = (k + 1) % 5;
        let p1 = center(k) + axis(k).rotated(std::f64::consts::FRAC_PI_2) * s;
        let p2 = center(k2) - axis(k2).rotated(std::f64::consts::FRAC_PI_2) * s;
        assert!(in_lhs(p1, k2) < 1.0 - 1e-6, "tip P1 (k={k}) not inside rhomb {k2}");
        assert!(in_lhs(p2, k) < 1.0 - 1e-6, "tip P2 (k={k}) not inside rhomb {k}");
        for p in [p1, p2] {
            assert!(((p - o).length() - tip).abs() < 1e-12, "tip radius from O");
        }
    }
}

// ---- fused census + honest gate truth ----------------------------------------

/// Every raw wall is exactly covered by the fused pieces of the
/// motif-only network (no gaps, no double coverage) — the M172 A3
/// idiom, run against `walls_layered(&[], δ, extra)` so the generic
/// emission cannot mask a dropped wall.
fn covered(ws: &[Wall], c: &Wall) -> bool {
    let d = c.b - c.a;
    let l = d.length();
    if l <= 0.0 {
        return true;
    }
    let u = d / l;
    let mut spans: Vec<(f64, f64)> = Vec::new();
    for w in ws {
        let wa = w.a - c.a;
        let wb = w.b - c.a;
        if wa.cross(u).abs() > 1e-9 || wb.cross(u).abs() > 1e-9 {
            continue;
        }
        let (mut s0, mut s1) = (wa.dot(u), wb.dot(u));
        if s0 > s1 {
            std::mem::swap(&mut s0, &mut s1);
        }
        let (a, b) = (s0.max(0.0), s1.min(l));
        if b > a {
            spans.push((a, b));
        }
    }
    spans.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut pos = 0.0f64;
    for (a, b) in spans {
        if a > pos + 1e-9 {
            return false;
        }
        if b > pos {
            pos = b;
        }
    }
    (pos - l).abs() < 1e-7
}

#[test]
fn aa_fused_at_delta_36() {
    let reg = tess_tilings::registry();
    let t = reg.get("penrose").unwrap();
    let r = region_s();
    let tiles = tiles_of("penrose", r);
    let wv = weave::fused_weave_motif(t, &tiles, &r, 36.0, "aa").expect("Penrose carries aa");
    let med = wv.med.as_ref().expect("layer present");
    assert_eq!(med.record, "22e Kepler Aa five-overlap rosette (figure-only)");
    assert_eq!(med.absorption, "BoundaryInference");
    assert_eq!(wv.walls.len(), 3961, "fused wall count at δ=36");
    let only = walls_layered(&[], 36.0, &med.extra);
    assert_eq!(only.len(), 1970, "motif-only network at δ=36");
    for c in med.extra.iter() {
        assert!(covered(&only, c), "raw wall not covered by the motif pieces");
    }
    let s = validity_stats(&wv.walls, &r);
    assert_eq!((s.exit, s.corner, s.bad, s.joint), (216, 136, 189, 1417), "stats δ=36");
    // Honest gate truth (M228 inherited): outline is ungated and
    // passes; fill and the interlace styles fail NAMED — the figure
    // layer's chord ends float free at this angle, exactly the M228
    // documented-blocker shape.
    let e = plan_decoration_medallion(&wv.walls, 0.3, Decoration::Fill, &r.padding(-1e-9), Some(&med.ctx()))
        .expect_err("the map is not Eulerian");
    assert!(e.to_string().contains("380 odd-degree"), "fill count: {e}");
    plan_decoration(&wv.walls, 0.3, Decoration::Outline, &r.padding(-1e-9)).expect("outline ungated");
    for style in [Decoration::Interlace, Decoration::OutlineInterlace] {
        let e = plan_decoration_medallion(&wv.walls, 0.3, style, &r.padding(-1e-9), Some(&med.ctx()))
            .expect_err("the weave stays open at δ=36");
        assert!(e.to_string().contains("352 open"), "open count {style:?}: {e}");
    }
    // The wall overlay reflects the fused count one <line> per wall.
    let svg = render_svg_with_options(&tiles, &r, ColorMode::Pattern, tess_core::svg::RenderOptions { walls: &wv.walls, highlight_supertiles: false, mirror: false, overlay: None, ..Default::default() });
    assert_eq!(svg.matches("<line ").count(), wv.walls.len(), "SVG line census");
}

/// Determinism (M172 A5, adapted): repeated calls give the identical
/// fused `Vec<Wall>` **bitwise**; tile-order permutations give the
/// identical map on the engine's own terms — equal wall counts, the
/// identical endpoint multiset on the engine's 1e-6 `SegKey` grid,
/// and pairwise drift under 1e-12. The raw emitter is stronger than
/// the 22e multiset pin: `aa_extra_walls` is a permutation-invariant
/// aggregate (bbox center, max edge) emitted in a fixed order, so the
/// full `Vec` is bitwise permutation-invariant.
#[test]
fn aa_fused_output_is_deterministic() {
    let reg = tess_tilings::registry();
    let t = reg.get("penrose").unwrap();
    let r = region_s();
    let tiles = tiles_of("penrose", r);
    let a = weave::fused_weave_motif(t, &tiles, &r, 36.0, "aa").unwrap();
    let b = weave::fused_weave_motif(t, &tiles, &r, 36.0, "aa").unwrap();
    assert_eq!(a.walls, b.walls, "repeat call diverged");
    // The raw emitter is bitwise permutation-invariant as a full Vec.
    let mut rev_tiles = tiles.clone();
    rev_tiles.reverse();
    assert_eq!(
        motif_aa::aa_extra_walls(&tiles),
        motif_aa::aa_extra_walls(&rev_tiles),
        "the raw Vec depends on tile order"
    );
    for (label, mut perm) in [
        ("reversal", {
            let mut v = tiles.clone();
            v.reverse();
            v
        }),
        ("rotation", {
            let mut v = tiles.clone();
            v.rotate_left(37);
            v
        }),
    ] {
        let c = weave::fused_weave_motif(t, &mut perm, &r, 36.0, "aa").unwrap();
        assert_eq!(a.walls.len(), c.walls.len(), "{label}: wall count changed");
        assert_eq!(
            sorted_grid(&a.walls),
            sorted_grid(&c.walls),
            "{label}: the fused map changed on the engine grid"
        );
        let mut worst = 0.0f64;
        for (x, y) in a.walls.iter().zip(&c.walls) {
            worst = worst.max((x.a - y.a).length().max((x.b - y.b).length()));
        }
        assert!(worst < 1e-12, "{label}: bitwise drift {worst:e} exceeds 1e-12");
    }
}

/// Wall multiset on the engine's 1e-6 endpoint grid.
fn sorted_grid(ws: &[Wall]) -> Vec<((i64, i64), (i64, i64))> {
    let mut v: Vec<((i64, i64), (i64, i64))> = ws.iter().map(wkey).collect();
    v.sort_unstable();
    v
}

