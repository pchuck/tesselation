//! Prototype-2 — "θ-search-selected two-point weave — leaderboard
//! tp-hex-ref0" — the pane entry `exp-theta-search-hex-two-point`:
//! the winner row of the θ-search v2 census (the M177/M255/M263
//! machinery) over the documented two-point freedom set of the
//! `hankin-hex-two-point` substrate (parent 30°/0.5, refined rank-0
//! point θₑ = 25.000252506123434°, δ_frac = 0.5997627517420715;
//! band balance B = 0.836901200983532, crossing density D = 0.0,
//! score_v2 = 17.309879901646795).
//!
//! Pins (re-measured and banked at 480×480 in
//! `.scratch/pane-rebuild/p2-entry/`, uptimes recorded in
//! `.scratch/pane-rebuild/p2-entry/REPORT.md`):
//!
//! * (a) re-export byte determinism: two in-process renders of the
//!   entry through the EXACT CLI export route (the θ-freedom
//!   rebuild-cells arm → the classic pipeline) are byte-identical to
//!   each other, match the banked CLI export's byte length, and carry
//!   its FNV-1a-64 (the pane's digest convention; the banked md5
//!   9132b29f4b4f4dbca11b64db05a57a92 is the external twin of these
//!   bytes);
//! * (b) distinctness floors vs the carrier's classic-outline render:
//!   the census-normalized d-shape multiset overlap stays ≤ 18.6%
//!   (measured 0.185062…), the set overlap ≤ 3.4% (measured
//!   0.033333…), and the novelty-shape count stays ≥ 100 (measured
//!   exactly 100), with the exact census counts on both sides;
//! * (c) leaderboard provenance: a fresh in-process θ v2 document
//!   (the landed `theta` subcommand's exact call order —
//!   `run_search` → `run_refinement` → `leaderboard_json_v2_with`)
//!   carries the posted row — axis two_point, substrate
//!   hankin-hex-two-point, parent {30°, 0.5} — whose refined
//!   θₑ/δ_frac and row θₑ/δ_frac equal the entry's flags at FULL
//!   FLOAT PRECISION, rank 0, with the banked score_v2/balance/
//!   n_cells; the structural census of the document (18 refined
//!   rows: 2 contact / 8 two-point / 8 motif-θ; the four hex
//!   two-point parent columns) is pinned too;
//! * (d) the legibility gate (the F11 bar, now permanent): the
//!   rendered entry's decoration stroke against the paper rect,
//!   IEC 61966-2-1 relative ΔL > 10% (measured 0.418942 — a 4.2×
//!   margin over the gate).
//!
//! The normalization for (b) is an exact port of
//! `.scratch/pane-rebuild/p2-census/census_p2.py::norm_d` (absolute
//! and relative M/L only, Z ignored, first point to the origin,
//! scaled to max-abs = 1, each coordinate rounded to 3 decimals,
//! joined `x,y;x,y;…`). Everything is text-parsed from the rendered
//! SVG — no image reads (the harness's file-based-evidence rule).

use std::collections::BTreeMap;

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::strapwork::{plan_decoration, walls, Decoration};
use tess_core::svg::{render_svg_decorated, FacePaint};
use tess_core::tiling::{Query, Tiling};
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

/// The pane entry's carrier (the published hankin-hex-two-point card,
/// Kaplan, dissertation Fig. 3.6).
const CARRIER: &str = "hankin-hex-two-point";
/// The entry's winning freedom point (leaderboard row tp-hex-ref0,
/// refined at the parent {30°, 0.5}): the exact CLI flag values.
const ENTRY_THETA: f64 = 25.000252506123434;
const ENTRY_DELTA: f64 = 0.5997627517420715;
/// The entry's wall-map contact angle (the CLI's `--strapwork 45`).
const STRAPWORK: f64 = 45.0;
/// The CLI's decoration band width default (`main.rs`: `band_w: 0.1`).
const BAND_W: f64 = 0.1;

// ---- the banked 480×480 census values (.scratch/pane-rebuild/
// p2-entry/verify/ — the two-run md5s 9132b29f… (winner) and
// 631db802… (baseline) are the external twins of these byte pins) ----

/// The winner export: 2,929,434 B, FNV-1a-64 0x1dfc8a0308cde784.
const WINNER_BYTES: usize = 2_929_434;
const WINNER_FNV: u64 = 0x1dfc8a0308cde784;
/// The winner census: 17,532 paths, 106 distinct normalized d-shapes.
const WINNER_PATHS: usize = 17_532;
const WINNER_DISTINCT: usize = 106;
/// The classic-outline baseline export: 3,247,823 B, FNV-1a-64
/// 0x3afb0753db3da9ed; census 19,660 paths, 80 distinct d-shapes.
const BASELINE_BYTES: usize = 3_247_823;
const BASELINE_FNV: u64 = 0x3afb0753db3da9ed;
const BASELINE_PATHS: usize = 19_660;
const BASELINE_DISTINCT: usize = 80;

/// The measured overlap floors (pinned with slack over the measured
/// values: multiset 0.18506245220494519, set 0.03333333333333333,
/// novelty exactly 100).
const MS_OVERLAP_CEIL: f64 = 0.186;
const SET_OVERLAP_CEIL: f64 = 0.034;
const NOVELTY_FLOOR: usize = 100;

/// The posted row's banked objective values (score_v2 = 17.309879901646795,
/// band balance B = 0.836901200983532, 13 rebuilt cells).
const SCORE_V2: f64 = 17.309879901646795;
const BALANCE: f64 = 0.836901200983532;
const N_CELLS: u64 = 13;

/// The θ v2 document's structural census: 18 refined rows — 2 contact
/// + 8 two-point + 8 motif-θ (the banked sha256-pinned artifact).
const REFINED_ROWS: usize = 18;
const TWO_POINT_ROWS: usize = 8;

// ---------------------------------------------------------------------------
// The CLI's 480×480 @ scale-1.0 export region: 20×20 world units
// centered on the origin (the census's capture size).
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

/// The export's ParamSet, derived exactly as `main.rs` derives it:
/// `default_for` the carrier's declared specs (scale 1.0, rotation
/// 0.0) and set the two similarity values explicitly.
fn params_default() -> ParamSet {
    let registry = tess_tilings::registry();
    let tiling = registry.get(CARRIER).expect("hankin-hex-two-point registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params
}

/// The pane entry's render through the EXACT CLI export route (the
/// `--two-point-theta/--two-point-delta` arm of `main.rs`): the
/// carrier's cells rebuilt through `theta_search::two_point_cells` at
/// the entry's freedom point, the registered carrier instance with
/// `cells` replaced, the SAME pipeline (walls at 45°, the Outline
/// decoration plan over the hairline-inset region, the two-tone SVG
/// emission) on the rebuilt tiles.
fn winner_render() -> String {
    let (cells, report) =
        tess_tilings::theta_search::two_point_cells(CARRIER, ENTRY_THETA, ENTRY_DELTA)
            .expect("the entry's freedom point is feasible (the banked census winner)");
    assert!(report.complete, "the θ-freedom rebuild pairing is incomplete");
    let mut rt = tess_tilings::families::islamic::hankin_hex::hankin_hex_two_point();
    rt.cells = cells;
    let params = params_default();
    let r = region_480();
    let res = rt.generate(&params, &Query { region: r });
    assert!(
        res.message.is_none(),
        "winner generation refused: {:?}",
        res.message
    );
    let plan_walls = walls(&res.tiles, STRAPWORK);
    let plan = plan_decoration(
        &plan_walls,
        BAND_W,
        Decoration::Outline,
        &r.padding(-1e-9),
    )
    .expect("the Outline plan at the entry point");
    render_svg_decorated(&r, &plan, FacePaint::TwoTone)
}

/// The carrier's CLASSIC render through the same pipeline (the
/// census baseline: the registered card's classic cells — θ = 45°,
/// δ = 0.5 — walls at 45°, the Outline decoration, the two-tone SVG).
/// This is the picture the entry must stay DISTINCT from.
fn baseline_render() -> String {
    let registry = tess_tilings::registry();
    let tiling = registry.get(CARRIER).expect("hankin-hex-two-point registered");
    let params = params_default();
    let r = region_480();
    let res = tiling.generate(&params, &Query { region: r });
    assert!(
        res.message.is_none(),
        "baseline generation refused: {:?}",
        res.message
    );
    let plan_walls = walls(&res.tiles, STRAPWORK);
    let plan = plan_decoration(
        &plan_walls,
        BAND_W,
        Decoration::Outline,
        &r.padding(-1e-9),
    )
    .expect("the Outline plan at the classic point");
    render_svg_decorated(&r, &plan, FacePaint::TwoTone)
}

// ---------------------------------------------------------------------------
// Finiteness + d-shape census helpers (the P1 kit's shape, ported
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
        let next_cmd =
            rest.find(|c: char| matches!(c, 'M' | 'm' | 'L' | 'l' | 'Z' | 'z'));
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
// The legibility helpers (the F11 bar): IEC 61966-2-1 luminance of the
// rendered stroke vs paper.
// ---------------------------------------------------------------------------

/// Parse an `rgb(r,g,b)` color token (the SVG palette's format).
fn parse_rgb(s: &str) -> Option<(u8, u8, u8)> {
    let s = s.trim();
    let inner = s.strip_prefix("rgb(")?.strip_suffix(")")?;
    let mut parts = inner.split(',');
    let r = parts.next()?.trim().parse().ok()?;
    let g = parts.next()?.trim().parse().ok()?;
    let b = parts.next()?.trim().parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((r, g, b))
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
fn iec_lum(rgb: (u8, u8, u8)) -> f64 {
    0.2126 * iec_lin(rgb.0) + 0.7152 * iec_lin(rgb.1) + 0.0722 * iec_lin(rgb.2)
}

/// The render's palette, text-parsed from the actual SVG: the single
/// decoration stroke color and the paper rect's fill.
fn palette_of(svg: &str) -> (String, String) {
    // The paper rect carries data-deco="paper"; its fill is the paper.
    let pi = svg
        .find("data-deco=\"paper\"")
        .expect("the render carries the paper rect");
    let tag_end = svg[pi..].find('>').expect("the paper rect closes");
    let tag = &svg[pi..pi + tag_end];
    let fi = tag.find("fill=\"").expect("the paper rect carries a fill");
    let fill = &tag[fi + 6..];
    let fill = fill[..fill.find('"').expect("the fill value closes")].to_string();
    // The paper rect has no stroke; the first rgb stroke is the
    // decoration's (the census inventory found exactly one).
    let si = svg
        .find("stroke=\"")
        .expect("the decoration paths carry a stroke");
    let stroke = &svg[si + 8..];
    let stroke = stroke[..stroke.find('"').expect("the stroke value closes")].to_string();
    (stroke, fill)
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
// Test (c)'s minimal hand-rolled JSON readers (the workspace carries no
// serde_json; the emitter's format is under our control — keys and
// scalar values never contain a comma or quote, so a brace-balanced
// string-aware scan is exact).
// ---------------------------------------------------------------------------

/// The brace-balanced top-level objects of the `refined_rows` array,
/// in document order (string-aware; the array's rows are flat
/// objects, so the row objects are exactly the depth-1 `{…}` spans).
fn refined_row_objects(doc: &str) -> Vec<String> {
    let key = doc
        .find("\"refined_rows\":")
        .expect("the document carries refined_rows");
    let start = key + doc[key..].find('[').expect("refined_rows is an array");
    let bytes = doc.as_bytes();
    let mut i = start + 1;
    let mut out = Vec::new();
    while i < bytes.len() {
        while i < bytes.len() && bytes[i] != b'{' && bytes[i] != b']' {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b']' {
            break;
        }
        let mut depth = 0usize;
        let mut in_str = false;
        let mut esc = false;
        let mut j = i;
        while j < bytes.len() {
            let c = bytes[j];
            if in_str {
                if esc {
                    esc = false;
                } else if c == b'\\' {
                    esc = true;
                } else if c == b'"' {
                    in_str = false;
                }
            } else if c == b'"' {
                in_str = true;
            } else if c == b'{' {
                depth += 1;
            } else if c == b'}' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            j += 1;
        }
        out.push(doc[i..=j].to_string());
        i = j + 1;
    }
    out
}

/// The raw value text of `key` in the top level of `obj`: a
/// brace-balanced span for object values, otherwise the scalar up to
/// the next `,` / `}` (strings kept quoted — the emitter's keys and
/// scalar values carry no commas or quotes).
fn json_value(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\":", key);
    let i = obj.find(&pat)?;
    let v = obj[i + pat.len()..].trim_start();
    if v.starts_with('{') {
        let bytes = v.as_bytes();
        let mut depth = 0usize;
        let mut in_str = false;
        let mut esc = false;
        let mut j = 0usize;
        while j < bytes.len() {
            let c = bytes[j];
            if in_str {
                if esc {
                    esc = false;
                } else if c == b'\\' {
                    esc = true;
                } else if c == b'"' {
                    in_str = false;
                }
            } else if c == b'"' {
                in_str = true;
            } else if c == b'{' {
                depth += 1;
            } else if c == b'}' {
                depth -= 1;
                if depth == 0 {
                    return Some(v[..=j].to_string());
                }
            }
            j += 1;
        }
        None
    } else {
        let end = v.find([',', '}']).unwrap_or(v.len());
        Some(v[..end].trim().to_string())
    }
}

/// An f64 field — `json_f` emits `format!("{v}")` (the shortest
/// round-trip), so `parse` recovers the EXACT bits.
fn json_f64(obj: &str, key: &str) -> Option<f64> {
    json_value(obj, key)?.parse().ok()
}

fn json_u64(obj: &str, key: &str) -> Option<u64> {
    json_value(obj, key)?.parse().ok()
}

fn json_s(obj: &str, key: &str) -> Option<String> {
    let v = json_value(obj, key)?;
    v.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .map(|s| s.to_string())
}

// ---------------------------------------------------------------------------
// The pins
// ---------------------------------------------------------------------------

/// (a) Re-export byte determinism: two in-process renders through the
/// exact CLI route agree byte-for-byte, and both match the banked CLI
/// export's byte length and FNV-1a-64 — the in-process render IS the
/// CLI export (the banked md5 9132b29f… is the external twin).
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

/// (b) The distinctness floors vs the carrier's classic-outline
/// render (the census of 2026-12-02, re-measured): the winner stays a
/// different picture — the overlap ceilings hold with slack, the
/// novelty floor holds exactly at the banked count, and both sides'
/// census counts are pinned (the baseline is byte-pinned too, so the
/// floors are only as honest as the baseline is fixed).
#[test]
fn b_distinctness_floors_vs_classic() {
    let w = winner_render();
    let base = baseline_render();

    // The baseline's byte pin (the banked classic-outline export).
    assert_eq!(
        base.len(),
        BASELINE_BYTES,
        "the baseline byte length drifted from the banked classic-outline export"
    );
    assert_eq!(
        fnv1a64(base.as_bytes()),
        BASELINE_FNV,
        "the baseline bytes drifted from the banked classic-outline export's FNV-1a-64"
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
    assert!(
        ms <= MS_OVERLAP_CEIL,
        "the d-shape multiset overlap with the classic render rose above the floor: {ms} (banked 0.185062)"
    );
    let st = jaccard_set(&wm, &bm);
    assert!(
        st <= SET_OVERLAP_CEIL,
        "the d-shape set overlap with the classic render rose above the floor: {st} (banked 0.033333)"
    );
    let novel = wm.keys().filter(|k| !bm.contains_key(*k)).count();
    assert!(
        novel >= NOVELTY_FLOOR,
        "the novelty-shape count against the classic render fell below the floor: {novel} (banked 100)"
    );
}

/// (c) Leaderboard provenance: a fresh in-process θ v2 document (the
/// landed `theta` subcommand's exact call order) carries the posted
/// row — axis two_point, substrate hankin-hex-two-point, parent
/// {30°, 0.5} — whose refined and row θₑ/δ_frac equal the entry's
/// flags at FULL FLOAT PRECISION (the emitter's shortest-round-trip
/// format recovers the exact bits), rank 0, with the banked
/// score_v2 / balance / n_cells; the document's structural census is
/// pinned too.
#[test]
fn c_leaderboard_provenance_pin() {
    use tess_tilings::theta_search::{
        leaderboard_json_v2_with, run_refinement, run_search, CONTACT_CHECK_IDS,
    };
    // The landed `theta_v2_document` call order (main.rs).
    let outcome = run_search(&CONTACT_CHECK_IDS, &tess_tilings::sweep::REGION);
    let refined = run_refinement(&outcome, &tess_tilings::sweep::REGION);
    assert_eq!(refined.len(), REFINED_ROWS, "the refined row count");
    let doc = leaderboard_json_v2_with(&outcome, &refined);

    let rows = refined_row_objects(&doc);
    assert_eq!(rows.len(), REFINED_ROWS, "the document carries 18 refined rows");

    // The structural census: 2 contact / 8 two-point / 8 motif-θ.
    let two_point = rows
        .iter()
        .filter(|r| json_s(r, "axis").as_deref() == Some("two_point"))
        .count();
    assert_eq!(two_point, TWO_POINT_ROWS, "the two-point refined row count");

    // The two-point hex rows: four parent columns (θ ∈ 30/35/40/45,
    // all δ = 0.5); the posted row is the parent-30 one.
    let hex: Vec<&String> = rows
        .iter()
        .filter(|r| {
            json_s(r, "axis").as_deref() == Some("two_point")
                && json_s(r, "substrate_id").as_deref() == Some(CARRIER)
        })
        .collect();
    assert_eq!(hex.len(), 4, "four parent columns on the two-point hex axis");
    let mut parents: Vec<(f64, f64)> = hex
        .iter()
        .map(|r| {
            let p = json_value(r, "parent").expect("the row carries a parent object");
            (
                json_f64(&p, "theta_e_deg").expect("the parent's θ"),
                json_f64(&p, "delta_frac").expect("the parent's δ"),
            )
        })
        .collect();
    parents.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(
        parents,
        vec![(30.0, 0.5), (35.0, 0.5), (40.0, 0.5), (45.0, 0.5)],
        "the two-point hex parent grid drifted"
    );

    let posted = hex
        .iter()
        .find(|r| {
            let p = json_value(r, "parent").expect("the row carries a parent object");
            json_f64(&p, "theta_e_deg") == Some(30.0)
                && json_f64(&p, "delta_frac") == Some(0.5)
        })
        .expect("the posted row (parent 30°/0.5) is in the document");
    let refined_obj = json_value(posted, "refined").expect("the posted row's refined object");
    let row_obj = json_value(posted, "row").expect("the posted row's row object");

    // Full-precision agreement with the entry's flags (the pane's
    // flags ARE these coordinates, bit for bit).
    assert_eq!(
        json_f64(&refined_obj, "theta_e_deg"),
        Some(ENTRY_THETA),
        "the refined θₑ drifted from the entry's --two-point-theta"
    );
    assert_eq!(
        json_f64(&refined_obj, "delta_frac"),
        Some(ENTRY_DELTA),
        "the refined δ_frac drifted from the entry's --two-point-delta"
    );
    assert_eq!(
        json_f64(&row_obj, "theta_e_deg"),
        Some(ENTRY_THETA),
        "the row θₑ drifted from the entry's --two-point-theta"
    );
    assert_eq!(
        json_f64(&row_obj, "delta_frac"),
        Some(ENTRY_DELTA),
        "the row δ_frac drifted from the entry's --two-point-delta"
    );
    assert_eq!(json_u64(&row_obj, "rank"), Some(0), "the posted row is rank 0");
    assert_eq!(
        json_f64(&row_obj, "score_v2"),
        Some(SCORE_V2),
        "score_v2 drifted from the banked winner"
    );
    assert_eq!(
        json_f64(&row_obj, "balance"),
        Some(BALANCE),
        "the band balance drifted from the banked winner"
    );
    assert_eq!(json_u64(&row_obj, "n_cells"), Some(N_CELLS), "n_cells drifted");
}

/// (d) The legibility gate (the F11 bar, now permanent): the rendered
/// entry's decoration stroke against its paper, IEC 61966-2-1
/// relative ΔL > 10%. Measured from the ACTUAL render: stroke
/// rgb(30,30,46) (L = 0.014018) on paper rgb(40,42,58) (L =
/// 0.024125) — relative ΔL 0.418942, a 4.2× margin over the gate.
/// Both palette values are pinned, so a palette change fails here,
/// not in the user's eyes.
#[test]
fn d_legibility_gate() {
    let svg = winner_render();
    let (stroke, paper) = palette_of(&svg);
    assert_eq!(
        stroke, "rgb(30,30,46)",
        "the decoration stroke palette drifted"
    );
    assert_eq!(paper, "rgb(40,42,58)", "the paper palette drifted");
    let ls = iec_lum(parse_rgb(&stroke).expect("the stroke parses as rgb"));
    let lp = iec_lum(parse_rgb(&paper).expect("the paper parses as rgb"));
    let rel = (ls - lp).abs() / ls.max(lp);
    assert!(
        rel > 0.10,
        "the legibility gate failed: relative ΔL {rel} (stroke L={ls}, paper L={lp}; banked 0.418942)"
    );
}
