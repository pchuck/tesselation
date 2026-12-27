//! 24d companion to the M172 dodecagon-hexagram-honeycomb landing
//! (design doc `docs/medallion-third-layer-design.md` §7): the
//! `khatam-ring-4-8-8` medallion composition — the M53 {8/2} khatam
//! octagon medallion on the 4.8.8 net, fused with its interstice
//! square substrate through the `MedallionLayerSpec` weave row.
//!
//! Ship shape: suppression of the medallion seed (0 — the octagon
//! hull footprint, §9.3) plus the record chords — the {8/2} figure's
//! `m_j → m_{j+2}` edge-midpoint chords, 8 per octagon (chord side²
//! = 3/2 + √2, the chord-ring side; 45° contact with the carrying
//! edge). The interstice square class (seed 1) is the wall carrier
//! and is NOT suppressed; the row declares no interstitial secondary
//! (the square class IS the fill), so `--interstitial-weave` refuses
//! by name.
//!
//! The record's contact angle is 45° (the M53 contact): at δ = 45
//! the fused map IS Eulerian (exit = 0, bad = 0) and every decoration
//! style passes — the interstice host is squares, whose classic angle
//! is 45°, and the {8/2} chords meet the rim at 45°, so the record
//! absorbs (this composition is the success case M172 is not). At the
//! generic angles δ ∈ {30, 60} the map opens and the M172 honesty
//! case holds: Fill fails with the §4.4 unnamed odd-degree error
//! (392 odd-degree vertices), the interlace styles fail NAMED (392
//! open wall ends, witness on the medallion layer), Outline passes
//! ungated. All of it pinned below with exact counts. The 24b
//! boundary-matched-inference premise does NOT apply to this
//! composition (field incommensurability Q(√2) vs the engine's
//! ℤ[√3] + record-table mismatch — module docs of
//! `families/islamic/khatam_ring.rs`, Fill reading: derived
//! edge-to-edge fill, 0 seams).
// T-9 feature gate: consumes `medallion::weave` (islamic-gated at
// compile time) and generates the khatam-ring card (islamic) plus
// the square/hexagon/truncated-* off-state cards (uniform) at
// runtime — the honest union of the families it consumes.
#![cfg(all(feature = "islamic", feature = "uniform"))]

use std::collections::{BTreeMap, BTreeSet};

use tess_core::geometry::Vec2;
use tess_core::params::ParamSet;
use tess_core::strapwork::{
    plan_decoration, plan_decoration_medallion, validity_stats, Decoration,
};
use tess_core::tiling::{Query, Tile};
use tess_tilings::medallion::weave::{self, InterstitialSel};

mod common;
use common::*;

const SQ2: f64 = 1.414_213_562_373_095_1;

const RECORD: &str = "M53 {8/2} khatam octagon \u{2295} interstice square (24d instance 2)";

fn khatam_tiles() -> Vec<Tile> {
    let reg = tess_tilings::registry();
    let t = reg.get("khatam-ring-4-8-8").expect("khatam-ring registered");
    let p = ParamSet::default_for(t.params());
    let res = t.generate(&p, &Query { region: region_square(8.0) });
    assert!(res.message.is_none());
    res.tiles
}

/// The wiring shape: seed {0} (the octagon hull footprint) suppressed,
/// exactly 8 {8/2} chords per octagon, seed 1 (the interstice square)
/// kept as the wall carrier.
#[test]
fn wiring_shape() {
    let tiles = khatam_tiles();
    let reg = tess_tilings::registry();
    let t = reg.get("khatam-ring-4-8-8").unwrap();
    let w = weave::medallion_wiring(t, &tiles, &region_square(8.0))
        .expect("khatam-ring carries a layer");
    assert_eq!(w.suppressed_seeds, vec![0]);
    let n_oct = tiles.iter().filter(|x| x.seed == 0).count();
    let n_sq = tiles.iter().filter(|x| x.seed == 1).count();
    assert_eq!(w.suppressed.len(), n_oct, "only the octagon hull is suppressed");
    assert_eq!(w.extra.len(), 8 * n_oct, "8 chords per octagon");
    // Pinned region census (default scale 1, region [-8, 8]²).
    assert_eq!(n_oct, 64);
    assert_eq!(n_sq, 49);
    assert_eq!(w.suppressed.len(), 64);
    assert_eq!(w.extra.len(), 512);
    assert_eq!(w.record, RECORD);
    assert_eq!(w.absorption, "LandingIdentity");
}

/// The chord shape, checked against the tile geometry analytically:
/// every chord joins two EDGE MIDPOINTS of one octagon tile (the
/// {8/2} figure `m_j → m_{j+2}`), and every chord has length² =
/// 3/2 + √2 exactly (1e-9 in float). The chord ends are pairwise at
/// contacts: every endpoint carries an even number of chord ends (2
/// at a diagonal-edge midpoint shared with a square — which emits no
/// chords; 4 at an axial-edge midpoint shared with a neighbouring
/// octagon, which emits its own two).
#[test]
fn chord_shape_is_analytic() {
    let tiles = khatam_tiles();
    let reg = tess_tilings::registry();
    let t = reg.get("khatam-ring-4-8-8").unwrap();
    let w = weave::medallion_wiring(t, &tiles, &region_square(8.0)).unwrap();
    let target = 1.5 + SQ2; // chord length² = 3/2 + √2 (chord-ring side)
    for (i, wl) in w.extra.iter().enumerate() {
        // Attribute the chord to an octagon tile by edge-midpoint
        // membership (only seed 0 carries chords).
        let mut found = false;
        for tile in &tiles {
            if tile.seed != 0 {
                continue;
            }
            let q = &tile.poly.pts;
            let mid: Vec<Vec2> =
                (0..q.len()).map(|j| (q[j] + q[(j + 1) % q.len()]) * 0.5).collect();
            let near = |p: Vec2| mid.iter().any(|m| (p - *m).length() < 1e-9);
            if near(wl.a) && near(wl.b) {
                let d = wl.b - wl.a;
                let len2 = d.x * d.x + d.y * d.y;
                assert!(
                    (len2 - target).abs() < 1e-9,
                    "chord {i}: length² {len2} != 3/2+√2 = {target}"
                );
                found = true;
                break;
            }
        }
        assert!(
            found,
            "chord {i} {:?}→{:?} is not an edge-midpoint pair of any octagon",
            wl.a,
            wl.b
        );
    }
    // Every chord end lands on an edge midpoint carrying an even
    // number (≤ 4) of chord ends — the contact census.
    let mut ends: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for wl in &w.extra {
        for p in [wl.a, wl.b] {
            *ends
                .entry(((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64))
                .or_insert(0) += 1;
        }
    }
    let values: BTreeSet<usize> = ends.values().copied().collect();
    let mut hist: BTreeMap<usize, usize> = BTreeMap::new();
    for &v in ends.values() {
        *hist.entry(v).or_insert(0) += 1;
    }
    // Pinned contact census: 288 midpoint contacts carry 2 chord ends
    // (diagonal-edge contacts, shared with a non-emitting square),
    // 112 carry 4 (axial-edge contacts, shared with a neighbouring
    // octagon that emits its own two). 288·1 + 112·2 = 512 midpoint
    // instances = 64 octagons × 8 edges ✓.
    assert_eq!(hist.get(&2), Some(&288), "2-end contacts");
    assert_eq!(hist.get(&4), Some(&112), "4-end contacts");
    assert_eq!(hist.len(), 2, "no odd or >4 contacts: {hist:?}");
    assert!(
        values.iter().all(|&v| v % 2 == 0 && v <= 4),
        "chord ends are not pairwise at contacts: {values:?}"
    );
}

/// The chords ride the fused map end-to-end at the classic angles
/// (and at the record angle 45).
#[test]
fn chords_covered_by_fused_pieces() {
    let tiles = khatam_tiles();
    let reg = tess_tilings::registry();
    let t = reg.get("khatam-ring-4-8-8").unwrap();
    for delta in [30.0, 45.0, 60.0] {
        let wv = weave::fused_weave(t, &tiles, &region_square(8.0), delta);
        let med = wv.med.as_ref().expect("layer present");
        for (i, c) in med.extra.iter().enumerate() {
            assert!(
                covered(&wv.walls, c),
                "chord {i} at δ={delta} not covered by fused pieces"
            );
        }
    }
}

/// Determinism: pure emission — repeated calls and tile-emit
/// permutations (reversal, rotation) give the identical fused
/// `Vec<Wall>`.
#[test]
fn fused_output_is_deterministic() {
    let tiles = khatam_tiles();
    let reg = tess_tilings::registry();
    let t = reg.get("khatam-ring-4-8-8").unwrap();
    let r = region_square(8.0);
    let a = weave::fused_weave(t, &tiles, &r, 45.0);
    let b = weave::fused_weave(t, &tiles, &r, 45.0);
    assert_eq!(a.walls, b.walls, "repeat call diverged");
    let mut rev = tiles.clone();
    rev.reverse();
    let c = weave::fused_weave(t, &rev, &r, 45.0);
    assert_eq!(a.walls, c.walls, "tile permutation changed the fused map");
    let mut rot = tiles.clone();
    rot.rotate_left(37);
    let d = weave::fused_weave(t, &rot, &r, 45.0);
    assert_eq!(a.walls, d.walls, "rotation of the tile order changed the fused map");
}

/// The honest gate truth (the M172 precedent, inverted): the weave
/// CLOSES at the record angle. At δ = 45 the fused map is Eulerian
/// (exit = 0, corner = 0, bad = 0; joint = 616) and every decoration
/// style passes. At the generic angles δ ∈ {30, 60} the map opens:
/// Fill fails with the §4.4 unnamed odd-degree error (392 odd-degree
/// vertices at both), the interlace styles fail NAMED (392 open wall
/// ends, witness on the medallion layer), and Outline passes ungated
/// at every δ.
#[test]
fn gate_truth_at_classic_angles() {
    let tiles = khatam_tiles();
    let reg = tess_tilings::registry();
    let t = reg.get("khatam-ring-4-8-8").unwrap();
    let r = region_square(8.0);

    // δ = 45 (the record angle): the weave closes — all styles pass.
    let wv = weave::fused_weave(t, &tiles, &r, 45.0);
    assert_eq!(wv.walls.len(), 1732, "fused wall count at δ=45");
    let s = validity_stats(&wv.walls, &r);
    assert_eq!(
        (s.exit, s.corner, s.bad, s.joint),
        (0, 0, 0, 616),
        "stats δ=45"
    );
    let med = wv.med.as_ref().unwrap();
    plan_decoration_medallion(
        &wv.walls,
        0.3,
        Decoration::Fill,
        &r.padding(-1e-9),
        Some(&med.ctx()),
    )
    .expect("the map IS Eulerian at the record angle");
    plan_decoration(&wv.walls, 0.3, Decoration::Outline, &r.padding(-1e-9))
        .expect("outline is ungated");
    for st in [Decoration::Interlace, Decoration::OutlineInterlace] {
        plan_decoration_medallion(
            &wv.walls,
            0.3,
            st,
            &r.padding(-1e-9),
            Some(&med.ctx()),
        )
        .expect("the weave closes at the record angle");
    }

    // δ ∈ {30, 60} (generic): the map opens — the honesty case.
    for (delta, walls, exit, corner, bad, joint) in [
        (30.0f64, 2320usize, 392usize, 0usize, 196usize, 616usize),
        (60.0, 3496, 392, 0, 196, 1204),
    ] {
        let wv = weave::fused_weave(t, &tiles, &r, delta);
        assert_eq!(wv.walls.len(), walls, "fused wall count at δ={delta}");
        let s = validity_stats(&wv.walls, &r);
        assert_eq!(
            (s.exit, s.corner, s.bad, s.joint),
            (exit, corner, bad, joint),
            "stats δ={delta}"
        );
        let med = wv.med.as_ref().unwrap();
        // fill: odd-degree gate, message unchanged (§4.4: unnamed).
        let e = plan_decoration_medallion(
            &wv.walls,
            0.3,
            Decoration::Fill,
            &r.padding(-1e-9),
            Some(&med.ctx()),
        )
        .expect_err("the map is not Eulerian at generic δ");
        let msg = e.to_string();
        assert!(msg.contains("392 odd-degree"), "fill count δ={delta}: {msg}");
        assert!(!msg.contains("medallion"), "fill must stay unnamed: {msg}");
        // outline: ungated, passes.
        plan_decoration(&wv.walls, 0.3, Decoration::Outline, &r.padding(-1e-9))
            .expect("outline is ungated");
        // interlace styles: open ends, NAMED error (law (L)).
        for st in [Decoration::Interlace, Decoration::OutlineInterlace] {
            let e = plan_decoration_medallion(
                &wv.walls,
                0.3,
                st,
                &r.padding(-1e-9),
                Some(&med.ctx()),
            )
            .expect_err("the weave does not close at generic δ");
            let msg = e.to_string();
            assert!(
                msg.contains("392 open wall end(s)"),
                "open count δ={delta} {st:?}: {msg}"
            );
            assert!(
                msg.contains(&format!("medallion layer '{RECORD}'")),
                "{msg}"
            );
            assert!(msg.contains("declared absorption LandingIdentity"), "{msg}");
            assert!(
                msg.contains("law (L) requires theta_record = delta"),
                "{msg}"
            );
        }
    }
}

/// Off-state through the wiring surface: a tiling with no layer row
/// and empty trait hooks resolves to `None` and plain `walls`
/// (byte-identity). Plus the khatam-ring row's interstitial posture:
/// no declared secondary (the square class IS the fill), so the
/// flag refuses by name.
#[test]
fn off_state_tilings_have_no_layer() {
    let reg = tess_tilings::registry();
    let r = region_square(8.0);
    for id in ["square", "hexagon", "truncated-square", "truncated-hexagonal"] {
        let t = reg.get(id).unwrap();
        let p = ParamSet::default_for(t.params());
        let res = t.generate(&p, &Query { region: r });
        let wv = weave::fused_weave(t, &res.tiles, &r, 45.0);
        assert!(wv.med.is_none(), "{id} must have no medallion layer");
        assert_eq!(wv.walls, tess_core::strapwork::walls(&res.tiles, 45.0), "{id} off-state walls");
    }
    // The khatam-ring row declares no interstitial secondary.
    assert!(weave::interstitial_layer_spec("khatam-ring-4-8-8").is_none());
    assert!(!weave::interstitial_carriers().contains(&"khatam-ring-4-8-8"));
    let tiles = khatam_tiles();
    let t = reg.get("khatam-ring-4-8-8").unwrap();
    assert!(
        weave::fused_weave_interstitial(
            t,
            &tiles,
            &r,
            45.0,
            InterstitialSel::Plain { deg: 45.0 }
        )
        .is_none(),
        "khatam-ring must refuse the interstitial flag by name"
    );
}