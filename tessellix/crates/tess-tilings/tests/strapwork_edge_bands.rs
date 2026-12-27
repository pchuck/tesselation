//! Strapwork-bands v4/v5 — the EDGE-BIJECTION probe over the FULL built-in
//! registry (D4 of the bandv4 brief; v5 adds the D1 orphan-stroke-tip
//! acceptance over every card).
//!
//! The v4 ruling: the strapwork bands ride the displayed tiling's OWN
//! base polygon edges ([`tess_core::strapwork::edge_walls`]), not the
//! derived Hankin contact wall map. This binary proves the edge graph is
//! a FAITHFUL substrate for the bands pipeline on every one of the 294
//! registry cards:
//!
//!   multiset(spine segments of `bands_spine_segments(edge_walls(tiles))`)
//!     ≡ multiset(unique edges of `tiles`)
//!
//! on the engine's 1e-6 endpoint grid, with the centroid-averaging ε
//! stated below. The walk decomposes the map into strands and emits ONE
//! segment per traversed edge; a bijection means every unique base edge
//! carries exactly one band spine and no edge is invented, dropped, or
//! double-counted. Zero cards may refuse generation.
//!
//! The bijection is checked on GRID KEYS (endpoint-canonical `SegKey`
//! order), the same canonical order `edge_walls` dedups on. The spine
//! endpoints are the map's CENTROID-AVERAGED vertices; they agree with
//! the wall endpoints' grid keys up to the centroid's sub-grid rounding —
//! the stated ε is the 1e-6 grid itself (a centroid of points sharing a
//! grid cell cannot leave that cell, and the rounding is half-away-from-
//! zero on the same lattice, so the grid keys agree).

use std::collections::BTreeMap;

use tess_core::params::ParamSet;
use tess_core::strapwork::{
    bands_spine_segments, edge_walls, DecorationPlan, Wall,
};
use tess_core::{BBox, ParamValue, Query, Tiling, Vec2};
use tess_tilings::census::REGISTRY_SIZE;
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

// ── strapwork-bands v5 — the orphan-stroke-tip metric (D1 acceptance) ──

/// The strictness margin of the metric: a side-stroke endpoint counts as
/// INSIDE a foreign band only when it is farther than this from the
/// band's border (world units). The flush-under trims of the v5 vertex
/// treatment end their side strokes exactly ON the host border, so their
/// endpoints sit at ~1e-15 from it — this margin keeps float noise from
/// reading as protrusion, while any real protrusion (a butt-cap foot a
/// full offset depth into the host) is orders of magnitude above it.
const TIP_EPS: f64 = 1e-9;

/// Even-odd point-in-polygon over one ring (ray cast, +x direction).
fn pip_ring(p: Vec2, ring: &[Vec2]) -> bool {
    let mut inside = false;
    let n = ring.len();
    if n < 3 {
        return false;
    }
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        // a.y <= p.y < b.y (or the mirror) — one crossing of the +x ray.
        if (a.y <= p.y && b.y > p.y) || (b.y <= p.y && a.y > p.y) {
            // x of the edge at p.y, via the two-point form.
            let x_at = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
            if x_at > p.x {
                inside = !inside;
            }
        }
    }
    inside
}

/// Distance from `p` to the segment `a→b`.
fn dist_pt_seg(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let ab = b - a;
    let l2 = ab.dot(ab);
    if l2 <= 0.0 {
        return (p - a).length();
    }
    let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

/// Is `p` strictly inside the band fill `(outer, hole + extra_holes)`
/// (even-odd, the renderer's fill rule) AND at least [`TIP_EPS`] from its
/// border?
fn tip_strictly_inside(
    p: Vec2,
    outer: &[Vec2],
    hole: Option<&Vec<Vec2>>,
    extra_holes: &[Vec<Vec2>],
) -> bool {
    let mut inside = pip_ring(p, outer);
    if let Some(h) = hole {
        inside ^= pip_ring(p, h);
    }
    for h in extra_holes {
        inside ^= pip_ring(p, h);
    }
    if !inside {
        return false;
    }
    let n = outer.len();
    let mut dmin = f64::INFINITY;
    for i in 0..n {
        dmin = dmin.min(dist_pt_seg(p, outer[i], outer[(i + 1) % n]));
    }
    for h in hole.iter().copied().chain(extra_holes.iter()) {
        let m = h.len();
        for i in 0..m {
            dmin = dmin.min(dist_pt_seg(p, h[i], h[(i + 1) % m]));
        }
    }
    dmin > TIP_EPS
}

/// The orphan-stroke-tip metric (bandv5 D1): the endpoints of the side
/// strokes of OPEN band strands that lie strictly inside a FOREIGN band's
/// fill polygon (a band of a different strand). A side-stroke endpoint
/// inside a foreign fill is a protruding stray line end — the user's
/// round-5 defect class: an ending strap's butt cap + side strokes sitting
/// on a host band instead of terminating flush under it.
///
/// `plan.side_lines` carries two rings per strand in strand order (left,
/// then right of travel), and bands plans add the parallel
/// [`DecorationPlan::side_owners`] (the owning strand of each entry) since
/// the continuous-crossing trim may split a side polyline into fragments.
/// When `side_owners` is empty (strict decoration plans, never fragmented)
/// ring `r` belongs to strand `r / 2`. Closed rings have no endpoints.
/// Returns `(strand, tip)` pairs, in ring order.
pub fn orphan_stroke_tips(plan: &DecorationPlan) -> Vec<(usize, Vec2)> {
    let mut out = Vec::new();
    for (ri, (ring, closed)) in plan.side_lines.iter().enumerate() {
        if *closed || ring.len() < 2 {
            continue;
        }
        let si = plan.side_owners.get(ri).copied().unwrap_or(ri / 2);
        for tip in [ring[0], *ring.last().unwrap()] {
            for (bi, (outer, hole)) in plan.band_fills.iter().enumerate() {
                if bi == si {
                    continue; // own band — not foreign
                }
                let extra_holes = plan
                    .band_holes
                    .get(bi)
                    .map(|h| h.as_slice())
                    .unwrap_or(&[]);
                if tip_strictly_inside(tip, outer, hole.as_ref(), extra_holes) {
                    out.push((si, tip));
                    break;
                }
            }
        }
    }
    out
}


/// The endpoint-canonical multiset key on the 1e-6 grid (the engine's
/// `key_seg` order — endpoint keys sorted `ka <= kb`).
fn seg_key(a: &Vec2, b: &Vec2) -> ((i64, i64), (i64, i64)) {
    let ka = ((a.x * 1e6).round() as i64, (a.y * 1e6).round() as i64);
    let kb = ((b.x * 1e6).round() as i64, (b.y * 1e6).round() as i64);
    if ka <= kb {
        (ka, kb)
    } else {
        (kb, ka)
    }
}

/// The card's generation params at the CLI default: the declared scale
/// default (else 1.0) and rotation 0 — mirroring `tess-tui`'s export.
fn default_params(t: &dyn Tiling) -> ParamSet {
    let mut params = ParamSet::default_for(t.params());
    let scale = params
        .get(SCALE_ID)
        .and_then(|v| v.as_f64())
        .unwrap_or(1.0);
    params.set(SCALE_ID, ParamValue::Float(scale));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params
}

/// The CLI default export region: ~20 world units tall at scale 1,
/// 1200×900 aspect (4:3), centred at the origin (the export's `--center`
/// default).
fn default_region(params: &ParamSet) -> BBox {
    let scale = params
        .get(SCALE_ID)
        .and_then(|v| v.as_f64())
        .unwrap_or(1.0);
    let world_h = 20.0 / scale.max(1e-9);
    let world_w = world_h * 1200.0 / 900.0;
    BBox::new(
        Vec2::new(-world_w / 2.0, -world_h / 2.0),
        Vec2::new(world_w / 2.0, world_h / 2.0),
    )
}

/// The multiset of endpoint-canonical wall keys over `walls`, counting
/// only walls whose endpoints quantize to DISTINCT grid keys (the map
/// skips degenerate `ka == kb` walls — they contribute no spine).
fn wall_multiset(walls: &[Wall]) -> BTreeMap<((i64, i64), (i64, i64)), usize> {
    let mut m: BTreeMap<((i64, i64), (i64, i64)), usize> = BTreeMap::new();
    for w in walls {
        let k = seg_key(&w.a, &w.b);
        if k.0 == k.1 {
            continue; // degenerate at grid precision — the map skips it
        }
        *m.entry(k).or_insert(0) += 1;
    }
    m
}

/// The multiset of endpoint-canonical spine segment keys over `spines`.
fn spine_multiset(
    spines: &[(Vec2, Vec2)],
) -> BTreeMap<((i64, i64), (i64, i64)), usize> {
    let mut m: BTreeMap<((i64, i64), (i64, i64)), usize> = BTreeMap::new();
    for (a, b) in spines {
        *m.entry(seg_key(a, b)).or_insert(0) += 1;
    }
    m
}

/// Every registry card: the edge graph of its default-region tiles is a
/// faithful bands substrate — the spine multiset equals the unique-edge
/// multiset, and generation never refuses.
#[test]
fn edge_bijection_holds_over_every_registry_card() {
    let reg = tess_tilings::registry();
    assert_eq!(
        reg.len(),
        REGISTRY_SIZE,
        "registry size pin (re-pin with an explicit registry landing)"
    );

    let mut refused: Vec<&str> = Vec::new();
    let mut mismatches: Vec<String> = Vec::new();
    let mut checked = 0usize;

    for t in reg.iter() {
        let params = default_params(t);
        let region = default_region(&params);
        let res = t.generate(&params, &Query { region });
        if res.message.is_some() {
            refused.push(t.id());
            continue;
        }
        let walls = edge_walls(&res.tiles);
        let spines = bands_spine_segments(&walls);
        let want = wall_multiset(&walls);
        let got = spine_multiset(&spines);
        checked += 1;
        if want != got {
            let divergent: Vec<(&((i64, i64), (i64, i64)), usize)> = want
                .iter()
                .filter(|(k, c)| got.get(k).copied().unwrap_or(0) != **c)
                .take(3)
                .map(|(k, c)| (k, *c))
                .collect();
            mismatches.push(format!(
                "{}: {} wall keys vs {} spine keys; first divergent {:?}",
                t.id(),
                want.values().sum::<usize>(),
                got.values().sum::<usize>(),
                divergent
            ));
        }
    }

    assert!(
        refused.is_empty(),
        "every registry card must generate in the default region (0 refused); refused: {refused:?}"
    );
    assert!(
        mismatches.is_empty(),
        "the spine multiset must equal the unique-edge multiset on every card; mismatches: {mismatches:?}"
    );
    assert_eq!(checked, REGISTRY_SIZE, "all cards checked");
}

// ── strapwork-bands v5 — D1 acceptance + per-card diagnostics ──

/// The v5 plan for one card at the probe's default region (the same
/// path the CLI/GUI toggles ride: `edge_walls` →
/// `plan_decoration_bands` at the width law's default width).
fn bands_plan(t: &dyn Tiling) -> Option<DecorationPlan> {
    let params = default_params(t);
    let region = default_region(&params);
    let res = t.generate(&params, &Query { region });
    if res.message.is_some() {
        return None;
    }
    let walls = edge_walls(&res.tiles);
    let band_w = tess_core::strapwork::bands_default_band_w(&walls);
    tess_core::strapwork::plan_decoration_bands(&walls, band_w, &region.padding(-1e-9)).ok()
}

/// The v5 diagnostic (D4 pre-fix measurement + layering census): the
/// eight brief cards — the four defect cards, the three good cards, and
/// the ideal reference — printed with the bands plan layering census
/// (regime, strands, woven crossings, flush joins, caps, polar-fallback
/// crossings) and the orphan-stroke-tip count. Prints; asserts nothing
/// (the assertions live in the tests below).
#[test]
fn bandv5_diagnostic_eight_cards() {
    let reg = tess_tilings::registry();
    let cards = [
        // defect cards (round-5 verdict)
        "dodecagon-hexagram-honeycomb",
        "girih-shesh-band",
        "girih-bowtie",
        "hankin-4-8-8-rosette",
        // good cards
        "pic-4-8-8",
        "pic-3-6-3-6",
        "pic-3-12-12",
        // the ideal reference
        "girih-w85",
    ];
    for id in cards {
        let t = reg.iter().find(|t| t.id() == id).unwrap_or_else(|| {
            panic!("card {id} not in the registry");
        });
        println!("=== {id} ===");
        if let Some(plan) = bands_plan(t) {
            let tips = orphan_stroke_tips(&plan);
            println!(
                "plan: regime={:?} fills={} sides={} quads={} caps={} flush={} fallback={} crossings={}",
                plan.bands,
                plan.band_fills.len(),
                plan.side_lines.len(),
                plan.break_quads.len(),
                plan.bands_caps,
                plan.bands_flush,
                plan.bands_fallback,
                plan.bands_crossings
            );
            println!(
                "orphan stroke tips: {} (caps={})",
                tips.len(),
                plan.bands_caps
            );
            for (si, tip) in tips.iter().take(8) {
                println!("  tip strand {si} at ({:.4}, {:.4})", tip.x, tip.y);
            }
        } else {
            println!("bands plan: REFUSED");
        }
    }
}

/// The bands-v8 default width acceptance (user width verdict): the
/// default ribbon width is a fixed proportion of the base edge scale —
/// `plan.band_w == BAND_EDGE_RATIO (0.16) × mean_edge_length(canonical raw
/// walls)` — so the flagged dense cards (the 2026-12-25 width verdict:
/// hankin rosette/motifs khatam, hex motifs, ah-hsq, the interior-gated
/// dodecagon θ-fields, tricolor ah-dod-b, najm template 44) no longer
/// get inflated ribbons: width stays at or below 0.25 × the median base
/// edge (pre-fix they ran 0.26–1.01 × median edge, with the motif and
/// rosette cards swallowing their fine faces). The approved reference
/// cards land on the same 0.16 proportion.
#[test]
fn band_width_is_the_base_edge_proportion_on_flagged_cards() {
    use tess_core::params::ParamSet;
    use tess_core::strapwork::{
        edge_walls, mean_edge_length, plan_decoration_bands_for_tiling,
        BAND_EDGE_RATIO,
    };
    let reg = tess_tilings::registry();
    let flagged = [
        "hankin-4-8-8-rosette",
        "hankin-4-8-8-motifs",
        "hankin-hex-motifs",
        "ah-hsq-60-60",
        "ah-dod-5",
        "ah-dod-b-5",
        "ah-dod-b-tri-20-30-45",
        "najm-44-3e-0-0-a",
    ];
    let refs = ["pic-4-8-8", "pic-3-6-3-6", "pic-3-12-12"];
    // Canonical k=1 ring (same bbox machinery the canonical census builds):
    // the raw wall set whose mean edge the canonical anchor reads.
    fn canon_walls(
        t: &dyn Tiling,
        params: &ParamSet,
        res: &tess_core::TilingResult,
    ) -> Option<Vec<Wall>> {
        let [l1, l2] = res.periodic?;
        let mut lo = Vec2::new(f64::INFINITY, f64::INFINITY);
        let mut hi = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
        for i in -1..=1 {
            for j in -1..=1 {
                let p = l1 * (i as f64) + l2 * (j as f64);
                lo.x = lo.x.min(p.x);
                lo.y = lo.y.min(p.y);
                hi.x = hi.x.max(p.x);
                hi.y = hi.y.max(p.y);
            }
        }
        let cr = BBox::new(lo, hi);
        let cres = t.generate(params, &Query { region: cr });
        if cres.message.is_none() && !cres.tiles.is_empty() {
            Some(edge_walls(&cres.tiles))
        } else {
            None
        }
    }
    for id in flagged.iter().chain(refs.iter()) {
        let t = reg
            .iter()
            .find(|t| t.id() == *id)
            .unwrap_or_else(|| panic!("card {id} not in the registry"));
        let params = default_params(t);
        let region = default_region(&params);
        let res = t.generate(&params, &Query { region });
        assert!(res.message.is_none(), "{id}: default generation refused");
        let raw = canon_walls(t, &params, &res)
            .unwrap_or_else(|| panic!("{id}: canonical ring refused/absent"));
        let mean = mean_edge_length(&raw).expect("canonical walls carry edges");
        let mut lens: Vec<f64> = raw.iter().map(|w| (w.b - w.a).length()).collect();
        lens.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let median = lens[lens.len() / 2];
        let plan = plan_decoration_bands_for_tiling(t, &params, &res, &region, None)
            .unwrap_or_else(|e| panic!("{id}: bands plan refused: {e:?}"));
        assert!(
            (plan.band_w - BAND_EDGE_RATIO * mean).abs() < 1e-12,
            "{id}: default width {:.5} is not the base-edge proportion {} × mean edge {:.5}",
            plan.band_w,
            BAND_EDGE_RATIO,
            mean
        );
        assert!(
            plan.band_w / median <= 0.25,
            "{id}: default width {:.5} exceeds 0.25 × median edge {:.5} (ratio {:.3})",
            plan.band_w,
            median,
            plan.band_w / median
        );
    }
}

/// The v5 D1 acceptance: ZERO orphan stroke tips across the whole
/// registry — no band side-stroke endpoint of any card lies strictly
/// inside a foreign band's fill polygon (the protrusion metric; pre-fix
/// it is > 0 on the cited defect cards).
#[test]
fn orphan_stroke_tips_zero_over_every_registry_card() {
    let reg = tess_tilings::registry();
    assert_eq!(
        reg.len(),
        REGISTRY_SIZE,
        "registry size pin (re-pin with an explicit registry landing)"
    );
    let mut offenders: Vec<String> = Vec::new();
    let mut checked = 0usize;
    for t in reg.iter() {
        let params = default_params(t);
        let region = default_region(&params);
        let res = t.generate(&params, &Query { region });
        if res.message.is_some() {
            continue; // refusal accounted by the bijection probe
        }
        let walls = edge_walls(&res.tiles);
        let band_w = tess_core::strapwork::bands_default_band_w(&walls);
        let plan = tess_core::strapwork::plan_decoration_bands(
            &walls,
            band_w,
            &region.padding(-1e-9),
        )
        .expect("the bands plan is honest on every card");
        let tips = orphan_stroke_tips(&plan);
        checked += 1;
        if !tips.is_empty() {
            let first = tips
                .iter()
                .take(3)
                .map(|(si, p)| format!("strand {si} at ({:.4}, {:.4})", p.x, p.y))
                .collect::<Vec<_>>();
            offenders.push(format!("{}: {} tips [{}]", t.id(), tips.len(), first.join("; ")));
        }
    }
    assert_eq!(checked, REGISTRY_SIZE, "all cards checked");
    assert!(
        offenders.is_empty(),
        "zero orphan stroke tips across the registry; offenders: {}",
        offenders.join(" | ")
    );
}

