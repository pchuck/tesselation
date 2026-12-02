//! Prototype 1 — "Darb-i-Imam Aperiodic Interleave" — the {10/3} Hankin
//! rosette medallion layer over the quasiperiodic girih substrate
//! (`girih-quasiperiodic`, the 3-prototile Darb-i-Imam substitution)
//! with a fused interstitial secondary (`star:75` on the bobbin /
//! bow-tie interstices) — the pane entry
//! `exp-girih-qp-interleave`'s wiring, regime, and distinctness pins.
//!
//! Mirrors the honeycomb kit in `interstitial_weave_phase1.rs`:
//!
//! * the ungated (`--medallion-weave`) wiring on the card suppresses
//!   exactly the decagon hulls (seed 0) and carries exactly the
//!   rosette chords (10 per decagon); the fused map still differs from
//!   the plain map;
//! * the ON-state `FusedWeave` keeps the P1 record / absorption labels
//!   and the decagon-only suppression; the secondary rides the same
//!   `extra` slice (record chords first, then the star figure);
//! * A5-style determinism of the ON-state fusion under repeat /
//!   reversal / rotation of the tile order;
//! * the §3.3 no-op trap at the wiring level: `star:75` fired at
//!   δ = 75 re-derives the generic interstice layer EXACTLY (wall
//!   multiset equality with the med-only baseline), and at every other
//!   probed δ the fused map changes strictly;
//! * the measured regime pin (the padded battery path, exactly the
//!   plan → render route the CLI takes): per-δ Fill / Outline /
//!   Interlace cells for both the med-only baseline and the star:75
//!   fused column, banked in
//!   `.scratch/pane-rebuild/p1-build/census-measure-padded.txt`
//!   (uptime 02:19:35, load ~25.2); the δ = 75 trap cell's equality is
//!   asserted from the wall maps in the same loop;
//! * the F11 distinctness pins at 480×480 (the pane-rebuild
//!   legibility bar, now permanent), measured in-process through the
//!   exact CLI render paths (byte-identical to the CLI exports,
//!   md5-bridged in the same scratch dir): the fused entry's d-shapes
//!   are DISJOINT from the bare card's (by construction — the
//!   decoration export draws no tile outlines and the bare card draws
//!   no walls; measured 0/171), stay at ≤ 15% distinct-d overlap with
//!   the plain `--medallion-weave` outline composition (measured
//!   226/2434 = 9.3%), and exceed it in path count by ≥ 5× (measured
//!   8.2×) and bytes by ≥ 7× (measured 7.8×).
//!
//! The accepted render regime is **Outline only** — Fill fails the
//! odd-degree gate and Interlace the open-end gate at every δ (the
//! substrate's generic PIC layer is not a closed weave; the honeycomb
//! card's M172 battery pins the same regime class). The pin below
//! records that regime with exact counts, never papers over it.

use std::collections::BTreeMap;

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::ParamSet;
use tess_core::strapwork::{plan_decoration_medallion, walls, Decoration, Wall};
use tess_core::svg::{
    render_svg_decorated, render_svg_with_walls_orbits_aperiodic_marks_insets, AperiodicToggles,
    FacePaint,
};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_tilings::families::islamic::girih_qc_weave;
use tess_tilings::medallion::weave::{self, InterstitialSel};

const CARD: &str = "girih-quasiperiodic";
const RECORD: &str = "P1 {10/3} decagon rosette medallion (Darb-i-Imam interleave)";
const ABSORPTION: &str = "LandingIdentity";

/// The pane entry's chosen interstitial secondary (census winner:
/// fewest odd-vertices among the dense candidates, star-figure echoing
/// the {10/3} rosette, the only figure with a medallion witness at
/// δ = 60, no-op only at 75° ≠ δ*).
const SEL: InterstitialSel = InterstitialSel::Star { deg: 75.0 };

/// The pane entry's contact angle (law (L): the {10/3} tangent-chord
/// angle; the cleanest fused map of the sweep).
const DELTA_STAR: f64 = 54.0;

/// The CLI's decoration band width default (`main.rs`: `band_w: 0.1`).
const BAND_W: f64 = 0.1;

/// The CLI's 1200×800 @ scale-1.0 export region: 30×20 world units
/// centered on the origin (the regime pin's region).
fn region() -> BBox {
    BBox::new(Vec2::new(-15.0, -10.0), Vec2::new(15.0, 10.0))
}

/// The CLI's 480×480 @ scale-1.0 export region: 20×20 world units
/// centered on the origin (the F11 distinctness pins' region).
fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

/// The card's registry plus its tiles at the 1200×800 region — built
/// per test (the registry holds unsized tiling objects and is not
/// `Sync`, so it cannot live in a static; the per-test rebuild is the
/// pattern the other batteries use).
fn card() -> (tess_core::Registry, Vec<Tile>) {
    let registry = tess_tilings::registry();
    let tiling = registry.get(CARD).expect("girih-quasiperiodic registered");
    let params = ParamSet::default_for(tiling.params());
    let res = tiling.generate(&params, &Query { region: region() });
    assert!(
        res.message.is_none(),
        "card generation refused: {:?}",
        res.message
    );
    (registry, res.tiles)
}

fn card_tiling(reg: &tess_core::Registry) -> &dyn tess_core::tiling::Tiling {
    reg.get(CARD).expect("girih-quasiperiodic registered")
}

type SegKey = ((i64, i64), (i64, i64));

fn key_pt(p: Vec2) -> (i64, i64) {
    ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64)
}

/// Endpoint-canonical (order- and direction-independent) key on the
/// engine's 1e-6 endpoint grid (the `strapwork_layer_mode` precedent).
fn key_seg(a: Vec2, b: Vec2) -> SegKey {
    let (ka, kb) = (key_pt(a), key_pt(b));
    if ka <= kb {
        (ka, kb)
    } else {
        (kb, ka)
    }
}

fn multiset(ws: &[Wall]) -> BTreeMap<SegKey, usize> {
    let mut m: BTreeMap<SegKey, usize> = BTreeMap::new();
    for w in ws {
        *m.entry(key_seg(w.a, w.b)).or_insert(0) += 1;
    }
    m
}

/// The battery's `assert_finite_svg` predicate (the
/// `decoration_finiteness_battery` precedent): no `NaN`/`inf`
/// substrings, every numeric token inside every `d="..."` finite, and
/// a `data-deco` decoration layer present.
fn assert_finite_svg(svg: &str, where_: &str) {
    assert!(!svg.contains("NaN"), "{where_}: NaN in rendered SVG");
    assert!(!svg.contains("inf"), "{where_}: inf in rendered SVG");
    let mut rest = svg;
    while let Some(i) = rest.find("d=\"") {
        let start = i + 3;
        let Some(close) = rest[start..].find('"') else {
            break
        };
        let d = &rest[start..start + close];
        for tok in d.split(|c: char| {
            !matches!(c, '-' | '.' | 'e' | 'E' | '+') && !c.is_ascii_digit()
        }) {
            if tok.is_empty() {
                continue;
            }
            let v: f64 = tok.parse().unwrap_or_else(|_| {
                panic!("{where_}: bad float token {tok:?} in d: {d:?}")
            });
            assert!(v.is_finite(), "{where_}: non-finite token {tok:?} in d: {d:?}");
        }
        rest = &rest[start + close..];
    }
    assert!(svg.contains("data-deco"), "{where_}: no decoration layers painted");
}

/// First whitespace token after the first occurrence of `marker`.
fn count_after(msg: &str, marker: &str) -> Option<usize> {
    msg.split(marker).nth(1)?.split_whitespace().next()?.parse().ok()
}

/// The ungated (`--medallion-weave`) wiring is the decagon rosette
/// layer only: it suppresses exactly the decagon hulls (seed 0 — the
/// bobbins and bow-ties stay in the map and carry the interstice) and
/// carries exactly the record chords (10 per decagon). Port of the
/// honeycomb `off_state_wiring_is_unchanged` shape, with the P1
/// twist: at θ-record δ = 54° (the {{10/3}} tangent-chord angle, law
/// (L) clean `LandingIdentity`) the decagon's own generic firing
/// re-derives the rosette chords exactly, so the fused map is the
/// multiset-equal twin of the plain map — pinned at δ = 54; at any
/// other δ the fused map differs strictly (pinned at δ = 60).
#[test]
fn off_state_wiring_is_the_decagon_rosette_only() {
    let (reg, tiles) = card();
    let t = card_tiling(&reg);
    let r = region();
    // δ = 60 (≠ θ-record): the fused map is not the plain map.
    let wv = weave::fused_weave(t, &tiles, &r, 60.0);
    let med = wv
        .med
        .as_ref()
        .expect("the girih card carries a layer in the ungated wiring");
    assert_eq!(med.record, RECORD);
    assert_eq!(med.absorption, ABSORPTION);
    let mut seeds: Vec<u32> = med.suppressed.iter().map(|x| x.seed).collect();
    seeds.sort_unstable();
    seeds.dedup();
    assert_eq!(seeds, vec![0], "off-state suppression is exactly the decagon hull");
    let n_dec = tiles.iter().filter(|x| x.seed == 0).count();
    assert_eq!(med.suppressed.len(), n_dec);
    assert_eq!(
        med.extra.len(),
        10 * n_dec,
        "off-state extra is the {{10/3}} rosette chords only (10 per decagon)"
    );
    assert_ne!(
        multiset(&wv.walls),
        multiset(&walls(&tiles, 60.0)),
        "δ = 60 (≠ θ-record): off-state fused map must differ from the plain map"
    );
    // δ = 54 = θ-record (law (L), clean LandingIdentity): the decagon's
    // generic firing re-derives the {{10/3}} record exactly, so the
    // fused map (generic-minus-decagon ++ record) is the multiset-equal
    // twin of the plain map (all-generic). First measurement run, pinned.
    let wv54 = weave::fused_weave(t, &tiles, &r, DELTA_STAR);
    assert_eq!(
        multiset(&wv54.walls),
        multiset(&walls(&tiles, DELTA_STAR)),
        "law (L) at δ = 54 = θ-record: the decagon's generic firing must \
         re-derive the {{10/3}} record exactly (clean LandingIdentity)"
    );
}

/// The ON-state `FusedWeave` keeps the PRIMARY row's record /
/// absorption labels and the decagon-only suppression set; the
/// secondary segments ride the same `extra` slice (record chords
/// first, then the chosen interstice figure).
#[test]
fn on_state_keeps_primary_record_labels_and_suppression() {
    let (reg, tiles) = card();
    let t = card_tiling(&reg);
    let r = region();
    let chords = girih_qc_weave::medallion_extra_walls(&tiles);
    let on = weave::fused_weave_interstitial(t, &tiles, &r, 60.0, SEL).expect("carrier card");
    let med = on.med.as_ref().expect("the fused weave carries the gate context");
    assert_eq!(med.record, RECORD, "record label");
    assert_eq!(med.absorption, ABSORPTION, "absorption label");
    let mut seeds: Vec<u32> = med.suppressed.iter().map(|x| x.seed).collect();
    seeds.sort_unstable();
    seeds.dedup();
    assert_eq!(seeds, vec![0], "suppression is the decagon hull only");
    let secondary = girih_qc_weave::interstitial_walls(&tiles, SEL);
    assert!(!secondary.is_empty(), "the secondary emitted nothing");
    assert_eq!(
        med.extra.len(),
        chords.len() + secondary.len(),
        "extra = record chords ++ secondary"
    );
    // The secondary segment multiset is present in `extra` (the record
    // chords live strictly inside the decagons, the star arms strictly
    // inside the interstice hexagons — disjoint segment multisets).
    let extra_ms = multiset(&med.extra);
    for (k, &n) in &multiset(&secondary) {
        let in_extra = extra_ms.get(k).copied().unwrap_or(0);
        assert!(
            in_extra >= n,
            "secondary segment {k:?}×{n} missing from the fused extra slice"
        );
    }
}

/// A5-style determinism for the ON-state fusion: repeat calls, a
/// tile-order reversal, and a rotation of the tile order all yield the
/// identical fused `Vec<Wall>` (the star emitter is tile-order
/// sensitive before the engine's canonical dedup — the fused output is
/// not). The ungated wiring is checked under the same permutations.
#[test]
fn on_state_fusion_is_deterministic_under_tile_permutation() {
    let (reg, tiles) = card();
    let t = card_tiling(&reg);
    let r = region();
    let a = weave::fused_weave_interstitial(t, &tiles, &r, 60.0, SEL).expect("carrier card");
    let b = weave::fused_weave_interstitial(t, &tiles, &r, 60.0, SEL).expect("carrier card");
    assert_eq!(a.walls, b.walls, "repeat call diverged");
    let mut rev = tiles.clone();
    rev.reverse();
    let c = weave::fused_weave_interstitial(t, &rev, &r, 60.0, SEL).expect("carrier card");
    assert_eq!(a.walls, c.walls, "tile reversal changed the fused map");
    let mut rot = tiles.clone();
    rot.rotate_left(37);
    let d = weave::fused_weave_interstitial(t, &rot, &r, 60.0, SEL).expect("carrier card");
    assert_eq!(a.walls, d.walls, "tile rotation changed the fused map");
    // The ungated wiring (the same `walls_layered` fusion): same law.
    let o1 = weave::fused_weave(t, &tiles, &r, 60.0);
    let o2 = weave::fused_weave(t, &rev, &r, 60.0);
    assert_eq!(o1.walls, o2.walls, "ungated fusion changed under tile reversal");
}

/// Measured regime cell: the pinned per-(δ, style) outcome of the
/// padded battery path (`plan_decoration_medallion` at
/// `region.padding(-1e-9)` + `render_svg_decorated` over the unpadded
/// region — exactly the CLI route).
#[derive(Debug, Clone, Copy)]
struct Cell {
    ok: bool,
    /// 1 = odd-degree-vertex, 2 = open-wall-end (ERR cells only).
    kind: u8,
    /// The exact error count (ERR) / `data-deco` attribute count (OK).
    n: usize,
    /// The fused wall-map length (every cell in a row shares it).
    walls: usize,
    /// The exact rendered SVG byte length (OK cells only).
    bytes: usize,
    /// The medallion-witness clause is present (open ERR cells only).
    witness: bool,
}

/// The pane-rebuild δ grid (the brief §4.4 sweep, re-measured through
/// the padded battery path and banked in
/// `.scratch/pane-rebuild/p1-build/census-measure-padded.txt`).
const DELTAS: [f64; 7] = [45.0, 54.0, 55.0, 60.0, 65.0, 70.0, 75.0];

const STYLES: [Decoration; 3] = [
    Decoration::Fill,
    Decoration::Outline,
    Decoration::Interlace,
];

/// **Baseline column** — the med-only (`--medallion-weave`) fused map,
/// δ-major (7 δ × 3 styles, style order Fill, Outline, Interlace).
/// Accepted regime: Outline COMPLETE at every δ (the only style that
/// ever completes on this substrate — the generic PIC layer is not a
/// closed weave); Fill fails the odd-degree gate 7/7 (unnamed — the
/// odd-degree gate carries no witness); Interlace fails the open-end
/// gate 7/7, unnamed too (the open ends of the generic interstice
/// rays do not sit on the decagon rosette layer).
const BASELINE_REGIME: [Cell; 21] = [
    // δ = 45
    Cell { ok: false, kind: 1, n: 1520, walls: 11566, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 3157, walls: 11566, bytes: 533349, witness: false },
    Cell { ok: false, kind: 2, n: 1826, walls: 11566, bytes: 0, witness: false },
    // δ = 54 (δ*)
    Cell { ok: false, kind: 1, n: 316, walls: 6958, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 405, walls: 6958, bytes: 71379, witness: false },
    Cell { ok: false, kind: 2, n: 316, walls: 6958, bytes: 0, witness: false },
    // δ = 55
    Cell { ok: false, kind: 1, n: 1512, walls: 14542, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 3157, walls: 14542, bytes: 533347, witness: false },
    Cell { ok: false, kind: 2, n: 1818, walls: 14542, bytes: 0, witness: false },
    // δ = 60
    Cell { ok: false, kind: 1, n: 1544, walls: 14542, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 3157, walls: 14542, bytes: 533333, witness: false },
    Cell { ok: false, kind: 2, n: 1854, walls: 14542, bytes: 0, witness: false },
    // δ = 65
    Cell { ok: false, kind: 1, n: 1556, walls: 15374, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 3157, walls: 15374, bytes: 533291, witness: false },
    Cell { ok: false, kind: 2, n: 1874, walls: 15374, bytes: 0, witness: false },
    // δ = 70
    Cell { ok: false, kind: 1, n: 1764, walls: 14478, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 3373, walls: 14478, bytes: 565437, witness: false },
    Cell { ok: false, kind: 2, n: 1974, walls: 14478, bytes: 0, witness: false },
    // δ = 75 — the no-op trap: the fused column's wall map is the
    // multiset-equal twin of this row.
    Cell { ok: false, kind: 1, n: 1768, walls: 15310, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 3373, walls: 15310, bytes: 565403, witness: false },
    Cell { ok: false, kind: 2, n: 1982, walls: 15310, bytes: 0, witness: false },
];

/// **Fused column** — the pane entry's figure (`star:75`), same δ-major
/// order. Interlace fails 7/7 but the open ends now sit ON the
/// fused layer (rosette chords / suppressed decagon rims): the
/// medallion-witness clause is present at every δ EXCEPT 75, where the
/// fused wall map is the multiset-equal twin of the baseline (the
/// {6/2} arms re-derive the generic δ = 75 rays) and inherits its
/// unnamed errors.
const STAR75_REGIME: [Cell; 21] = [
    // δ = 45
    Cell { ok: false, kind: 1, n: 2964, walls: 22190, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 5843, walls: 22190, bytes: 987001, witness: false },
    Cell { ok: false, kind: 2, n: 3630, walls: 22190, bytes: 0, witness: true },
    // δ = 54 (δ* — the pane entry's angle)
    Cell { ok: false, kind: 1, n: 1760, walls: 14958, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 3395, walls: 14958, bytes: 574200, witness: false },
    Cell { ok: false, kind: 2, n: 2120, walls: 14958, bytes: 0, witness: true },
    // δ = 55
    Cell { ok: false, kind: 1, n: 2956, walls: 28494, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 5843, walls: 28494, bytes: 987601, witness: false },
    Cell { ok: false, kind: 2, n: 3622, walls: 28494, bytes: 0, witness: true },
    // δ = 60
    Cell { ok: false, kind: 1, n: 2988, walls: 28494, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 5843, walls: 28494, bytes: 987587, witness: false },
    Cell { ok: false, kind: 2, n: 3658, walls: 28494, bytes: 0, witness: true },
    // δ = 65
    Cell { ok: false, kind: 1, n: 3000, walls: 29326, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 5843, walls: 29326, bytes: 987545, witness: false },
    Cell { ok: false, kind: 2, n: 3678, walls: 29326, bytes: 0, witness: true },
    // δ = 70
    Cell { ok: false, kind: 1, n: 3208, walls: 28430, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 6059, walls: 28430, bytes: 1019689, witness: false },
    Cell { ok: false, kind: 2, n: 3778, walls: 28430, bytes: 0, witness: true },
    // δ = 75 — the no-op trap: multiset-equal to the baseline row
    // (wall count 15310, unnamed errors, witness-less).
    Cell { ok: false, kind: 1, n: 1768, walls: 15310, bytes: 0, witness: false },
    Cell { ok: true,  kind: 0, n: 3373, walls: 15310, bytes: 565407, witness: false },
    Cell { ok: false, kind: 2, n: 1982, walls: 15310, bytes: 0, witness: false },
];

/// **The regime pin** (measurement, banked): the padded battery path
/// over both columns, every cell either rendering finite with a
/// `data-deco` layer or failing with an honest named `DecorationError`
/// of a known class (no panic, no hang, no silent fallback). Also
/// asserts the §3.3 no-op trap in the same loop: the fused wall map
/// is the multiset-equal twin of the baseline ONLY at δ = 75.
#[test]
fn regime_pin_both_columns() {
    let (reg, tiles) = card();
    let t = card_tiling(&reg);
    let r = region();
    let plan_r = r.padding(-1e-9);

    // The fused column's wall maps, cached for the trap check.
    let fused_by_delta: Vec<weave::FusedWeave> = DELTAS
        .iter()
        .map(|&delta| {
            weave::fused_weave_interstitial(t, &tiles, &r, delta, SEL)
                .expect("carrier card")
        })
        .collect();

    for (i, &delta) in DELTAS.iter().enumerate() {
        let base = weave::fused_weave(t, &tiles, &r, delta);
        // The §3.3 no-op trap, in-loop: the fused wall map is the
        // multiset-equal twin of the baseline ONLY at δ = 75 (the
        // {6/2} star arms re-derive the generic interstice rays
        // exactly there); strictly different at every other δ.
        assert_eq!(
            multiset(&fused_by_delta[i].walls) == multiset(&base.walls),
            delta == 75.0,
            "δ={delta}: fused/baseline wall-map multiset equality drifted \
             (the no-op trap fires only at δ = 75)"
        );
        for (col, wv, table) in [
            ("baseline", &base, &BASELINE_REGIME),
            ("star75", &fused_by_delta[i], &STAR75_REGIME),
        ] {
            let med = wv.med.as_ref().expect("the card carries a layer");
            for (s, &style) in STYLES.iter().enumerate() {
                let where_ = format!("{col} δ={delta} {style:?}");
                let exp = table[i * 3 + s];
                assert_eq!(
                    wv.walls.len(),
                    exp.walls,
                    "{where_}: fused wall count drifted from the banked regime"
                );
                match plan_decoration_medallion(
                    &wv.walls, BAND_W, style, &plan_r, Some(&med.ctx()),
                ) {
                    Ok(plan) => {
                        assert!(exp.ok, "{where_}: pinned ERR but the plan succeeded");
                        let svg = render_svg_decorated(&r, &plan, FacePaint::TwoTone);
                        assert_finite_svg(&svg, &where_);
                        let deco = svg.matches("data-deco=").count();
                        assert_eq!(deco, exp.n, "{where_}: data-deco count drifted");
                        assert_eq!(
                            svg.len(),
                            exp.bytes,
                            "{where_}: rendered byte length drifted"
                        );
                    }
                    Err(e) => {
                        assert!(!exp.ok, "{where_}: pinned OK but the plan failed: {e}");
                        let msg = e.to_string();
                        let (kind, n) = if msg.contains("odd-degree vertex/vertices") {
                            (1u8, count_after(&msg, "the wall map has "))
                        } else if msg.contains("open wall end(s)") {
                            (2u8, count_after(&msg, "precondition failed: "))
                        } else {
                            panic!("{where_}: unclassified DecorationError: {msg}");
                        };
                        assert_eq!(
                            kind, exp.kind,
                            "{where_}: error class drifted (pin: {}): {msg}",
                            if exp.kind == 1 { "odd" } else { "open" }
                        );
                        let n = n.expect("error count missing from the message");
                        assert_eq!(n, exp.n, "{where_}: error count drifted: {msg}");
                        let witness = msg.contains("medallion layer 'P1 {10/3}");
                        assert_eq!(
                            witness, exp.witness,
                            "{where_}: medallion-witness clause presence drifted: {msg}"
                        );
                        if exp.witness {
                            assert!(
                                msg.contains("declared absorption LandingIdentity")
                                    && msg.contains("law (L) requires theta_record = delta"),
                                "{where_}: witness clause incomplete: {msg}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// The F11 distinctness pins at 480×480 (the pane-rebuild legibility
/// bar, now permanent): in-process renders through the EXACT CLI
/// render paths (byte-identical to the CLI exports — the md5 bridge
/// was banked in `.scratch/pane-rebuild/p1-build/scan/` alongside the
/// `p1-inproc-*.svg` files):
///
/// * (a) the bare `girih-quasiperiodic` card (`ColorMode::Pattern`,
///   no walls) — the decoration export draws no tile outlines and the
///   bare card draws no walls, so the fused entry's d-shapes are
///   DISJOINT from the bare card's (measured 0/171);
/// * (b) the plain `--medallion-weave --decoration outline`
///   composition at δ = 54 — the fused entry's distinct-d overlap with
///   it stays ≤ 15% (measured 226/2434 = 9.3%), its path count is ≥ 5×
///   (measured 8.2×) and its bytes ≥ 7× (measured 7.8×).
#[test]
fn f11_distinctness_pins_at_480() {
    let reg = tess_tilings::registry();
    let t = reg.get(CARD).expect("girih-quasiperiodic registered");
    let r = region_480();
    let plan_r = r.padding(-1e-9);
    let params = ParamSet::default_for(t.params());
    let res = t.generate(&params, &Query { region: r });
    assert!(res.message.is_none(), "card generation refused: {:?}", res.message);
    let tiles = res.tiles;

    // The bare card: the CLI's flag-absent aperiodic route.
    let toggles = AperiodicToggles {
        highlight_reflected: false,
        large_tile_outline: false,
    };
    let bare = render_svg_with_walls_orbits_aperiodic_marks_insets(
        &tiles, &r, ColorMode::Pattern, &[], false, false, None, None, toggles, None, None,
    );
    // The plain-medallion composition: `--strapwork 54 --medallion-weave
    // --decoration outline`.
    let wv = weave::fused_weave(t, &tiles, &r, DELTA_STAR);
    let medm = wv.med.as_ref().expect("the card carries a layer");
    let pm = plan_decoration_medallion(&wv.walls, BAND_W, Decoration::Outline, &plan_r, Some(&medm.ctx()))
        .expect("med-only Outline plan");
    let medonly = render_svg_decorated(&r, &pm, FacePaint::TwoTone);
    // The pane entry: + `--interstitial-weave star:75`.
    let wf = weave::fused_weave_interstitial(t, &tiles, &r, DELTA_STAR, SEL).expect("carrier card");
    let medf = wf.med.as_ref().expect("the card carries a layer");
    let pf = plan_decoration_medallion(&wf.walls, BAND_W, Decoration::Outline, &plan_r, Some(&medf.ctx()))
        .expect("fused Outline plan");
    let fused = render_svg_decorated(&r, &pf, FacePaint::TwoTone);

    assert_finite_svg(&medonly, "medonly-54");
    assert_finite_svg(&fused, "fused-star75-54");
    // The bare card carries no decoration layer (the finiteness check
    // without the data-deco clause).
    assert!(!bare.contains("NaN") && !bare.contains("inf"), "bare: non-finite");

    let ds = |svg: &str| svg_ds(svg).into_iter().collect::<std::collections::HashSet<_>>();
    let (db, dm, df) = (ds(&bare), ds(&medonly), ds(&fused));
    let overlap = |a: &std::collections::HashSet<String>, b: &std::collections::HashSet<String>| {
        a.iter().filter(|d| b.contains(*d)).count()
    };

    // (a) bare card: disjoint by construction (measured 0/171).
    assert_eq!(
        overlap(&df, &db),
        0,
        "F11(a): the fused entry's d-shapes must stay disjoint from the \
         bare card's (decoration export draws no tile outlines; the bare \
         card draws no walls)"
    );
    // (b) plain-medallion composition: the measured floors.
    let shared = overlap(&df, &dm);
    assert!(
        shared * 100 <= df.len() * 15,
        "F11(b): distinct-d overlap with the plain-medallion composition \
         drifted above the 15% floor: {shared} of {} fused d-shapes",
        df.len()
    );
    let paths = |svg: &str| svg_ds(svg).len();
    assert!(
        paths(&fused) >= 5 * paths(&medonly),
        "F11(b): path count must stay ≥ 5× the plain-medallion composition \
         (fused={} medonly={})",
        paths(&fused),
        paths(&medonly)
    );
    assert!(
        fused.len() >= 7 * medonly.len(),
        "F11(b): byte count must stay ≥ 7× the plain-medallion composition \
         (fused={} medonly={})",
        fused.len(),
        medonly.len()
    );
    // And against the bare card, the same ratio bar (measured 14.2×
    // paths / 9.2× bytes): the entry is a different picture, not a
    // re-parameterization.
    assert!(
        paths(&fused) >= 5 * paths(&bare),
        "F11(a): path count must stay ≥ 5× the bare card's (fused={} bare={})",
        paths(&fused),
        paths(&bare)
    );
    assert!(
        fused.len() >= 7 * bare.len(),
        "F11(a): byte count must stay ≥ 7× the bare card's (fused={} bare={})",
        fused.len(),
        bare.len()
    );
}

/// All `d="..."` attribute values, in document order.
fn svg_ds(svg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(i) = rest.find("d=\"") {
        let start = i + 3;
        let Some(close) = rest[start..].find('"') else {
            break
        };
        out.push(rest[start..start + close].to_string());
        rest = &rest[start + close..];
    }
    out
}
