//! C2 construction column (islamic expansion, phase 2 — design doc
//! `.scratch/islamic-phase2/DESIGN-PHASE2.md` §0, verdict REACHABLE).
//!
//! The construction render **drops the generic δ-ray wall layer
//! entirely** and emits the medallion chord layer (`Tiling::extra_walls`)
//! as **full supporting lines clipped to the view bbox**, restricted to
//! an orientation-class set **S containing none of the three forbidden
//! consecutive triples** {(165°,0°,15°), (45°,60°,75°), (105°,120°,135°)}
//! (class indices {(11,0,1), (3,4,5), (7,8,9)}). The resulting wall map
//! is δ-free: every wall derives from the medallion record geometry
//! alone, and the `--strapwork DEG` contact angle does not enter it.
//!
//! The pipeline (each step ported from the pinned spike
//! `.scratch/islamic-phase2/c1.py`, engine-exact split included):
//!
//! 1. [`canonical_lines`] — merge exactly-collinear chords into
//!    canonical full lines (7-decimal normal-form keys; the fused-map
//!    dedup convention makes the output permutation-independent).
//! 2. [`angle_class`] — the orientation class of a canonical line:
//!    multiples of 15° mod 180; an off-grid direction is `None`
//!    (unreachable on the honeycomb arrangement, measured: every
//!    canonical line of the 6,096-chord full-region emission sits on
//!    the 15° grid).
//! 3. class filter — keep lines whose class is in S.
//! 4. [`clip_line`] — clip each kept line to the view bbox (corner
//!    grazers may clip to nothing and are dropped).
//! 5. the engine's own split pass over the bare layer with **no
//!    generic base** ([`crate::strapwork::fuse_extra`]) — the
//!    injection shape the spike validated against the engine
//!    (`split_arrangement` ≡ `fuse_layers(∅, segs)`, 39,776 = 39,776
//!    identical on the all-classes pilot window).
//!
//! Steps 1–4 never re-place a chord: every output line passes through
//! the chords' own supporting line (extension, not re-placement), and
//! the three semantic gate sites in `strapwork.rs` are untouched — the
//! construction render changes only the wall set flowing into the
//! planner.
//!
//! Measured anchors (spike, full region (−15,−10)×(15,10) — the CLI
//! default view at scale 1 on a 1200×800 canvas): 6,096 chords over
//! the 2,189-tile slice dedup to 3,342 canonical lines with class
//! census {0: 42, 4: 72, 8: 72, others 526 each} (only the nine
//! classes {0,1,3,4,5,7,8,9,11} ever occur); S = {0°,60°,120°} keeps
//! 186 lines (2 corner grazers clip to zero), and the split map has
//! 12,520 walls, 6,168 core vertices — every one a clean deg-4 Joint —
//! and 80 strands with the full gate battery green (opens=0, odds3=0,
//! fill_odd=0, bads=0, not2=0, parity=ok).

use std::collections::BTreeMap;

use crate::geometry::{BBox, Vec2};
use crate::strapwork::Wall;

/// Degenerate-segment threshold (world units) — same convention as the
/// engine's `EPS_EDGE`: a chord shorter than this carries no line.
const EPS_EDGE: f64 = 1e-12;

/// A canonical full line: `a` a point on the line (a float-exact chord
/// endpoint — the longest merged chord's start, the spike's choice),
/// `u` the unit direction (sign-canonicalized with the normal form),
/// `chords` the number of chords merged onto the line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanonLine {
    pub a: Vec2,
    pub u: Vec2,
    pub chords: usize,
}

/// Round to the 7-decimal canonicalization grid as a scaled integer
/// (the dedup key). Integer keys keep the ordering total (f64 has no
/// `Ord`) and normalize −0.0 to 0.
fn r7i(v: f64) -> i64 {
    (v * 1e7).round() as i64
}

/// Internal merge record: the canonical line plus its anchor chord's
/// length (the spike keeps the longest chord's start point as `a`).
#[derive(Debug, Clone, Copy)]
struct LineAcc {
    line: CanonLine,
    len: f64,
}

/// Merge exactly-collinear chords into canonical full lines.
///
/// Two chords share a line iff their canonical normal forms —
/// `(n·x) = c` with `n` the left-normal of the unit direction, all
/// three components rounded onto the 7-decimal grid — agree after the
/// sign canonicalization that keeps the lexicographically smaller of
/// `(n, c)` and `(−n, −c)` (the spike's `k1`/`k2` rule; the flip also
/// fixes the stored direction sign). The stored anchor point comes
/// from the longest merged chord (strictly longer replaces; ties keep
/// the first seen), mirroring `dedup_lines` in the spike. Output is in
/// key order (a `BTreeMap` walk), so the result is permutation-
/// independent for a fixed chord set.
pub fn canonical_lines(chords: &[Wall]) -> Vec<CanonLine> {
    let mut lines: BTreeMap<(i64, i64, i64), LineAcc> = BTreeMap::new();
    for w in chords {
        let dx = w.b.x - w.a.x;
        let dy = w.b.y - w.a.y;
        let len = (dx * dx + dy * dy).sqrt();
        if len <= EPS_EDGE {
            continue;
        }
        let (mut ux, mut uy) = (dx / len, dy / len);
        let (nx, ny) = (-uy, ux);
        let c = nx * w.a.x + ny * w.a.y;
        let k1 = (r7i(nx), r7i(ny), r7i(c));
        let k2 = (-k1.0, -k1.1, -k1.2);
        let (key, flip) = if k2 < k1 { (k2, true) } else { (k1, false) };
        if flip {
            ux = -ux;
            uy = -uy;
        }
        match lines.get_mut(&key) {
            None => {
                lines.insert(
                    key,
                    LineAcc {
                        line: CanonLine {
                            a: w.a,
                            u: Vec2::new(ux, uy),
                            chords: 1,
                        },
                        len,
                    },
                );
            }
            Some(acc) => {
                acc.line.chords += 1;
                if len > acc.len {
                    acc.len = len;
                    acc.line.a = w.a;
                    acc.line.u = Vec2::new(ux, uy);
                }
            }
        }
    }
    lines.into_values().map(|acc| acc.line).collect()
}

/// The orientation class of a canonical line: multiples of 15° mod
/// 180, class `k` at `15k°`. `None` for a direction off the 15° grid
/// (tolerance 1e-6 — the spike's anomaly guard; unreachable on the
/// honeycomb arrangement, where every canonical line sits on the grid).
pub fn angle_class(line: &CanonLine) -> Option<u8> {
    let ang = line.u.y.atan2(line.u.x).to_degrees().rem_euclid(180.0);
    let cls = ((ang / 15.0).round() as i64).rem_euclid(12) as u8;
    let err = (ang - 15.0 * cls as f64).abs();
    if err.min(180.0 - err) > 1e-6 {
        return None;
    }
    Some(cls)
}

/// Clip the line `a + t·u` to the region bbox; `Some((s0, s1))` are the
/// parameter bounds of the inside span, `None` when the line misses the
/// bbox or only grazes it (degenerate span ≤ 1e-9 — the spike's
/// corner-grazer guard; 22 lines clip to zero at the full region).
pub fn clip_line(a: Vec2, u: Vec2, region: &BBox) -> Option<(f64, f64)> {
    let (mut s0, mut s1) = (f64::NEG_INFINITY, f64::INFINITY);
    for (p, uv, lo, hi) in [
        (a.x, u.x, region.min.x, region.max.x),
        (a.y, u.y, region.min.y, region.max.y),
    ] {
        if uv.abs() < 1e-15 {
            if p < lo || p > hi {
                return None;
            }
            continue;
        }
        let (mut t0, mut t1) = ((lo - p) / uv, (hi - p) / uv);
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        s0 = s0.max(t0);
        s1 = s1.min(t1);
    }
    if s1 - s0 <= 1e-9 {
        return None;
    }
    Some((s0, s1))
}

/// The C2 construction wall set: the chords' canonical full lines
/// restricted to the class set `classes` (orientation classes, 0..12),
/// clipped to `region`, and split with the engine's own pass over the
/// bare layer — **no generic δ-ray base** (the construction map is
/// δ-free). Off-class lines, lines off the 15° grid and corner grazers
/// that clip to nothing contribute nothing.
pub fn construction_walls(chords: &[Wall], region: &BBox, classes: &[u8]) -> Vec<Wall> {
    let lines = canonical_lines(chords);
    let mut segs: Vec<Wall> = Vec::new();
    for line in &lines {
        let Some(cls) = angle_class(line) else {
            continue;
        };
        if !classes.contains(&cls) {
            continue;
        }
        if let Some((t0, t1)) = clip_line(line.a, line.u, region) {
            segs.push(Wall {
                a: Vec2::new(line.a.x + line.u.x * t0, line.a.y + line.u.y * t0),
                b: Vec2::new(line.a.x + line.u.x * t1, line.a.y + line.u.y * t1),
            });
        }
    }
    crate::strapwork::fuse_extra(&segs)
}

/// The three forbidden consecutive orientation-class triples (class
/// indices, 15° each): three consecutive classes meet three-at-a-point
/// on the medallion-line arrangement, and the interlace gate's not2
/// clause refuses that map (the spike measured 5,214 exact 3-line
/// concurrences for the all-9-class set). A reaching class set S must
/// contain none of them; the default axis grid {0,4,8} contains none.
pub const FORBIDDEN_TRIPLES: [(u8, u8, u8); 3] = [(11, 0, 1), (3, 4, 5), (7, 8, 9)];

/// The default class set: the axis grid {0°, 60°, 120°} — the
/// measured-clean full-region cell (12,520 walls / 6,168 core Joints /
/// 80 strands / parity ok).
pub const DEFAULT_CLASSES: [u8; 3] = [0, 4, 8];

/// The allowed class indices on the honeycomb arrangement: exactly the
/// nine classes a triple-free set can draw from (classes 2, 6, 10 —
/// 30°/90°/150° — carry no canonical line; measured class census on
/// the full region: {0: 42, 4: 72, 8: 72, 1/3/5/7/9/11: 526 each}).
pub const ARRANGEMENT_CLASSES: [u8; 9] = [0, 1, 3, 4, 5, 7, 8, 9, 11];

/// Parse and validate a `--construction-classes` value: a
/// comma-separated list of degrees, each a multiple of 15 in
/// [0, 180), no duplicates, and — as a set — containing none of the
/// three [`FORBIDDEN_TRIPLES`]. Returns the class indices sorted.
/// Every failure is a named parse error carrying the raw value.
pub fn parse_classes(v: &str) -> Result<Vec<u8>, String> {
    let mut classes: Vec<u8> = Vec::new();
    for tok in v.split(',') {
        let deg: f64 = tok.trim().parse().map_err(|_| {
            format!("bad --construction-classes '{v}': '{tok}' is not a number")
        })?;
        if !deg.is_finite() || deg < 0.0 || deg >= 180.0 || (deg % 15.0) != 0.0 {
            return Err(format!(
                "bad --construction-classes '{v}': degree {deg} is not a multiple of 15 in [0, 180)"
            ));
        }
        let cls = (deg / 15.0) as u8;
        if classes.contains(&cls) {
            return Err(format!(
                "bad --construction-classes '{v}': duplicate degree {deg}"
            ));
        }
        classes.push(cls);
    }
    classes.sort_unstable();
    for &(a, b, c) in &FORBIDDEN_TRIPLES {
        if classes.contains(&a) && classes.contains(&b) && classes.contains(&c) {
            let deg = |k: u8| 15 * k as u32;
            return Err(format!(
                "bad --construction-classes '{v}': degrees {}, {} and {} form a forbidden consecutive triple (three consecutive 15° classes meet three-at-a-point and the not2 gate refuses that map; drop one class of the triple)",
                deg(a),
                deg(b),
                deg(c)
            ));
        }
    }
    Ok(classes)
}

/// The orientation classes the carrier's chords actually draw: the
/// set of classes that appear in the canonical lines of the raw
/// chord layer — the same canonical-line data the class filter is
/// applied to. Classes absent from this set carry no canonical line
/// on this carrier; the gate derives the empty set from this alphabet
/// (never a hardcoded list — the alphabet is a property of the
/// carrier's data, not of the module).
pub fn arrangement_alphabet(chords: &[Wall]) -> Vec<u8> {
    let lines = canonical_lines(chords);
    let mut classes: Vec<u8> = lines.iter().filter_map(angle_class).collect();
    classes.sort_unstable();
    classes.dedup();
    classes
}

/// The classes in `classes` that carry no canonical line on this
/// chord layer — the empty classes. Empty iff every class in the set
/// draws, which is exactly the mixed-set case the render must keep:
/// an off-arrangement class is a harmless filter, never a refusal.
pub fn empty_classes(chords: &[Wall], classes: &[u8]) -> Vec<u8> {
    let alphabet = arrangement_alphabet(chords);
    classes
        .iter()
        .copied()
        .filter(|c| !alphabet.contains(c))
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;

    fn wall(ax: f64, ay: f64, bx: f64, by: f64) -> Wall {
        Wall {
            a: Vec2::new(ax, ay),
            b: Vec2::new(bx, by),
        }
    }

    // ---- canonical_lines ------------------------------------------------

    #[test]
    fn canonical_lines_merge_collinear_and_canonicalize_sign() {
        // Two chords on the same horizontal line y=1 (emitted in both
        // endpoint orders) merge into one canonical line.
        let lines = canonical_lines(&[
            wall(-1.0, 1.0, 2.0, 1.0),
            wall(3.0, 1.0, 0.5, 1.0),
        ]);
        assert_eq!(lines.len(), 1, "exactly-collinear chords share a line");
        let l = &lines[0];
        assert_eq!(l.chords, 2);
        assert!((l.u.y).abs() < 1e-12, "horizontal direction");
        // Sign canonicalization: the lexicographically smaller normal
        // form of a horizontal line is n = (0, −1) (n.y = −1 < +1), so
        // the canonical direction points −x. The sign is deterministic
        // and class-neutral (a class reads the direction mod 180°).
        assert!(l.u.x < 0.0, "canonical direction sign, got {:?}", l.u);
        // The anchor is the longest chord's start: (−1,1) has length 3,
        // (3,1)→(0.5,1) has length 2.5.
        assert_eq!((l.a.x, l.a.y), (-1.0, 1.0));

        // Reversing one chord's endpoints must not change the line set.
        let flipped = canonical_lines(&[wall(2.0, 1.0, -1.0, 1.0)]);
        assert_eq!(flipped.len(), 1);
        assert_eq!(flipped[0].u, l.u, "endpoint order fixes no direction");
        assert_eq!(flipped[0].chords, 1);
    }

    #[test]
    fn canonical_lines_keep_parallel_distinct_and_drop_degenerate() {
        // Two parallel lines at y=1 and y=1.0000001 (distinct at the
        // 7-decimal grid) stay distinct; a zero-length chord drops.
        let lines = canonical_lines(&[
            wall(0.0, 1.0, 1.0, 1.0),
            wall(0.0, 1.0000001, 1.0, 1.0000001),
            wall(5.0, 5.0, 5.0, 5.0),
        ]);
        assert_eq!(lines.len(), 2, "distinct parallels never merge");
        assert_eq!(
            lines.iter().map(|l| l.chords).sum::<usize>(),
            2,
            "the degenerate chord is dropped"
        );
    }

    // ---- angle_class -----------------------------------------------------

    #[test]
    fn angle_class_covers_the_15_degree_grid() {
        for k in 0..12u8 {
            let rad = (15.0 * k as f64).to_radians();
            let line = CanonLine {
                a: Vec2::new(0.0, 0.0),
                u: Vec2::new(rad.cos(), rad.sin()),
                chords: 1,
            };
            assert_eq!(angle_class(&line), Some(k), "class of {:+} deg", 15 * k as i32);
        }
        // Off-grid directions are anomalies (None) — unreachable on the
        // honeycomb arrangement, but the guard must stay honest.
        let off = CanonLine {
            a: Vec2::new(0.0, 0.0),
            u: Vec2::new(1.0f64.to_radians().cos(), 1.0f64.to_radians().sin()),
            chords: 1,
        };
        assert_eq!(angle_class(&off), None, "1 deg is off the 15 deg grid");
    }

    // ---- clip_line -------------------------------------------------------

    #[test]
    fn clip_line_spans_and_grazers() {
        let region = BBox::new(Vec2::new(-10.0, -5.0), Vec2::new(10.0, 5.0));
        // Horizontal line y=0 crosses the whole box: x in [−10, 10].
        let (t0, t1) = clip_line(Vec2::new(-100.0, 0.0), Vec2::new(1.0, 0.0), &region)
            .expect("the axis line crosses the box");
        assert_eq!((t0, t1), (90.0, 110.0));
        // Diagonal y=x: enters at (−5,−5), exits at (5,5).
        let (t0, t1) = clip_line(Vec2::new(0.0, 0.0), Vec2::new(1.0, 1.0), &region)
            .expect("the diagonal crosses the box");
        assert_eq!((t0, t1), (-5.0, 5.0));
        // A line parallel to x at y=6 misses the box entirely.
        assert_eq!(
            clip_line(Vec2::new(0.0, 6.0), Vec2::new(1.0, 0.0), &region),
            None,
            "outside span is refused"
        );
        // A vertical tangent lying ON the box edge x=10 is not a
        // grazer: the edge itself is inside, so the span covers it.
        let (t0, t1) = clip_line(Vec2::new(10.0, 0.0), Vec2::new(0.0, 1.0), &region)
            .expect("the box-edge line spans the edge");
        assert_eq!((t0, t1), (-5.0, 5.0));
        // A true corner grazer: direction (1, −1) through the corner
        // (10, 5) touches the box in exactly that point (the box is
        // strictly on one side of the line) — degenerate span, None.
        assert_eq!(
            clip_line(Vec2::new(10.0, 5.0), Vec2::new(1.0, -1.0), &region),
            None,
            "the corner grazer clips to nothing"
        );
    }

    // ---- class-set validation -------------------------------------------

    #[test]
    fn parse_classes_accepts_grid_sets_and_defaults() {
        assert_eq!(parse_classes("0,60,120").unwrap(), vec![0, 4, 8]);
        assert_eq!(parse_classes("15").unwrap(), vec![1]);
        assert_eq!(parse_classes("165,0,45").unwrap(), vec![0, 3, 11]);
        // Whitespace around tokens is tolerated; the set sorts.
        assert_eq!(parse_classes(" 60 , 0 ").unwrap(), vec![0, 4]);
        // 180 is out of [0, 180) — class 0 must be spelled 0.
        assert!(parse_classes("180").is_err());
    }

    #[test]
    fn parse_classes_refuses_each_forbidden_triple_by_name() {
        for (a, b, c) in FORBIDDEN_TRIPLES {
            let v = format!("{},{},{}", 15 * a as u32, 15 * b as u32, 15 * c as u32);
            let err = parse_classes(&v).unwrap_err();
            assert!(
                err.contains(&v) && err.contains("forbidden consecutive triple"),
                "triple {v} must be refused by name, got {err:?}"
            );
        }
        // A wrapping triple across 180 must refuse too: 165,0,15.
        let err = parse_classes("165,0,15").unwrap_err();
        assert!(err.contains("forbidden consecutive triple"), "{err:?}");
        // A pair inside a forbidden triple stays legal.
        assert!(parse_classes("165,0").is_ok());
        assert!(parse_classes("0,15").is_ok());
    }

    #[test]
    fn parse_classes_refuses_off_grid_and_duplicates() {
        // Off-grid degrees.
        for bad in ["47.5", "10", "1e30"] {
            let err = parse_classes(bad).unwrap_err();
            assert!(
                err.contains("multiple of 15 in [0, 180)"),
                "off-grid {bad} must be refused by name, got {err:?}"
            );
        }
        // Non-numeric token.
        let err = parse_classes("0,abc").unwrap_err();
        assert!(err.contains("'abc' is not a number"), "{err:?}");
        // Duplicates.
        let err = parse_classes("60,60").unwrap_err();
        assert!(
            err.contains("duplicate degree 60"),
            "duplicates must be refused by name, got {err:?}"
        );
        // Same class spelled in two ways is still a duplicate.
        let err = parse_classes("60,60.0").unwrap_err();
        assert!(err.contains("duplicate degree"), "{err:?}");
    }

    // ---- arrangement_alphabet / empty_classes (the all-empty gate) ----

    // A synthetic axis-grid chord set: class 0 (0°), class 4 (60°) and
    // class 8 (120°), plus a degenerate chord that must drop. The
    // alphabet is exactly {0, 4, 8} — deduped and sorted, never the
    // 12-class grid, never a hardcoded carrier list.
    fn axis_chords() -> Vec<Wall> {
        let dir = |deg: f64| Vec2::new(deg.to_radians().cos(), deg.to_radians().sin());
        let chord = |deg: f64, off: f64| {
            let u = dir(deg);
            wall(off, off * 0.5, off + u.x, off * 0.5 + u.y)
        };
        vec![
            chord(0.0, 1.0),
            chord(60.0, 2.0),
            chord(120.0, 3.0),
            wall(5.0, 5.0, 5.0, 5.0),
        ]
    }

    #[test]
    fn arrangement_alphabet_is_the_classes_the_chords_actually_draw() {
        let chords = axis_chords();
        assert_eq!(
            arrangement_alphabet(&chords),
            vec![0, 4, 8],
            "the alphabet is the classes the chords draw, deduped and sorted"
        );
        // A chord at a class not on the grid is anomalous (None) — the
        // alphabet never invents a class the chords do not draw.
        let off_grid = wall(0.0, 0.0, 1.0 * 5.0f64.to_radians().cos(), 1.0 * 5.0f64.to_radians().sin());
        assert_eq!(
            arrangement_alphabet(&[off_grid]),
            Vec::<u8>::new(),
            "an off-grid chord carries no class at all"
        );
        assert!(
            arrangement_alphabet(&[]).is_empty(),
            "no chords means no alphabet"
        );
    }

    #[test]
    fn empty_classes_finds_only_classes_that_draw_nothing() {
        let chords = axis_chords();
        // The all-empty triple and the singles: every class in the
        // set is off the axis grid.
        assert_eq!(empty_classes(&chords, &[2, 6, 10]), vec![2, 6, 10]);
        assert_eq!(empty_classes(&chords, &[2]), vec![2]);
        assert_eq!(empty_classes(&chords, &[6]), vec![6]);
        assert_eq!(empty_classes(&chords, &[10]), vec![10]);
        // The default axis grid draws: nothing is empty.
        assert!(empty_classes(&chords, &[0, 4, 8]).is_empty());
        // A mixed set: the off-arrangement class stays a harmless
        // filter — the render must keep it, so it must NOT refuse.
        assert_eq!(empty_classes(&chords, &[2, 4]), vec![2]);
        assert_eq!(empty_classes(&chords, &[0, 4, 2]), vec![2]);
    }

    // ---- the reaching-family combinatorics (spike §0 / review V2) -------

    #[test]
    fn triple_free_family_enumeration_matches_the_pinned_counts() {
        // The 9 arrangement classes; count triple-free subsets by size.
        let allowed = ARRANGEMENT_CLASSES;
        let triple_free = |set: &[u8]| {
            FORBIDDEN_TRIPLES
                .iter()
                .all(|&(a, b, c)| !set.contains(&a) || !set.contains(&b) || !set.contains(&c))
        };
        let mut by_size = [0usize; 13];
        let mut total = 0usize;
        let mut maximal = Vec::new();
        for mask in 0..1u32 << 9 {
            let set: Vec<u8> = (0..9u8)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| allowed[i as usize])
                .collect();
            if triple_free(&set) {
                if !set.is_empty() {
                    total += 1;
                }
                by_size[set.len()] += 1;
                if set.len() == 6 {
                    maximal.push(set);
                }
            }
        }
        assert_eq!(
            &by_size[1..7],
            &[9, 36, 81, 108, 81, 27],
            "triple-free counts by size 1..=6 (sizes 1–6)"
        );
        assert_eq!(by_size[7], 0, "no size-7+ subset is triple-free");
        assert_eq!(by_size[0], 1, "the empty set is trivially triple-free");
        assert_eq!(total, 342, "9 + 36 + 81 + 108 + 81 + 27 (nonempty)");
        // 270 = the sizes 3 + 4 + 5 (the review's V2 identity).
        assert_eq!(by_size[3] + by_size[4] + by_size[5], 270);
        // The 27 maximal families are exactly the size-6 sets: the
        // three forbidden triples are disjoint and live inside the 9
        // arrangement classes, so breaking all three while keeping six
        // classes means dropping exactly one class from each triple —
        // a transversal, 3×3×3 = 27 of them. (Adding any dropped class
        // back would complete its triple, so each is truly maximal.)
        assert_eq!(maximal.len(), 27);
        for set in &maximal {
            let dropped: Vec<u8> = ARRANGEMENT_CLASSES
                .iter()
                .filter(|c| !set.contains(c))
                .copied()
                .collect();
            assert_eq!(dropped.len(), 3);
            for &(a, b, c) in &FORBIDDEN_TRIPLES {
                let hits = dropped.iter().filter(|d| **d == a || **d == b || **d == c).count();
                assert_eq!(
                    hits, 1,
                    "a maximal family drops exactly one class of each forbidden triple (set {set:?}, dropped {dropped:?}, triple ({a},{b},{c}))"
                );
            }
        }
        // Every class set the pipeline accepts (S may also be smaller
        // than the arrangement) — the default axis grid is one of the
        // reaching families' subsets and is triple-free.
        assert!(triple_free(&DEFAULT_CLASSES));
    }
}
