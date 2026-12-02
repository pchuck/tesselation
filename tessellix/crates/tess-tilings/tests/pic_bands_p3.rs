//! Prototype-3 — "pic-3-6-3-6 strapwork-bands interleave, δ=90
//! classic" — the pane entry `exp-pic-bands-d90`: the winner row of the
//! P3 fill-class census (`.scratch/pane-rebuild/p3-census/RESULTS.md`)
//! over the documented islamic substrates — the 3-tone
//! strapwork-bands render (the M245/M249 machinery) on the
//! `pic-3-6-3-6` substrate (Hankin PIC sixfold khatam) at
//! `--strapwork 90` with the `classic` palette: exactly 1,273 star
//! faces (lapis) / 1,273 petal faces (ochre), the perfect 1:1
//! face-population split (B′ = 1.0000), 0.0% d-shape overlap vs the
//! bare substrate render.
//!
//! Pins (re-measured and banked at 480×480 in
//! `.scratch/pane-rebuild/p3-census/candidates/`, uptimes recorded in
//! `.scratch/pane-rebuild/p3-entry/REPORT.md`):
//!
//! * (a) re-export byte determinism: two in-process renders of the
//!   entry through the EXACT CLI export route (the `--strapwork-bands`
//!   arm of `main.rs`: δ = 90 walls → the Fill decoration plan over
//!   the hairline-inset 480×480 region → the classic 3-tone SVG
//!   emission) are byte-identical to each other, match the banked CLI
//!   export's byte length (365,569 B), and carry its FNV-1a-64
//!   (the pane's digest convention; the banked md5
//!   05fb5cab40f31d53921cd7ecc1d8ceb3 is the external twin of these
//!   bytes);
//! * (b) face-class population pin: text-parsed from the rendered SVG,
//!   exactly 1,273 `face0` paths painted lapis `rgb(42,82,132)`
//!   (DECOR_FACE_STAR) + 1,273 `face1` paths painted ochre
//!   `rgb(198,138,61)` (DECOR_BAND) + 1 paper rect
//!   `rgb(40,42,58)` — the three-tone legibility contract (each face
//!   class ≥ 5% of the painted faces, all three tones materially
//!   present); the census's B′ = 1 − CV over per-class path counts is
//!   exactly 1.0000 here (labelled TEXT-ONLY PROXY — it ranks
//!   populations, it is not the true M177 face-width objective);
//! * (c) distinctness floor vs the bare `pic-3-6-3-6` render (the
//!   plain tiling export): the census-normalized d-shape multiset
//!   Jaccard is exactly 0.0 (measured 0.0 — the wall-map face
//!   polygons share no normalized shape with the tiling-mode tile
//!   shapes), the set Jaccard is exactly 0.0, with the exact census
//!   counts on both sides (winner: 2,546 paths / 13 distinct
//!   d-shapes; bare: 261,817 B, 3,042 paths / 7 distinct d-shapes,
//!   byte-pinned too so the denominator is fixed).
//!
//! The normalization for (c) is an exact port of
//! `.scratch/pane-rebuild/p3-census/census.py::norm_d` (absolute and
//! relative M/L only, Z ignored, first point to the origin, scaled to
//! max-abs = 1, each coordinate rounded to 3 decimals, joined
//! `x,y;x,y;…`). Everything is text-parsed from the rendered SVG — no
//! image reads (the harness's file-based-evidence rule).

use std::collections::BTreeMap;

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::strapwork::{plan_decoration, walls, Decoration};
use tess_core::svg::{render_svg_decorated, Palette};
use tess_core::tiling::Query;
use tess_core::view::ColorMode;
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

/// The pane entry's substrate (the published pic-3-6-3-6 card, Hankin
/// PIC sixfold khatam) — the survey-verified Eulerian-passing
/// substrate at δ = 90.
const CARRIER: &str = "pic-3-6-3-6";
/// The entry's wall-map contact angle (the CLI's `--strapwork 90`).
const ENTRY_DELTA: f64 = 90.0;
/// The CLI's decoration band width default (`main.rs`: `band_w: 0.1`).
/// Under the Fill style it is inert (band fills are empty) but the CLI
/// arm still feeds it, so the in-process route keeps it.
const BAND_W: f64 = 0.1;

// ---- the banked 480×480 census values (.scratch/pane-rebuild/
// p3-census/candidates/ — the two-run md5 05fb5cab… (winner) and
// cddcdc6b… (bare) are the external twins of these byte pins) ----

/// The winner export: 365,569 B, FNV-1a-64 0x15f6196d9e8ba3ea.
const WINNER_BYTES: usize = 365_569;
const WINNER_FNV: u64 = 0x15f6196d9e8ba3ea;
/// The winner census: 2,546 paths, 13 distinct normalized d-shapes.
const WINNER_PATHS: usize = 2_546;
const WINNER_DISTINCT: usize = 13;
/// The face-class population (the classic 3-tone law: class 0 = star
/// lapis, class 1 = petal ochre, else = background — the defensive
/// background arm never fired in the census).
const FACE0_LAPIS: usize = 1_273;
const FACE1_OCHRE: usize = 1_273;
/// The three-tone legibility gate: each face class must be a
/// material share of the painted faces (census gate: ≥ 5%).
const CLASS_SHARE_FLOOR: f64 = 0.05;

/// The bare-substrate export: 261,817 B, FNV-1a-64 0xd1adb44d560ee261;
/// census 3,042 paths, 7 distinct d-shapes.
const BASELINE_BYTES: usize = 261_817;
const BASELINE_FNV: u64 = 0xd1adb44d560ee261;
const BASELINE_PATHS: usize = 3_042;
const BASELINE_DISTINCT: usize = 7;

// ---------------------------------------------------------------------------
// The CLI's 480×480 @ scale-1.0 export region: 20×20 world units
// centered on the origin (the census's capture size: `world_h = 20/scale`,
// `world_w = world_h * width/height` at the defaults).
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

/// The export's ParamSet, derived exactly as `main.rs` derives it:
/// `default_for` the substrate's declared specs (scale 1.0, rotation
/// 0.0) and set the two similarity values explicitly.
fn params_default() -> ParamSet {
    let registry = tess_tilings::registry();
    let tiling = registry.get(CARRIER).expect("pic-3-6-3-6 registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params
}

/// The substrate's tiles at the export region (the shared first half
/// of both render routes).
fn tiles_480() -> tess_core::TilingResult {
    let registry = tess_tilings::registry();
    let tiling = registry.get(CARRIER).expect("pic-3-6-3-6 registered");
    let params = params_default();
    let r = region_480();
    let res = tiling.generate(&params, &Query { region: r });
    assert!(
        res.message.is_none(),
        "substrate generation refused: {:?}",
        res.message
    );
    res
}

/// The pane entry's render through the EXACT CLI export route (the
/// `--strapwork 90 --strapwork-bands --palette classic` arm of
/// `main.rs`): the δ = 90 wall map, the Fill decoration plan over the
/// hairline-inset region, the classic 3-tone SVG emission. `--palette
/// classic` is the shipped default, so the flag's absence and its
/// explicit spelling route to the same `FacePaint::ThreeTone`
/// (byte-identical by construction).
fn winner_render() -> String {
    let res = tiles_480();
    let plan_walls = walls(&res.tiles, ENTRY_DELTA);
    let plan = plan_decoration(
        &plan_walls,
        BAND_W,
        Decoration::Fill,
        &region_480().padding(-1e-9),
    )
    .expect("the Fill plan at δ=90 (the survey-verified Eulerian-passing angle)");
    render_svg_decorated(&region_480(), &plan, Palette::Classic.face_paint())
}

/// The bare substrate render through the SAME pipeline's plain arm
/// (the census baseline: the registered card's classic export — no
/// walls, no decoration; the tiling-mode tile palette). This is the
/// picture the entry must stay DISTINCT from.
fn bare_render() -> String {
    let res = tiles_480();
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

// ---------------------------------------------------------------------------
// Finiteness + d-shape census helpers (the P2 kit's shape, ported
// census normalization)
// ---------------------------------------------------------------------------

/// The `decoration_finiteness_battery` predicate: no `NaN`/`inf`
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
            let v: f64 = tok
                .parse()
                .unwrap_or_else(|_| panic!("{where_}: bad float token {tok:?} in d: {d:?}"));
            assert!(v.is_finite(), "{where_}: non-finite token {tok:?} in d: {d:?}");
        }
        rest = &rest[start + close..];
    }
    assert!(svg.contains("data-deco"), "{where_}: no decoration layers painted");
}

/// All `d="..."` attribute values, in document order (one per
/// decoration path — the census's path count).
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

/// The number tokens of one command's argument run — exactly the
/// census's `re.findall(r'-?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?')` (a bare
/// `-` with no digits is a separator, not a token).
fn number_tokens(text: &str) -> Vec<f64> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'-' || bytes[i].is_ascii_digit() {
            let start = i;
            if bytes[i] == b'-' {
                i += 1;
            }
            let mut digits = 0;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
                digits += 1;
            }
            if digits == 0 {
                // A bare '-': skipped as a separator (findall semantics).
                i = start + 1;
                continue;
            }
            if i < bytes.len() && bytes[i] == b'.' {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                let mut j = i + 1;
                if j < bytes.len() && (bytes[j] == b'+' || bytes[j] == b'-') {
                    j += 1;
                }
                if j < bytes.len() && bytes[j].is_ascii_digit() {
                    while j < bytes.len() && bytes[j].is_ascii_digit() {
                        j += 1;
                    }
                    i = j;
                }
            }
            out.push(
                text[start..i]
                    .parse::<f64>()
                    .expect("a digit run parses as f64"),
            );
        } else {
            i += 1;
        }
    }
    out
}

/// The census `norm_d`, ported exactly: walk absolute/relative M/L
/// (Z ignored) building the point list, translate the first point to
/// the origin, scale so the max-abs coordinate is 1, round each
/// coordinate to 3 decimals, and join `x,y;x,y;…` (Python
/// `f"{x:.3f},{y:.3f}"` — correctly rounded to the same string for the
/// same doubles).
fn norm_d(d: &str) -> Option<String> {
    let mut groups: Vec<(char, Vec<f64>)> = Vec::new();
    let mut rest = d.trim();
    while !rest.is_empty() {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        let cmd = rest.as_bytes()[0] as char;
        if !matches!(cmd, 'M' | 'm' | 'L' | 'l' | 'Z' | 'z') {
            return None;
        }
        rest = &rest[1..];
        // The argument run extends to the next command character.
        let next_cmd = rest.find(|c: char| matches!(c, 'M' | 'm' | 'L' | 'l' | 'Z' | 'z'));
        let (run, tail) = match next_cmd {
            Some(j) => (&rest[..j], &rest[j..]),
            None => (rest, ""),
        };
        groups.push((cmd, number_tokens(run)));
        rest = tail;
        if groups.len() > 10_000 {
            return None;
        }
    }
    if groups.is_empty() {
        return None;
    }
    let mut pts: Vec<(f64, f64)> = Vec::new();
    let mut prev: Option<(f64, f64)> = None;
    for (c, ns) in &groups {
        match *c {
            'M' | 'm' => {
                let abs = *c == 'M';
                for k in (0..ns.len()).step_by(2) {
                    let x = ns[k];
                    let y = ns.get(k + 1).copied().unwrap_or(0.0);
                    if abs {
                        pts.push((x, y));
                    } else {
                        let base = pts.last().copied().unwrap_or((0.0, 0.0));
                        pts.push((base.0 + x, base.1 + y));
                    }
                }
                if let Some(p) = pts.last() {
                    prev = Some(*p);
                }
            }
            'L' | 'l' => {
                for k in (0..ns.len()).step_by(2) {
                    let x = ns[k];
                    let y = ns.get(k + 1).copied().unwrap_or(0.0);
                    let p = if *c == 'L' {
                        (x, y)
                    } else {
                        let base = prev?;
                        (base.0 + x, base.1 + y)
                    };
                    pts.push(p);
                    prev = Some(p);
                }
            }
            'Z' | 'z' => {}
            _ => unreachable!("the command filter above admits only M/L/Z"),
        }
    }
    if pts.is_empty() {
        return None;
    }
    let (ox, oy) = pts[0];
    let mut m = 0.0_f64;
    for &(x, y) in &pts {
        m = m.max((x - ox).abs()).max((y - oy).abs());
    }
    let m = if m == 0.0 { 1.0 } else { m };
    let mut key = String::with_capacity(pts.len() * 16);
    for (i, &(x, y)) in pts.iter().enumerate() {
        if i > 0 {
            key.push(';');
        }
        key.push_str(&format!("{:.3},{:.3}", (x - ox) / m, (y - oy) / m));
    }
    Some(key)
}

/// The census d-shape multiset: key → occurrence count over every
/// `d="..."` in document order (unnormalizable d attributes are
/// skipped, as in the census).
fn dshape_multiset(svg: &str) -> BTreeMap<String, usize> {
    let mut m: BTreeMap<String, usize> = BTreeMap::new();
    for d in svg_ds(svg) {
        if let Some(k) = norm_d(&d) {
            *m.entry(k).or_insert(0) += 1;
        }
    }
    m
}

/// The census `jaccard_multiset`: Σ min / Σ max over the key union.
fn jaccard_multiset(a: &BTreeMap<String, usize>, b: &BTreeMap<String, usize>) -> f64 {
    let union: usize = a
        .iter()
        .map(|(k, &ca)| ca.max(b.get(k).copied().unwrap_or(0)))
        .sum::<usize>()
        + b.iter()
            .filter(|(k, _)| !a.contains_key(*k))
            .map(|(_, &cb)| cb)
            .sum::<usize>();
    let inter: usize = a
        .iter()
        .map(|(k, &ca)| ca.min(b.get(k).copied().unwrap_or(0)))
        .sum();
    if union == 0 {
        0.0
    } else {
        inter as f64 / union as f64
    }
}

/// The census `jaccard_set`: |A∩B| / |A∪B| over the distinct keys.
fn jaccard_set(a: &BTreeMap<String, usize>, b: &BTreeMap<String, usize>) -> f64 {
    let inter = a.keys().filter(|k| b.contains_key(*k)).count();
    let union = a.len() + b.len() - inter;
    if union == 0 {
        0.0
    } else {
        inter as f64 / union as f64
    }
}

// ---------------------------------------------------------------------------
// The face-class census helpers (the census's method: paths grouped by
// their `data-deco="faceN"` class attribute, fill value text-parsed).
// ---------------------------------------------------------------------------

/// The winner's face census: `(data-deco, fill) → count` over every
/// `<path …/>` tag in document order, plus the `data-deco="paper"`
/// rect count (the census's method: paths grouped by their `faceN`
/// class attribute, fill value text-parsed).
fn face_census(svg: &str) -> (BTreeMap<(String, String), usize>, usize) {
    let attr = |tag: &str, name: &str| -> Option<String> {
        let j = tag.find(name)?;
        let v = &tag[j + name.len()..];
        let v = v.strip_prefix('"')?;
        Some(v[..v.find('"').expect("attribute closes")].to_string())
    };
    let mut census: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut paper = 0usize;
    let mut rest = svg;
    while let Some(i) = rest.find('<') {
        let tag = &rest[i..];
        let tag_end = tag.find('>').expect("the tag closes");
        let t = &tag[..=tag_end];
        rest = &rest[i + tag_end + 1..];
        if t.starts_with("<path") {
            if let (Some(deco), Some(fill)) = (attr(t, "data-deco="), attr(t, "fill=")) {
                *census.entry((deco, fill)).or_insert(0) += 1;
            }
        } else if t.starts_with("<rect") && t.contains("data-deco=\"paper\"") {
            paper += 1;
        }
    }
    (census, paper)
}

/// IEC 61966-2-1 channel linearization (sRGB → linear).
fn iec_lin(c: u8) -> f64 {
    let c = c as f64 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// IEC 61966-2-1 relative luminance: 0.2126 R + 0.7152 G + 0.0722 B.
fn iec_lum((r, g, b): (u8, u8, u8)) -> f64 {
    0.2126 * iec_lin(r) + 0.7152 * iec_lin(g) + 0.0722 * iec_lin(b)
}

/// The census's TEXT-ONLY balance proxy: B′ = 1 − CV over the per-
/// class path-count vector (population balance, not face widths).
fn balance_proxy_bprime(counts: &[usize]) -> Option<f64> {
    let n = counts.len();
    if n < 2 {
        return None;
    }
    let m: f64 = counts.iter().map(|&c| c as f64).sum::<f64>() / n as f64;
    if m == 0.0 {
        return None;
    }
    let var: f64 = counts.iter().map(|&c| (c as f64 - m).powi(2)).sum::<f64>() / n as f64;
    Some(1.0 - var.sqrt() / m)
}

// ---------------------------------------------------------------------------
// The pane's FNV-1a-64 convention (identical to `tess-tui`'s
// `fnv1a64` and the census's Python check).
// ---------------------------------------------------------------------------

fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data {
        h ^= *b as u64;
        h = h.wrapping_mul(0x00000100000001b3);
    }
    h
}

// ---------------------------------------------------------------------------
// The pins
// ---------------------------------------------------------------------------

/// (a) Re-export byte determinism: two in-process renders through the
/// exact CLI route agree byte-for-byte, and both match the banked CLI
/// export's byte length and FNV-1a-64 — the in-process render IS the
/// CLI export (the banked md5 05fb5cab… is the external twin).
#[test]
fn a_determinism_reexport_pin() {
    let a = winner_render();
    let b = winner_render();
    assert_eq!(a, b, "two in-process renders must be byte-identical");
    assert_eq!(
        a.len(),
        WINNER_BYTES,
        "the rendered byte length drifted from the banked CLI export"
    );
    assert_eq!(
        fnv1a64(a.as_bytes()),
        WINNER_FNV,
        "the rendered bytes drifted from the banked CLI export's FNV-1a-64"
    );
    assert_finite_svg(&a, "winner");
}

/// (b) Face-class population pin: the classic 3-tone law paints
/// exactly 1,273 class-0 (star) faces lapis and 1,273 class-1 (petal)
/// faces ochre over 1 paper rect — the perfect 1:1 population split
/// the census awarded. The defensive background arm never fires, and
/// each face class clears the three-tone legibility gate (≥ 5% of the
/// painted faces); the text-only B′ proxy is exactly 1.0.
#[test]
fn b_face_class_population_pin() {
    let svg = winner_render();
    let (census, paper) = face_census(&svg);

    // The two face classes, with their exact classic-law fills.
    let n_lapis = census
        .get(&("face0".to_string(), "rgb(42,82,132)".to_string()))
        .copied()
        .unwrap_or(0);
    let n_ochre = census
        .get(&("face1".to_string(), "rgb(198,138,61)".to_string()))
        .copied()
        .unwrap_or(0);
    // The defensive background arm (class ∉ {0,1}) never fires in the
    // census — any background-painted face is a class-count drift.
    let n_bg: usize = census
        .iter()
        .filter(|(k, _)| k.0.starts_with("face"))
        .map(|(_, &c)| c)
        .sum::<usize>()
        - n_lapis
        - n_ochre;
    assert_eq!(
        n_bg, 0,
        "no face painted outside the two face classes: {census:?}"
    );
    assert_eq!(
        n_lapis, FACE0_LAPIS,
        "the class-0 (star) face count drifted from the banked census"
    );
    assert_eq!(
        n_ochre, FACE1_OCHRE,
        "the class-1 (petal) face count drifted from the banked census"
    );
    assert_eq!(
        paper, 1,
        "the paper rect count drifted from the banked census (expected 1)"
    );

    // The three-tone legibility gate: each face class a material
    // share of the painted faces (census: ≥ 5%; measured 50/50).
    let painted = n_lapis + n_ochre;
    let share_lapis = n_lapis as f64 / painted as f64;
    let share_ochre = n_ochre as f64 / painted as f64;
    assert!(
        share_lapis >= CLASS_SHARE_FLOOR,
        "the star class fell below the three-tone legibility gate: {share_lapis}"
    );
    assert!(
        share_ochre >= CLASS_SHARE_FLOOR,
        "the petal class fell below the three-tone legibility gate: {share_ochre}"
    );

    // The text-only balance proxy (the census's B′, 1 − CV over
    // per-class path counts — NOT the M177 face-width objective): the
    // perfect split is exactly 1.0.
    let bprime = balance_proxy_bprime(&[n_lapis, n_ochre])
        .expect("two non-empty face classes");
    assert!(
        (bprime - 1.0).abs() < 1e-12,
        "the text-only B′ proxy drifted from the banked 1.0000: {bprime}"
    );

    // The three distinct tones of the classic law are all present in
    // the document: lapis, ochre, and the paper charcoal.
    const LAPIS: (u8, u8, u8) = (42, 82, 132);
    const OCHRE: (u8, u8, u8) = (198, 138, 61);
    const PAPER: (u8, u8, u8) = (40, 42, 58);
    for tone in ["rgb(42,82,132)", "rgb(198,138,61)", "rgb(40,42,58)"] {
        assert!(
            svg.contains(format!("fill=\"{tone}\"").as_str()),
            "the classic 3-tone tone {tone} is missing from the render"
        );
    }

    // The palette-contrast half of the fill-class legibility gate
    // (F11 for a fill-class entry is face-class contract + palette
    // contrast — NOT the outline ΔL gate: the Fill mode paints no
    // stroke paths, so there is no outline luminance to gate on).
    // IEC 61966-2-1 relative-luminance contrast ratio
    // (L_hi + 0.05) / (L_lo + 0.05); measured 2.68 / 1.79 / 4.79
    // against the floors below — a fill-mode legibility floor that
    // the classic law clears with margin.
    let contrast = |a: (u8, u8, u8), b: (u8, u8, u8)| {
        let (hi, lo) = if iec_lum(a) >= iec_lum(b) { (a, b) } else { (b, a) };
        (iec_lum(hi) + 0.05) / (iec_lum(lo) + 0.05)
    };
    assert!(
        contrast(LAPIS, OCHRE) >= 2.0,
        "the star/petal face classes are too close in luminance: {}",
        contrast(LAPIS, OCHRE)
    );
    assert!(
        contrast(LAPIS, PAPER) >= 1.5,
        "the star faces do not lift off the paper background: {}",
        contrast(LAPIS, PAPER)
    );
    assert!(
        contrast(OCHRE, PAPER) >= 3.0,
        "the petal faces do not lift off the paper background: {}",
        contrast(OCHRE, PAPER)
    );
}

/// (c) The distinctness floor vs the bare substrate render (the
/// census of 2026-12-02, re-measured): the winner is a different
/// picture — the normalized-d multiset Jaccard is exactly 0.0 (the
/// wall-map face polygons share no shape with the tiling-mode tile
/// shapes), the set Jaccard is exactly 0.0, and both sides' census
/// counts are pinned (the baseline is byte-pinned too, so the floor is
/// only as honest as the baseline is fixed).
#[test]
fn c_distinctness_floor_vs_bare() {
    let w = winner_render();
    let base = bare_render();

    // The baseline's byte pin (the banked bare-substrate export).
    assert_eq!(
        base.len(),
        BASELINE_BYTES,
        "the baseline byte length drifted from the banked bare export"
    );
    assert_eq!(
        fnv1a64(base.as_bytes()),
        BASELINE_FNV,
        "the baseline bytes drifted from the banked bare export's FNV-1a-64"
    );

    let wm = dshape_multiset(&w);
    let bm = dshape_multiset(&base);

    assert_eq!(
        wm.values().sum::<usize>(),
        WINNER_PATHS,
        "the winner's path count drifted from the banked census"
    );
    assert_eq!(
        wm.len(),
        WINNER_DISTINCT,
        "the winner's distinct d-shape count drifted from the banked census"
    );
    assert_eq!(
        bm.values().sum::<usize>(),
        BASELINE_PATHS,
        "the baseline's path count drifted from the banked census"
    );
    assert_eq!(
        bm.len(),
        BASELINE_DISTINCT,
        "the baseline's distinct d-shape count drifted from the banked census"
    );

    let ms = jaccard_multiset(&wm, &bm);
    assert_eq!(
        ms, 0.0,
        "the d-shape multiset overlap with the bare render is nonzero: {ms} (banked 0.0)"
    );
    let st = jaccard_set(&wm, &bm);
    assert_eq!(
        st, 0.0,
        "the d-shape set overlap with the bare render is nonzero: {st} (banked 0.0)"
    );
}
