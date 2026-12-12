//! Islamic expansion, phase 1 — the flag-gated **declared interstitial
//! secondary** on the two registered composition cards,
//! `dodecagon-hexagram-honeycomb` and `girih-quasiperiodic` (prototype
//! 1, the Darb-i-Imam interleave).
//!
//! This file pins the WIRING/SELECTION surface across the crate
//! boundary (the in-crate `interstitial_secondary_battery` in `lib.rs`
//! carries the U5-regime pins and the rendered finiteness checks):
//!
//! * the interstitial carrier table is exactly the two composition
//!   cards, and every other registered tiling — including the
//!   motif-gated 22e rows — is a named refusal
//!   (`fused_weave_interstitial` → `None`);
//! * the off-state (`fused_weave`) wiring is unchanged by the layer
//!   table extension: same suppressed seeds, same record chords, and
//!   the fused map still differs from the plain map;
//! * the §3.3 no-op trap: `plain:<δ>` at `δ == the strapwork angle`
//!   re-derives the implicit interstice layer **exactly** (wall
//!   multiset equality), while any other selection angle changes the
//!   fused wall map strictly;
//! * A5-style determinism of the ON-state fusion: repeated calls, a
//!   tile-order reversal, and a rotation of the tile order all give
//!   the identical fused `Vec<Wall>`;
//! * the ON-state `FusedWeave` keeps the **primary** row's record /
//!   absorption labels and the same suppression set (the secondary
//!   is part of the same declared layer, and the engine's
//!   `MedallionContext` carries one record label).
//!
//! The interstice figure is CHOSEN by the flag value
//! (`--interstitial-weave plain:<deg>|star:<deg>`), never inferred
//! from the fused map's contact angle — the selection rule is phase 2.
//! Zero engine change: the secondary rides the same `extra` slice
//! through the same `walls_layered` call as the primary record chords.
// T-9 feature gate: consumes `medallion::weave` (islamic-gated at
// compile time) and generates the honeycomb card (islamic) plus the
// square/hexagon/truncated-* (uniform) and penrose/ammann-beenker
// (quasiperiodic) named-refusal cards at runtime — the honest union
// of the families it consumes.
#![cfg(all(feature = "islamic", feature = "quasiperiodic", feature = "uniform"))]

use std::collections::BTreeMap;

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::ParamSet;
use tess_core::strapwork::Wall;
use tess_core::tiling::{Query, Tile};
use tess_tilings::families::islamic::dodecagon_hexagram_honeycomb as card;
use tess_tilings::medallion::weave::{self, InterstitialSel};

const CARD: &str = "dodecagon-hexagram-honeycomb";

/// The U5-MEASURE.md / CLI default export region: 1200×800 px at
/// scale 1.0 → 30×20 world units centered on the origin.
fn region() -> BBox {
    BBox::new(Vec2::new(-15.0, -10.0), Vec2::new(15.0, 10.0))
}

fn card_tiles() -> (tess_core::Registry, Vec<Tile>) {
    let reg = tess_tilings::registry();
    let t = reg.get(CARD).expect("honeycomb card registered");
    let p = ParamSet::default_for(t.params());
    let res = t.generate(&p, &Query { region: region() });
    assert!(res.message.is_none(), "card generation refused: {:?}", res.message);
    (reg, res.tiles)
}

/// Endpoint-canonical (order- and direction-independent) wall multiset
/// on the engine's 1e-6 endpoint grid (the `strapwork_layer_mode`
/// precedent).
fn multiset(ws: &[Wall]) -> BTreeMap<((i64, i64), (i64, i64)), usize> {
    let mut m: BTreeMap<((i64, i64), (i64, i64)), usize> = BTreeMap::new();
    for w in ws {
        let ka = ((w.a.x * 1e6).round() as i64, (w.a.y * 1e6).round() as i64);
        let kb = ((w.b.x * 1e6).round() as i64, (w.b.y * 1e6).round() as i64);
        let (a, b) = if ka <= kb { (ka, kb) } else { (kb, ka) };
        *m.entry((a, b)).or_insert(0) += 1;
    }
    m
}

/// The interstitial carrier table is exactly the two declared
/// composition cards (the honeycomb card, and the girih quasiperiodic
/// card — prototype 1, the Darb-i-Imam interleave); the motif-gated 22e
/// rows declare no interstitial secondary.
#[test]
fn interstitial_carriers_are_exactly_the_declared_cards() {
    assert_eq!(
        weave::interstitial_carriers(),
        vec!["dodecagon-hexagram-honeycomb", "girih-quasiperiodic"]
    );
    let spec = weave::interstitial_layer_spec(CARD).expect("card declares a secondary");
    assert!(spec.interstitial.is_some(), "carrier row has an emitter");
    assert_eq!(spec.record, "M172 {12/4} dodecagon \u{2295} {6/2} hexagram");
    assert_eq!(spec.suppressed, [0, 1]);
    // The P1 girih row: decagon rosette medallion over the Darb-i-Imam
    // substrate, suppressing only the decagon hull (seed 0); the
    // bobbins and bow-ties stay in the map and carry the interstice.
    let gspec = weave::interstitial_layer_spec("girih-quasiperiodic")
        .expect("girih card declares a secondary");
    assert!(gspec.interstitial.is_some(), "girih carrier row has an emitter");
    assert_eq!(gspec.record, "P1 {10/3} decagon rosette medallion (Darb-i-Imam interleave)");
    assert_eq!(gspec.absorption, "LandingIdentity");
    assert_eq!(gspec.suppressed, [0]);
    // Non-carriers, including the 22e motif rows: no declared secondary.
    assert!(weave::interstitial_layer_spec("square").is_none());
    assert!(weave::interstitial_layer_spec("hexagon").is_none());
    assert!(weave::interstitial_layer_spec("ammann-beenker").is_none());
    assert!(weave::interstitial_layer_spec("penrose").is_none());
}

/// Non-carrier tilings are named refusals: `fused_weave_interstitial`
/// returns `None` (the CLI maps this to the named refusal; it is never
/// a silent no-op).
#[test]
fn non_carriers_are_named_refusals() {
    let r = region();
    for id in ["square", "hexagon", "truncated-square", "truncated-hexagonal", "penrose", "ammann-beenker"] {
        let reg = tess_tilings::registry();
        let t = reg.get(id).unwrap_or_else(|| panic!("{id} registered"));
        let p = ParamSet::default_for(t.params());
        let res = t.generate(&p, &Query { region: r });
        assert!(res.message.is_none(), "{id} generation refused: {:?}", res.message);
        assert!(
            weave::fused_weave_interstitial(t, &res.tiles, &r, 45.0, InterstitialSel::Star { deg: 45.0 }).is_none(),
            "{id} must not carry a declared interstitial secondary"
        );
        // The ungated wiring is unaffected: no layer for non-carriers.
        assert!(weave::fused_weave(t, &res.tiles, &r, 45.0).med.is_none(), "{id} off-state");
    }
}

/// The off-state wiring is unchanged by the layer-table extension:
/// `fused_weave` on the card still suppresses seeds [0, 1], carries
/// exactly the record chords (12 per dodecagon + 6 per star), and the
/// fused map still differs from the plain map.
#[test]
fn off_state_wiring_is_unchanged() {
    let (reg, tiles) = card_tiles();
    let t = reg.get(CARD).unwrap();
    let r = region();
    let wv = weave::fused_weave(t, &tiles, &r, 60.0);
    let med = wv.med.as_ref().expect("the card carries a layer in the off state");
    let mut seeds: Vec<u32> = med.suppressed.iter().map(|x| x.seed).collect();
    seeds.sort_unstable();
    seeds.dedup();
    assert_eq!(seeds, vec![0, 1], "off-state suppression is exactly the hull seeds");
    let n_dod = tiles.iter().filter(|x| x.seed == 0).count();
    let n_star = tiles.iter().filter(|x| x.seed == 1).count();
    assert_eq!(med.suppressed.len(), n_dod + n_star);
    assert_eq!(med.extra.len(), 12 * n_dod + 6 * n_star, "off-state extra is the record chords only");
    // The fused map is not the plain map (the record chords were fused in).
    assert_ne!(
        multiset(&wv.walls),
        multiset(&tess_core::strapwork::walls(&tiles, 60.0)),
        "off-state fused map must differ from the plain map"
    );
}

/// The §3.3 no-op trap at the wiring level: `plain:<δ>` fired at the
/// strapwork angle re-derives the implicit interstice layer EXACTLY —
/// per-tile PIC independence + the 1e-6-grid dedup absorb the
/// coincident layer. At any other secondary angle (or for the star
/// figure) the fused wall map changes strictly.
#[test]
fn no_op_trap_equality_only_at_the_strapwork_angle() {
    let (reg, tiles) = card_tiles();
    let t = reg.get(CARD).unwrap();
    let r = region();

    // δ = 45, plain:45 → identical wall multiset (the no-op).
    let off = weave::fused_weave(t, &tiles, &r, 45.0);
    let on = weave::fused_weave_interstitial(t, &tiles, &r, 45.0, InterstitialSel::Plain { deg: 45.0 })
        .expect("carrier");
    assert_eq!(
        multiset(&on.walls),
        multiset(&off.walls),
        "plain:45 at δ=45 must re-derive the implicit interstice layer exactly"
    );

    // δ = 60: both selections change the map strictly.
    let off60 = weave::fused_weave(t, &tiles, &r, 60.0);
    for (sel, name) in [
        (InterstitialSel::Plain { deg: 45.0 }, "plain:45"),
        (InterstitialSel::Star { deg: 45.0 }, "star:45"),
    ] {
        let on = weave::fused_weave_interstitial(t, &tiles, &r, 60.0, sel).expect("carrier");
        assert_ne!(
            multiset(&on.walls),
            multiset(&off60.walls),
            "{name} at δ=60 must change the fused wall map"
        );
    }
}

/// A5-style determinism for the ON-state fusion: repeat calls, a
/// tile-order reversal, and a rotation of the tile order all yield the
/// identical fused `Vec<Wall>` (the star emitter is tile-order
/// sensitive before the engine's canonical dedup — the fused output is
/// not).
#[test]
fn on_state_fusion_is_deterministic_under_tile_permutation() {
    let (reg, tiles) = card_tiles();
    let t = reg.get(CARD).unwrap();
    let r = region();
    for sel in [
        InterstitialSel::Plain { deg: 45.0 },
        InterstitialSel::Star { deg: 45.0 },
    ] {
        let a = weave::fused_weave_interstitial(t, &tiles, &r, 60.0, sel).expect("carrier");
        let b = weave::fused_weave_interstitial(t, &tiles, &r, 60.0, sel).expect("carrier");
        assert_eq!(a.walls, b.walls, "{sel:?}: repeat call diverged");
        let mut rev = tiles.clone();
        rev.reverse();
        let c = weave::fused_weave_interstitial(t, &rev, &r, 60.0, sel).expect("carrier");
        assert_eq!(a.walls, c.walls, "{sel:?}: tile reversal changed the fused map");
        let mut rot = tiles.clone();
        rot.rotate_left(37);
        let d = weave::fused_weave_interstitial(t, &rot, &r, 60.0, sel).expect("carrier");
        assert_eq!(a.walls, d.walls, "{sel:?}: tile rotation changed the fused map");
    }
}

/// The ON-state `FusedWeave` keeps the PRIMARY row's record /
/// absorption labels and suppression set; the secondary segments ride
/// the same `extra` slice (record chords first, then the chosen
/// interstice figure).
#[test]
fn on_state_keeps_primary_record_labels_and_suppression() {
    let (reg, tiles) = card_tiles();
    let t = reg.get(CARD).unwrap();
    let r = region();
    let chords = card::medallion_extra_walls(&tiles);
    for (sel, name) in [
        (InterstitialSel::Plain { deg: 45.0 }, "plain:45"),
        (InterstitialSel::Star { deg: 45.0 }, "star:45"),
    ] {
        let on = weave::fused_weave_interstitial(t, &tiles, &r, 60.0, sel).expect("carrier");
        let med = on.med.as_ref().expect("the fused weave carries the gate context");
        assert_eq!(med.record, "M172 {12/4} dodecagon \u{2295} {6/2} hexagram", "{name} record label");
        assert_eq!(med.absorption, "LandingIdentity", "{name} absorption label");
        let mut seeds: Vec<u32> = med.suppressed.iter().map(|x| x.seed).collect();
        seeds.sort_unstable();
        seeds.dedup();
        assert_eq!(seeds, vec![0, 1], "{name} suppression");
        let secondary = card::interstitial_walls(&tiles, sel);
        assert!(!secondary.is_empty(), "{name}: the secondary emitted nothing");
        assert_eq!(
            med.extra.len(),
            chords.len() + secondary.len(),
            "{name}: extra = record chords ++ secondary"
        );
        // The secondary segment multiset is present in `extra` (the
        // record chords and the secondary do not share segments here).
        let extra_ms = multiset(&med.extra);
        let chord_ms = multiset(&chords);
        for (k, &n) in &multiset(&secondary) {
            let in_extra = extra_ms.get(k).copied().unwrap_or(0);
            let in_chords = chord_ms.get(k).copied().unwrap_or(0);
            assert!(
                in_extra >= n,
                "{name}: secondary segment {k:?}×{n} missing from the fused extra slice"
            );
            let _ = in_chords;
        }
    }
}
