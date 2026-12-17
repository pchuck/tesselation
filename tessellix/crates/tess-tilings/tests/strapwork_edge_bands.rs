//! Strapwork-bands v4 — the EDGE-BIJECTION probe over the FULL built-in
//! registry (D4 of the bandv4 brief).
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
use tess_core::strapwork::{bands_spine_segments, edge_walls, Wall};
use tess_core::{BBox, ParamValue, Query, Tiling, Vec2};
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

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

/// The registry size pin (mirrors `family_tag_survival_census` and the
/// lib.rs census) — re-pin ONLY with an explicit registry landing.
const REGISTRY_SIZE: usize = 294;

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
