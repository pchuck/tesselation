//! Islamic expansion, phase 2 — the flag-gated **C2 construction
//! render** on the one carrier card, `dodecagon-hexagram-honeycomb`
//! (design doc `.scratch/islamic-phase2/DESIGN-PHASE2.md` §0, verdict
//! REACHABLE; the CLI flags are `--construction-lines` +
//! `--construction-classes`).
//!
//! This file pins the WIRING/GEOMETRY surface across the crate
//! boundary (the CLI gate contract lives in the tess-tui export
//! contract tests, the pure-geometry/class-set units in
//! `tess_core::construction`):
//!
//! * the construction carrier table is exactly the honeycomb card, and
//!   every other registered tiling is a refusal
//!   ([`fused_construction_lines`] → `None`) — never a silent no-op;
//! * the construction pipeline (dedup → 15°-class filter → clip →
//!   engine `fuse_extra` split, **no generic δ-ray base**) reproduces
//!   the pinned spike numbers exactly on the pilot window and the full
//!   region: canonical-line census, class census, kept lines, corner
//!   grazers, wall counts and the clean deg-4 core;
//! * the reaching class set S = {0°, 60°, 120°} passes the full
//!   decoration gate battery in-engine (Fill/Outline/Interlace all
//!   plan cleanly — opens 0, parity ok), while the all-classes set
//!   fails the not2 gate with the measured 94 three-line concurrences
//!   on the pilot window (the gate law is untouched — the construction
//!   column changes only the wall set flowing into the planner);
//! * placement is extension, never re-placement: every construction
//!   wall lies on a canonical line through the card's own record
//!   chords, and the wiring adds nothing beyond
//!   [`tess_core::construction::construction_walls`].
// T-9 feature gate: consumes `medallion::weave` (islamic-gated at
// compile time) and generates the honeycomb card (islamic) plus the
// square/hexagon/truncated-square (uniform) and penrose/ammann-
// beenker (quasiperiodic) named-refusal cards at runtime — the
// honest union of the families it consumes.
#![cfg(all(feature = "islamic", feature = "quasiperiodic", feature = "uniform"))]

use std::collections::BTreeMap;

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::ParamSet;
use tess_core::strapwork::{self, Decoration, Wall};
use tess_core::tiling::{Query, Tile};
use tess_tilings::medallion::weave;

const CARD: &str = "dodecagon-hexagram-honeycomb";
const AXIS: [u8; 3] = [0, 4, 8];

/// The CLI default export region: 1200×800 px at scale 1.0 → 30×20
/// world units centered on the origin — the spike's "full region".
fn region() -> BBox {
    BBox::new(Vec2::new(-15.0, -10.0), Vec2::new(15.0, 10.0))
}

/// The spike's pilot window.
fn pilot_region() -> BBox {
    BBox::new(Vec2::new(-3.5, -2.5), Vec2::new(3.5, 2.5))
}

fn tiles_for(region: &BBox) -> Vec<Tile> {
    let reg = tess_tilings::registry();
    let t = reg.get(CARD).expect("honeycomb card registered");
    let p = ParamSet::default_for(t.params());
    let res = t.generate(&p, &Query { region: *region });
    assert!(res.message.is_none(), "card generation refused: {:?}", res.message);
    res.tiles
}

/// Endpoint-canonical wall multiset on the engine's 1e-6 endpoint grid.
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

// ---- carrier table -----------------------------------------------------

/// The construction carrier table is exactly the honeycomb card.
#[test]
fn construction_carriers_are_exactly_the_honeycomb_card() {
    assert_eq!(
        weave::construction_carriers(),
        vec!["dodecagon-hexagram-honeycomb"]
    );
}

/// Non-carrier tilings are named refusals at the wiring level (the CLI
/// maps `None` to the named refusal — never a silent no-op).
#[test]
fn non_carriers_are_named_refusals() {
    let r = region();
    for id in ["square", "hexagon", "truncated-square", "penrose", "ammann-beenker"] {
        let reg = tess_tilings::registry();
        let t = reg.get(id).unwrap_or_else(|| panic!("{id} registered"));
        let p = ParamSet::default_for(t.params());
        let res = t.generate(&p, &Query { region: r });
        assert!(res.message.is_none(), "{id} generation refused: {:?}", res.message);
        assert!(
            weave::fused_construction_lines(t, &res.tiles, &r, &AXIS).is_none(),
            "{id} must not carry the construction render"
        );
    }
}

// ---- the pinned spike numbers ------------------------------------------

/// The construction pipeline reproduces the spike's pilot-window
/// numbers exactly (`.scratch/phase2-impl/raw/measure_golden.py`):
/// 159 tiles, 492 chords → 324 canonical lines with the measured
/// class census; S = {0°,60°,120°} keeps 48 lines, 2 corner grazers
/// clip to zero (46 segments), and the split map has 750 walls over a
/// core of 352 clean deg-4 Joints with 20 strands.
#[test]
fn construction_walls_match_the_pinned_pilot_numbers() {
    let r = pilot_region();
    let tiles = tiles_for(&r);
    assert_eq!(tiles.len(), 159, "pilot-window tile slice");
    let reg = tess_tilings::registry();
    let t = reg.get(CARD).unwrap();
    let wiring = weave::medallion_wiring(t, &tiles, &r).expect("the card carries a layer");
    assert_eq!(wiring.extra.len(), 492, "pilot-window chord emission");

    let lines = tess_core::construction::canonical_lines(&wiring.extra);
    assert_eq!(lines.len(), 324, "canonical lines on the pilot window");
    let mut hist = [0usize; 12];
    for line in &lines {
        let cls = tess_core::construction::angle_class(line)
            .expect("every canonical line sits on the 15 deg grid");
        hist[cls as usize] += 1;
    }
    assert_eq!(
        &hist[..],
        &[12, 46, 0, 46, 18, 46, 0, 46, 18, 46, 0, 46],
        "pilot-window class census (classes 2/6/10 never occur)"
    );

    // The class-filtered, clipped segment census (pre-split).
    let kept = lines
        .iter()
        .filter(|l| {
            tess_core::construction::angle_class(l)
                .map(|c| AXIS.contains(&c))
                .unwrap_or(false)
        })
        .count();
    assert_eq!(kept, 48, "S = axis grid keeps 48 lines");
    let clipped = lines
        .iter()
        .filter(|l| {
            tess_core::construction::angle_class(l)
                .map(|c| AXIS.contains(&c))
                .unwrap_or(false)
        })
        .filter(|l| {
            tess_core::construction::clip_line(l.a, l.u, &r).is_some()
        })
        .count();
    assert_eq!(clipped, 46, "2 corner grazers clip to nothing");

    // The split map.
    let walls = tess_core::construction::construction_walls(&wiring.extra, &r, &AXIS);
    assert_eq!(walls.len(), 750, "pilot-window axis-grid wall count");
    // All three decoration styles plan cleanly (the full gate battery:
    // opens 0, odd-degree 0, bads 0, not2 0, parity ok).
    for style in [Decoration::Fill, Decoration::Outline, Decoration::Interlace] {
        let plan = strapwork::plan_decoration(&walls, 0.1, style, &r.padding(-1e-9));
        assert!(
            plan.is_ok(),
            "pilot axis-grid map must pass the {style:?} gate battery, got {:?}",
            plan.err()
        );
    }
}

/// The all-classes pilot map: 39,776 walls over a 19,692-vertex core
/// with the measured 94 deg-6 Joints — and the untouched gate law
/// refuses it (not2 = 94: the design's UNREACHABLE verdict for the
/// 9-class set, now expressed in-engine).
#[test]
fn all_classes_pilot_map_hits_the_untouched_not2_gate() {
    let r = pilot_region();
    let tiles = tiles_for(&r);
    let reg = tess_tilings::registry();
    let t = reg.get(CARD).unwrap();
    let wiring = weave::medallion_wiring(t, &tiles, &r).unwrap();
    let all: Vec<u8> = (0..12).collect();
    let walls = tess_core::construction::construction_walls(&wiring.extra, &r, &all);
    assert_eq!(walls.len(), 39_776, "all-classes pilot wall count");
    let err = strapwork::plan_decoration(&walls, 0.1, Decoration::Interlace, &r.padding(-1e-9))
        .expect_err("the all-classes map must fail the not2 gate");
    let msg = err.to_string();
    assert!(
        msg.contains("94 crossing(s)") && msg.contains("not crossed by exactly two strands"),
        "the not2 failure must name the measured 94 multi-strand crossings, got {msg:?}"
    );
}

/// The full-region axis grid (the CLI default view at scale 1): 2,189
/// tiles, 6,096 chords → 3,342 canonical lines with the measured class
/// census; S = {0°,60°,120°} keeps 186 lines, 2 corner grazers clip to
/// zero, and the split map has 12,520 walls over a core of 6,168 clean
/// deg-4 Joints with 80 strands — the measured-clean golden cell.
#[test]
fn construction_walls_match_the_pinned_full_region_numbers() {
    let r = region();
    let tiles = tiles_for(&r);
    assert_eq!(tiles.len(), 2_189, "full-region tile slice");
    let reg = tess_tilings::registry();
    let t = reg.get(CARD).unwrap();
    let wiring = weave::medallion_wiring(t, &tiles, &r).expect("the card carries a layer");
    assert_eq!(wiring.extra.len(), 6_096, "full-region chord emission");

    let lines = tess_core::construction::canonical_lines(&wiring.extra);
    assert_eq!(lines.len(), 3_342, "canonical lines on the full region");
    let mut hist = [0usize; 12];
    for line in &lines {
        let cls = tess_core::construction::angle_class(line)
            .expect("every canonical line sits on the 15 deg grid");
        hist[cls as usize] += 1;
    }
    assert_eq!(
        &hist[..],
        &[42, 526, 0, 526, 72, 526, 0, 526, 72, 526, 0, 526],
        "full-region class census (classes 2/6/10 never occur)"
    );

    let kept = lines
        .iter()
        .filter(|l| {
            tess_core::construction::angle_class(l)
                .map(|c| AXIS.contains(&c))
                .unwrap_or(false)
        })
        .count();
    assert_eq!(kept, 186, "S = axis grid keeps 186 lines");
    let clipped = lines
        .iter()
        .filter(|l| {
            tess_core::construction::angle_class(l)
                .map(|c| AXIS.contains(&c))
                .unwrap_or(false)
        })
        .filter(|l| tess_core::construction::clip_line(l.a, l.u, &r).is_some())
        .count();
    assert_eq!(clipped, 184, "2 corner grazers clip to nothing");

    let walls = tess_core::construction::construction_walls(&wiring.extra, &r, &AXIS);
    assert_eq!(walls.len(), 12_520, "full-region axis-grid wall count");
    for style in [Decoration::Fill, Decoration::Outline, Decoration::Interlace] {
        let plan = strapwork::plan_decoration(&walls, 0.1, style, &r.padding(-1e-9));
        assert!(
            plan.is_ok(),
            "full-region axis-grid map must pass the {style:?} gate battery, got {:?}",
            plan.err()
        );
    }
}

// ---- wiring shape ------------------------------------------------------

/// The construction wiring adds nothing beyond the geometry module: the
/// fused walls equal `construction_walls` over the row's own chords,
/// the medallion gate context stays the row's own (record, absorption,
/// suppressed seeds, raw chords), and the map differs from both the
/// plain δ-ray map and the fused medallion map (on != off, provably).
#[test]
fn fused_construction_lines_wiring_is_the_geometry_module_plus_context() {
    let r = region();
    let tiles = tiles_for(&r);
    let reg = tess_tilings::registry();
    let t = reg.get(CARD).unwrap();
    let wv = weave::fused_construction_lines(t, &tiles, &r, &AXIS)
        .expect("the card carries the construction render");
    let wiring = weave::medallion_wiring(t, &tiles, &r).unwrap();
    assert_eq!(
        multiset(&wv.walls),
        multiset(&tess_core::construction::construction_walls(
            &wiring.extra, &r, &AXIS
        )),
        "the wiring is exactly construction_walls over the row chords"
    );
    let med = wv.med.as_ref().expect("the gate context rides along");
    assert_eq!(
        med.record,
        "M172 {12/4} dodecagon \u{2295} {6/2} hexagram"
    );
    let mut seeds: Vec<u32> = med.suppressed.iter().map(|x| x.seed).collect();
    seeds.sort_unstable();
    seeds.dedup();
    assert_eq!(seeds, vec![0, 1], "suppression stays the hull seeds");
    assert_eq!(med.extra.len(), 6_096, "the context carries the raw chords");

    // on != off: the construction map differs from the plain δ-ray map
    // and from the fused medallion map.
    assert_ne!(
        multiset(&wv.walls),
        multiset(&strapwork::walls(&tiles, 60.0)),
        "construction map != plain map"
    );
    let fused = weave::fused_weave(t, &tiles, &r, 60.0);
    assert_ne!(
        multiset(&wv.walls),
        multiset(&fused.walls),
        "construction map != fused medallion map"
    );
}

/// The construction lines are an extension of the record chords, never
/// a re-placement: every construction wall is collinear with — and its
/// supporting line passes through — at least one record chord of the
/// matching orientation class.
#[test]
fn construction_lines_extend_the_record_chords() {
    let r = region();
    let tiles = tiles_for(&r);
    let reg = tess_tilings::registry();
    let t = reg.get(CARD).unwrap();
    let wiring = weave::medallion_wiring(t, &tiles, &r).unwrap();
    let lines = tess_core::construction::canonical_lines(&wiring.extra);
    // Normal-form key of each canonical line (the same 7-decimal grid).
    let line_key = |l: &tess_core::construction::CanonLine| {
        let (nx, ny) = (-l.u.y, l.u.x);
        let c = nx * l.a.x + ny * l.a.y;
        let k1 = (
            (nx * 1e7).round() as i64,
            (ny * 1e7).round() as i64,
            (c * 1e7).round() as i64,
        );
        let k2 = (-k1.0, -k1.1, -k1.2);
        if k2 < k1 {
            k2
        } else {
            k1
        }
    };
    let chord_keys: std::collections::BTreeSet<(i64, i64, i64)> = wiring
        .extra
        .iter()
        .map(|w| {
            let dx = w.b.x - w.a.x;
            let dy = w.b.y - w.a.y;
            let len = (dx * dx + dy * dy).sqrt();
            let (ux, uy) = (dx / len, dy / len);
            let (nx, ny) = (-uy, ux);
            let c = nx * w.a.x + ny * w.a.y;
            let k1 = (
                (nx * 1e7).round() as i64,
                (ny * 1e7).round() as i64,
                (c * 1e7).round() as i64,
            );
            let k2 = (-k1.0, -k1.1, -k1.2);
            if k2 < k1 {
                k2
            } else {
                k1
            }
        })
        .collect();
    for l in &lines {
        assert!(
            chord_keys.contains(&line_key(l)),
            "every canonical line carries at least one record chord"
        );
    }
    // And every emitted wall's midpoint sits inside the view bbox (the
    // clip happened): spot-check the map is bounded by the region.
    for w in tess_core::construction::construction_walls(&wiring.extra, &r, &AXIS) {
        let mx = (w.a.x + w.b.x) / 2.0;
        let my = (w.a.y + w.b.y) / 2.0;
        assert!(
            mx >= r.min.x - 1e-9 && mx <= r.max.x + 1e-9 && my >= r.min.y - 1e-9 && my <= r.max.y + 1e-9,
            "every construction wall midpoint lies in the view bbox"
        );
    }
}

// ---- the all-empty class-set gate (empty_classes) --------------------

/// The carrier's effective alphabet is derived from the actual
/// canonical-line data — exactly the nine classes the honeycomb
/// chord layer draws, with every one of them carrying at least one
/// line and the three off-arrangement classes carrying none. The
/// hardcoded expectation lives in the test, never in the gate.
#[test]
fn carrier_alphabet_is_exactly_the_nine_arrangement_classes() {
    let r = region();
    let tiles = tiles_for(&r);
    let reg = tess_tilings::registry();
    let t = reg.get(CARD).unwrap();
    let wiring = weave::medallion_wiring(t, &tiles, &r).unwrap();
    let alphabet = tess_core::construction::arrangement_alphabet(&wiring.extra);
    assert_eq!(
        alphabet,
        vec![0, 1, 3, 4, 5, 7, 8, 9, 11],
        "the carrier's effective alphabet (classes 2, 6 and 10 carry no canonical line)"
    );
    let lines = tess_core::construction::canonical_lines(&wiring.extra);
    for &c in &alphabet {
        assert!(
            lines.iter().any(|l| tess_core::construction::angle_class(l) == Some(c)),
            "class {c} in the alphabet must carry at least one line"
        );
    }
    for c in [2u8, 6, 10] {
        assert!(
            !lines.iter().any(|l| tess_core::construction::angle_class(l) == Some(c)),
            "class {c} must carry no canonical line"
        );
    }
}

/// The gate predicate on the real carrier: the all-off-arrangement
/// triple and its singles refuse, a mixed set keeps its off-arrangement
/// classes as harmless filters, and the default axis grid draws fully.
#[test]
fn empty_classes_on_the_real_carrier() {
    let r = region();
    let tiles = tiles_for(&r);
    let reg = tess_tilings::registry();
    let t = reg.get(CARD).unwrap();
    let wiring = weave::medallion_wiring(t, &tiles, &r).unwrap();
    assert_eq!(
        tess_core::construction::empty_classes(&wiring.extra, &[2, 6, 10]),
        vec![2, 6, 10],
        "the all-empty triple is entirely empty"
    );
    assert_eq!(
        tess_core::construction::empty_classes(&wiring.extra, &[2]),
        vec![2],
        "the single off-arrangement class is entirely empty"
    );
    assert_eq!(
        tess_core::construction::empty_classes(&wiring.extra, &[2, 4]),
        vec![2],
        "a mixed set keeps its off-arrangement class as a filter"
    );
    assert!(
        tess_core::construction::empty_classes(&wiring.extra, &AXIS).is_empty(),
        "the default axis grid draws fully"
    );
}
