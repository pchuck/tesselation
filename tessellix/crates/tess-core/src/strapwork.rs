//! Hankin polygons-in-contact (PIC) strapwork **layer mode** (M57).
//!
//! The general engine behind the registered PIC partition tilings
//! (`pic-4-8-8`, `pic-3-6-3-6`, `pic-3-12-12` in `tess-tilings`): given
//! the tiles of an *arbitrary* host tiling and a contact angle δ, it
//! computes the wall network the PIC construction lays over that host —
//! an overlay for rendering, not a registered partition. All arithmetic
//! is f64 (hosts are arbitrary generators); exactness is asserted only
//! where the host is exact, and the three canonical substrates tie this
//! engine to the tiling-mode modules below.
//!
//! ## Construction
//!
//! For every edge midpoint M of every tile, two wall rays depart into
//! that tile at contact angle δ to the edge, symmetric about the inward
//! normal (the same convention as the PIC modules: δ measured from the
//! edge, so δ = 90° runs along the normal). Each ray travels to the tile
//! boundary; the adjacent tile across the edge fires the point-reflected
//! pair at the shared midpoint, so every wall is **continuous across the
//! edge, straight through at M**. Inside its tile a ray is split at
//! every crossing with another ray of the same tile, and each piece
//! between consecutive events (start, crossings, boundary exit) is
//! emitted as one [`Wall`].
//!
//! Crossing-splitting, not first-crossing termination, is what the
//! ground truth demands: the registered partitions cut strands at every
//! crossing — the rosette core of `pic-4-8-8` (octagon edges) and of
//! `pic-3-6-3-6` / `pic-3-12-12` (hexagon / dodecagon edges) is bounded
//! by the chord segments *between two crossings*, which a ray that stops
//! at its first crossing would never emit. The per-tile network is the
//! full strand from midpoint to boundary exit, segmented at crossings;
//! rays therefore terminate at the boundary (rule (b)), and a crossing
//! only ever subdivides (rule (a) refined — PIC modules are ground
//! truth per PROPOSED #14).
//!
//! ## Numerical guards
//!
//! * Tiles with < 3 vertices, or with twice-signed-area below
//!   `1e-12 · scale²` (collinear/degenerate), are skipped; zero-length
//!   edges fire no rays.
//! * Rays whose unit directions satisfy `|d₁ × d₂| < 1e-9` are treated
//!   as parallel and produce no crossing event. This also covers the
//!   collinear case that occurs everywhere: the two ends of one strand
//!   (`M → M'` and `M' → M`) overlap on the same line, and the identical
//!   pieces they emit are removed by the deduplication grid below rather
//!   than turned into spurious split points.
//! * A crossing counts only strictly inside both spans (margin
//!   `1e-9 · tile scale`), events closer than `1e-8 · tile scale` merge
//!   (multi-strand crossings), and pieces shorter than the start margin
//!   are dropped. A boundary hit at `s ≤ 1e-9 · scale` is the ray's own
//!   starting midpoint, never an exit.
//!
//! ## Determinism
//!
//! [`walls`] is a pure function of `(tiles, δ)` — no hidden state, no
//! RNG — and its output is ordered and deduplicated through a
//! [`BTreeMap`] keyed on the segment endpoints rounded to a 1e-6 grid
//! (endpoint-canonical, order- and direction-independent), so the
//! emitted vector is identical across calls on identical input.

use std::collections::{BTreeMap, HashSet};

use crate::geometry::{signed_area, BBox, Vec2};
use crate::params::ParamSet;
use crate::tiling::{Query, Tile, Tiling, TilingResult};

/// One strapwork wall piece: the segment from `a` to `b`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    pub a: Vec2,
    pub b: Vec2,
}

impl Wall {
    pub fn length(&self) -> f64 {
        (self.b - self.a).length()
    }
}

/// Edges shorter than this (world units) are degenerate; no midpoint ray.
const EPS_EDGE: f64 = 1e-12;
/// Near-parallel guard on unit ray directions (`|d₁ × d₂| = |sin θ|`).
const EPS_PAR: f64 = 1e-9;
/// Dedup grid: endpoints round to 1e-6 world units (same key convention
/// as the tess-tilings cross-checks).
const GRID: f64 = 1e6;

/// v6 D1: parameter window for [`split_walls_at_crossings`] — a crossing
/// closer than this (as a fraction of a piece) to either piece's endpoint
/// is a vertex hit or a T-contact, not an interior pass-through.
const CROSS_SPLIT_EPS: f64 = 1e-7;

type SegKey = ((i64, i64), (i64, i64));

fn key_pt(p: Vec2) -> (i64, i64) {
    ((p.x * GRID).round() as i64, (p.y * GRID).round() as i64)
}

/// Endpoint-canonical key: the two grid points in fixed order.
fn key_seg(a: Vec2, b: Vec2) -> SegKey {
    let (ka, kb) = (key_pt(a), key_pt(b));
    if ka <= kb {
        (ka, kb)
    } else {
        (kb, ka)
    }
}

/// A ray inside one tile: start point, unit direction, boundary-exit
/// distance along the direction.
struct Ray {
    p: Vec2,
    d: Vec2,
    exit: f64,
}

/// The PIC strapwork wall network over `tiles` at contact angle
/// `delta_deg` **in degrees**.
///
/// Each wall piece lies fully inside the host tile that produced it;
/// pieces are deduplicated on the 1e-6 endpoint grid and returned in a
/// deterministic (sorted) order. See the module docs for the
/// construction and the numerical guards.
///
/// Delegates to [`walls_layered`] with an empty third layer, which in
/// turn calls [`walls_with_delta`] with a constant function, so its
/// output is byte-identical to the pre-deformation engine for any
/// constant δ (the regression anchor).
pub fn walls(tiles: &[Tile], delta_deg: f64) -> Vec<Wall> {
    walls_layered(tiles, delta_deg, &[])
}

/// The fused strapwork wall network: the generic PIC emission over
/// `tiles` at contact angle `delta_deg` plus an optional third layer
/// of record-supplied segments `extra` (design doc
/// `docs/medallion-third-layer-design.md` §4.1 — the medallion weave;
/// `extra` is plain `Wall` geometry and tess-core names no medallion
/// concept, design F1).
///
/// * `extra` empty → byte-identical to [`walls_with_delta`] at a
///   constant angle: [`walls`] delegates here and the fusion pass
///   below is skipped entirely (design §7 A4, the off-state anchor).
/// * `extra` present → every piece (generic and layer) is cut at its
///   interior crossings with — and endpoint contacts on — every other
///   piece, using the same margins as the ray cut events in
///   [`walls_with_delta`] (parallel guard [`EPS_PAR`] on unit
///   directions, `1e-9 · scale` strict-interior margin, `1e-8 · scale`
///   event merge), then the whole set deduplicates through the same
///   [`SegKey`] 1e-6 endpoint grid. A layer whose segments coincide
///   with the generic network is therefore a no-op on the wall set
///   (design §4.2 "coincide", anchor A2); a layer that overrides adds
///   chords and their genuine split points.
///
/// # Determinism
///
/// Pure function of `(tiles, delta_deg, extra)` — no hidden state, no
/// RNG — ordered through the same endpoint-canonical [`BTreeMap`]
/// dedup, so repeated calls and tile-order permutations of the input
/// yield identical output (design §7 A5).
pub fn walls_layered(tiles: &[Tile], delta_deg: f64, extra: &[Wall]) -> Vec<Wall> {
    let base = walls_with_delta(tiles, |_| delta_deg);
    if extra.is_empty() {
        return base;
    }
    fuse_layers(base, extra)
}

/// The base-polygon edge network of `tiles` (strapwork-bands v4): every
/// unique polygon edge — the edges the generator emitted, shared edges
/// deduplicated — as one [`Wall`]. This is the wall source the
/// strapwork-bands render rides on (user ruling, round-4 visual verdict:
/// the bands must follow the displayed tiling's OWN edges, not a derived
/// contact wall map), and it feeds [`plan_decoration_bands`] unchanged —
/// the bands entry accepts any segment set, so the M393/M395 machinery
/// (odd-junction pairing, w85-proportioned width, interlace/flat verdict)
/// carries over verbatim with the base tiling's edge lengths as the host
/// scale.
///
/// # Construction
///
/// Every edge `pts[i] → pts[(i+1) % n]` of every tile with `n ≥ 3`
/// vertices is collected; edges shorter than [`EPS_EDGE`] are degenerate
/// and dropped; the set is deduplicated endpoint-canonical on the same
/// 1e-6 grid as [`walls`] ( [`key_seg`] ), so an edge shared by two
/// tiles yields exactly one wall. Rim edges and partial-tile edges are
/// kept as-is — the view region's hairline inset (the callers feed
/// `region.padding(-1e-9)`) is what trims the core/rim distinction inside
/// [`plan_decoration_bands`], not this function.
///
/// # Vertex treatment (the documented rule)
///
/// The edge graph has NO mid-edge crossings (no two distinct base edges
/// cross at an interior point of both — tiles meet edge-to-edge), so
/// every vertex is a polygon vertex, and [`build_map_with`] classifies
/// it exactly as the wall-map engine does:
///
/// * **4-valent pass-throughs** (the square-grid interior, the 3.6.3.6
///   vertices, every vertex where the two edge families continue
///   straight): greedy antiparallel pairing succeeds within the audit
///   tolerance → [`VKind::Joint`] — the strands PASS THROUGH the vertex,
///   and the existing crossing semantics apply: where the interlace
///   regime closes, each such crossing carries a two-strand over/under
///   break, exactly as on the wall map (the M394/M395 break machinery
///   keys on the Joint visits, unchanged).
/// * **Pure turns** (degree-2 polygon corners — the band reads the tile
///   boundary): the two darts pair, [`VKind::Corner`]/[`VKind::Straight2`],
///   the strand walk turns there and [`offset_pts`] mitres the band round
///   the corner — a turn JOINS, it never breaks.
/// * **Odd-degree vertices** (T-junction stubs, 3/5-valent meetings):
///   [`OddMode::Pair`] pairs the most-nearly-opposite darts and leaves
///   one true dangling end (butt-capped), unchanged from bands v3.
///
/// The default suggestion of the v4 brief is thus exactly what the
/// existing engine delivers: keep the crossing semantics where pairing
/// produces pass-throughs; pure turns join. No new vertex rule was
/// needed — the rule IS the wall-map rule, applied to the base edges.
///
/// # Determinism
///
/// Pure function of `tiles` — no hidden state, no RNG. Output order: the
/// dedup [`BTreeMap`]'s key order (endpoint-canonical [`SegKey`], the
/// same canonical order as [`walls`]), so repeated calls — and
/// permutations of the tile order — yield identical output.
pub fn edge_walls(tiles: &[Tile]) -> Vec<Wall> {
    let mut out: BTreeMap<SegKey, Wall> = BTreeMap::new();
    for tile in tiles {
        let pts = &tile.poly.pts;
        let n = pts.len();
        if n < 3 {
            continue; // degenerate tile (no loop to emit)
        }
        for i in 0..n {
            let (a, b) = (pts[i], pts[(i + 1) % n]);
            if (b - a).length() <= EPS_EDGE {
                continue; // degenerate zero-length edge
            }
            // Canonical orientation: store the wall in the dedup key's
            // endpoint order, so the emitting tile's edge direction never
            // leaks into the result — permutations of the tile order yield
            // byte-identical output (the determinism contract above). This
            // is a pure representational canonicalisation: [`build_map_with`]
            // accumulates endpoint centroids and SYMMETRIC adjacency, and
            // pairs by geometric direction, so the bands geometry is
            // orientation-agnostic.
            let (ka, kb) = (key_pt(a), key_pt(b));
            let (key, wall) = if ka <= kb {
                ((ka, kb), Wall { a, b })
            } else {
                // NB: explicit `a: b, b: a` — the field shorthand
                // `Wall { b, a }` would NOT swap (it means `b: b, a: a`).
                ((kb, ka), Wall { a: b, b: a })
            };
            out.insert(key, wall);
        }
    }
    out.into_values().collect()
}

/// The strand spines of the BANDS map built on `walls` — the D4 probe
/// surface for [`edge_walls`]-driven bands: the vertex-merged map
/// ([`build_map_with`] with [`OddMode::Pair`], the bands' odd-junction
/// treatment) decomposed into strands ([`walk_strands`]), with ONE
/// segment per traversed map edge, in walk order — a closed strand
/// contributes its wrap edge (`pts[n-1] → pts[0]`) as its last segment.
///
/// Every wall whose endpoints quantize to distinct grid keys appears in
/// EXACTLY ONE spine segment (the walk marks each dart seen in both
/// directions, so no edge is traversed twice); walls that quantize to a
/// single key (degenerate at [`GRID`] precision) are skipped by the map
/// and contribute nothing. The segment endpoints are the map's
/// CENTROID-AVERAGED vertices — they agree with the wall endpoints'
/// [`key_pt`] grid keys up to the centroid's sub-grid rounding (the
/// stated ε of the edge-bijection probe: the 1e-6 grid itself).
///
/// Deterministic: the map's vertex order is the [`BTreeMap`] key order,
/// the walk order follows it. This is a probe/library surface — the
/// render itself rides [`plan_decoration_bands`], which walks the same
/// strands internally.
pub fn bands_spine_segments(walls: &[Wall]) -> Vec<(Vec2, Vec2)> {
    let m = build_map_with(walls, OddMode::Pair);
    let (strands, _) = walk_strands(&m);
    let mut out = Vec::new();
    for s in &strands {
        let pts = &s.pts;
        for i in 0..pts.len().saturating_sub(1) {
            out.push((m.pts[pts[i]], m.pts[pts[i + 1]]));
        }
        if s.closed && pts.len() >= 2 {
            out.push((m.pts[pts[pts.len() - 1]], m.pts[pts[0]]));
        }
    }
    out
}


/// Split a **bare** segment layer with no generic base at all — the
/// C2 construction entry (islamic expansion, phase 2): the layer is
/// self-split at its mutual crossings and T-junctions exactly as
/// [`fuse_layers`] splits an `extra` layer, and the δ-ray base is
/// simply absent. This is the injection shape the pinned spike
/// validated engine-exact (`split_arrangement` ≡ `fuse_layers(∅,
/// segs)`, identical on the all-classes pilot window).
pub fn fuse_extra(extra: &[Wall]) -> Vec<Wall> {
    fuse_layers(Vec::new(), extra)
}

/// Fuse a generic emission with layer segments: split every piece at
/// interior crossings and T-junction endpoints of every other piece,
/// drop degenerate slivers, dedup on [`SegKey`].
///
/// The generic pieces are already split at their mutual ray crossings
/// by [`walls_with_delta`], so only pairs with **at least one layer
/// segment** need cut events. Candidate pairs come from a uniform
/// bounding-box cell index (a point shared by two bboxes lies in a
/// cell shared by both segments, so the query is exact, not
/// heuristic), keeping the pass near-linear on chord-dense layers.
/// Deterministic: the index is a [`BTreeMap`], cut events are sorted,
/// and the output order is the [`SegKey`] order (generic-then-layer
/// insertion fixes the surviving endpoint values for grid-equal
/// duplicates).
fn fuse_layers(base: Vec<Wall>, extra: &[Wall]) -> Vec<Wall> {
    let mut segs: Vec<(Vec2, Vec2)> = base.into_iter().map(|w| (w.a, w.b)).collect();
    let nb = segs.len();
    segs.extend(
        extra
            .iter()
            .filter(|w| (w.b - w.a).length() > EPS_EDGE)
            .map(|w| (w.a, w.b)),
    );
    let n = segs.len();
    // Cell index over segment bboxes. Cell size adapts to the layer:
    // the mean layer-segment length, floored at 1/8 world unit.
    let mut elen = 0.0f64;
    for &(a, b) in &segs[nb..] {
        elen += (b - a).length();
    }
    let cell = if nb < n {
        (elen / (n - nb) as f64).max(0.125)
    } else {
        1.0
    };
    let cid = |v: f64| (v / cell).floor() as i64;
    let mut grid: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
    let mut boxes: Vec<(i64, i64, i64, i64)> = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b) = segs[i];
        let r = (
            cid(a.x.min(b.x)),
            cid(a.y.min(b.y)),
            cid(a.x.max(b.x)),
            cid(a.y.max(b.y)),
        );
        boxes.push(r);
        for cx in r.0..=r.2 {
            for cy in r.1..=r.3 {
                grid.entry((cx, cy)).or_default().push(i);
            }
        }
    }
    // Cut events per segment, from every candidate pair (i, j>i) with
    // at least one layer segment (generic-generic pairs are already
    // consistent from the ray emission).
    let mut ev: Vec<Vec<f64>> = vec![Vec::new(); n];
    let mut seen: Vec<bool> = vec![false; n];
    let mut cand: Vec<usize> = Vec::new();
    for i in nb..n {
        let r = boxes[i];
        for cx in r.0..=r.2 {
            for cy in r.1..=r.3 {
                if let Some(list) = grid.get(&(cx, cy)) {
                    for &j in list {
                        if j != i && !seen[j] {
                            seen[j] = true;
                            cand.push(j);
                        }
                    }
                }
            }
        }
        for &j in &cand {
            // Disjoint mutable event slots (i is fixed, j varies).
            if j < i {
                let (lo, hi) = ev.split_at_mut(j + 1);
                fuse_pair(segs[i], segs[j], &mut hi[i - j - 1], &mut lo[j]);
            } else {
                let (lo, hi) = ev.split_at_mut(i + 1);
                fuse_pair(segs[i], segs[j], &mut lo[i], &mut hi[j - i - 1]);
            }
        }
        for &j in &cand {
            seen[j] = false;
        }
        cand.clear();
    }
    // Emit: cut every segment at its sorted events, dedup pieces.
    let mut out: BTreeMap<SegKey, Wall> = BTreeMap::new();
    for i in 0..n {
        let (a, b) = segs[i];
        let d = b - a;
        let len = d.length();
        if len <= EPS_EDGE {
            continue;
        }
        let u = d / len;
        let eps = 1e-9 * len.max(1.0);
        let eps_merge = 1e-8 * len.max(1.0);
        let mut events = std::mem::take(&mut ev[i]);
        events.sort_by(f64::total_cmp);
        let mut cuts: Vec<f64> = Vec::new();
        let mut prev = 0.0;
        for &s in &events {
            if s > eps && s < len - eps && s - prev > eps_merge {
                cuts.push(s);
                prev = s;
            }
        }
        cuts.push(len);
        prev = 0.0;
        for s in cuts {
            let pa = a + u * prev;
            let pb = a + u * s;
            prev = s;
            if (pb - pa).length() <= EPS_EDGE {
                continue;
            }
            out.insert(key_seg(pa, pb), Wall { a: pa, b: pb });
        }
    }
    out.into_values().collect()
}

/// One candidate pair: interior crossing events on both segments and
/// T-junction endpoint events (endpoint of either lying strictly
/// inside the other). Same margins as the ray cut events.
fn fuse_pair(i: (Vec2, Vec2), j: (Vec2, Vec2), evi: &mut Vec<f64>, evj: &mut Vec<f64>) {
    let (a, b) = i;
    let (c, e) = j;
    let d = b - a;
    let len = d.length();
    let f = e - c;
    let lf = f.length();
    if len <= EPS_EDGE || lf <= EPS_EDGE {
        return;
    }
    let u = d / len;
    let v = f / lf;
    let eps_i = 1e-9 * len.max(1.0);
    let eps_j = 1e-9 * lf.max(1.0);
    let q = c - a;
    let den = u.cross(v);
    if den.abs() >= EPS_PAR {
        let s1 = q.cross(v) / den;
        let s2 = q.cross(u) / den;
        if s1 > eps_i && s1 < len - eps_i && s2 > eps_j && s2 < lf - eps_j {
            evi.push(s1);
            evj.push(s2);
        }
    }
    // T-junctions, both directions.
    for p in [c, e] {
        let wv = p - a;
        let s = wv.dot(u);
        if s > eps_i && s < len - eps_i && wv.cross(u).abs() < eps_i {
            evi.push(s);
        }
    }
    for p in [a, b] {
        let wv = p - c;
        let s = wv.dot(v);
        if s > eps_j && s < lf - eps_j && wv.cross(v).abs() < eps_j {
            evj.push(s);
        }
    }
}

/// Islamic parquet deformation over the PIC strapwork engine
/// (diss. §3.4.1): the contact angle at every contact point is
/// determined by the location of that point — `f(p)` returns the angle
/// in degrees **at the shared edge midpoint `p`** (both tiles adjacent
/// to an edge share that point, so the point-reflection identity
/// survives the deformation structurally: tile A's pair
/// `{±cos f(p)·t + sin f(p)·nin}` reflects about `p` to exactly tile B's
/// pair, nin flipping sign with the winding side).
///
/// `f` is called once per non-degenerate edge midpoint (the two rays of
/// one midpoint share a single angle), and the per-tile construction —
/// degenerate-tile skip, exit trimming, crossing-split, dedup — is
/// unchanged from [`walls`]. The output is ordered and deduplicated
/// exactly as [`walls`].
///
/// # Determinism
///
/// Pure function of `(tiles, f)` — no hidden state, no RNG — ordered
/// through the same 1e-6 endpoint-canonical dedup grid.
pub fn walls_with_delta(tiles: &[Tile], f: impl Fn(Vec2) -> f64) -> Vec<Wall> {
    let mut out: BTreeMap<SegKey, Wall> = BTreeMap::new();

    for tile in tiles {
        let pts = &tile.poly.pts;
        let n = pts.len();
        if n < 3 {
            continue; // degenerate tile
        }
        // Twice the signed area + a per-tile scale for the tolerances.
        let mut a2 = 0.0f64;
        let mut scale = 0.0f64;
        for i in 0..n {
            let (p, q) = (pts[i], pts[(i + 1) % n]);
            a2 += p.cross(q);
            scale = scale.max((q - p).length());
        }
        if a2.abs() < 1e-12 * scale.max(1.0) * scale.max(1.0) {
            continue; // collinear / zero-area tile
        }
        let sgn = if a2 > 0.0 { 1.0 } else { -1.0 };
        let eps = 1e-9 * scale.max(1.0);
        let eps_merge = 1e-8 * scale.max(1.0);

        // Fire the two tilted rays at every non-degenerate edge midpoint.
        let mut rays: Vec<Ray> = Vec::new();
        for i in 0..n {
            let (va, vb) = (pts[i], pts[(i + 1) % n]);
            let e = vb - va;
            let len = e.length();
            if len < EPS_EDGE {
                continue;
            }
            let t = e / len;
            // Inward normal: left of the edge for CCW loops, right for CW.
            let nin = Vec2::new(-t.y * sgn, t.x * sgn);
            let m = (va + vb) * 0.5;
            // §3.4.1: the angle is a function of the contact point.
            let (sd, cd) = f(m).to_radians().sin_cos();
            for lean in [-1.0, 1.0] {
                // Unit: t ⊥ nin, both unit, lean² + … = cd² + sd² = 1.
                let d = Vec2::new(lean * cd * t.x + sd * nin.x, lean * cd * t.y + sd * nin.y);
                // Boundary exit: first hit (s > eps) with any tile edge.
                let mut exit = f64::INFINITY;
                for j in 0..n {
                    let (qa, qb) = (pts[j], pts[(j + 1) % n]);
                    let ee = qb - qa;
                    let den = d.cross(ee);
                    if den.abs() < EPS_PAR * ee.length() {
                        continue; // ray parallel to this edge
                    }
                    let q = qa - m;
                    let s = q.cross(ee) / den;
                    let u = q.cross(d) / den;
                    if s > eps && u > -1e-9 && u < 1.0 + 1e-9 && s < exit {
                        exit = s;
                    }
                }
                if exit.is_finite() && exit > eps_merge {
                    rays.push(Ray { p: m, d, exit });
                }
            }
        }

        // Split each ray at its crossings with the other rays of this
        // tile and emit the pieces.
        for (ri, r) in rays.iter().enumerate() {
            let mut events: Vec<f64> = Vec::new();
            for (rj, o) in rays.iter().enumerate() {
                if ri == rj {
                    continue;
                }
                let den = r.d.cross(o.d);
                if den.abs() < EPS_PAR {
                    continue; // parallel, incl. the collinear strand ends
                }
                let q = o.p - r.p;
                let s1 = q.cross(o.d) / den;
                let s2 = q.cross(r.d) / den;
                if s1 > eps && s1 < r.exit - eps && s2 > eps && s2 < o.exit - eps {
                    events.push(s1);
                }
            }
            events.sort_by(f64::total_cmp);
            let mut prev = 0.0;
            let mut cuts: Vec<f64> = Vec::new();
            for &s in &events {
                if s - prev > eps_merge && r.exit - s > eps_merge {
                    cuts.push(s);
                    prev = s;
                }
            }
            cuts.push(r.exit);
            prev = 0.0;
            for s in cuts {
                let a = r.p + r.d * prev;
                let b = r.p + r.d * s;
                prev = s;
                if (b - a).length() <= eps {
                    continue;
                }
                out.insert(key_seg(a, b), Wall { a, b });
            }
        }
    }

    out.into_values().collect()
}

// ──────────────────────────────────────────────────────────────────────────
// Built-in deformation profiles (diss. §3.4.1) + envelope snap.
//
// The profiles are deliberately substrate-agnostic and unclamped: the
// Phase-A envelope (tess-tilings `envelope_for`) is a data-table decision
// that lives with the substrates, and the clamp is applied by the caller.
// The profiles' own `nominal_range` exists so the caller can check honestly
// whether the profile's range ever intersects the envelope — profiles whose
// range is entirely outside the envelope get a named error, not a silent
// clamp.
// ──────────────────────────────────────────────────────────────────────────

/// A built-in parquet-deformation profile: the contact angle as a function
/// of point (diss. §3.4.1 — the angle at the contact point, not a
/// parameter of the whole design). Analytic, deterministic, no RNG.
///
/// All values are degrees. The profile is unclamped: the caller applies
/// the Phase-A envelope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BuiltInProfile {
    /// δ(p) = a + (b − a)·(p.x − x0)/(x1 − x0) — ramp along x between
    /// the angles a (at x0) and b (at x1).
    Linear { a: f64, b: f64, x0: f64, x1: f64 },
    /// δ(p) = a + (b − a)·(dist(p, c) − r0)/(r1 − r0) — ramp along the
    /// distance from centre `c` between the angles a (at r0) and b (at r1).
    Radial { a: f64, b: f64, c: Vec2, r0: f64, r1: f64 },
    /// δ(p) = mid + amp·sin(k·p.x) — oscillation along x, midline `mid`,
    /// amplitude `amp`, frequency `k`.
    Sine { mid: f64, amp: f64, k: f64 },
}

impl BuiltInProfile {
    /// The contact angle in degrees at point `p` (unclamped).
    pub fn delta(&self, p: Vec2) -> f64 {
        match *self {
            BuiltInProfile::Linear { a, b, x0, x1 } => a + (b - a) * (p.x - x0) / (x1 - x0),
            BuiltInProfile::Radial { a, b, c, r0, r1 } => {
                a + (b - a) * ((p - c).length() - r0) / (r1 - r0)
            }
            BuiltInProfile::Sine { mid, amp, k } => mid + amp * (k * p.x).sin(),
        }
    }

    /// The profile's honest nominal range over its own span — the interval
    /// checked against the Phase-A envelope for the honest-error policy.
    /// Not the unbounded plane: linear/radial report [min(a,b), max(a,b)]
    /// (the range over the interpolation span [x0,x1] / [r0,r1]); sine
    /// reports [mid−|amp|, mid+|amp|] (the honest range of sin over the
    /// whole x-axis).
    pub fn nominal_range(&self) -> (f64, f64) {
        match *self {
            BuiltInProfile::Linear { a, b, .. } | BuiltInProfile::Radial { a, b, .. } => {
                (a.min(b), a.max(b))
            }
            BuiltInProfile::Sine { mid, amp, .. } => (mid - amp.abs(), mid + amp.abs()),
        }
    }
}

/// Snap `delta` to the nearest angle in `envelope` — the Phase-A snap policy
/// for deformed walls. The envelope is a discrete set of closed angles (see
/// the tess-tilings `envelope_for` table); clamping to the endpoints of an
/// interval would place points at non-closed angles in between, which is
/// meaningless, so the honest treatment is the nearest closed angle.
///
/// Ties break toward the lower angle. Returns `None` for an empty envelope
/// or a non-finite `delta` — the caller maps that to a named error.
pub fn snap_to_envelope(delta: f64, envelope: &[f64]) -> Option<f64> {
    if envelope.is_empty() || !delta.is_finite() {
        return None;
    }
    let mut best = envelope[0];
    let mut best_d = (best - delta).abs();
    for &e in &envelope[1..] {
        let d = (e - delta).abs();
        if d < best_d {
            best = e;
            best_d = d;
        }
    }
    Some(best)
}

// ──────────────────────────────────────────────────────────────────────────
// Kaplan §3.7 decoration styles: fill / outline / interlace over the wall
// network.
//
// Phase-A audit (see the decoration-suite brief) established the regimes:
// classic contact angles give 2/4-valent wall maps (even degrees, straight
// strand pairing at every joint) — the precondition domain for fill and
// interlace; generic angles add degree-1 exits, ray end-caps (deg-2
// corners) and unpaired crossings, where those styles are ill-formed and
// [`plan_decoration`] says so honestly.
//
// Conventions pinned by the Python spike (spike_mitre.py, all pins ported
// below at 1e-9):
//
// * Band = equidistant offset of a strand polyline at half-width d
//   (Kaplan §3.7.1: band thickness w, parallels at w/2, so d = w/2).
// * Mitered join at a corner V with interior angle θ: the corner point is
//   on the bisector at distance l from V. Euclidean derivation: the
//   parallels sit at distance d and meet the bisector under angle θ/2,
//   so |VC|·sin(θ/2) = d, i.e. **l = d / sin(θ/2)** — Kaplan §3.7.2's
//   Θ(l) = Θ(w)/sin(θ/2) evaluated at the offset (his Θ(x) = 2πx, his w
//   the parallels' separation in the join diagram). Both mitre points
//   (left/right of travel) lie on the bisector line at distance l, in
//   opposite directions.
// * θ→0 clamp: l grows without bound; when l > [`MITRE_CLAMP`]·d the join
//   falls back to a BEVEL through the four offset feet V ± d·n₁, V ± d·n₂.
// * Interlace (§3.7.3): over/under by strand-parity alternation — each
//   strand alternates at its successive crossings, and the assignment is
//   solved as a GF(2) system (union-find with parity). The break is drawn
//   as a background-coloured inset of the over-strand footprint (§3.7.4).
// ──────────────────────────────────────────────────────────────────────────

/// Side-line stroke width as a fraction of the band width.
pub const LINE_FRAC: f64 = 0.16;
/// Max mitre length as a multiple of the half-width d before the join
/// clamps to a bevel (§3.7.2 θ→0 spike policy).
pub const MITRE_CLAMP: f64 = 10.0;
/// Break-gap inset at interlace crossings, as a fraction of d: the
/// background cut is inset from the over band's edges by `BREAK_GAP·d`,
/// so the visible gap between the over band edge and the under strand's
/// break edge is exactly `BREAK_GAP·d` on both sides.
pub const BREAK_GAP: f64 = 0.3;
/// Round-9 clamp budget: the cover patch half-length `t_cover` must stay
/// inside `BREAK_CLAMP_BUDGET · cap` (the nearest neighbouring crossing
/// distance along the OVER strand), or the break is skipped. The budget
/// leaves a 4% inter-patch gap at equal ratios (two patches on adjacent
/// crossings cannot overlap: 2 × 0.48 < 1), while admitting dense but
/// separable crossings — e.g. `pic-3-12-12`'s 30° crossings sit at
/// t_cover/cap ≈ 0.4715 and were previously drawn continuous (no break
/// geometry), so the fill paint order decided the overlap colour and the
/// under strap's colour showed on top. Raising the budget from 0.45 to
/// 0.48 weaves those crossings with the over strand's patch class.
pub const BREAK_CLAMP_BUDGET: f64 = 0.48;
/// Continuous-crossing side trim (the under-ink fix): minimum crossing
/// angle sine for RECORDING a clamp-skipped crossing. The floor is the
/// tangential regime's own bound ([`break_at_detailed`] returns
/// [`BreakOutcome::Tangential`] below 1e-3), so every readable-angle
/// clamp-skip — shallow ones included — records the under strand's side
/// trim. Which TREATMENT applies is decided downstream: crossings at
/// `sin ≥ CONTINUOUS_TRIM_DEEP_MIN_SIN` keep the byte-identical strip
/// cut; shallower ones use the fill-hazard cut (only the side ink whose
/// stroke actually touches the over band fill is removed, so the chord
/// `2·(d+lh)/sin ≥ 6.7·(d+lh)` never shreds the under side lines).
const CONTINUOUS_TRIM_MIN_SIN: f64 = 1e-3;
/// Continuous-crossing side trim: minimum crossing angle sine for the
/// strip treatment. A shallow clamp-skip (sin below this) has a strip
/// chord `2·(d+lh)/sin ≥ 6.7·(d+lh)` — longer than the over band's
/// footprint by far — and cutting that chord shreds the under side
/// lines; it gets the fill-hazard treatment in [`trim_side_continuous`]
/// instead (cut the side polyline only where its stroke — the side line
/// dilated by the half stroke width `lh` — overlaps the over band's
/// fill, then walk the cut ends to the foreign-fill union border).
const CONTINUOUS_TRIM_DEEP_MIN_SIN: f64 = 0.3;
/// Continuous-crossing side trim: crossings closer than this many band
/// widths to the clipped plan region's border are window-edge junctions
/// (the phase-3 foot trim's territory) and are left to it.
const CONTINUOUS_TRIM_REGION_MARGIN: f64 = 1.0;
/// Round-7 weave fix (k-point displaced-break splitting): at a Joint
/// vertex carrying k≥3 strand passes, the canonical angular pairing
/// emits ⌊k/2⌋ synthetic binary crossings (collapsed to the distinct
/// geometric X's by the collinear dedupe), and a joint whose pairing
/// yields ≥2 DISTINCT crossings displaces each break point along its
/// UNDER strand by `JOINT_BREAK_SHIFT·d` so the break quads do not
/// coincide near the vertex. Single-crossing joints keep the break
/// vertex-centred (no separation benefit). Round-8 cover fix: the erase
/// quad rides the displaced centre, but [`break_at`] re-registers the
/// patch and over lines onto the projection of the centre onto the TRUE
/// over axis, so the displacement no longer floats the over band off by
/// δ·sinθ ⊥ (the round-7 class-D misregistration). See
/// [`joint_synthetic_crossings`] and the round7-weave-fix / round8-fix
/// REPORTs for the measured trade-off.
pub const JOINT_BREAK_SHIFT: f64 = 2.0;

/// A Kaplan §3.7 rendering style over the wall network.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decoration {
    /// §3.7.1: two-colour the faces of the wall map (Eulerian precondition).
    Fill,
    /// §3.7.2: thicken each wall to a band (offsets + mitered joins), stroke
    /// the two side lines only.
    Outline,
    /// §3.7.3: filled bands with over/under breaks at every crossing.
    Interlace,
    /// §3.7.4 composition: outline the interlaced rendering (side lines +
    /// breaks, no band fill).
    OutlineInterlace,
}

impl Decoration {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "fill" => Some(Self::Fill),
            "outline" => Some(Self::Outline),
            "interlace" => Some(Self::Interlace),
            "outline-interlace" => Some(Self::OutlineInterlace),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Fill => "fill",
            Self::Outline => "outline",
            Self::Interlace => "interlace",
            Self::OutlineInterlace => "outline-interlace",
        }
    }
}

/// A style whose preconditions the wall map does not satisfy. The message
/// is user-facing: counts plus a witness vertex, never a panic upstream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecorationError {
    style: &'static str,
    reason: String,
    /// The §4.4 message variant: `Some((record, absorption path))` when
    /// the witness vertex sits on a suppressed medallion hull rim or at
    /// a layer-segment endpoint — the fused weave does not absorb this
    /// record at this contact angle. `None` everywhere else, keeping
    /// every pre-existing message byte-identical.
    medallion: Option<(&'static str, &'static str)>,
}

impl std::fmt::Display for DecorationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "decoration '{}' precondition failed: {}",
            self.style, self.reason
        )?;
        if let Some((record, path)) = self.medallion {
            write!(
                f,
                " — the witness lies on the medallion layer '{record}' \
                 (declared absorption {path}): the weave at this contact \
                 angle does not absorb the record (law (L) requires \
                 theta_record = delta)",
            )?;
        }
        Ok(())
    }
}

/// Layer identity and geometry attached to a gated decoration plan so
/// the open-end gate can name the record behind a failure (design doc
/// `docs/medallion-third-layer-design.md` §4.4). Purely advisory: the
/// gate logic itself is unchanged.
#[derive(Debug, Clone, Copy)]
pub struct MedallionContext<'a> {
    /// Record id (opaque label, e.g. `"M172-dodecagon-12/4"`).
    pub record: &'static str,
    /// Declared absorption path (e.g. `"LandingIdentity"`).
    pub absorption: &'static str,
    /// The suppressed (hull) tiles as emitted, used to recognise a
    /// witness on a hull rim edge.
    pub suppressed: &'a [Tile],
    /// The layer segments handed to [`walls_layered`], used to
    /// recognise a witness at a layer endpoint.
    pub extra: &'a [Wall],
}

/// Does the witness point lie on the medallion layer (a layer-segment
/// endpoint or a suppressed hull rim edge)? Grid-scale tolerance 1e-6,
/// matching the dedup grid.
fn medallion_at(
    med: Option<&MedallionContext>,
    p: Vec2,
) -> Option<(&'static str, &'static str)> {
    let med = med?;
    let tol2 = 1e-6f64 * 1e-6;
    let on_seg = |a: Vec2, b: Vec2| {
        let d = b - a;
        let l2 = d.dot(d);
        if l2 <= f64::EPSILON {
            return (p - a).dot(p - a) <= tol2;
        }
        let t = ((p - a).dot(d) / l2).clamp(0.0, 1.0);
        let w = p - (a + d * t);
        w.dot(w) <= tol2
    };
    let hit = med
        .extra
        .iter()
        .any(|w| on_seg(w.a, w.b) || on_seg(w.b, w.a))
        || med.suppressed.iter().any(|t| {
            let q = &t.poly.pts;
            (0..q.len()).any(|i| on_seg(q[i], q[(i + 1) % q.len()]))
        });
    if hit {
        Some((med.record, med.absorption))
    } else {
        None
    }
}

fn deco_err(style: Decoration, reason: String) -> DecorationError {
    DecorationError {
        style: style.name(),
        reason,
        medallion: None,
    }
}

/// [`deco_err`] for a failure with a witness vertex: attaches the §4.4
/// medallion message variant when the witness lies on the layer.
fn deco_err_w(
    med: Option<&MedallionContext>,
    style: Decoration,
    reason: String,
    witness: Vec2,
) -> DecorationError {
    let mut e = deco_err(style, reason);
    e.medallion = medallion_at(med, witness);
    e
}

/// The bands verdict of a [`DecorationPlan`] built by
/// [`plan_decoration_bands`] (strapwork bands v2; regime law v6): the
/// map weaves whenever a break exists at a pass-through crossing; flat
/// only when the census carries NO crossable crossing (crossing-free, or
/// every pass-through tangential/degenerate — the continuous rider counts
/// those). The v5 "regime gate" reading (flat = crossing treatment
/// refused) is gone: crossings are censused and woven in BOTH regimes
/// (v6 D1, [`split_walls_at_crossings`]), and parity provenance rides the
/// verdict as a rider, never as a treatment gap. Strict `--decoration`
/// plans carry `bands: None` — the verdict is the bands path's own channel
/// (SVG annotation comment, GUI canvas note, TUI stderr note).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BandsMode {
    /// Full interlace: the map carries at least one woven crossing —
    /// over/under breaks at every X pass-through (the alternation
    /// parity where its component closes, the polar-angle fallback
    /// where a component contradicts).
    Interlace,
    /// Flat bands: no crossable crossing exists — the map is
    /// crossing-free, or every pass-through is tangential/degenerate
    /// (the continuous rider names them). The bands render as flat
    /// ribbons (side lines + band fills, no breaks) with the v5 vertex
    /// treatment: T-ends trimmed flush under their host bands, dangling
    /// ends square butt-capped.
    #[default]
    Flat,
}

impl BandsMode {
    /// The verdict's canonical name (annotation channel).
    pub fn name(self) -> &'static str {
        match self {
            Self::Interlace => "interlace",
            Self::Flat => "flat",
        }
    }
}

/// Everything a renderer needs to paint one decoration style: geometry in
/// world coordinates, in painting order per layer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DecorationPlan {
    /// Requested band width w (world units); d = w/2 is the offset.
    pub band_w: f64,
    /// Side-line stroke width to use (world units).
    pub line_w: f64,
    /// Fill style: interior faces of the wall map with their colour class.
    pub faces: Vec<(Vec<Vec2>, u8)>,
    /// Strand offset boundary polylines (left, then right of travel),
    /// plus whether the strand is a closed cycle.
    pub side_lines: Vec<(Vec<Vec2>, bool)>,
    /// Per-side owner: the [`band_fills`](Self::band_fills) index of the
    /// strand that owns each [`side_lines`](Self::side_lines) entry,
    /// parallel to it. Empty on strict decoration plans (which never
    /// split a side polyline, so the legacy convention of two entries
    /// per strand, `entry / 2`, holds). Bands plans always fill it —
    /// the identity mapping when no side was split — so the orphan-
    /// stroke-tip metric can attribute split fragments correctly.
    pub side_owners: Vec<usize>,
    /// Band fill outlines: (outer loop, inner hole for closed strands).
    pub band_fills: Vec<(Vec<Vec2>, Option<Vec<Vec2>>)>,
    /// Extra EVEN-ODD subpaths for OPEN band fills, parallel to
    /// [`band_fills`] (empty inner vector for every fill that carries no
    /// extra rings — closed strands keep their paired `hole` ring, strict
    /// plans keep the outer vector empty). When an open strand's raw
    /// `left + rev(right)` fill ring self-intersects (mitre-spike
    /// collisions across narrow necks), [`plan_decoration_bands`]
    /// regularizes it to the boundary loops of its even-odd fill region
    /// (the exact region SVG's `fill-rule="evenodd"` already painted):
    /// the largest CCW outer component fills `band_fills` and the CW hole
    /// loops (petal interiors plus tiny parity-inverted lens holes) — or
    /// any other disjoint CCW odd component — ride here. Under the
    /// renderers' even-odd rule every ring is an XOR subpath: holes
    /// subtract, disjoint components add; the base tiling shows through
    /// the holes. Both renderers subtract them under their even-odd fill
    /// rule (SVG appends them as extra hole subpaths; the canvas
    /// triangulates outer-minus-holes by horizontal slab slicing), so the
    /// two surfaces agree and no non-simple open ring reaches the canvas
    /// ear-clipper (whose fan fallback was the round-7 solid-colour block).
    pub band_holes: Vec<Vec<Vec<Vec2>>>,
    /// Interlace: background-coloured break quads (one per crossing).
    pub break_quads: Vec<Vec<Vec2>>,
    /// Interlace: over-strand repaint patches over each break.
    pub break_patch: Vec<Vec<Vec2>>,
    /// Interlace: over-strand side-line segments redrawn over the patch,
    /// ((a1, b1), (a2, b2)).
    pub over_lines: Vec<[(Vec2, Vec2); 2]>,
    /// True when this plan's faces come from the GENERALIZED fill
    /// ([`plan_decoration_general`]) on a non-Eulerian wall map: the
    /// region-merge colouring documented there. False on every strict /
    /// Eulerian plan — the renderers ignore the flag (it changes no
    /// geometry), it is the honest-UX channel: the strapwork-bands
    /// surfaces read it to annotate that the render happened on a
    /// non-Eulerian wall map, where odd face cycles were resolved by
    /// region merges (the merged pairs' band boundaries vanished).
    /// Every byte the SVG/canvas paint carries is identical with and
    /// without the flag set.
    pub general_fill: bool,
    /// The bands verdict of a [`plan_decoration_bands`] plan (strapwork
    /// bands v2, regime law v5): `None` on every strict `--decoration`
    /// plan (byte identity — the strict pipeline never sets it),
    /// `Some(Interlace)` when the map carries at least one woven
    /// crossing (over/under breaks at the X pass-throughs), `Some(Flat)`
    /// when it carries none (every crossing tangential or the map
    /// crossing-free) — the bands then render as flat ribbons with the
    /// v5 vertex treatment (T-ends trimmed flush, dangling ends
    /// butt-capped). The annotation channel: [`bands_annotation`]
    /// renders it into the SVG comment, the GUI canvas note and the TUI
    /// stderr note.
    pub bands: Option<BandsMode>,
    /// Per-band-fill strand class (parallel to [`band_fills`]; empty on
    /// every strict plan): the direction arm (0..2) of the band's
    /// strap — the arm of its dominant travel direction on the fixed
    /// absolute angle grid (see [`strand_classes`]; on periodic cards
    /// the canonical torus census's arms, [`torus_classes`]). The
    /// shared palette law [`crate::svg::band_paint_rgb`] reads it; the
    /// strict renders keep their fixed [`crate::svg::DECOR_BAND`] ochre
    /// (they never carry classes).
    pub band_classes: Vec<u8>,
    /// Per-patch strand class (parallel to [`break_patch`]; empty on
    /// every strict plan): the OVER strand's class, so the repaint
    /// patch matches the over band under any palette mode.
    pub patch_classes: Vec<u8>,
    /// Trim-exposure patches (bandsplit stage 3): (slab polygon, strand
    /// class) pairs of bottom-layer band ink re-covering the slabs a
    /// phase-3 trim cut removed while NO surviving foreign fill covered
    /// them — the trim's host-coverage assumption failing under the
    /// fixpoint cascade (or a host that only partially covers a slab),
    /// which would otherwise leave paper inside the ideal band union.
    /// The renderers paint them UNDER every [`band_fills`]: a host's ink
    /// always wins where the host overlaps the slab (no colour seam),
    /// only the genuinely exposed slab region shows. Empty on every
    /// strict plan and on every card whose trims all stayed covered
    /// (the common case — unpatched renders are byte-identical).
    pub trim_patches: Vec<(Vec<Vec2>, u8)>,
    /// Open strand ends carrying square butt caps (the band ring closes
    /// across the offset feet — [`offset_pts`], the M393 "documented
    /// square cap" vocabulary): the ends NO host band covers — the v5
    /// vertex treatment trims the rest flush under their hosts
    /// ([`bands_flush`]), and drops the strands a host fill swallows
    /// whole. 0 on every strict plan.
    pub bands_caps: usize,
    /// Open strand ends trimmed FLUSH under a host band (v5 D1): the
    /// T-end treatment — the stub's side polylines are truncated at the
    /// first union-exit crossing walking inward from the foot (the first
    /// host-border crossing whose point is strictly inside no foreign
    /// fill — overlapping hosts can put one host's border inside a
    /// neighbour, so the walk continues past those) and the band ring
    /// rebuilt across the cut, the host band stays unbroken and nothing
    /// protrudes (the D1 orphan-stroke-tip acceptance: zero side-stroke
    /// endpoints strictly inside a foreign fill). The trim runs to a
    /// fixpoint against the rebuilt geometry (a pass's cuts are re-verified
    /// against the previous pass's final fills), so the acceptance holds
    /// on the FINAL plan, not just the first pass. Excluded from
    /// [`bands_caps`] — a flush-joined end carries no cap. 0 on every
    /// strict plan.
    pub bands_flush: usize,
    /// Crossings whose over/under came from the polar-angle fallback —
    /// a parity-contradictory crossing component where the alternation
    /// system cannot close (v5 D1: the greater polar angle over, ties to
    /// the lower strand index, noted in the verdict rider). 0 when every
    /// crossing component's parity closes; 0 on every strict plan.
    pub bands_fallback: usize,
    /// The census's pass-through crossing count (v6 D1): vertices of the
    /// bands map crossed by exactly two distinct strand passes — including
    /// the crossings the wall-splitting step ([`split_walls_at_crossings`])
    /// turns interior mid-segment crossings of the edge map into map
    /// vertices. [`DecorationPlan::break_quads`] counts the crossings that
    /// actually WOKE (break geometry exists); the difference rides the
    /// verdict as the continuous rider — a crossing with no break geometry
    /// (tangential or degenerate patch) is drawn continuous, never silently
    /// dropped. 0 on every strict plan.
    pub bands_crossings: usize,
    /// Canonical per-cell layering counts (round-7 canonical plan): the
    /// pattern-graph census that makes the bands verdict/annotation
    /// view-invariant on periodic cards. `Some` only on a canonical plan
    /// (periodic cards); the annotation channels ([`bands_layering_facts`]
    /// and the continuous rider) read these instead of the window's local
    /// geometry counts. `None` on every strict plan and on the region-local
    /// fallback (non-periodic cards) — their bytes are unchanged.
    pub bands_canonical: Option<CanonicalCounts>,
}

/// Canonical per-cell layering counts of a periodic bands pattern
/// (round-7 canonical plan, torus census).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CanonicalCounts {
    /// Strands (post vertex-split pieces) per fundamental cell.
    pub strands: usize,
    /// Woven crossings per fundamental cell (break geometry exists).
    pub woven: usize,
    /// Open ends trimmed flush under a host band per fundamental cell.
    pub flush: usize,
    /// Open ends carrying a square butt cap per fundamental cell.
    pub caps: usize,
    /// The canonical pass-through crossing census per fundamental cell.
    pub crossings: usize,
    /// Crossings whose over/under took the polar-angle fallback.
    pub fallback: usize,
}

// --------------------------------------------------------------- wall map --

/// Vertex classes of the wall map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VKind {
    /// Degree-1 wall endpoint (a ray's boundary exit, or a clipped rim).
    Exit,
    /// Degree-2 bend: a ray end-cap on a host edge (generic δ), or a bend
    /// where two wall pieces meet at a non-straight angle.
    Corner,
    /// Degree 2, straight through (midpoint joint of two opposite pieces).
    Straight2,
    /// Degree ≥ 4 whose darts pair into antiparallel strand continuations.
    Joint,
    /// Anything else: odd degree ≥ 3, or a degree ≥ 4 vertex whose darts
    /// do not pair straight (or pair into fewer than two strands).
    Bad,
    /// Odd degree ≥ 3 on the BANDS map only (bands v3, W2): the darts
    /// paired by the documented most-nearly-opposite rule (see
    /// [`build_map_with`]), one leftover dart unpaired. Strands flow
    /// through the paired darts; the leftover is a true dangling end
    /// (butt-capped). Never occurs on the strict map (odd degree ≥ 3 is
    /// [`VKind::Bad`] there); carries no crossings (not a [`VKind::Joint`]),
    /// so it records no visits and contributes no break.
    OddPair,
}

/// The planar map induced by wall segments: merged vertices (1e-6 grid,
/// centroided like the audit), neighbour sets, and the straight-through
/// dart pairing that defines strands.
struct WallMap {
    pts: Vec<Vec2>,
    adj: Vec<Vec<usize>>,
    pairs: Vec<Vec<Option<usize>>>, // aligned with adj[v]: continuation of dart v→adj[v][i]
    kind: Vec<VKind>,
}

fn unit(v: Vec2) -> Vec2 {
    v / v.length()
}

impl WallMap {
    fn deg(&self, v: usize) -> usize {
        self.adj[v].len()
    }

    /// The continuation of the dart that arrived at `v` from `prev`.
    fn pair_at(&self, v: usize, prev: usize) -> Option<usize> {
        self.adj[v]
            .iter()
            .position(|&w| w == prev)
            .and_then(|i| self.pairs[v][i])
    }

    /// Vertices inside `region`: the tiling contract guarantees the
    /// emitted tiles cover it, so every unshared host edge (and with it
    /// every windowing artefact — a degree-1 exit or ray end-cap on a
    /// boundary edge) lies outside, never strictly inside. Precondition
    /// gates therefore run on the region-interior vertices only (the
    /// audit's core convention, made region-based instead of
    /// bbox-margin-based, which fails on sheared patches).
    fn core(&self, region: &BBox) -> Vec<bool> {
        self.pts
            .iter()
            .map(|p| region.contains_point(*p))
            .collect()
    }

    fn witness(m: &WallMap, core: &[bool], pred: impl Fn(usize) -> bool) -> Option<usize> {
        (0..m.pts.len()).find(|&v| core[v] && pred(v))
    }
}

/// How [`build_map_with`] treats odd-degree vertices (bands v3, W2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OddMode {
    /// The strict map: odd degree ≥ 3 is [`VKind::Bad`], nothing pairs
    /// (the pre-bands-v3 behaviour — byte-identical by construction).
    Strict,
    /// The bands map: the most-nearly-opposite darts pair (the rule
    /// documented on [`build_map_with`]), one leftover dart stays
    /// unpaired, and the vertex is [`VKind::OddPair`].
    Pair,
}

/// Deviation tolerance for the odd-junction tie-break: two candidate
/// pairs whose straight-through deviations differ by at most this are
/// TIED (the documented rule then breaks to the greater polar angle,
/// then canonical adjacency order). Bucketing keeps 1-ulp float noise
/// from pre-empting the geometric tie-breaks on exactly-tied darts.
const ODD_TIE_EPS: f64 = 1e-9;

/// Merge wall endpoints on the 1e-6 grid (centroid-averaged, like the
/// audit's map) and compute vertex kinds + the straight-through pairing.
fn build_map(walls: &[Wall]) -> WallMap {
    build_map_with(walls, OddMode::Strict)
}

/// [`build_map`] with an explicit odd-degree treatment.
///
/// The even-degree machinery is shared verbatim: degree 0 → [`VKind::Bad`];
/// degree 1 → [`VKind::Exit`]; degree 2 → [`VKind::Straight2`] /
/// [`VKind::Corner`] with the two darts paired; degree ≥ 4 → greedy
/// antiparallel pairing within the audit tolerance (1e-4 on |sin| of the
/// deviation), [`VKind::Joint`] on success and [`VKind::Bad`] on failure.
///
/// # The odd-degree rule (bands v3, W2 — [`OddMode::Pair`] only)
///
/// At an odd-degree vertex `v` (degree `d ≥ 3`), the half-edges are
/// indexed by adjacency slot `i = 0..d` — adjacency order, i.e. sorted by
/// neighbour vertex index, the map's canonical order — with unit directions
/// `u_i`. The pairing runs globally-greedy:
///
/// 1. While at least two half-edges are unused, consider every unused
///    pair `(i, j)`, `i < j`, with straight-through deviation
///    `dev(i, j) = |π − angle(u_i, u_j)|` (the angle in `[0, π]`; the
///    minimum deviation is the most nearly opposite pair).
/// 2. Pair the minimum-deviation pair. Ties (equal deviation — hence, up
///    to float rounding, equal included angle) break to the pair whose
///    larger polar angle `max(φ_i, φ_j)` (`atan2`, normalised to
///    `[0, 2π)`) is greater; a remaining tie breaks to canonical adjacency
///    order (`i`, then `j`, ascending). "Equal deviation" is bucketed by
///    [`ODD_TIE_EPS`]: candidates within that slack of the running minimum
///    are tied, so 1-ulp float noise cannot pre-empt the geometric
///    tie-breaks.
/// 3. Repeat until one dart is left; it stays unpaired — a TRUE dangling
///    end (butt-capped; it seeds one stub strand).
///
/// So a 3-valent vertex yields one pair + one cap, a 5-valent one two
/// pairs + one cap, and so on. The vertex is [`VKind::OddPair`]: not a
/// [`VKind::Joint`], so [`walk_one`] records no visit there, the parity
/// system never constrains it, and it contributes no break — breaks stay
/// at the 4-valent crossings. [`OddMode::Strict`] keeps the pre-v3
/// behaviour (odd degree ≥ 3 → [`VKind::Bad`], nothing pairs): the strict
/// decoration pipeline is byte-identical to the pre-v3 engine.
fn build_map_with(walls: &[Wall], odd: OddMode) -> WallMap {
    let mut acc: BTreeMap<(i64, i64), (f64, f64, u32)> = BTreeMap::new();
    let mut edges: Vec<((i64, i64), (i64, i64))> = Vec::with_capacity(walls.len());
    for w in walls {
        let (ka, kb) = (key_pt(w.a), key_pt(w.b));
        if ka == kb {
            continue;
        }
        for (k, p) in [(ka, w.a), (kb, w.b)] {
            let e = acc.entry(k).or_insert((0.0, 0.0, 0));
            e.0 += p.x;
            e.1 += p.y;
            e.2 += 1;
        }
        edges.push((ka, kb));
    }
    let idx: BTreeMap<(i64, i64), usize> =
        acc.keys().enumerate().map(|(i, k)| (*k, i)).collect();
    let mut pts: Vec<Vec2> = vec![Vec2::new(0.0, 0.0); acc.len()];
    for (k, (sx, sy, n)) in &acc {
        pts[idx[k]] = Vec2::new(sx / *n as f64, sy / *n as f64);
    }
    let mut adjset: Vec<std::collections::BTreeSet<usize>> = vec![Default::default(); pts.len()];
    for (ka, kb) in &edges {
        let (a, b) = (idx[ka], idx[kb]);
        if a != b {
            adjset[a].insert(b);
            adjset[b].insert(a);
        }
    }
    let adj: Vec<Vec<usize>> = adjset.into_iter().map(|s| s.into_iter().collect()).collect();

    // Pairing: at every even-degree vertex pair darts by best-antiparallel
    // match (audit tol 1e-4 on |sin| of the deviation). Odd-degree
    // vertices pair nothing in Strict mode (VKind::Bad); in Pair mode
    // (bands v3, W2) the most-nearly-opposite darts pair greedily with
    // one leftover dart unpaired (VKind::OddPair — see build_map_with).
    // Degree-2 bends pair their two darts (a band
    // turns there — the audit stops strand walks at corners, but band
    // geometry must follow them; corners still gate interlace).
    let mut pairs = vec![Vec::new(); adj.len()];
    let mut kind = vec![VKind::Bad; adj.len()];
    for v in 0..adj.len() {
        let deg = adj[v].len();
        pairs[v] = vec![None; deg];
        if deg == 0 {
            kind[v] = VKind::Bad;
            continue;
        }
        if deg == 1 {
            kind[v] = VKind::Exit;
            continue;
        }
        if deg % 2 == 1 {
            if odd == OddMode::Strict {
                kind[v] = VKind::Bad; // odd degree ≥ 3
                continue;
            }
            // Bands v3 (W2): global-greedy most-nearly-opposite pairing,
            // one leftover dart unpaired (a true dangling end). The exact
            // selection + tie-break rule is documented on build_map_with.
            let p = pts[v];
            let dirs: Vec<Vec2> = adj[v].iter().map(|&w| unit(pts[w] - p)).collect();
            let phis: Vec<f64> = dirs
                .iter()
                .map(|d| d.y.atan2(d.x).rem_euclid(2.0 * std::f64::consts::PI))
                .collect();
            let mut used = vec![false; deg];
            loop {
                // Global-greedy min-deviation pair with the documented
                // tie-break. `best` holds (dev, −max(φ_i,φ_j), i, j); a
                // candidate replaces it only when its deviation is
                // STRICTLY smaller by more than ODD_TIE_EPS, or (dev
                // tied within the eps) its −max(φ) is smaller (greater
                // polar angle wins), or (dev AND φ tied) its canonical
                // (i, j) adjacency order is smaller. Bucketing dev by
                // ODD_TIE_EPS keeps 1-ulp float noise from silently
                // pre-empting the geometric tie-breaks.
                let mut best: Option<(f64, f64, usize, usize)> = None;
                for i in 0..deg {
                    if used[i] {
                        continue;
                    }
                    for j in i + 1..deg {
                        if used[j] {
                            continue;
                        }
                        let dev =
                            std::f64::consts::PI - dirs[i].dot(dirs[j]).clamp(-1.0, 1.0).acos();
                        let cand = (dev, -phis[i].max(phis[j]), i, j);
                        let better = match best {
                            None => true,
                            Some((bd, bnphi, bi, bj)) => {
                                if (cand.0 - bd).abs() > ODD_TIE_EPS {
                                    cand.0 < bd
                                } else if cand.1 != bnphi {
                                    cand.1 < bnphi
                                } else {
                                    (cand.2, cand.3) < (bi, bj)
                                }
                            }
                        };
                        if better {
                            best = Some(cand);
                        }
                    }
                }
                let Some((_, _, i, j)) = best else { break };
                used[i] = true;
                used[j] = true;
                pairs[v][i] = Some(adj[v][j]);
                pairs[v][j] = Some(adj[v][i]);
            }
            kind[v] = VKind::OddPair;
            continue;
        }
        if deg == 2 {
            let p = pts[v];
            let a = unit(pts[adj[v][0]] - p);
            let b = unit(pts[adj[v][1]] - p);
            let err = if a.dot(b) < 0.0 {
                a.cross(b).abs()
            } else {
                2.0
            };
            kind[v] = if err <= 1e-4 {
                VKind::Straight2
            } else {
                VKind::Corner
            };
            pairs[v][0] = Some(adj[v][1]);
            pairs[v][1] = Some(adj[v][0]);
            continue;
        }
        // deg ≥ 4: greedy antiparallel pairing.
        let p = pts[v];
        let dirs: Vec<Vec2> = adj[v].iter().map(|&w| unit(pts[w] - p)).collect();
        let mut used = vec![false; deg];
        let mut ok = true;
        for i in 0..deg {
            if used[i] {
                continue;
            }
            let (mut best, mut bj) = (f64::INFINITY, None);
            for j in i + 1..deg {
                if used[j] {
                    continue;
                }
                let err = if dirs[i].dot(dirs[j]) < 0.0 {
                    dirs[i].cross(dirs[j]).abs()
                } else {
                    2.0
                };
                // Round-7 canonical plan: on the BANDS map (OddMode::Pair)
                // bucket exact ties within ODD_TIE_EPS so 1-ulp float noise
                // cannot flip which collinear duplicate dart pairs first
                // (canonical adjacency order wins, keeping the earlier j).
                // The strict map keeps the pre-v3 strict `<` rule for byte
                // identity (OddMode::Strict is touched by no bands code).
                let better = if odd == OddMode::Pair {
                    err < best - ODD_TIE_EPS
                } else {
                    err < best
                };
                if better {
                    best = err;
                    bj = Some(j);
                }
            }
            let Some(j) = bj else { ok = false; break };
            if best > 1e-4 {
                ok = false;
                break;
            }
            used[i] = true;
            used[j] = true;
            pairs[v][i] = Some(adj[v][j]);
            pairs[v][j] = Some(adj[v][i]);
        }
        kind[v] = if ok { VKind::Joint } else { VKind::Bad };
    }
    WallMap { pts, adj, pairs, kind }
}

/// Read-only summary of a wall map's vertex kinds inside a region.
///
/// This is the per-substrate δ-validity envelope input (diss. §3.4.1 — the
/// angle ranges whose strands close) and the substrate scoring input for the
/// explorer: a closed strand network has **zero** degree-1 exits, zero
/// ray end-caps and zero bad (odd-degree / unpaired) vertices inside the
/// core. Straight-through midpoint joints (`straight2`) and antiparallel
/// crossings (`joint`) are the normal, expected vertex kinds.
///
/// Uses the same merge and core-region gates as the decoration plan:
/// vertices inside `region` only (windowing artefacts — exits and
/// end-caps on unshared boundary edges — lie outside a covered region).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ValidityStats {
    /// Total merged vertices inside the core region.
    pub core_vertices: usize,
    /// Degree-1 boundary exits (degree-1 ray endpoints) — strand openings.
    pub exit: usize,
    /// Degree-2 ray end-caps (corners) — strand openings.
    pub corner: usize,
    /// Odd-degree vertices (≥ 3) or deg ≥ 4 crossings whose darts do not
    /// pair antiparallel — unpaired strands.
    pub bad: usize,
    /// Degree-2 straight-through midpoint joints (normal).
    pub straight2: usize,
    /// Degree ≥ 4 antiparallel crossings (normal).
    pub joint: usize,
}

/// Count the wall-map vertex kinds inside `region`.
///
/// `region` is the view region to audit — the decoration plan's window
/// contract keeps every unshared host edge outside it, so the core here
/// is the region itself (optionally hairline-inset, as the caller likes).
pub fn validity_stats(walls: &[Wall], region: &BBox) -> ValidityStats {
    let m = build_map(walls);
    let core = m.core(region);
    let mut stats = ValidityStats::default();
    for (v, &in_core) in core.iter().enumerate() {
        if !in_core {
            continue;
        }
        stats.core_vertices += 1;
        match m.kind[v] {
            VKind::Exit => stats.exit += 1,
            VKind::Corner => stats.corner += 1,
            VKind::Bad => stats.bad += 1,
            VKind::Straight2 => stats.straight2 += 1,
            VKind::Joint => stats.joint += 1,
            // The strict map never carries OddPair (odd degree ≥ 3 is
            // Bad there); the arm keeps the match exhaustive.
            VKind::OddPair => {}
        }
    }
    stats
}

/// Wall-map feature extraction for the 24h δ/θ sweep (`sweep`).
///
/// A thin read-only wrapper over the private planar-map primitives
/// (`build_map`, `walk_strands`, `face_traversal`) so the sweep consumes
/// the same engine logic as the decoration gates instead of duplicating
/// the merge/walk/traverse pipeline. `region` is the view region used by
/// the audit convention: only vertices inside it are counted.
#[derive(Debug, Clone, PartialEq)]
pub struct WallMapFeatures {
    /// Vertex degree histogram over core vertices (region-interior).
    pub degree_hist: BTreeMap<usize, usize>,
    /// Number of strands decomposed from the map.
    pub strand_count: usize,
    /// Number of faces found by the half-edge traversal (conflict flag
    /// ignored — the audit's gates already decide conflicts separately).
    pub face_count: usize,
    /// Minimum absolute face area across all faces (0.0 if no faces).
    pub min_face_area: f64,
}

/// Count wall-map features over the view region (core vertices only).
pub fn wall_map_features(walls: &[Wall], region: &BBox) -> WallMapFeatures {
    let m = build_map(walls);
    let core = m.core(region);
    let mut degree_hist: BTreeMap<usize, usize> = BTreeMap::new();
    for (v, &in_core) in core.iter().enumerate() {
        if !in_core {
            continue;
        }
        let d = m.adj[v].len();
        *degree_hist.entry(d).or_insert(0usize) += 1;
    }
    let (strands, _census) = walk_strands(&m);
    let (faces, _conflict) = face_traversal(&m);
    let face_count = faces.len();
    let min_face_area = if face_count == 0 {
        0.0
    } else {
        faces.iter().map(|(_, a)| a.abs()).fold(f64::INFINITY, f64::min)
    };
    WallMapFeatures {
        degree_hist,
        strand_count: strands.len(),
        face_count,
        min_face_area,
    }
}

// ------------------------------------------------------------ strand walk --

/// One pass of a strand through a crossing vertex.
#[derive(Debug, Clone, Copy)]
struct Visit {
    vtx: usize,
    /// Index of this crossing along the strand (alternation parity).
    pos: usize,
    /// Unit travel tangent (previous visit/endpoint → next).
    dir: Vec2,
    /// Arc length from the previous crossing (or strand end) to this one.
    dprev: f64,
    /// Arc length to the next crossing (or strand end); NaN while open.
    dnext: f64,
}

#[derive(Debug, Clone)]
struct Strand {
    /// Vertices in travel order (a cycle without repetition if closed).
    pts: Vec<usize>,
    closed: bool,
    visits: Vec<Visit>,
}

/// Decompose the wall map into strands: maximal walks that pass straight
/// through joints, turn at corners, and stop at exits / unpaired darts.
/// Returns the strands plus per-vertex visit lists (crossing census).
fn walk_strands(m: &WallMap) -> (Vec<Strand>, Vec<Vec<(usize, usize)>>) {
    let n = m.pts.len();
    let mut seen: std::collections::HashSet<(usize, usize)> = Default::default();
    let mut ends: Vec<(usize, usize)> = Vec::new();
    for v in 0..n {
        for (i, &w) in m.adj[v].iter().enumerate() {
            if m.pairs[v][i].is_none() {
                ends.push((v, w));
            }
        }
    }
    let mut strands: Vec<Strand> = Vec::new();
    {
        let mut run_starts = |cand: &[(usize, usize)]| {
            for &(v0, w0) in cand {
                if seen.contains(&(v0, w0)) {
                    continue;
                }
                strands.push(walk_one(m, v0, w0, &mut seen));
            }
        };
        run_starts(&ends);
    }
    // Remaining darts belong to closed cycles.
    for v in 0..n {
        for &w in &m.adj[v] {
            if seen.contains(&(v, w)) {
                continue;
            }
            strands.push(walk_one(m, v, w, &mut seen));
        }
    }
    let mut at = vec![Vec::new(); n];
    for (si, s) in strands.iter().enumerate() {
        for vi in &s.visits {
            at[vi.vtx].push((si, vi.pos));
        }
    }
    (strands, at)
}

fn walk_one(
    m: &WallMap,
    v0: usize,
    w0: usize,
    seen: &mut std::collections::HashSet<(usize, usize)>,
) -> Strand {
    let mut pts = vec![v0];
    let mut visits: Vec<Visit> = Vec::new();
    let (mut prev, mut cur) = (v0, w0);
    let mut pos = 0;
    let mut run = 0.0;
    let mut closed = false;
    loop {
        seen.insert((prev, cur));
        seen.insert((cur, prev));
        run += (m.pts[cur] - m.pts[prev]).length();
        if cur == v0 && m.pair_at(cur, prev) == Some(w0) {
            // Back at the start with the arriving dart closing onto the
            // starting dart: the pass-through at v0 pairs them. (A
            // self-crossing orbit may pass through v0 mid-cycle — then
            // the arriving dart pairs elsewhere and the walk continues.)
            closed = true;
            if m.deg(v0) >= 4 && m.kind[v0] == VKind::Joint {
                visits.push(Visit {
                    vtx: v0,
                    pos,
                    dir: unit(m.pts[w0] - m.pts[prev]),
                    dprev: run,
                    dnext: f64::NAN,
                });
            }
            break;
        }
        pts.push(cur);
        let Some(nxt) = m.pair_at(cur, prev) else {
            break; // strand end (exit or unpaired dart)
        };
        if m.deg(cur) >= 4 && m.kind[cur] == VKind::Joint {
            visits.push(Visit {
                vtx: cur,
                pos,
                dir: unit(m.pts[nxt] - m.pts[prev]),
                dprev: run,
                dnext: f64::NAN,
            });
            pos += 1;
            run = 0.0;
        }
        prev = cur;
        cur = nxt;
    }
    // Fill in the arc lengths between consecutive crossings.
    for i in 0..visits.len() {
        visits[i].dnext = if i + 1 < visits.len() {
            visits[i + 1].dprev
        } else {
            run // tail after the last crossing (also the cycle's closing leg)
        };
    }
    if closed {
        // pts already starts at v0; no repeated vertex to remove.
        if visits.len() > 1 {
            // Closing visit's forward distance is the ring's opening leg.
            let first = visits.first().map(|v| v.dprev).unwrap_or(f64::NAN);
            visits.last_mut().unwrap().dnext = first;
        }
    }
    Strand {
        pts,
        closed,
        visits,
    }
}

/// Window-edge cap honesty: mark the stub-terminated arcs of every open
/// strand so the break cap law ignores them. The clip border (region ±
/// [`CLIP_PAD`]) is the view's own edge: a strand ending there is a clip
/// stub, not a strap end, and the cap (`cap = dprev.min(dnext)` — the
/// nearest NEIGHBOURING CROSSING along the over strand) has nothing to
/// measure there: no crossing sits past a stub, and a patch protruding
/// past it leaves the rendered view (≤ [`CLIP_PAD`] beyond the border).
/// Left unmarked, a first/last visit whose dprev/dnext runs to a stub
/// carries a cap of ~CLIP_PAD·√2 instead of the true neighbouring-
/// crossing distance, and every genuine crossing at such a joint is
/// clamp-skipped — the under side-line ink crosses the top band's fill
/// unbroken. (Measured 2026-12-27: all 264 clamp-skipped unders on the
/// five originals' 132 window-edge joints are stub arcs — zero genuine
/// neighbours — and 110/132 of those joints expose the ink inside the
/// top footprint at 3200px.)
///
/// Exits NOT on the clip border keep their cap: a protrusion past a
/// genuine interior strap end IS visible (the round-8 clamp policy's
/// home turf — [`break_at_detailed`]). Runs on the POST-split strands:
/// bandsplit recomputes dprev/dnext piecewise, and the pieces' head/tail
/// ends ARE the parent's stub ends, so the position test is exact there
/// too. A zero arc (a synthetic cut-end visit at the piece end) is left
/// alone — cap = 0 already means "no clamp" there, and marking it ∞
/// could newly clamp the crossing.
fn mark_clip_stub_caps(strands: &mut [Strand], m: &WallMap, region: &BBox) {
    for s in strands.iter_mut() {
        if s.closed || s.visits.is_empty() {
            continue;
        }
        let (Some(&head), Some(&tail)) = (s.pts.first(), s.pts.last()) else {
            continue;
        };
        if on_clip_border(m.pts[head], region) && s.visits[0].dprev > 0.0 {
            s.visits[0].dprev = f64::INFINITY;
        }
        let last = s.visits.len() - 1;
        if on_clip_border(m.pts[tail], region) && s.visits[last].dnext > 0.0 {
            s.visits[last].dnext = f64::INFINITY;
        }
    }
}

// ------------------------------------------------------ vertex splitting --

/// The piece set replacing the walked strands at a self-contact vertex
/// (bandsplit stage 2). A strand passing through the same map vertex
/// twice is cut at EVERY occurrence of EVERY repeated vertex, so each
/// piece's offset ring is simple where the parent's ring carved an
/// evenodd lens hole. `at` is the census rebuilt from the pieces'
/// visits — cut ends carry SYNTHESISED visits (the parent's position and
/// chord direction) so the crossing network keeps weaving the contact —
/// and `groups` lists each split parent's piece indices (in order).
/// The direction-arm class law (round-7 defect 5) reads each piece's
/// OWN centreline — a straight strap's pieces stay collinear (same arm,
/// no seam) and a bent strap's pieces legitimately differ at the bend —
/// so groups has no class-law consumer left; it remains as the
/// splitter's piece-provenance output, pinned by the split tests.
struct SplitSet {
    strands: Vec<Strand>,
    at: Vec<Vec<(usize, usize)>>,
    /// Piece provenance only (struct doc): the rank law's class
    /// pre-union — its only reader — is retired.
    #[allow(dead_code)]
    groups: Vec<Vec<usize>>,
}

/// Split every strand at every occurrence of every repeated vertex.
/// Strands without a repeated vertex pass through UNCHANGED (identity —
/// the byte-identity mechanism for zero-repeat cards: strand order,
/// indices and census are preserved exactly, so their renders are
/// byte-identical).
fn split_repeated_vertices(m: &WallMap, strands: &[Strand]) -> SplitSet {
    let mut out: Vec<Strand> = Vec::with_capacity(strands.len());
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for s in strands {
        let pieces = split_strand(m, s);
        if pieces.len() == 1 {
            out.push(pieces.into_iter().next().unwrap());
        } else {
            let base = out.len();
            groups.push((base..base + pieces.len()).collect());
            out.extend(pieces);
        }
    }
    let mut at = vec![Vec::new(); m.pts.len()];
    for (si, s) in out.iter().enumerate() {
        for vi in &s.visits {
            at[vi.vtx].push((si, vi.pos));
        }
    }
    SplitSet {
        strands: out,
        at,
        groups,
    }
}

/// One strand cut at every occurrence of every repeated vertex.
///
/// Pieces are the index ranges between consecutive cuts; a piece is
/// CLOSED iff its two endpoints share the cut vertex (the figure-8's
/// middle loop). The census stays honest at the contact: at each cut
/// occurrence carrying a parent pass-through visit, the synthetic visit
/// goes to the ARRIVING piece — unless that piece is a loop at the
/// vertex (both its ends at v), in which case the DEPARTING piece
/// carries it. Exactly one piece represents each pass, so the rebuilt
/// census keeps the parent's multiplicity (2 → a woven crossing; ≥3 →
/// the census's skip — the at3/at4p residual). Pieces inherit the
/// parent's visit POSITIONS, so the alternation parity carries over
/// piecewise; dprev/dnext are recomputed as the piece's own arc lengths
/// (the break patch clamp). Repeated vertices that are NOT joints record
/// no parent visit: the split still applies (the lens coverage fix), but
/// no synthetic crossing is possible there.
fn split_strand(m: &WallMap, s: &Strand) -> Vec<Strand> {
    let n = s.pts.len();
    if n < 2 {
        return vec![s.clone()];
    }
    let mut occ: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, &v) in s.pts.iter().enumerate() {
        occ.entry(v).or_default().push(i);
    }
    let repeated: Vec<usize> = occ
        .iter()
        .filter(|(_, os)| os.len() >= 2)
        .map(|(&v, _)| v)
        .collect();
    if repeated.is_empty() {
        return vec![s.clone()]; // zero repeats: identity (byte-identity)
    }
    let mut cuts: Vec<usize> = repeated
        .iter()
        .flat_map(|&v| occ[&v].iter().copied())
        .collect();
    cuts.sort_unstable();
    cuts.dedup();

    // Parent visit -> pts occurrence. Walk order == pts order, so the
    // Joint indices enumerate s.visits in order; the closed strand's
    // closing visit sits at occurrence 0 and sorts LAST. (An open
    // strand's start/end vertices are never joints — their darts are
    // unpaired — so the mapping is exact.)
    let is_joint = |i: usize| m.deg(s.pts[i]) >= 4 && m.kind[s.pts[i]] == VKind::Joint;
    let mut occ_visit: Vec<Option<usize>> = vec![None; n];
    let mut slot = 0usize;
    for i in 1..n {
        if (s.closed || i < n - 1) && is_joint(i) {
            occ_visit[i] = Some(slot);
            slot += 1;
        }
    }
    if s.closed && is_joint(0) {
        occ_visit[0] = Some(slot);
        slot += 1;
    }
    debug_assert_eq!(slot, s.visits.len());

    // Piece ranges: (start, end) parent indices, `wrapped` for the
    // closed strand's [ck..n-1]+[0..c1] arc. Open: the head [0..c1] and
    // tail [ck..n-1] exist only when they carry ≥2 vertices.
    let mut ranges: Vec<(usize, usize, bool)> = Vec::new();
    if s.closed {
        for w in cuts.windows(2) {
            ranges.push((w[0], w[1], false));
        }
        ranges.push((*cuts.last().unwrap(), *cuts.first().unwrap(), true));
    } else {
        if cuts[0] > 0 {
            ranges.push((0, cuts[0], false));
        }
        for w in cuts.windows(2) {
            ranges.push((w[0], w[1], false));
        }
        if *cuts.last().unwrap() < n - 1 {
            ranges.push((*cuts.last().unwrap(), n - 1, false));
        }
    }
    if ranges.len() == 1 {
        // Pathological: the cuts bound the whole strand (an open strand
        // starting AND ending at the same repeated vertex) — nothing to
        // cut; the parent passes through unchanged.
        return vec![s.clone()];
    }

    // Which cut ends carry a synthetic visit, and which parent slot.
    let np = ranges.len();
    let mut synth_start: Vec<Option<usize>> = vec![None; np];
    let mut synth_end: Vec<Option<usize>> = vec![None; np];
    for &c in &cuts {
        let Some(slot) = occ_visit[c] else { continue };
        let v = s.pts[c];
        // The piece ARRIVING at c (its range ends at c) and the piece
        // DEPARTING from c.
        let (ei, &(ea, _, _)) = ranges
            .iter()
            .enumerate()
            .find(|(_, &(_, b, _))| b == c)
            .expect("every cut ends a piece");
        let di = ranges
            .iter()
            .position(|&(a, _, _)| a == c)
            .expect("every cut starts a piece");
        let e_loop = s.pts[ea] == v; // the arriving piece is a loop at v
        if e_loop {
            synth_start[di] = Some(slot);
        } else {
            synth_end[ei] = Some(slot);
        }
    }

    // Build the pieces.
    let mut pieces: Vec<Strand> = Vec::with_capacity(np);
    for (pi, &(a, b, wrapped)) in ranges.iter().enumerate() {
        // The piece's vertices (parent indices) in travel order. A piece
        // whose ends share the cut vertex is a LOOP: stored WITHOUT the
        // repeated endpoint — the parent's closed convention
        // ([`offset_pts_at`] cycles pts modulo n; a duplicated end would
        // offset a zero-length seam edge). Consecutive duplicate vertices
        // cannot occur (degenerate walls are skipped by the map), so a
        // loop keeps ≥2 vertices after the pop.
        let mut pp: Vec<usize> = if wrapped {
            let mut v: Vec<usize> = s.pts[a..].to_vec();
            v.extend_from_slice(&s.pts[..=b]);
            v
        } else {
            s.pts[a..=b].to_vec()
        };
        let closed = pp[0] == pp[pp.len() - 1];
        if closed {
            pp.pop();
        }
        let l = pp.len();
        // Visit slots at the piece's own positions, in piece order:
        // start synthetic (position 0), interiors, end synthetic.
        let mut slots: Vec<usize> = Vec::new();
        let mut vpos: Vec<usize> = Vec::new(); // parallel: pp positions
        if let Some(t) = synth_start[pi] {
            slots.push(t);
            vpos.push(0);
        }
        // Interior occurrences: parent indices strictly inside the range.
        let interior: Vec<usize> = if wrapped {
            let mut v: Vec<usize> = (a + 1..n).collect();
            v.extend(0..b);
            v
        } else {
            (a + 1..b).collect()
        };
        for &i in &interior {
            if let Some(t) = occ_visit[i] {
                slots.push(t);
                let pos = if i >= a { i - a } else { (n - a) + i };
                vpos.push(pos);
            }
        }
        if let Some(t) = synth_end[pi] {
            slots.push(t);
            vpos.push(l - 1);
        }
        // Arc lengths along the piece (its own polyline).
        let arc = |i: usize, j: usize| -> f64 {
            (i..j)
                .map(|k| (m.pts[pp[k + 1]] - m.pts[pp[k]]).length())
                .sum()
        };
        let mut visits: Vec<Visit> = Vec::with_capacity(slots.len());
        for (k, &t) in slots.iter().enumerate() {
            let pv = s.visits[t];
            let dprev = if k == 0 {
                arc(0, vpos[k])
            } else {
                arc(vpos[k - 1], vpos[k])
            };
            let mut dnext = if k + 1 < slots.len() {
                arc(vpos[k], vpos[k + 1])
            } else {
                arc(vpos[k], l - 1)
            };
            if closed && k + 1 == slots.len() {
                // Cyclic closure: the last visit's next runs on to the
                // cycle seam edge and (the parent's rule) the opening leg
                // back to the first visit.
                dnext += (m.pts[pp[0]] - m.pts[pp[l - 1]]).length();
                if slots.len() > 1 {
                    dnext += arc(0, vpos[0]);
                }
            }
            visits.push(Visit {
                vtx: pv.vtx,
                pos: pv.pos,
                dir: pv.dir,
                dprev,
                dnext,
            });
        }
        pieces.push(Strand {
            pts: pp,
            closed,
            visits,
        });
    }
    pieces
}

// ------------------------------------------------------------- parity UF --

/// Union-find over strands carrying seed parities: `x[a] ^ x[b] = w`
/// equations (interlace alternation), solved incrementally; `unite`
/// returns false on contradiction.
struct ParityUf {
    parent: Vec<usize>,
    rank: Vec<u8>,
    xr: Vec<bool>, // seed[x] ^ seed[parent[x]]
}

impl ParityUf {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
            xr: vec![false; n],
        }
    }

    fn find(&mut self, x: usize) -> (usize, bool) {
        if self.parent[x] == x {
            return (x, false);
        }
        let (r, p) = self.find(self.parent[x]);
        self.xr[x] ^= p;
        self.parent[x] = r;
        (r, self.xr[x])
    }

    fn unite(&mut self, a: usize, b: usize, w: bool) -> bool {
        let (ra, pa) = self.find(a);
        let (rb, pb) = self.find(b);
        if ra == rb {
            return (pa ^ pb) == w;
        }
        // seed[a] = pa' relative to ra etc.; need seed[ra]^seed[rb] so that
        // seed[a]^seed[b] = w.
        let link = pa ^ pb ^ w; // seed[ra] ^ seed[rb]
        if self.rank[ra] < self.rank[rb] {
            self.parent[ra] = rb;
            self.xr[ra] = link;
        } else {
            self.parent[rb] = ra;
            self.xr[rb] = link;
            if self.rank[ra] == self.rank[rb] {
                self.rank[ra] += 1;
            }
        }
        true
    }
}

// --------------------------------------------------------------- faces ----

/// Half-edge face traversal (same CCW-order / prev-neighbour rule and
/// interior-face convention as the audit). Returns (cycle, signed area)
/// per face, plus a conflict flag if any dart is claimed twice.
fn face_traversal(m: &WallMap) -> (Vec<(Vec<usize>, f64)>, bool) {
    let n = m.pts.len();
    let order: Vec<Vec<usize>> = (0..n)
        .map(|v| {
            let mut o = m.adj[v].clone();
            o.sort_by(|&a, &b| {
                let p = m.pts[v];
                fa(m.pts[a].y - p.y, m.pts[a].x - p.x)
                    .total_cmp(&fa(m.pts[b].y - p.y, m.pts[b].x - p.x))
            });
            o
        })
        .collect();
    // next[(u,v)] = (v, the neighbour of v just BEFORE u in CCW order).
    let mut nxt: BTreeMap<(usize, usize), (usize, usize)> = BTreeMap::new();
    for v in 0..n {
        let d = order[v].len();
        for i in 0..d {
            nxt.insert(
                (order[v][i], v),
                (v, order[v][(i + d - 1) % d]),
            );
        }
    }
    let mut seen: std::collections::HashSet<(usize, usize)> = Default::default();
    let mut faces: Vec<(Vec<usize>, f64)> = Vec::new();
    let mut conflict = false;
    let mut claimed: std::collections::HashSet<(usize, usize)> = Default::default();
    for d0 in nxt.keys().copied() {
        if seen.contains(&d0) {
            continue;
        }
        let mut cyc = Vec::new();
        let mut c = d0;
        while !seen.contains(&c) {
            seen.insert(c);
            if !claimed.insert(c) {
                conflict = true;
            }
            cyc.push(c.0);
            c = nxt[&c];
        }
        let mut area = 0.0;
        let k = cyc.len();
        for i in 0..k {
            let (p, q) = (m.pts[cyc[i]], m.pts[cyc[(i + 1) % k]]);
            area += p.cross(q);
        }
        faces.push((cyc, area / 2.0));
    }
    (faces, conflict)
}

fn fa(y: f64, x: f64) -> f64 {
    // atan2 mapped to [0, 2pi) with a total order
    let a = y.atan2(x);
    if a < 0.0 {
        a + std::f64::consts::TAU
    } else {
        a
    }
}

/// Fill style: interior face 2-colouring (dual BFS restricted to faces
/// whose cycle lies entirely in the core — clipped rim oddities are
/// window artefacts, audit convention).
fn faces_and_colors(
    m: &WallMap,
    core: &[bool],
    style: Decoration,
) -> Result<Vec<(Vec<Vec2>, u8)>, DecorationError> {
    let n = m.pts.len();
    let any = |k: VKind| (0..n).any(|v| core[v] && m.kind[v] == k);
    let odd = (0..n).filter(|&v| core[v] && m.deg(v) % 2 == 1).count();
    if odd > 0 {
        let w = WallMap::witness(m, core, |v| m.deg(v) % 2 == 1).unwrap();
        return Err(deco_err(
            style,
            format!(
                "the wall map has {odd} odd-degree vertex/vertices inside the view \
                 (e.g. at ({:.3}, {:.3})) — fill needs an Eulerian map (2- and \
                 4-valent vertices only, Kaplan §3.7.1); generic contact angles \
                 open the strands, try a classic angle",
                m.pts[w].x, m.pts[w].y
            ),
        ));
    }
    if any(VKind::Corner) {
        let w = WallMap::witness(m, core, |v| m.kind[v] == VKind::Corner).unwrap();
        return Err(deco_err(
            style,
            format!(
                "a ray ends on a host edge inside the view (a 2-valent end-cap \
                 at ({:.3}, {:.3})) — the wall map does not close into a face \
                 tiling at this angle",
                m.pts[w].x, m.pts[w].y
            ),
        ));
    }
    let (faces, conflict) = face_traversal(m);
    if conflict {
        return Err(deco_err(
            style,
            "the wall map is non-manifold (a dart is claimed by two faces)".into(),
        ));
    }
    let interior: Vec<bool> = faces
        .iter()
        .map(|(cyc, _)| cyc.iter().all(|&v| core[v]))
        .collect();
    // Dual adjacency across darts whose BOTH endpoints are core.
    let mut first: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut adjf: Vec<Vec<usize>> = vec![Vec::new(); faces.len()];
    for (fi, (cyc, _)) in faces.iter().enumerate() {
        let k = cyc.len();
        for i in 0..k {
            first.insert((cyc[i], cyc[(i + 1) % k]), fi);
        }
    }
    for (d, fi) in &first {
        if !interior[*fi] {
            continue;
        }
        if !(core[d.0] && core[d.1]) {
            continue;
        }
        if let Some(&fj) = first.get(&(d.1, d.0)) {
            if fj != *fi && interior[fj] {
                adjf[*fi].push(fj);
                adjf[fj].push(*fi);
            }
        }
    }
    let mut col = vec![u8::MAX; faces.len()];
    for s in 0..faces.len() {
        if col[s] != u8::MAX || !interior[s] {
            continue;
        }
        col[s] = 0;
        let mut q = std::collections::VecDeque::from([s]);
        while let Some(u) = q.pop_front() {
            for &w in &adjf[u] {
                if col[w] == u8::MAX {
                    col[w] = col[u] ^ 1;
                    q.push_back(w);
                } else if col[w] == col[u] {
                    return Err(deco_err(
                        style,
                        "the face adjacency is not 2-colourable (odd dual cycle)"
                            .to_string(),
                    ));
                }
            }
        }
    }
    let out = faces
        .iter()
        .zip(&col)
        .filter(|((_, a), c)| **c != u8::MAX && *a > 1e-12)
        .map(|((cyc, _), &c)| (cyc.iter().map(|&v| m.pts[v]).collect(), c))
        .collect();
    Ok(out)
}

// ------------------------------------------------- generalised fill (D2) --

/// The generalised decoration entry (strapgen D2): the bands-style Fill
/// that renders on NON-Eulerian wall maps too, identical to
/// [`plan_decoration`] everywhere the strict pipeline already applies.
///
/// # The derived formulation (conflict-driven region merge)
///
/// The strict Fill gate is the Eulerian precondition of Kaplan §3.7.1:
/// a connected plane graph's faces are properly 2-colourable exactly
/// when its dual is bipartite, and an odd-degree vertex makes its face
/// fan an odd dual cycle. The wall map's oddities come in two kinds,
/// and they are NOT equally constraining:
///
/// * **Degree-1 exits are bridges.** An edge with the same face on both
///   sides is a bridge; bridges carry no dual edge and impose NO
///   colouring constraint — an open strand end is a zero-width spike in
///   its face's boundary, invisible to the fill. The strict gate refuses
///   them conservatively (degree 1 is odd); the generalised fill accepts
///   them.
/// * **Odd degree ≥ 3 (bad vertices)** force a real conflict: the face
///   fan around the vertex is an odd dual cycle (some consecutive pair
///   must share a colour). The resolution is a canonical REGION MERGE,
///   applied exactly where it is forced: the BFS 2-colouring scans dual
///   edges in dart order, and the moment an edge joins two regions
///   forced to the same colour — an odd dual cycle crossing it, whose
///   local signature is such a vertex fan — the two regions are unioned
///   and keep that colour. The merged pair's band boundary vanishes;
///   that vanishing is the documented semantic cost of the merge. No
///   vertex-local geometry pre-decides the merges: every odd fan
///   surfaces as a conflict exactly where it blocks alternation, and
///   merges happen there and nowhere else — no boundary is lost where
///   alternation is still possible. Degree-2 end-caps (corners) are
///   even: the face traversal closes through them normally, no merge.
///
/// # The painted set (why generalisation is possible at all)
///
/// The strict output filter keeps only faces of POSITIVE signed area —
/// the unbounded/background face (and any degenerate zero-area cycle)
/// is never painted, in either path. The generalised fill therefore
/// COLOURS EXACTLY WHAT IT PAINTS: the dual graph and the BFS run over
/// the painted faces only, and the background carries no colour and no
/// edge. An odd dual cycle running through the background is invisible
/// — its resolution can never be seen — so ignoring the background
/// resolves it for free; this is the key that unlocks the domino map
/// (odd cycle square–square–background, no visible merge needed). Only
/// odd cycles among PAINTED faces (e.g. K4's three bounded triangles,
/// whose dual is itself a triangle) force a visible merge, and there
/// the conflict-driven rule applies it where alternation blocks.
///
/// The result is a proper 2-colouring of the PAINTED region graph BY
/// CONSTRUCTION (each merge removes one odd-cycle obstruction; face
/// colours are assigned once and never change; every painted dual edge
/// is scanned), so no fallback pass is needed. Deterministic:
/// face-index seed order, BTreeMap dart order, first-touch root
/// colours — every render is a pure function of the wall set, no RNG,
/// no hidden state.
///
/// # Byte-identity contract
///
/// When the map satisfies the strict preconditions (no odd-degree core
/// vertex, no core end-cap), this function delegates to the strict
/// pipeline verbatim — every Eulerian render is byte-identical to
/// [`plan_decoration`] BY CONSTRUCTION (the same code runs), including
/// the strict path's silent empty plan on an empty wall map. The
/// deviations are exactly: (a) the odd-degree and end-cap refusal
/// classes become renders; (b) the plan carries
/// [`DecorationPlan::general_fill`] = true, which no renderer reads.
///
/// # The other styles
///
/// Outline is ungated in the strict pipeline already (open strands get
/// butt-capped side lines — [`walk_strands`] stops at exits and
/// unpaired darts, and [`offset_pts`] feet them). Interlace /
/// OutlineInterlace keep their strict gates: the over/under breaks need
/// every crossing paired into exactly two strands and a consistent
/// parity system, and open-end maps are the clearly-impossible class
/// for a total over/under order. Those styles delegate to
/// [`plan_decoration`] unchanged, refusals and messages included.
pub fn plan_decoration_general(
    walls: &[Wall],
    band_w: f64,
    style: Decoration,
    region: &BBox,
) -> Result<DecorationPlan, DecorationError> {
    if style != Decoration::Fill {
        // Outline / Interlace / OutlineInterlace: the strict pipeline
        // (Outline is already ungated; the interlace gates are the
        // honest refusals — see the function docs).
        return plan_decoration(walls, band_w, style, region);
    }
    if !band_w.is_finite() || band_w <= 0.0 {
        return Err(DecorationError {
            style: style.name(),
            reason: format!("band width must be a positive finite number, got {band_w}"),
            medallion: None,
        });
    }
    let line_w = LINE_FRAC * band_w;
    let m = build_map(walls);
    if m.pts.is_empty() {
        // Mirrors the strict path exactly (it returns the empty plan):
        // the byte-identity contract covers every map the strict gate
        // accepts, and an empty map satisfies the strict preconditions.
        return Ok(DecorationPlan {
            band_w,
            line_w,
            ..Default::default()
        });
    }
    let core = m.core(region);
    // The Eulerian subcase: strict preconditions hold → delegate
    // verbatim (the byte-identity contract: same code, same bytes).
    let odd = (0..m.pts.len()).any(|v| core[v] && m.deg(v) % 2 == 1);
    let corner = (0..m.pts.len()).any(|v| core[v] && m.kind[v] == VKind::Corner);
    if !odd && !corner {
        let mut plan = DecorationPlan {
            band_w,
            line_w,
            ..Default::default()
        };
        plan.faces = faces_and_colors(&m, &core, style)?;
        return Ok(plan);
    }
    // The generalised fill: conflict-driven region merge + root BFS
    // 2-colouring over the painted faces, flagged for the honest UX.
    let faces = faces_and_colors_general(&m, &core, style)?;
    Ok(DecorationPlan {
        band_w,
        line_w,
        faces,
        general_fill: true,
        ..Default::default()
    })
}

/// Union-find over faces for the region merge: path-halving find,
/// union by size. Deterministic — no randomness anywhere in the module.
struct FaceUf {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl FaceUf {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        let mut x = x;
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra == rb {
            return;
        }
        if self.size[ra] < self.size[rb] {
            self.parent[ra] = rb;
            self.size[rb] += self.size[ra];
        } else {
            self.parent[rb] = ra;
            self.size[ra] += self.size[rb];
        }
    }
}

/// The generalised fill's colouring (see [`plan_decoration_general`]):
/// face traversal → dual adjacency (the SAME construction as the strict
/// path) → conflict-driven region-merge BFS 2-colouring (the odd dual
/// cycles the strict path refuses are merged where they block
/// alternation; the result is a proper 2-colouring of the region graph
/// by construction). Returns the painted faces with the strict path's
/// interior/area filters (a map with no interior faces yields an empty
/// face list, exactly as the strict path does), or the honest
/// non-manifold refusal (the only refusal class the strict path keeps
/// that the generalised path must also keep).
fn faces_and_colors_general(
    m: &WallMap,
    core: &[bool],
    style: Decoration,
) -> Result<Vec<(Vec<Vec2>, u8)>, DecorationError> {
    let (faces, conflict) = face_traversal(m);
    if conflict {
        return Err(deco_err(
            style,
            "the wall map is non-manifold (a dart is claimed by two faces)".into(),
        ));
    }
    let interior: Vec<bool> = faces
        .iter()
        .map(|(cyc, _)| cyc.iter().all(|&v| core[v]))
        .collect();
    // The PAINTED set: interior faces with positive signed area —
    // exactly the faces the output filter (`*a > 1e-12`, the strict
    // path's own criterion) keeps. The unbounded/background face (and
    // any degenerate zero-area cycle) is NEVER painted: it gets no
    // colour and joins no dual edge. An odd dual cycle running through
    // the unpainted background is therefore invisible and is resolved
    // by IGNORING the background — that invisibility is what makes the
    // generalisation possible at all (the strict gate refuses those
    // cycles conservatively, unable to see that their resolution would
    // never be visible). Only odd cycles among PAINTED faces force a
    // visible merge, applied by the conflict-driven pass below.
    let painted: Vec<bool> = faces
        .iter()
        .zip(&interior)
        .map(|((_, a), &i)| i && *a > 1e-12)
        .collect();
    // Dual adjacency across darts whose BOTH endpoints are core and
    // whose BOTH faces are painted — the strict path's dart
    // construction (kept verbatim so the two paths can never drift on
    // WHICH faces exist), narrowed to the painted set.
    let mut first: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for (fi, (cyc, _)) in faces.iter().enumerate() {
        let k = cyc.len();
        for i in 0..k {
            first.insert((cyc[i], cyc[(i + 1) % k]), fi);
        }
    }
    let mut adjf: Vec<Vec<usize>> = vec![Vec::new(); faces.len()];
    for (d, fi) in &first {
        if !painted[*fi] {
            continue;
        }
        if !(core[d.0] && core[d.1]) {
            continue;
        }
        if let Some(&fj) = first.get(&(d.1, d.0)) {
            if fj != *fi && painted[fj] {
                adjf[*fi].push(fj);
                adjf[fj].push(*fi);
            }
        }
    }
    // Conflict-driven region merge + BFS 2-colouring (single pass).
    //
    // The strict path REFUSES the odd dual cycle ("not 2-colourable");
    // the generalised path RESOLVES it: colours live on union-find
    // roots, and the moment BFS scans a dual edge whose two region
    // colours are equal — an odd dual cycle crossing that edge (the
    // local signature is an odd-degree vertex's face fan) — the two
    // regions are unioned and keep that colour. The merged pair's
    // band boundary vanishes; that vanishing is the documented
    // semantic cost. No vertex-local geometry decides the merges:
    // every odd fan surfaces as a conflict exactly where it blocks
    // alternation, and merges happen there and nowhere else. Degree-1
    // exits are bridges (same face both sides → no dual edge, never
    // scanned, never merged); degree-2 end-caps close faces normally.
    //
    // Termination: each merge unions two distinct roots (the root
    // count strictly decreases); face colours are assigned once and
    // never change. Completeness: every PAINTED face is coloured (the
    // painted dual graph is exactly the graph this pass traverses; the
    // unpainted background carries no colour and no edge) and every
    // painted dual edge is scanned when its endpoint pops, so
    // same-coloured dual-adjacent painted faces at the end are exactly
    // the merged pairs — the colouring is a proper 2-colouring of the
    // painted region graph BY CONSTRUCTION, no fallback needed.
    // Determinism: face-index seed order, BTreeMap dart order,
    // first-touch root colours.
    let mut uf = FaceUf::new(faces.len());
    let mut col = vec![u8::MAX; faces.len()];
    let mut root_col: BTreeMap<usize, u8> = BTreeMap::new();
    for s in 0..faces.len() {
        if !painted[s] || col[s] != u8::MAX {
            continue;
        }
        let rs = uf.find(s);
        root_col.insert(rs, 0);
        col[s] = 0;
        let mut q = std::collections::VecDeque::from([s]);
        while let Some(u) = q.pop_front() {
            let cu = col[u];
            for &w in &adjf[u] {
                let ru = uf.find(u);
                let rw = uf.find(w);
                if rw == ru {
                    // Internal to the region: same colour; keep the
                    // traversal going so the region's far faces are
                    // reached even when the region has no other
                    // border.
                    if col[w] == u8::MAX {
                        col[w] = cu;
                        q.push_back(w);
                    }
                    continue;
                }
                match root_col.get(&rw).copied() {
                    None => {
                        root_col.insert(rw, cu ^ 1);
                        col[w] = cu ^ 1;
                        q.push_back(w);
                    }
                    Some(cw) if cw != cu => {
                        // Region rw already carries the opposite
                        // colour (its first face was coloured earlier
                        // in the traversal); w joins it.
                        if col[w] == u8::MAX {
                            col[w] = cw;
                            q.push_back(w);
                        }
                    }
                    Some(_) => {
                        // cw == cu: the odd dual cycle crosses THIS
                        // edge — merge the two regions. Both already
                        // carry colour cu, so the merged region keeps
                        // it; the stale root entries of ru/rw are
                        // never consulted again (lookups go through
                        // find()).
                        uf.union(ru, rw);
                        let nr = uf.find(u);
                        root_col.insert(nr, cu);
                        if col[w] == u8::MAX {
                            col[w] = cu;
                            q.push_back(w);
                        }
                    }
                }
            }
        }
    }    let out = faces
        .iter()
        .zip(&col)
        .filter(|((_, a), c)| **c != u8::MAX && *a > 1e-12)
        .map(|((cyc, _), &c)| (cyc.iter().map(|&v| m.pts[v]).collect(), c))
        .collect();
    Ok(out)
}

// ------------------------------------------------------------ join geometry --

/// Outcome of the offset-join computation at one polyline vertex
/// (spike_mitre.py `join_geometry`).
enum Join {
    /// Collinear: emit the plain offset feet.
    Noop,
    /// Mitre: (left, right) corner points on the bisector at distance
    /// l = d / sin(θ/2) from the vertex, in opposite directions.
    Mitre(Vec2, Vec2),
    /// Clamped near-hairpin: bevel through the offset feet
    /// (f1l, f1r, f2l, f2r), each at distance exactly d from the vertex.
    Bevel(Vec2, Vec2, Vec2, Vec2),
}

/// The mitre law applied while offsetting a strand's centerline.
///
/// [`JoinLaw::Classic`] is the historical law, byte-pinned by the strict
/// `--decoration` battery: every corner mitres unless the spike exceeds
/// [`MITRE_CLAMP`]·d, in which case it clamps to a bevel through the
/// offset feet.
///
/// [`JoinLaw::CollisionBevel`] adds one local collision check (threaded
/// through [`offset_pts_at`] for the strapwork-bands path, but kept
/// UNWIRED there on the census evidence below): along each strand
/// edge (v_i → v_{i+1}) of length L, a mitre corner's spike point projects
/// onto the edge line at
///
/// `reach = l·cos(θ/2) = d / tan(θ/2)`   (θ = interior angle at the corner)
///
/// from the vertex (the mitre point sits at `l = d/sin(θ/2)` on the
/// bisector, and the bisector meets each leg under θ/2 — the same
/// derivation as [`MITRE_CLAMP`]'s clamp). When the two endpoint corners'
/// reaches overlap the edge —
///
/// `reach_i + reach_{i+1} > L`  ⇒  bevel BOTH corners,
///
/// because the mitre points then cross along the edge. Noop corners
/// (θ ≈ π, reach ≈ 0) and clamped-bevel corners (already feet, no spike)
/// contribute reach 0, so they never trigger — and never change — the law.
///
/// Honest scope (bandsimple job, 2026-12-17 census, all 294 cards): the
/// mitre-collision hypothesis is REFUTED as a fix for the registry's
/// non-simple band rings. The non-simple defect cards (hexagram,
/// star-cross, star-cross-8-2, khatam-girih, girih-rhombus) fire ZERO
/// edges under this law — their ring crossings are topological (strand
/// orbits pass through self-coincident centerline vertices twice, so
/// both passes' offset feet cross; every join at those vertices is a
/// [`Join::Noop`], there is no mitre to bevel), which no corner-local
/// law can reach. And wiring the law registry-wide REGRESSES: it fires
/// on 48 032 edges across ~90 other cards and proper self-crossings go
/// 38 526 → 142 152 (+269%), 67 cards worse / 0 better, nine
/// perfectly-simple cards broken (mechanism: bevel foot-foldback — the
/// bevel chord of a beveled long mitre spike crosses the adjacent
/// offset segment; pinned by the golden-triangle 0 → 1 probe). So the
/// law ships as tested, unit-test-pinned machinery, unwired:
/// [`plan_decoration_bands`] keeps [`JoinLaw::Classic`] and the bands
/// path stays byte-identical to the pre-job tip registry-wide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JoinLaw {
    /// Historical law — every strict decoration path pins it, and the
    /// bands path keeps it (census evidence above).
    Classic,
    /// Bevel both corners of every strand edge whose endpoint mitre
    /// reaches collide along the edge. Constructed only by the unit
    /// tests below — wiring it into [`plan_decoration_bands`] is the
    /// one-word change at that call site, deliberately not taken on
    /// the 2026-12-17 census evidence.
    #[allow(dead_code)]
    CollisionBevel,
}

/// The classic single-corner join law (Noop / Mitre / clamp-Bevel), kept
/// as the pinned entry point for the strict-decoration unit tests. The
/// production offsetters all go through [`join_geometry_at`]; with
/// `force_bevel == false` that is exactly this function, so the strict
/// paths stay byte-identical by construction.
#[cfg(test)]
fn join_geometry(prev: Vec2, v: Vec2, next: Vec2, d: f64) -> Join {
    join_geometry_at(prev, v, next, d, false)
}

fn join_geometry_at(prev: Vec2, v: Vec2, next: Vec2, d: f64, force_bevel: bool) -> Join {
    let u = unit(prev - v);
    let x = unit(next - v);
    let cos_t = u.dot(x).clamp(-1.0, 1.0);
    let theta = cos_t.acos();
    // Straight-through vertex (anti-parallel legs, θ ≈ π): the two
    // offset parallels coincide, so the mitre intersection is
    // degenerate (isect divides by ~0 → NaN). Detect it geometrically
    // (the cross product vanishes) rather than via π − theta: acos near
    // -1 loses precision (θ = π − 2.1e-8 measured here, NOT within 1e-12
    // of π), so the old tolerance let genuine straight-through vertices
    // fall through to the parallel-lines mitre branch.
    if u.cross(x).abs() < 1e-6 && cos_t < 0.0 {
        return Join::Noop;
    }
    // Left normals of travel: incoming direction = -u, outgoing = x.
    let n1 = Vec2::new(u.y, -u.x);
    let n2 = Vec2::new(-x.y, x.x);
    let s = (theta / 2.0).sin();
    if d / s > MITRE_CLAMP * d || force_bevel {
        return Join::Bevel(
            v + n1 * d,
            v - n1 * d,
            v + n2 * d,
            v - n2 * d,
        );
    }
    // Exact mitre: intersect the left parallels and the right parallels.
    let cl = isect(v + n1 * d, -u, v + n2 * d, x);
    let cr = isect(v - n1 * d, -u, v - n2 * d, x);
    Join::Mitre(cl, cr)
}

fn isect(p: Vec2, d1: Vec2, q: Vec2, d2: Vec2) -> Vec2 {
    let den = d1.cross(d2);
    let t = (q - p).cross(d2) / den;
    p + d1 * t
}

/// Feet of the offset at a polyline endpoint, given the travel direction.
fn feet(p: Vec2, dir: Vec2, d: f64) -> (Vec2, Vec2) {
    let dir = unit(dir);
    let n = Vec2::new(-dir.y, dir.x);
    (p + n * d, p - n * d)
}

/// Per-corner bevel flags for [`JoinLaw::CollisionBevel`]: `flags[k]` is
/// true when the mitre spike of corner `k` (or of the edge's other
/// endpoint corner) reaches past the opposite endpoint along the strand
/// edge, i.e. when
///
/// `reach_i + reach_j > L`,  reach = d / tan(θ/2),  L = |v_j − v_i|
///
/// for the edge (v_i → v_j) — the two mitre points then cross along the
/// edge, so BOTH corners bevel through their offset feet instead. Corners
/// that the classic law already resolves without a spike contribute
/// reach 0 and can never fire: straight-through vertices (Noop: the two
/// offset parallels coincide, no mitre exists) and near-hairpins (clamped
/// to a bevel — feet, not a spike). Endpoints of open strands likewise
/// carry no join and contribute reach 0.
///
/// `pts` is the strand's resolved centerline (same order as the emitted
/// ring), `d` the half band width, `closed` mirrors [`Strand::closed`].
fn collision_bevel_flags(pts: &[Vec2], d: f64, closed: bool) -> Vec<bool> {
    let n = pts.len();
    let mut flags = vec![false; n];
    if n < 3 {
        return flags;
    }
    // Spike reach per corner (0 = no spike: Noop, clamped bevel, or an
    // open-strand endpoint).
    let mut reach = vec![0.0f64; n];
    let interior = if closed { 0..n } else { 1..n - 1 };
    for i in interior {
        let (prev, v, next) = (
            pts[(i + n - 1) % n],
            pts[i],
            pts[(i + 1) % n],
        );
        let u = unit(prev - v);
        let x = unit(next - v);
        let cos_t = u.dot(x).clamp(-1.0, 1.0);
        // Same Noop test as [`join_geometry_at`]: straight-through.
        if u.cross(x).abs() < 1e-6 && cos_t < 0.0 {
            continue;
        }
        let theta = cos_t.acos();
        // Same clamp test as [`join_geometry_at`]: a clamped corner is
        // already a bevel (feet, no spike) — reach 0.
        if (theta / 2.0).sin() < 1.0 / MITRE_CLAMP {
            continue;
        }
        // reach = l·cos(θ/2) = d / tan(θ/2) (θ = interior angle at the
        // corner); tan(θ/2) → ∞ as θ → π, so reach → 0 there naturally.
        reach[i] = d / (theta / 2.0).tan();
    }
    // Flag both endpoint corners of every colliding edge.
    let edges = if closed { 0..n } else { 0..n - 1 };
    for i in edges {
        let j = (i + 1) % n;
        let l = (pts[j] - pts[i]).length();
        if l <= 1e-12 {
            continue; // degenerate edge: nothing to collide along
        }
        if reach[i] + reach[j] > l {
            flags[i] = true;
            flags[j] = true;
        }
    }
    flags
}

/// Pure multi-wall junction test for the round-9 Bad-vertex wedge join: a
/// `VKind::Bad` vertex of degree ≥ 3 with NO paired dart is a junction
/// where every incident strand ends (no pass-through strand occupies the
/// vertex neighbourhood). Endpoints at such a vertex are treated as one
/// angularly partitioned junction: each band is clipped to the angular
/// wedge around its wall ray, bounded by the bisector rays to its two
/// neighbouring walls, so incident bands abut on radial seams with zero
/// overlap and zero gap (no colour bleed, no mutilated trim slabs).
fn is_pure_bad_junction(m: &WallMap, v: usize) -> bool {
    m.kind[v] == VKind::Bad
        && m.deg(v) >= 3
        && m.pairs[v].iter().all(|p| p.is_none())
}

/// The two wedge-clip ray parameters `(t_ccw, t_cw)` for the incident wall
/// ray `v → w_own`: cutting the band side line (offset `d` from the ray) at
/// the bisector ray to the nearest neighbouring wall CCW / CW gives
/// `t = d * cot(gap / 2)` along the ray. `None` when either adjacent gap is
/// not a proper convex gap (< π) or the bisector reach is degenerate.
fn junction_wedge_ts(m: &WallMap, v: usize, w_own: usize, d: f64) -> Option<(f64, f64)> {
    let p = m.pts[v];
    let own = unit(m.pts[w_own] - p);
    let phi = own.y.atan2(own.x);
    let mut ccw = f64::INFINITY;
    let mut cw = f64::INFINITY;
    for &w in &m.adj[v] {
        if w == w_own {
            continue;
        }
        let dir = unit(m.pts[w] - p);
        // Skip a duplicate direction (degenerate collinear overlap).
        if dir.dot(own) > 1.0 - 1e-9 && dir.cross(own).abs() < 1e-9 {
            continue;
        }
        let other = dir.y.atan2(dir.x);
        let delta = (other - phi).rem_euclid(2.0 * std::f64::consts::PI);
        if delta > 1e-9 && delta < ccw {
            ccw = delta;
        }
        let rev = 2.0 * std::f64::consts::PI - delta;
        if rev > 1e-9 && rev < cw {
            cw = rev;
        }
    }
    let pi = std::f64::consts::PI;
    if !ccw.is_finite() || !cw.is_finite() || ccw >= pi - 1e-6 || cw >= pi - 1e-6 {
        return None;
    }
    let t_ccw = d / (ccw / 2.0).tan();
    let t_cw = d / (cw / 2.0).tan();
    if !t_ccw.is_finite() || !t_cw.is_finite() || t_ccw <= 0.0 || t_cw <= 0.0 {
        return None;
    }
    Some((t_ccw, t_cw))
}

/// Round-9 junction wedge clip on one open strand's offset sides at a pure
/// Bad junction end. Returns true when that end was clipped.
fn wedge_clip_end(
    m: &WallMap,
    strand: &Strand,
    d: f64,
    start: bool,
    left: &mut Vec<Vec2>,
    right: &mut Vec<Vec2>,
) -> bool {
    if strand.closed || strand.pts.len() < 2 {
        return false;
    }
    let v = if start {
        strand.pts[0]
    } else {
        *strand.pts.last().unwrap()
    };
    if !is_pure_bad_junction(m, v) {
        return false;
    }
    let w_own = if start {
        strand.pts[1]
    } else if strand.pts.len() >= 3 {
        // The endpoint could be reached after a turn; use the actual
        // centreline predecessor vertex.
        strand.pts[strand.pts.len() - 2]
    } else {
        strand.pts[0]
    };
    let Some((t_ccw, t_cw)) = junction_wedge_ts(m, v, w_own, d) else {
        return false;
    };
    let p = m.pts[v];
    let u = unit(m.pts[w_own] - p); // outward ray from the junction into the strand
    let ln = Vec2::new(-u.y, u.x); // CCW normal of the outward ray
    let q_l;
    let q_r;
    if start {
        // Side l starts at the left/CCW foot (+ln·d); side r at -ln·d.
        q_l = p + u * t_ccw + ln * d;
        q_r = p + u * t_cw - ln * d;
        if left.len() < 2 || right.len() < 2 {
            return false;
        }
        // Replace the butt feet with the radial bisector edges through v.
        left[0] = p;
        left.insert(1, q_l);
        right[0] = p;
        right.insert(1, q_r);
    } else {
        // At the end the travel direction is -u, so side l's foot is on
        // the CW side of the outward ray and side r on the CCW side.
        q_l = p + u * t_cw - ln * d;
        q_r = p + u * t_ccw + ln * d;
        let kl = left.len();
        let kr = right.len();
        if kl < 2 || kr < 2 {
            return false;
        }
        left.pop();
        left.push(q_l);
        left.push(p);
        right.pop();
        right.push(q_r);
        right.push(p);
    }
    true
}

/// Dedupe consecutive duplicate points and a trailing duplicate of the
/// start (strict junction wedge ends share the junction vertex between the
/// two sides).
fn dedupe_ring(mut ring: Vec<Vec2>) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::with_capacity(ring.len());
    for p in ring.drain(..) {
        if out.last().map(|q: &Vec2| (p - *q).length() <= 1e-12).unwrap_or(false) {
            continue;
        }
        out.push(p);
    }
    if out.len() > 1 && (out[0] - *out.last().unwrap()).length() <= 1e-12 {
        out.pop();
    }
    out
}

/// Offset polylines (left, right) of a strand's centerline. Open strands
/// get butt feet at both ends; closed strands offset as rings. The mitre
/// law and clamp behaviour mirror the spike exactly (both pinned at 1e-9).
fn offset_pts(m: &WallMap, s: &Strand, d: f64) -> (Vec<Vec2>, Vec<Vec2>) {
    offset_pts_at(m, s, d, JoinLaw::Classic)
}

/// [`offset_pts`] under an explicit [`JoinLaw`]. The bands path threads
/// the law but keeps [`JoinLaw::Classic`] (see [`JoinLaw`]'s census
/// note); every strict decoration path also keeps
/// [`JoinLaw::Classic`] (byte-identical by construction).
fn offset_pts_at(m: &WallMap, s: &Strand, d: f64, law: JoinLaw) -> (Vec<Vec2>, Vec<Vec2>) {
    let p = &s.pts;
    let n = p.len();
    let mut left: Vec<Vec2> = Vec::new();
    let mut right: Vec<Vec2> = Vec::new();
    let bevel: Vec<bool> = match law {
        JoinLaw::Classic => vec![false; n],
        JoinLaw::CollisionBevel => {
            let coords: Vec<Vec2> = p.iter().map(|&k| m.pts[k]).collect();
            collision_bevel_flags(&coords, d, s.closed)
        }
    };
    if s.closed {
        for i in 0..n {
            let (a, v, b) = (m.pts[p[(i + n - 1) % n]], m.pts[p[i]], m.pts[p[(i + 1) % n]]);
            match join_geometry_at(a, v, b, d, bevel[i]) {
                Join::Noop => {
                    let dir = unit(b - v);
                    let nrm = Vec2::new(-dir.y, dir.x);
                    left.push(v + nrm * d);
                    right.push(v - nrm * d);
                }
                Join::Mitre(cl, cr) => {
                    left.push(cl);
                    right.push(cr);
                }
                Join::Bevel(f1l, f1r, f2l, f2r) => {
                    left.push(f1l);
                    left.push(f2l);
                    right.push(f1r);
                    right.push(f2r);
                }
            }
        }
    } else {
        if n < 2 {
            return (left, right);
        }
        let (fl, fr) = feet(m.pts[p[0]], m.pts[p[1]] - m.pts[p[0]], d);
        left.push(fl);
        right.push(fr);
        for i in 1..n - 1 {
            let (a, v, b) = (m.pts[p[i - 1]], m.pts[p[i]], m.pts[p[i + 1]]);
            match join_geometry_at(a, v, b, d, bevel[i]) {
                Join::Noop => {}
                Join::Mitre(cl, cr) => {
                    left.push(cl);
                    right.push(cr);
                }
                Join::Bevel(f1l, f1r, f2l, f2r) => {
                    left.push(f1l);
                    left.push(f2l);
                    right.push(f1r);
                    right.push(f2r);
                }
            }
        }
        let (fl, fr) = feet(m.pts[p[n - 1]], m.pts[p[n - 1]] - m.pts[p[n - 2]], d);
        left.push(fl);
        right.push(fr);
    }
    (left, right)
}

/// Shoelace area of a polygon (absolute).
fn poly_area(p: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..p.len() {
        let (q, r) = (p[i], p[(i + 1) % p.len()]);
        a += q.cross(r);
    }
    a.abs() / 2.0
}

// ------------------------------------ open-ring self-intersection regularizer --

/// Proper interior intersection of the two segments `a→b` and `c→d`
/// (parameter pair `(t, u)` in `(0, 1)` — endpoints, parallel and
/// collinear pairs return `None`).
fn proper_cross(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<(f64, f64, Vec2)> {
    let r = b - a;
    let s = d - c;
    let den = r.cross(s);
    if den.abs() < 1e-14 {
        return None;
    }
    let t = (c - a).cross(s) / den;
    let u = (c - a).cross(r) / den;
    const EPS: f64 = 1e-9;
    if t > EPS && t < 1.0 - EPS && u > EPS && u < 1.0 - EPS {
        Some((t, u, a + r * t))
    } else {
        None
    }
}

/// Signed winding number of `ring` around `p` (ray cast to +x, the same
/// oracle as the test metric's `pip_ring` but returning the count so
/// overlapping windings do not cancel under a parity test).
fn ring_winding(p: Vec2, ring: &[Vec2]) -> i32 {
    let mut w = 0i32;
    let n = ring.len();
    for i in 0..n {
        let a = ring[i];
        let b = ring[(i + 1) % n];
        if a.y <= p.y {
            if b.y > p.y
                && (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) > 0.0
            {
                w += 1;
            }
        } else if b.y <= p.y
            && (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) < 0.0
        {
            w -= 1;
        }
    }
    w
}

/// Signed (shoelace) area of a closed ring (no abs) — delegates to the
/// canonical [`crate::geometry::signed_area`], bit-for-bit (same term
/// order and accumulation; for n<3 the old loop body also summed to
/// +0.0 — the single-vertex cross is zero and a two-vertex ring sums
/// `c + (-c)` — matching the canonical guard's +0.0).
fn signed_area_ring(ring: &[Vec2]) -> f64 {
    signed_area(ring)
}

/// True when the ring's non-adjacent segments never properly cross.
fn ring_is_simple(ring: &[Vec2]) -> bool {
    let n = ring.len();
    if n < 3 {
        return false;
    }
    for i in 0..n {
        let a = ring[i];
        let b = ring[(i + 1) % n];
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            let c = ring[j];
            let d = ring[(j + 1) % n];
            if proper_cross(a, b, c, d).is_some() {
                return false;
            }
        }
    }
    true
}

/// Regularize a non-simple OPEN band-fill ring (the raw
/// `left + rev(right)` boundary) into the simple boundary of its
/// EVEN-ODD fill region (parity of the signed winding — the region the
/// SVG renderer's `fill-rule="evenodd"` already painted). Keeping the
/// even-odd region (rather than switching to nonzero winding) preserves
/// the fill coverage every existing acceptance metric measured on the
/// raw ring (notably the orphan-stroke-tip metric), while making the
/// ring simple and renderable identically on canvas and SVG.
///
/// Returns `None` when the ring has no proper self-crossing (identity —
/// unaffected cards stay byte-identical), or when the arrangement cannot
/// be reduced to geometrically simple loops (defensive fallback: the
/// caller keeps the raw ring unchanged). On a proper self-crossing the
/// ring segments are split at every proper crossing into a planar graph;
/// every graph edge is classified filled vs unfilled by sampling its
/// signed winding on both sides under the parity rule; the boundary
/// edges separating the two are assembled into loops (filled side on the
/// left): CCW odd components (the largest fills `band_fills`, any other
/// disjoint component joins the extra ring list) and CW hole loops (the
/// petal interiors and the tiny parity-inverted lens holes the crossing
/// arms bound; a loop may revisit a crossing node — vertex-touching
/// rings render identically under even-odd/SVG and slab triangulation).
/// Deterministic: node/edge/loop order follows ring order.
fn regularize_open_ring(ring: &[Vec2]) -> Option<(Vec<Vec2>, Vec<Vec<Vec2>>)> {
    let n = ring.len();
    if n < 4 {
        return None;
    }
    // Node ids 0..n are the ring's own vertices; crossing points append
    // after them (clustered within `MERGE_TOL` so triple crossings share
    // a node). `splits[seg]` carries the crossing nodes on segment
    // `ring[seg] → ring[seg+1]` with their line parameters.
    let mut nodes: Vec<Vec2> = ring.to_vec();
    let mut splits: Vec<Vec<(f64, usize)>> = vec![Vec::new(); n];
    let mut found = false;
    const MERGE_TOL: f64 = 1e-9;
    for i in 0..n {
        let a = ring[i];
        let b = ring[(i + 1) % n];
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            let c = ring[j];
            let d = ring[(j + 1) % n];
            if let Some((t, u, pt)) = proper_cross(a, b, c, d) {
                found = true;
                let mut nid = nodes.len();
                for k in n..nodes.len() {
                    let q = nodes[k];
                    if (q.x - pt.x).abs() < MERGE_TOL && (q.y - pt.y).abs() < MERGE_TOL {
                        nid = k;
                        break;
                    }
                }
                if nid == nodes.len() {
                    nodes.push(pt);
                }
                splits[i].push((t, nid));
                splits[j].push((u, nid));
            }
        }
    }
    if !found {
        return None;
    }
    // Planar graph edges: each ring segment split at its crossing nodes.
    let mut edges: Vec<(usize, usize)> = Vec::new();
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    for i in 0..n {
        let mut seq = splits[i].clone();
        seq.sort_by(|a, b| {
            a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut prev = i;
        for &(_, nid) in &seq {
            if nid != prev {
                let key = if prev < nid { (prev, nid) } else { (nid, prev) };
                if seen.insert(key) {
                    edges.push(key);
                }
                prev = nid;
            }
        }
        let end = (i + 1) % n;
        if prev != end {
            let key = if prev < end { (prev, end) } else { (end, prev) };
            if seen.insert(key) {
                edges.push(key);
            }
        }
    }
    if edges.len() < 2 {
        return None;
    }
    // Sample epsilon: small enough to stay inside the adjacent face of
    // the thinnest subsegment, far above double-precision noise.
    let mut min_len = f64::INFINITY;
    for &(u, v) in &edges {
        let l = (nodes[v] - nodes[u]).length();
        if !l.is_finite() || l <= 1e-12 {
            return None;
        }
        min_len = min_len.min(l);
    }
    let eps = (min_len * 0.05).min(1e-5);
    if eps <= 1e-12 {
        return None;
    }
    // Boundary edges: under the even-odd rule an edge separates the
    // filled and unfilled regions iff exactly one side has ODD winding;
    // orient it with the filled region on the LEFT (outer loop CCW,
    // holes CW).
    let mut directed: Vec<(usize, usize)> = Vec::new();
    for &(u, v) in &edges {
        let a = nodes[u];
        let b = nodes[v];
        let m = (a + b) * 0.5;
        let d = b - a;
        let len = d.length();
        let nrm = Vec2::new(-d.y / len, d.x / len);
        let wl = ring_winding(m + nrm * eps, ring);
        let wr = ring_winding(m - nrm * eps, ring);
        let fl = wl % 2 != 0;
        let fr = wr % 2 != 0;
        if fl && !fr {
            directed.push((u, v));
        } else if fr && !fl {
            directed.push((v, u));
        }
    }
    if directed.is_empty() {
        return None;
    }
    // Assemble boundary loop(s), following outgoing boundary edges and
    // resolving any multi-edge vertex with the most clockwise turn (the
    // continuation that keeps the filled region on the left).
    let mut out_next: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
    for &(u, v) in &directed {
        out_next[u].push(v);
    }
    let mut used: HashSet<(usize, usize)> = HashSet::new();
    let mut outers: Vec<(f64, Vec<Vec2>)> = Vec::new();
    let mut holes: Vec<Vec<Vec2>> = Vec::new();
    for &(u0, v0) in &directed {
        if used.contains(&(u0, v0)) {
            continue;
        }
        let mut path: Vec<usize> = vec![u0];
        let mut cur = (u0, v0);
        let mut ok = true;
        while !used.contains(&cur) {
            used.insert(cur);
            let (a, b) = cur;
            path.push(b);
            let outs: Vec<usize> = out_next[b]
                .iter()
                .copied()
                .filter(|&w| !used.contains(&(b, w)))
                .collect();
            if outs.is_empty() {
                if b == u0 {
                    break;
                }
                ok = false;
                break;
            }
            let nxt = if outs.len() == 1 {
                outs[0]
            } else {
                let din = nodes[b] - nodes[a];
                let mut best = outs[0];
                let mut bestang = f64::INFINITY;
                for &w in &outs {
                    let dout = nodes[w] - nodes[b];
                    let ang = din.cross(dout).atan2(din.dot(dout));
                    if ang < bestang {
                        bestang = ang;
                        best = w;
                    }
                }
                best
            };
            cur = (b, nxt);
        }
        if !ok || path.len() < 4 || path[0] != *path.last().unwrap() {
            return None;
        }
        // Drop the closing duplicate vertex; validate it is geometrically
        // simple (no proper self-crossing — a repeated NODE is allowed:
        // parity boundary loops can touch themselves at a crossing vertex
        // where two odd sectors meet diagonally; the slab triangulator and
        // SVG even-odd both handle a vertex-touching ring) and classify by
        // signed area.
        let lp: Vec<Vec2> = path[..path.len() - 1].iter().map(|&k| nodes[k]).collect();
        let ar = signed_area_ring(&lp);
        if ar > 1e-12 {
            if !ring_is_simple(&lp) {
                return None;
            }
            outers.push((ar, lp));
        } else if ar < -1e-12 {
            if !ring_is_simple(&lp) {
                return None;
            }
            holes.push(lp);
        } else {
            return None;
        }
    }
    if outers.is_empty() {
        return None;
    }
    // The largest-area outer component fills `band_fills`; any other
    // disjoint odd component rides in `band_holes` (even-odd XOR subpath
    // semantics: the renderer's fill rule and the orphan metric treat all
    // subpaths alike). Order stays deterministic (loop order).
    let mut best = 0usize;
    for i in 1..outers.len() {
        if outers[i].0 > outers[best].0 {
            best = i;
        }
    }
    let (_, outer) = outers.remove(best);
    for (_, extra) in outers {
        holes.push(extra);
    }
    Some((outer, holes))
}

// ------------------------------------------------------------- planning ----

/// Build the render plan for one decoration style over `walls`.
///
/// `region` is the patch's view region: precondition gates run only on
/// vertices inside it (windowing artefacts — degree-1 exits and ray
/// end-caps on unshared boundary edges — cannot lie strictly inside a
/// covered region; see [`WallMap::core`]).
pub fn plan_decoration(
    walls: &[Wall],
    band_w: f64,
    style: Decoration,
    region: &BBox,
) -> Result<DecorationPlan, DecorationError> {
    plan_decoration_medallion(walls, band_w, style, region, None)
}

/// [`plan_decoration`] carrying a medallion layer context (design doc
/// `docs/medallion-third-layer-design.md` §4.4). Identical gate logic
/// and identical messages, except that the open-end failure whose
/// witness lies on the layer gains the named-record message variant.
/// `med = None` — and hence [`plan_decoration`] itself — is
/// byte-identical to the two-layer pipeline.
pub fn plan_decoration_medallion(
    walls: &[Wall],
    band_w: f64,
    style: Decoration,
    region: &BBox,
    med: Option<&MedallionContext<'_>>,
) -> Result<DecorationPlan, DecorationError> {
    if !band_w.is_finite() || band_w <= 0.0 {
        return Err(DecorationError {
            style: style.name(),
            reason: format!("band width must be a positive finite number, got {band_w}"),
            medallion: None,
        });
    }
    let line_w = LINE_FRAC * band_w;
    let mut plan = DecorationPlan {
        band_w,
        line_w,
        ..Default::default()
    };
    let m = build_map(walls);
    if m.pts.is_empty() {
        return Ok(plan);
    }
    let core = m.core(region);
    match style {
        Decoration::Fill => {
            plan.faces = faces_and_colors(&m, &core, style)?;
        }
        Decoration::Outline => {
            let (strands, _) = walk_strands(&m);
            for s in &strands {
                let (l, r) = offset_pts(&m, s, band_w / 2.0);
                plan.side_lines.push((l, s.closed));
                plan.side_lines.push((r, s.closed));
            }
        }
        Decoration::Interlace | Decoration::OutlineInterlace => {
            let (strands, at) = walk_strands(&m);
            check_interlace(&m, &core, &at, style, med)?;
            let seeds = parity_seeds(&m, &strands, &at, style)?;
            let d = band_w / 2.0;
            let lh = line_w / 2.0;
            for s in &strands {
                let (l, r) = offset_pts(&m, s, d);
                plan.side_lines.push((l.clone(), s.closed));
                plan.side_lines.push((r.clone(), s.closed));
                if style == Decoration::Interlace {
                    if s.closed {
                        let (outer, hole) = if poly_area(&l) >= poly_area(&r) {
                            (l, Some(r))
                        } else {
                            (r, Some(l))
                        };
                        plan.band_fills.push((outer, hole));
                    } else {
                        let mut ring = l;
                        ring.extend(r.into_iter().rev());
                        plan.band_fills.push((ring, None));
                    }
                }
            }
            for v in 0..m.pts.len() {
                if at[v].len() != 2 || m.deg(v) < 4 {
                    continue;
                }
                let (s1, p1) = at[v][0];
                let (s2, _p2) = at[v][1];
                if s1 == s2 {
                    continue; // self-crossing: gated out above
                }
                let over1 = seeds[s1] ^ (p1 & 1 == 1);
                let (u, o) = if over1 {
                    (&strands[s2], &strands[s1])
                } else {
                    (&strands[s1], &strands[s2])
                };
                let vu = u.visits.iter().find(|vi| vi.vtx == v).unwrap();
                let vo = o.visits.iter().find(|vi| vi.vtx == v).unwrap();
                // Strict interlace: the crossing is always vertex-centred —
                // the over anchor IS the centre, so the patch/over-line
                // projection is the identity (path semantics unchanged).
                if let Some((quad, patch, lines)) = break_at(m.pts[v], m.pts[v], vu, vo, d, lh) {
                    plan.break_quads.push(quad);
                    plan.break_patch.push(patch);
                    plan.over_lines.push(lines);
                }
            }
        }
    }
    Ok(plan)
}

// ---------------------------------------------------- strapwork bands v2 --

/// The bands width proportion of the base edge scale (bands v8,
/// default width): [`bands_default_band_w`] = this ×
/// [`mean_edge_length`] — the ribbon width is a fixed fraction of the
/// mean base polygon edge length of the wall set the bands run along.
///
/// Calibration (measured on the visually approved base-edge cards at the
/// canonical anchor): the reviewed ribbons sit at 0.143–0.162 of the mean
/// edge — pic-4-8-8 0.158, pic-3-6-3-6 0.157, pic-3-12-12 0.143,
/// kisrhombille 0.162, kuniform-n13 0.149 — so 0.16 reproduces their
/// reviewed ribbon weights unchanged.
///
/// History: bands v3 (W1) anchored the width to the Wichmann W85 panel's
/// baked strap width:spine midpoint (`BAND_SPINE_RATIO_W85 = 0.126`) ×
/// [`mean_strap_spine`]. On EDGE-wall maps that spine statistic is not a
/// stable edge scale: its runs telescope through corners and odd-pair
/// junctions and count a stop-less closed ring as one whole-perimeter
/// run, so the mean spine measured 1.2–8× the mean base edge across the
/// registry (e.g. najm template 8.0×, hankin motif khatam 5.3×), inflating
/// the default width to 0.4–1.0× the median edge on dense Islamic cards
/// (and up to 3.4× on isohedral cards) while the approved pic cards sat
/// near 0.16. The base edge is the segment the ribbon actually follows,
/// so the law anchors there: width and edge scale together, the
/// proportion IS the constant, at any host scale or contact angle.
pub const BAND_EDGE_RATIO: f64 = 0.16;

/// The bands default band width (bands v8): [`BAND_EDGE_RATIO`] × the
/// mean base-edge length ([`mean_edge_length`]) of the wall set — the
/// ribbon's own scale anchor. Dense patterns (many short ray/sliver
/// edges) get proportionally narrower ribbons than coarse substrates at
/// the same host scale; the proportion to the pattern's edge scale is
/// constant. Pure function of the walls, deterministic; no usable walls
/// (empty or all-degenerate) falls back to the historical 0.1 (no walls
/// ⇒ no bands ⇒ the value is inert there anyway).
pub fn bands_default_band_w(walls: &[Wall]) -> f64 {
    match mean_edge_length(walls) {
        Some(edge) if edge.is_finite() && edge > 0.0 => BAND_EDGE_RATIO * edge,
        _ => 0.1,
    }
}

/// The mean base-edge length of the wall set: the arithmetic mean of
/// segment lengths over the walls whose endpoints are distinct on the
/// map's 1e-6 key grid (the same degenerate skip [`build_map_with`]
/// applies), so the statistic tracks the walls the bands actually draw.
/// Deterministic, scale-covariant (2× walls ⇒ 2× mean), view-independent
/// when fed the canonical ring's raw walls ([`bands_default_band_w`]).
/// `None` for an empty or all-degenerate wall set (the width law then
/// falls back to the historical 0.1).
///
/// The bands width law ([`bands_default_band_w`]) is
/// [`BAND_EDGE_RATIO`] × this: the rendered width:edge proportion IS the
/// constant at any host scale or contact angle.
pub fn mean_edge_length(walls: &[Wall]) -> Option<f64> {
    let mut sum = 0.0f64;
    let mut n = 0usize;
    for w in walls {
        if key_pt(w.a) == key_pt(w.b) {
            continue;
        }
        let len = (w.b - w.a).length();
        if len.is_finite() && len > 0.0 {
            sum += len;
            n += 1;
        }
    }
    if n == 0 {
        None
    } else {
        Some(sum / n as f64)
    }
}

/// The mean wall-map spine length: the mean straight-run length over ALL
/// strands of the bands map. A **run** is the maximal sub-path between
/// consecutive junction stops — occurrences in the strand's vertex order
/// of a degree ≥ 4 [`VKind::Joint`] (exactly the vertices where
/// [`walk_one`] records a visit) — plus the run-outs from the strand ends
/// to the first/last stop. A stop-less open strand is one run; a
/// stop-less closed strand is the whole cycle. Corners and odd junctions
/// do NOT split runs: the walk follows them.
///
/// DIAGNOSTIC ONLY since bands v8: this statistic is NOT the default
/// width anchor ([`bands_default_band_w`] now scales by
/// [`mean_edge_length`]). The run telescopes through corners and odd-pair
/// junctions and counts a stop-less closed ring as its whole perimeter,
/// so on edge-wall maps it can measure 1.2–8× the mean base edge and
/// inflated the old width law on dense patterns. Kept public as the
/// wall-map's own strand-run metric; deterministic (walk order, plain
/// sums). `None` for an empty map or a strand-less map.
pub fn mean_strap_spine(walls: &[Wall]) -> Option<f64> {
    let m = build_map_with(walls, OddMode::Pair);
    if m.pts.is_empty() {
        return None;
    }
    let (strands, _at) = walk_strands(&m);
    if strands.is_empty() {
        return None;
    }
    let seg = |a: usize, b: usize| (m.pts[b] - m.pts[a]).length();
    let mut sum = 0.0f64;
    let mut n = 0usize;
    for s in &strands {
        let np = s.pts.len();
        let path = |lo: usize, hi: usize| -> f64 {
            s.pts[lo..=hi]
                .windows(2)
                .map(|w| seg(w[0], w[1]))
                .sum()
        };
        let stops: Vec<usize> = (0..np)
            .filter(|&i| m.deg(s.pts[i]) >= 4 && m.kind[s.pts[i]] == VKind::Joint)
            .collect();
        if s.closed {
            if stops.is_empty() {
                // A joint-less cycle: the whole ring is one run (the
                // closing edge pts[np-1] → pts[0] included).
                sum += path(0, np - 1) + seg(s.pts[np - 1], s.pts[0]);
                n += 1;
            } else {
                // Cyclic runs between consecutive stops; the last wraps
                // through the closing edge back onto the first stop.
                for w in 0..stops.len() {
                    let a = stops[w];
                    let b = stops[(w + 1) % stops.len()];
                    if a <= b && (a != b || stops.len() > 1) {
                        sum += path(a, b);
                    } else {
                        // The wrap run (a == b: the single-stop cycle —
                        // the whole ring from the stop back onto itself).
                        sum +=
                            path(a, np - 1) + seg(s.pts[np - 1], s.pts[0]) + path(0, b);
                    }
                }
                n += stops.len();
            }
        } else {
            // Open: the ends are boundaries too — the run-outs to the
            // first and from the last stop.
            let mut bounds = vec![0usize];
            bounds.extend(stops.iter().copied());
            bounds.push(np - 1);
            for w in bounds.windows(2) {
                sum += path(w[0], w[1]);
            }
            n += bounds.len() - 1;
        }
    }
    if n == 0 {
        None
    } else {
        Some(sum / n as f64)
    }
}

/// The honest annotation of a bands plan (D4, layering facts v5): the
/// user-facing verdict string every surface carries — the SVG comment,
/// the GUI canvas note, the TUI stderr note — so the three can never
/// drift. `None` for a strict plan (no bands verdict).
///
/// Every regime carries the same layering facts ([`bands_layering_facts`]):
///
/// * [`BandsMode::Interlace`]: "interlace bands — N strands · N woven
///   crossings · N flush joins · N caps" (the map weaves: over/under
///   breaks at the X pass-throughs).
/// * [`BandsMode::Flat`]: "flat bands — N strands · 0 woven crossings ·
///   N flush joins · N caps" (no crossing weaves — every crossing
///   tangential or the map crossing-free; the T-ends still trim flush,
///   the dangling ends still cap).
///
/// A parity-contradictory crossing component rides a rider — "· N
/// polar-fallback crossings" — the v5 D1 note that those crossings took
/// the deterministic polar-angle over/under instead of the alternation
/// parity. A censused pass-through whose break geometry refuses rides
/// the v6 D1 continuous rider — "· N crossings drawn continuous (no
/// break geometry)" — so a flat verdict never claims "no crossings"
/// while the census counts them ([`DecorationPlan::bands_crossings`]).
///
/// This is the REGIME-only verdict (the SVG export's comment channel).
/// The strapwork-bands v5 toggle surfaces (CLI stderr note, GUI canvas
/// note) carry the source-tagged [`edge_bands_annotation`] instead — the
/// bands ride the base polygon edges ([`edge_walls`]), not a derived
/// wall map — reading the same plan counts.
pub fn bands_annotation(plan: &DecorationPlan) -> Option<String> {
    let mode = plan.bands?;
    let mut s = format!(
        "{} bands — {}",
        mode.name(),
        bands_layering_facts(plan)
    );
    let fallback = bands_fallback_count(plan);
    if fallback > 0 {
        s.push_str(&format!(" · {fallback} polar-fallback crossings"));
    }
    let continuous = bands_crossings_count(plan).saturating_sub(bands_woven_count(plan));
    if continuous > 0 {
        s.push_str(&format!(
            " · {continuous} crossings drawn continuous (no break geometry)"
        ));
    }
    Some(s)
}

/// The layering facts every verdict channel carries (v5 D3): the strand
/// count, the woven-crossing count (the break quads), the flush-join
/// count (open ends trimmed flush under host bands) and the cap count —
/// "N strands · N woven crossings · N flush joins · N caps". The two
/// annotation channels share it verbatim, so they can never disagree on
/// the plan's layering.
fn bands_layering_facts(plan: &DecorationPlan) -> String {
    let (strands, woven, flush, caps) = match plan.bands_canonical {
        Some(c) => (c.strands, c.woven, c.flush, c.caps),
        None => (
            plan.band_fills.len(),
            plan.break_quads.len(),
            plan.bands_flush,
            plan.bands_caps,
        ),
    };
    format!("{strands} strands · {woven} woven crossings · {flush} flush joins · {caps} caps")
}

/// The plan's woven-crossing count for annotation riders: the canonical
/// count when the plan is canonical (periodic), else the local break quads.
fn bands_woven_count(plan: &DecorationPlan) -> usize {
    plan.bands_canonical
        .map(|c| c.woven)
        .unwrap_or(plan.break_quads.len())
}

/// The plan's crossing census for annotation riders: canonical when the
/// plan is canonical, else the local `bands_crossings` census.
fn bands_crossings_count(plan: &DecorationPlan) -> usize {
    plan.bands_canonical
        .map(|c| c.crossings)
        .unwrap_or(plan.bands_crossings)
}

/// The plan's polar-fallback crossing count for annotation riders:
/// canonical when the plan is canonical, else the local count.
fn bands_fallback_count(plan: &DecorationPlan) -> usize {
    plan.bands_canonical
        .map(|c| c.fallback)
        .unwrap_or(plan.bands_fallback)
}

/// The honest verdict of the EDGE bands render (strapwork-bands v4, D3;
/// layering facts v5): the surface note the two toggle surfaces carry —
/// the CLI stderr note and the GUI canvas note — when the bands ride the
/// displayed tiling's BASE POLYGON EDGES ([`edge_walls`]) rather than a
/// derived contact wall map. Same layering facts as [`bands_annotation`]
/// ([`bands_layering_facts`]: strands · woven crossings · flush joins ·
/// caps) — tagged with the edge source and the regime, so the render
/// states WHAT it bands and HOW the layers fall:
///
/// * [`BandsMode::Interlace`]: "edge bands (base polygon edges) —
///   interlace, N strands · N woven crossings · N flush joins · N caps"
/// * [`BandsMode::Flat`]: "edge bands (base polygon edges) — flat (no
///   woven crossings), N strands · 0 woven crossings · N flush joins ·
///   N caps" — no crossing weaves (every crossing tangential or the map
///   crossing-free); the T-ends still trim flush, the dangling ends
///   still cap.
///
/// A parity-contradictory crossing component rides a rider — "· N
/// polar-fallback crossings" — exactly as [`bands_annotation`]. `None`
/// for a plan without a bands verdict (a strict decoration plan or the
/// empty map).
///
/// # The two verdict channels (v4 split, documented)
///
/// [`bands_annotation`] remains the REGIME-only verdict — the SVG export's
/// `<!-- … -->` comment channel (the renderer's shared string) and the
/// library surfaces keep it; this function is the SOURCE-TAGGED surface
/// note. Both read the same plan counts (the shared layering facts), so
/// they can never disagree on the plan's layering — only the surface
/// note additionally names the edge source (the v4 ruling: the straps
/// follow the base polygons, the user's criterion).
pub fn edge_bands_annotation(plan: &DecorationPlan) -> Option<String> {
    let mode = plan.bands?;
    let tag = match mode {
        BandsMode::Interlace => "interlace".to_string(),
        BandsMode::Flat => "flat (no woven crossings)".to_string(),
    };
    let mut s = format!(
        "edge bands (base polygon edges) — {tag}, {}",
        bands_layering_facts(plan)
    );
    let fallback = bands_fallback_count(plan);
    if fallback > 0 {
        s.push_str(&format!(" · {fallback} polar-fallback crossings"));
    }
    let continuous = bands_crossings_count(plan).saturating_sub(bands_woven_count(plan));
    if continuous > 0 {
        s.push_str(&format!(
            " · {continuous} crossings drawn continuous (no break geometry)"
        ));
    }
    Some(s)
}

/// The clip pad (world units) [`clip_walls_to_region`] expands the region
/// by before trimming walls: every foot/slab stays within region +
/// CLIP_PAD of the view, and a strand end on that border is a CLIP STUB —
/// the window's own edge, not a strap end ([`mark_clip_stub_caps`]).
const CLIP_PAD: f64 = 5e-4;

/// Round-7 stray root fix: clip every wall piece to the plan region BEFORE
/// the wall map is built. The tiles a generator emits intersect the region
/// with a halo: at deep zoom the halo edges can run far off-canvas, so a
/// strand's feet land off the view, its trim cuts fall inside the view,
/// and the stage-3 slab rebuild spans multiple canvases (the round-7
/// "long thin lines across the canvas" defect on sparse windows). Clipping
/// the base walls to the plan region first bounds every strand, foot and
/// slab to the region: no geometry can reach beyond the view by more than
/// the band half-width. Axis-aligned Liang–Barsky clip; endpoints on the
/// box boundary stay inside (inclusive, matching [`BBox::contains_point`]);
/// degenerate/clipped-away pieces are dropped. Order follows `walls` (the
/// edge map's deterministic order).
fn clip_walls_to_region(walls: &[Wall], region: &BBox) -> Vec<Wall> {
    // Round-7 rim pairing fix: clip to the region expanded by a tiny pad
    // (CLIP_PAD world units) so pattern vertices lying exactly on the
    // region border keep their outward darts: clipping to the exact box
    // drops a wall whose only in-box point is its on-border endpoint
    // (degenerate segment), lowering the vertex degree and letting the
    // odd-pairing stitch unrelated torus strands at the rim (class flips).
    // The pad bounds every foot/slab to region + CLIP_PAD (≤ 0.001 world
    // units beyond the view — sub-pixel at every zoom, no stray).
    let region = &BBox::new(
        Vec2::new(region.min.x - CLIP_PAD, region.min.y - CLIP_PAD),
        Vec2::new(region.max.x + CLIP_PAD, region.max.y + CLIP_PAD),
    );
    let mut out = Vec::with_capacity(walls.len());
    for w in walls {
        let (a, b) = (w.a, w.b);
        let d = b - a;
        let mut t0 = 0.0f64;
        let mut t1 = 1.0f64;
        let mut ok = true;
        let axis = |p0: f64, dp: f64, lo: f64, hi: f64, t0: &mut f64, t1: &mut f64| -> bool {
            if dp.abs() < 1e-15 {
                return p0 >= lo && p0 <= hi;
            }
            let u0 = (lo - p0) / dp;
            let u1 = (hi - p0) / dp;
            let (l, h) = if u0 <= u1 { (u0, u1) } else { (u1, u0) };
            *t0 = t0.max(l);
            *t1 = t1.min(h);
            *t0 <= *t1
        };
        if !axis(a.x, d.x, region.min.x, region.max.x, &mut t0, &mut t1) {
            ok = false;
        }
        if ok && !axis(a.y, d.y, region.min.y, region.max.y, &mut t0, &mut t1) {
            ok = false;
        }
        if !ok || t1 - t0 <= 0.0 {
            continue;
        }
        let pa = a + d * t0;
        let pb = a + d * t1;
        if (pb - pa).length() <= EPS_EDGE {
            continue;
        }
        out.push(Wall { a: pa, b: pb });
    }
    out
}

/// True when `p` lies on the clip border — the region expanded by
/// [`CLIP_PAD`], the box [`clip_walls_to_region`] trims to. The clip sets
/// a stub endpoint by `a + d·t` with `t` placing it exactly on the border
/// line, and the map's grid merge ([`GRID`] cells, coordinate-averaging)
/// can shift a merged stub by at most a cell diagonal (~1.4e-6); the
/// tolerance sits ~50× below [`CLIP_PAD`] — a genuine region-border
/// vertex is 5e-4 away from the clip line — and far above that drift. A
/// vertex within it of the border IS effectively on it: anything past
/// such an end leaves the rendered view.
fn on_clip_border(p: Vec2, region: &BBox) -> bool {
    const EPS: f64 = 1e-5;
    let on = |c: f64, line: f64| (c - line).abs() < EPS;
    on(p.x, region.min.x - CLIP_PAD)
        || on(p.x, region.max.x + CLIP_PAD)
        || on(p.y, region.min.y - CLIP_PAD)
        || on(p.y, region.max.y + CLIP_PAD)
}

/// Round-7 canonical plan: fold a world point into the fundamental
/// parallelogram of the lattice `(l1, l2)` (coefficients in `[0, 1)²`
/// with a boundary snap). Pure, deterministic.
fn canon_fold(p: Vec2, l1: Vec2, l2: Vec2) -> Vec2 {
    let det = l1.cross(l2);
    if det.abs() < 1e-15 {
        return p;
    }
    let coeff = |q: Vec2| -> (f64, f64) {
        ((q.x * l2.y - q.y * l2.x) / det, (l1.x * q.y - l1.y * q.x) / det)
    };
    let (c1, c2) = coeff(p);
    let mut r = p - l1 * c1.floor() - l2 * c2.floor();
    let eps = 1e-7;
    for _ in 0..3 {
        let (a1, a2) = coeff(r);
        let mut changed = false;
        if a1 > 1.0 - eps {
            r = r - l1;
            changed = true;
        } else if a1 < -eps {
            r = r + l1;
            changed = true;
        }
        if a2 > 1.0 - eps {
            r = r - l2;
            changed = true;
        } else if a2 < -eps {
            r = r + l2;
            changed = true;
        }
        if !changed {
            break;
        }
    }
    r
}

/// Lattice coefficients of a world vector (inverse of the basis).
fn canon_lattice_coeff(p: Vec2, l1: Vec2, l2: Vec2) -> (f64, f64) {
    let det = l1.cross(l2);
    if det.abs() < 1e-15 {
        return (0.0, 0.0);
    }
    ((p.x * l2.y - p.y * l2.x) / det, (l1.x * p.y - l1.y * p.x) / det)
}

/// One edge class of the canonical torus graph: world displacement
/// `dir * len = disp` between a lift of `u` and a lift of `v`.
#[derive(Debug, Clone, Copy)]
struct TorusEdge {
    u: usize,
    v: usize,
    dir: Vec2,
    len: f64,
    disp: Vec2,
}

/// The quotient wall graph on the lattice torus: vertices are wall-map
/// vertex classes folded modulo the lattice, edges are the wall classes
/// (multi-edges keyed by endpoint classes AND world displacement), darts
/// are the two directions of every edge, and `pair` is the straight
/// antiparallel continuation pairing (`OddMode::Pair` rules with the
/// same `ODD_TIE_EPS` tie bucket as [`build_map_with`]).
#[derive(Debug)]
struct TorusGraph {
    l1: Vec2,
    l2: Vec2,
    vert_keys: Vec<(i64, i64)>,
    vevery: BTreeMap<(i64, i64), usize>,
    vpos: Vec<Vec2>,
    edges: Vec<TorusEdge>,
    adj: Vec<Vec<usize>>,
    dart_v: Vec<usize>,
    dart_dir: Vec<Vec2>,
    dart_len: Vec<f64>,
    pair: Vec<Option<usize>>,
    kind: Vec<VKind>,
}

fn build_torus_graph(walls: &[Wall], l1: Vec2, l2: Vec2) -> TorusGraph {
    let mut vkeys: BTreeMap<(i64, i64), Vec<Vec2>> = BTreeMap::new();
    let mut ekeys: BTreeMap<
        ((i64, i64), (i64, i64), (i64, i64)),
        (Vec2, f64),
    > = BTreeMap::new();
    for w in walls {
        let fa = canon_fold(w.a, l1, l2);
        let fb = canon_fold(w.b, l1, l2);
        let ka = key_pt(fa);
        let kb = key_pt(fb);
        if ka == kb {
            continue; // folded-away / degenerate class edge
        }
        let (u, v, d) = if ka <= kb {
            (ka, kb, w.b - w.a)
        } else {
            (kb, ka, w.a - w.b)
        };
        let dq = key_pt(d);
        ekeys.entry((u, v, dq)).or_insert((d, d.length()));
        vkeys.entry(ka).or_default().push(fa);
        vkeys.entry(kb).or_default().push(fb);
    }
    let mut vert_keys: Vec<(i64, i64)> = Vec::new();
    let mut vevery: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    let mut vpos: Vec<Vec2> = Vec::with_capacity(vkeys.len());
    for (k, pts) in &vkeys {
        let idx = vpos.len();
        vevery.insert(*k, idx);
        vert_keys.push(*k);
        let sx: f64 = pts.iter().map(|p| p.x).sum();
        let sy: f64 = pts.iter().map(|p| p.y).sum();
        let n = pts.len() as f64;
        vpos.push(Vec2::new(sx / n, sy / n));
    }
    let mut edges: Vec<TorusEdge> = Vec::with_capacity(ekeys.len());
    for ((u, v, _), (d, len)) in ekeys {
        let ui = vevery[&u];
        let vi = vevery[&v];
        let dir = if len > 0.0 {
            Vec2::new(d.x / len, d.y / len)
        } else {
            Vec2::new(1.0, 0.0)
        };
        edges.push(TorusEdge {
            u: ui,
            v: vi,
            dir,
            len,
            disp: d,
        });
    }
    let nv = vpos.len();
    let nd = 2 * edges.len();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); nv];
    let mut dart_v: Vec<usize> = Vec::with_capacity(nd);
    let mut dart_dir: Vec<Vec2> = Vec::with_capacity(nd);
    let mut dart_len: Vec<f64> = Vec::with_capacity(nd);
    for (ei, e) in edges.iter().enumerate() {
        let h0 = 2 * ei;
        let h1 = 2 * ei + 1;
        adj[e.u].push(h0);
        adj[e.v].push(h1);
        // dart 2e leaves u toward v, dart 2e+1 leaves v toward u
        dart_v.push(e.u);
        dart_v.push(e.v);
        dart_dir.push(e.dir);
        dart_dir.push(Vec2::new(-e.dir.x, -e.dir.y));
        dart_len.push(e.len);
        dart_len.push(e.len);
    }
    let mut pair: Vec<Option<usize>> = vec![None; nd];
    let mut kind: Vec<VKind> = vec![VKind::Bad; nv];
    for v in 0..nv {
        let darts = &adj[v];
        let deg = darts.len();
        if deg == 0 {
            kind[v] = VKind::Bad;
            continue;
        }
        if deg == 1 {
            kind[v] = VKind::Exit;
            continue;
        }
        let dirs: Vec<Vec2> = darts.iter().map(|&h| dart_dir[h]).collect();
        if deg % 2 == 1 {
            // Odd-degree Pair-mode rule (same law as build_map_with).
            let phis: Vec<f64> = dirs
                .iter()
                .map(|d| d.y.atan2(d.x).rem_euclid(2.0 * std::f64::consts::PI))
                .collect();
            let mut used = vec![false; deg];
            loop {
                let mut best: Option<(f64, f64, usize, usize)> = None;
                for i in 0..deg {
                    if used[i] {
                        continue;
                    }
                    for j in i + 1..deg {
                        if used[j] {
                            continue;
                        }
                        let dev = std::f64::consts::PI
                            - dirs[i].dot(dirs[j]).clamp(-1.0, 1.0).acos();
                        let cand = (dev, -phis[i].max(phis[j]), i, j);
                        let better = match best {
                            None => true,
                            Some((bd, bnphi, bi, bj)) => {
                                if (cand.0 - bd).abs() > ODD_TIE_EPS {
                                    cand.0 < bd
                                } else if cand.1 != bnphi {
                                    cand.1 < bnphi
                                } else {
                                    (cand.2, cand.3) < (bi, bj)
                                }
                            }
                        };
                        if better {
                            best = Some(cand);
                        }
                    }
                }
                let Some((_, _, i, j)) = best else { break };
                used[i] = true;
                used[j] = true;
                pair[darts[i]] = Some(darts[j]);
                pair[darts[j]] = Some(darts[i]);
            }
            kind[v] = VKind::OddPair;
            continue;
        }
        if deg == 2 {
            let a = dirs[0];
            let b = dirs[1];
            let err = if a.dot(b) < 0.0 { a.cross(b).abs() } else { 2.0 };
            kind[v] = if err <= 1e-4 { VKind::Straight2 } else { VKind::Corner };
            pair[darts[0]] = Some(darts[1]);
            pair[darts[1]] = Some(darts[0]);
            continue;
        }
        // deg >= 4: greedy antiparallel pairing (Pair eps-bucketed ties).
        let mut used = vec![false; deg];
        let mut ok = true;
        for i in 0..deg {
            if used[i] {
                continue;
            }
            let (mut best, mut bj) = (f64::INFINITY, None);
            for j in i + 1..deg {
                if used[j] {
                    continue;
                }
                let err = if dirs[i].dot(dirs[j]) < 0.0 {
                    dirs[i].cross(dirs[j]).abs()
                } else {
                    2.0
                };
                if err < best - ODD_TIE_EPS {
                    best = err;
                    bj = Some(j);
                }
            }
            let Some(j) = bj else {
                ok = false;
                break;
            };
            if best > 1e-4 {
                ok = false;
                break;
            }
            used[i] = true;
            used[j] = true;
            pair[darts[i]] = Some(darts[j]);
            pair[darts[j]] = Some(darts[i]);
        }
        kind[v] = if ok { VKind::Joint } else { VKind::Bad };
    }
    TorusGraph {
        l1,
        l2,
        vert_keys,
        vevery,
        vpos,
        edges,
        adj,
        dart_v,
        dart_dir,
        dart_len,
        pair,
        kind,
    }
}

/// One lifted landmark visit of a canonical torus strand: the vertex
/// class, its position index along the strand (`pos`, the alternation
/// parity law), travel tangent, arc lengths, the plane lift position,
/// the lattice offset of the lift relative to the vertex representative,
/// and the occurrence index in the strand's `pts`.
#[derive(Debug, Clone, Copy)]
struct CVisit {
    vtx: usize,
    pos: usize,
    dir: Vec2,
    dprev: f64,
    dnext: f64,
    off: (i64, i64),
}

/// A strand of the canonical torus graph, walked in the plane lift: its
/// vertex classes (`pts`), their plane lift positions (`lifts`; for a
/// closed torus strand this excludes the closing endpoint, which is
/// `lifts[0] + net_disp` — a lattice translate when the strand wraps),
/// the crossing visits, the traversed edge ids, and the closing
/// displacement (`net_disp` / `net_coeff`).
#[derive(Debug, Clone)]
struct CStrand {
    pts: Vec<usize>,
    lifts: Vec<Vec2>,
    closed: bool,
    visits: Vec<CVisit>,
    edges: Vec<usize>,
    net_disp: Vec2,
    net_coeff: (i64, i64),
}

/// Walk the torus graph in its plane lift, mirroring [`walk_strands`]:
/// open strands start at unpaired darts, closed cycles cover the rest.
/// The walk records visits only at deg ≥ 4 [`VKind::Joint`] vertices and
/// accumulates the plane lift with the dart displacements, so every visit
/// carries its plane lift and lattice offset — the data the copy-aware
/// crossing/parity/class and flush laws need.
fn walk_torus(tor: &TorusGraph) -> (Vec<CStrand>, Vec<Vec<(usize, usize)>>) {
    let nd = tor.dart_v.len();
    let mut seen = vec![false; nd];
    let mut ends: Vec<usize> = Vec::new();
    for h in 0..nd {
        if tor.pair[h].is_none() {
            ends.push(h);
        }
    }
    let off_of = |vtx: usize, lift: Vec2| -> (i64, i64) {
        let c = canon_lattice_coeff(lift - tor.vpos[vtx], tor.l1, tor.l2);
        (c.0.round() as i64, c.1.round() as i64)
    };
    let run_one = |h_start: usize, seen: &mut Vec<bool>, out: &mut Vec<CStrand>| {
        let v0 = tor.dart_v[h_start];
        let mut pts = vec![v0];
        let mut lifts: Vec<Vec2> = vec![tor.vpos[v0]];
        let mut visits: Vec<CVisit> = Vec::new();
        let mut edges: Vec<usize> = Vec::new();
        let mut cur_lift = tor.vpos[v0];
        let mut h = h_start;
        let mut pos = 0usize;
        let mut run = 0.0f64;
        let mut closed = false;
        loop {
            seen[h] = true;
            seen[h ^ 1] = true;
            edges.push(h / 2);
            let len = tor.dart_len[h];
            let disp = tor.dart_dir[h] * len;
            run += len;
            let arr = h ^ 1;
            let cur = tor.dart_v[arr];
            let next_lift = cur_lift + disp;
            if cur == v0 && tor.pair[arr] == Some(h_start) {
                closed = true;
                if tor.adj[v0].len() >= 4 && tor.kind[v0] == VKind::Joint {
                    let disp_out = tor.dart_dir[h_start] * tor.dart_len[h_start];
                    let dir = unit(disp + disp_out);
                    visits.push(CVisit {
                        vtx: v0,
                        pos,
                        dir,
                        dprev: run,
                        dnext: f64::NAN,
                        off: off_of(v0, next_lift),
                    });
                }
                cur_lift = next_lift;
                break;
            }
            pts.push(cur);
            lifts.push(next_lift);
            let Some(nxt) = tor.pair[arr] else {
                cur_lift = next_lift;
                break;
            };
            if tor.adj[cur].len() >= 4 && tor.kind[cur] == VKind::Joint {
                let disp_out = tor.dart_dir[nxt] * tor.dart_len[nxt];
                let dir = unit(disp + disp_out);
                visits.push(CVisit {
                    vtx: cur,
                    pos,
                    dir,
                    dprev: run,
                    dnext: f64::NAN,
                    off: off_of(cur, next_lift),
                });
                pos += 1;
                run = 0.0;
            }
            cur_lift = next_lift;
            h = nxt;
            if seen[h] && h != h_start {
                break;
            }
        }
        let net_disp = cur_lift - tor.vpos[v0];
        let nc = canon_lattice_coeff(net_disp, tor.l1, tor.l2);
        let net_coeff = (nc.0.round() as i64, nc.1.round() as i64);
        for i in 0..visits.len() {
            visits[i].dnext = if i + 1 < visits.len() {
                visits[i + 1].dprev
            } else {
                run
            };
        }
        if closed && visits.len() > 1 {
            let first = visits.first().map(|v| v.dprev).unwrap_or(f64::NAN);
            visits.last_mut().unwrap().dnext = first;
        }
        out.push(CStrand {
            pts,
            lifts,
            closed,
            visits,
            edges,
            net_disp,
            net_coeff,
        });
    };
    let mut strands: Vec<CStrand> = Vec::new();
    for &h in &ends {
        if seen[h] || seen[h ^ 1] {
            continue;
        }
        run_one(h, &mut seen, &mut strands);
    }
    for h in 0..nd {
        if seen[h] || seen[h ^ 1] {
            continue;
        }
        run_one(h, &mut seen, &mut strands);
    }
    let nv = tor.adj.len();
    let mut at: Vec<Vec<(usize, usize)>> = vec![Vec::new(); nv];
    for (si, s) in strands.iter().enumerate() {
        for vi in &s.visits {
            at[vi.vtx].push((si, vi.pos));
        }
    }
    (strands, at)
}

/// Visit lookup in a canonical torus strand by alternation position `p`
/// (positions are unique along a strand; `vtx` must match when given).
fn tor_visit_at(strands: &[CStrand], s: usize, vtx: usize, p: usize) -> Option<CVisit> {
    strands[s]
        .visits
        .iter()
        .find(|vi| vi.pos == p && vi.vtx == vtx)
        .copied()
}

/// Lattice-offset copy of visit `(s, p)` (the visit's own lift minus the
/// vertex representative, rounded in lattice coefficients).
fn tor_visit_off(strands: &[CStrand], s: usize, p: usize) -> (i64, i64) {
    strands[s]
        .visits
        .iter()
        .find(|vi| vi.pos == p)
        .map(|vi| vi.off)
        .unwrap_or((0, 0))
}

/// Copy-aware synthetic binary crossings at torus Joint vertices (the
/// canonical analogue of [`joint_synthetic_crossings_n`]): at a vertex
/// visited by ≥3 strand passes, pair angularly adjacent visits with
/// non-tangential directions, preferring the max-|cross| (most
/// perpendicular) partner (round-8 preference, ties to the
/// canonical-earliest visit), skipping only a pair that is the SAME
/// plane copy of the same torus strand (`sj == s1 && off == o1`); a
/// torus strand visiting the vertex at ≥2 lattice offsets is ≥2 distinct
/// planar strand copies weaving there. Collinear line-pair dedupe as in
/// the local law (swap-aware, keeper greatest strand-index sum).
fn joint_synthetic_crossings_copies(
    strands: &[CStrand],
    at: &[Vec<(usize, usize)>],
) -> Vec<(usize, usize, usize, usize, usize)> {
    let mut out = Vec::new();
    for v in 0..at.len() {
        let visits = &at[v];
        if visits.len() < 3 {
            continue;
        }
        let dir_of = |s: usize, p: usize| -> Vec2 {
            strands[s]
                .visits
                .iter()
                .find(|vi| vi.vtx == v && vi.pos == p)
                .map(|vi| vi.dir)
                .unwrap_or(Vec2::new(1.0, 0.0))
        };
        let mut ord: Vec<(f64, usize, usize)> = visits
            .iter()
            .map(|&(s, p)| {
                let dir = dir_of(s, p);
                (fa(dir.y, dir.x), s, p)
            })
            .collect();
        ord.sort_by(|a, b| {
            a.0.partial_cmp(&b.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.1.cmp(&b.1))
                .then(a.2.cmp(&b.2))
        });
        let line_of = |t: Vec2| -> f64 {
            let a = fa(t.y, t.x);
            if a >= std::f64::consts::PI {
                a - std::f64::consts::PI
            } else {
                a
            }
        };
        let mut taken = vec![false; ord.len()];
        let mut pairs: Vec<((f64, f64), (usize, usize, usize, usize, usize))> = Vec::new();
        for i in 0..ord.len() {
            if taken[i] {
                continue;
            }
            let (s1, p1) = (ord[i].1, ord[i].2);
            let o1 = tor_visit_off(strands, s1, p1);
            let t1 = dir_of(s1, p1);
            // Round-8 max-perpendicular preference (mirrors the local
            // [`joint_synthetic_crossings_n`] law): among the unpaired,
            // non-same-copy, non-tangential candidates take the MAX-|cross|
            // partner, ties to the canonical-earliest j (1e-9 tolerance
            // absorbs float noise on genuinely equal angles; the scan order
            // is the canonical angular order, so the result is a pure
            // function of the directions).
            let mut found: Option<(usize, f64)> = None;
            for j in (i + 1)..ord.len() {
                if taken[j] {
                    continue;
                }
                let (sj, pj) = (ord[j].1, ord[j].2);
                if sj == s1 && tor_visit_off(strands, sj, pj) == o1 {
                    continue; // same torus strand, same plane copy
                }
                let t2 = dir_of(sj, pj);
                let c = t1.cross(t2).abs();
                if c < 1e-3 {
                    continue; // tangential: skip
                }
                match found {
                    None => found = Some((j, c)),
                    Some((_, bc)) if c > bc + 1e-9 => found = Some((j, c)),
                    _ => {}
                }
            }
            if let Some((j, _)) = found {
                taken[i] = true;
                taken[j] = true;
                let t2 = dir_of(ord[j].1, ord[j].2);
                let (l1, l2) = (line_of(t1), line_of(t2));
                let sig = if l1 <= l2 { (l1, l2) } else { (l2, l1) };
                pairs.push((sig, (v, s1, p1, ord[j].1, ord[j].2)));
            }
        }
        pairs.sort_by(|a, b| {
            let (sa, sb) = (a.1 .1 + a.1 .3, b.1 .1 + b.1 .3);
            sb.cmp(&sa)
                .then(b.1 .1.cmp(&a.1 .1))
                .then(b.1 .2.cmp(&a.1 .2))
                .then(b.1 .3.cmp(&a.1 .3))
                .then(b.1 .4.cmp(&a.1 .4))
        });
        let mut kept: Vec<(f64, f64)> = Vec::new();
        for (sig, cross) in &pairs {
            let dup = kept.iter().any(|&k| {
                (line_angle_dist(sig.0, k.0) < 1e-6 && line_angle_dist(sig.1, k.1) < 1e-6)
                    || (line_angle_dist(sig.0, k.1) < 1e-6
                        && line_angle_dist(sig.1, k.0) < 1e-6)
            });
            if !dup {
                kept.push(*sig);
                out.push(*cross);
            }
        }
    }
    out
}

/// Canonical crossing census over the torus: copy-aware J2 pass-throughs
/// (a vertex with exactly two visits of the same torus strand at the SAME
/// lattice offset is one planar band copy — no crossing; otherwise each
/// visit is a distinct plane pass) plus the copy-aware synthetic k≥3
/// crossings. Returns the crossings plus a per-vertex synthetic count
/// (the displaced-break gate).
fn torus_crossings(
    tor: &TorusGraph,
    strands: &[CStrand],
    at: &[Vec<(usize, usize)>],
) -> (Vec<(usize, usize, usize, usize, usize)>, Vec<usize>, usize) {
    // J2: degree >= 4 Joint vertices visited by exactly two passes (unless
    // the two visits are the same torus strand in the same plane copy).
    let mut out = Vec::new();
    for v in 0..tor.adj.len() {
        if at[v].len() != 2 || tor.adj[v].len() < 4 || tor.kind[v] != VKind::Joint {
            continue;
        }
        let (s1, p1) = at[v][0];
        let (s2, p2) = at[v][1];
        if s1 == s2 && tor_visit_off(strands, s1, p1) == tor_visit_off(strands, s2, p2) {
            continue;
        }
        out.push((v, s1, p1, s2, p2));
    }
    let n_j2 = out.len();
    let syn = joint_synthetic_crossings_copies(strands, at);
    // Per-vertex count of synthetic crossings (displaced-break gate).
    let mut syn_at_v: Vec<usize> = vec![0; tor.adj.len()];
    let mut syn_counts: Vec<usize> = Vec::with_capacity(syn.len());
    for &(v, _, _, _, _) in &syn {
        syn_at_v[v] += 1;
    }
    for &(v, _, _, _, _) in &syn {
        syn_counts.push(syn_at_v[v]);
    }
    out.extend_from_slice(&syn);
    (out, syn_counts, n_j2)
}

/// Extended gcd on signed integers: returns (g, s, t) with g > 0 and
/// `s·a + t·b = g` (for not both zero).
fn ext_gcd_signed(a: i64, b: i64) -> (i64, i64, i64) {
    fn eg(a: i64, b: i64) -> (i64, i64, i64) {
        if b == 0 {
            (a, 1, 0)
        } else {
            let (g, s, t) = eg(b, a % b);
            (g, t, s - t * (a / b))
        }
    }
    let (aa, bb) = (a.abs(), b.abs());
    let (g, s, t) = eg(aa, bb);
    let (s, t) = (
        if a < 0 { -s } else { s },
        if b < 0 { -t } else { t },
    );
    (g, s, t)
}

/// Existence of a homomorphism `Y: Z² → GF(2)` (plane-copy alternation
/// parity bit) with `Y(t + h_i) ^ Y(t) = W_i` for every equation in a
/// crossing component. `h_i` are full INTEGER translation vectors (not
/// reduced mod 2 — a cycle translating by an even vector can still flip
/// parity, e.g. Y(t + (2,0)) = Y(t) ^ 1 is a valid function), so the test
/// builds an integer HNF basis of the subgroup H ⊂ Z² generated by the
/// cycle vectors and checks whether the W assignment extends to a
/// homomorphism on H (rank 1: one GF(2) unknown per basis vector; rank 2:
/// two). Equations with h = 0 and W = 1 contradict immediately.
fn zn2_homomorphism_exists(eqs: &[(i64, i64, i32)]) -> bool {
    for &(hx, hy, w) in eqs {
        if hx == 0 && hy == 0 && (w & 1) == 1 {
            return false;
        }
    }
    let vecs: Vec<(i64, i64, i32)> = eqs
        .iter()
        .copied()
        .filter(|&(x, y, _)| x != 0 || y != 0)
        .collect();
    if vecs.is_empty() {
        return true;
    }
    // Rank 1: all vectors collinear.
    let (x0, y0, _) = vecs[0];
    let collinear = vecs.iter().all(|&(x, y, _)| x0 * y - y0 * x == 0);
    if collinear {
        let g = ext_gcd_signed(x0, y0).0;
        let (vx, vy) = (x0 / g, y0 / g);
        let mut a_i: Vec<i64> = Vec::with_capacity(vecs.len());
        for &(x, y, _) in &vecs {
            let a = if vx != 0 { x / vx } else { y / vy };
            a_i.push(a);
        }
        let d = a_i.iter().fold(0i64, |acc, &v| ext_gcd_signed(acc, v).0);
        let d = d.max(1);
        for u in 0..2i64 {
            let ok = vecs.iter().enumerate().all(|(i, &(_, _, w))| {
                let c = (a_i[i] / d).rem_euclid(2);
                (c * u).rem_euclid(2) == (w & 1) as i64
            });
            if ok {
                return true;
            }
        }
        return false;
    }
    // Rank 2: HNF basis b1 = (g, y0), b2 = (0, t).
    let g = vecs
        .iter()
        .map(|&(x, _, _)| x.abs())
        .fold(0i64, |acc, v| ext_gcd_signed(acc, v).0);
    if g == 0 {
        return true; // defensive: all x zero would have been collinear
    }
    let mut w = (0i64, 0i64);
    let mut have = false;
    for &(x, y, _) in &vecs {
        if !have {
            if x != 0 {
                w = (x, y);
                have = true;
            }
        } else {
            let (gg, s, t) = ext_gcd_signed(w.0, x);
            let ny = s as i128 * w.1 as i128 + t as i128 * y as i128;
            w = (gg, ny as i64);
        }
    }
    if w.0 < 0 {
        w = (-w.0, -w.1);
    }
    let y0 = w.1;
    let mut yp: Vec<i64> = Vec::with_capacity(vecs.len());
    for &(x, y, _) in &vecs {
        let c1 = x / g;
        let yi = y as i128 - c1 as i128 * y0 as i128;
        yp.push(yi as i64);
    }
    let t = yp.iter().map(|&v| v.abs()).fold(0i64, |acc, v| ext_gcd_signed(acc, v).0);
    if t == 0 {
        // All vectors are multiples of w — the basis is rank 1 (w).
        for u in 0..2i64 {
            let ok = vecs.iter().all(|&(x, _, ww)| {
                let c = (x / w.0).rem_euclid(2);
                (c * u).rem_euclid(2) == (ww & 1) as i64
            });
            if ok {
                return true;
            }
        }
        return false;
    }
    for u in 0..2i64 {
        for vq in 0..2i64 {
            let ok = vecs.iter().zip(yp.iter()).all(|(&(x, _, ww), &yi)| {
                let c1 = (x / g).rem_euclid(2);
                let c2 = (yi / t).rem_euclid(2);
                (c1 * u + c2 * vq).rem_euclid(2) == (ww & 1) as i64
            });
            if ok {
                return true;
            }
        }
    }
    false
}

/// Canonical parity consistency: the plane parity variables are
/// `Y(s, t)` over torus strand `s` and lattice translation `t ∈ Z²`.
/// Crossing constraints relate `Y(s1, t)` and `Y(s2, t + Δ)` with
/// Δ = offset(s1) − offset(s2), and closed torus strands carry the twist
/// relation `Y(t + net_coeff) = Y(t) ^ (visits & 1)`. Solves the voltage
/// graph per strand component (spanning-tree parity + translation
/// potentials), then tests the component's fundamental-cycle equations
/// for a homomorphic assignment with [`zn2_homomorphism_exists`].
/// Returns `(comp, ok)` — `ok[c] = false` marks a contradictory
/// component (all its crossings take the polar-angle fallback).
fn torus_parity_consistent(strands: &[CStrand], crossings: &[(usize, usize, usize, usize, usize)]) -> (Vec<usize>, Vec<bool>) {
    let n = strands.len();
    let mut adj: Vec<Vec<(usize, (i64, i64), bool)>> = vec![Vec::new(); n];
    for &(_, s1, p1, s2, p2) in crossings {
        let o1 = tor_visit_off(strands, s1, p1);
        let o2 = tor_visit_off(strands, s2, p2);
        let d = (o1.0 - o2.0, o1.1 - o2.1);
        let w = ((p1 ^ p2) & 1) == 0;
        adj[s1].push((s2, d, w));
        adj[s2].push((s1, (-d.0, -d.1), w));
    }
    let mut comp = vec![usize::MAX; n];
    let mut pp = vec![false; n];
    let mut vv = vec![(0i64, 0i64); n];
    let mut ncomp = 0usize;
    for root in 0..n {
        if comp[root] != usize::MAX {
            continue;
        }
        comp[root] = ncomp;
        pp[root] = false;
        vv[root] = (0, 0);
        let mut stack = vec![root];
        while let Some(a) = stack.pop() {
            for &(b, d, w) in &adj[a] {
                if comp[b] == usize::MAX {
                    comp[b] = ncomp;
                    pp[b] = pp[a] ^ w;
                    vv[b] = (vv[a].0 + d.0, vv[a].1 + d.1);
                    stack.push(b);
                }
            }
        }
        ncomp += 1;
    }
    let mut eqs: Vec<Vec<(i64, i64, i32)>> = vec![Vec::new(); ncomp];
    for &(_, s1, p1, s2, p2) in crossings {
        let o1 = tor_visit_off(strands, s1, p1);
        let o2 = tor_visit_off(strands, s2, p2);
        let d = (o1.0 - o2.0, o1.1 - o2.1);
        let w = ((p1 ^ p2) & 1) == 0;
        let c = comp[s1];
        let hx = vv[s1].0 + d.0 + vv[s2].0;
        let hy = vv[s1].1 + d.1 + vv[s2].1;
        let ww = (pp[s1] ^ pp[s2] ^ w) as i32;
        eqs[c].push((hx, hy, ww));
    }
    // Closed torus strands: Y(t + net_coeff) = Y(t) ^ (visits & 1).
    for (si, s) in strands.iter().enumerate() {
        if !s.closed {
            continue;
        }
        let e = (s.visits.len() & 1) as i32;
        eqs[comp[si]].push((s.net_coeff.0, s.net_coeff.1, e));
    }
    let ok: Vec<bool> = eqs
        .iter()
        .map(|e| zn2_homomorphism_exists(e))
        .collect();
    (comp, ok)
}

/// Canonical strand classes on the torus (round-7 defect 5): the
/// direction-arm law ([`class_from_centreline`]) read off each torus
/// strand's OWN untrimmed centreline — the plane-lift polyline
/// [`CStrand::lifts`] the walk accumulated (a closed strand's seam edge
/// closes across its lattice [`CStrand::net_disp`], the one-period
/// strip). The SAME fixed absolute angle grid as the local path
/// ([`class_bin_arm`]), so a strap's arm is a property of its
/// direction alone: the canonical ring is itself view-independent, and
/// the local render inherits the class through
/// [`map_local_classes_canon`]'s edge votes — view-invariant by
/// construction on both sides.
///
/// The rank law this replaces (union-find over the copy-aware crossing
/// network, ranked by each component's lowest torus-strand index) was
/// window-dependent when re-run over clipped local walks — panning
/// re-ranked components and flipped band colours mid-pan (measured:
/// 72–100% rim flip rates, `.scratch/round7-colors/REPORT.md` §2.2).
/// The crossing network still drives parity/woven/flush ([`torus_parity_consistent`],
/// [`torus_crossings`]); only the class channel moved to geometry.
fn torus_classes(strands: &[CStrand]) -> Vec<u8> {
    strands
        .iter()
        .map(|s| class_from_centreline(&s.lifts, s.closed, s.net_disp))
        .collect()
}

/// Join geometry points for a canonical offset side: one `(left, right)`
/// pair for Noop/Mitre, two consecutive pairs for a clamped Bevel — the
/// same push order as [`offset_pts_at`].
fn canon_join_points(prev: Vec2, v: Vec2, next: Vec2, d: f64) -> Vec<(Vec2, Vec2)> {
    match join_geometry_at(prev, v, next, d, false) {
        Join::Noop => {
            let dir = unit(next - v);
            let nrm = Vec2::new(-dir.y, dir.x);
            vec![(v + nrm * d, v - nrm * d)]
        }
        Join::Mitre(cl, cr) => vec![(cl, cr)],
        Join::Bevel(f1l, f1r, f2l, f2r) => vec![(f1l, f1r), (f2l, f2r)],
    }
}

/// Offset the two side polylines of an OPEN canonical strand from its
/// plane-lift centerline positions (identical law to [`offset_pts_at`]).
fn canon_offset_open(lifts: &[Vec2], d: f64) -> (Vec<Vec2>, Vec<Vec2>) {
    let n = lifts.len();
    let mut left = Vec::new();
    let mut right = Vec::new();
    if n < 2 {
        return (left, right);
    }
    let (fl, fr) = feet(lifts[0], lifts[1] - lifts[0], d);
    left.push(fl);
    right.push(fr);
    for i in 1..n - 1 {
        for (l, r) in canon_join_points(lifts[i - 1], lifts[i], lifts[i + 1], d) {
            left.push(l);
            right.push(r);
        }
    }
    let (fl, fr) = feet(lifts[n - 1], lifts[n - 1] - lifts[n - 2], d);
    left.push(fl);
    right.push(fr);
    (left, right)
}

/// One canonical band fill used for the flush/caps periodic coverage test:
/// `ring` closed polygon (and `hole` for the closed-loop left/right pair
/// when `net_disp` vanishes), tested with the same even-odd + margin law
/// ([`strictly_inside_fill`]) as the local trim.
#[derive(Debug, Clone)]
struct CanonFill {
    ring: Vec<Vec2>,
    hole: Option<Vec<Vec2>>,
    bbox: (Vec2, Vec2),
}

fn canon_fill_from_pair(ring: Vec<Vec2>, hole: Option<Vec<Vec2>>) -> CanonFill {
    let (lo, hi) = fill_bbox(&(ring.clone(), hole.clone()));
    CanonFill { ring, hole, bbox: (lo, hi) }
}

/// Build the canonical band fill of a torus strand at half-width `d`:
/// * open strand: the offset ring `left + reversed(right)` at its plane
///   lift positions (its plane copies are lattice translates);
/// * closed strand with zero net displacement: a genuine closed plane
///   loop — the two offset rings (left/right) as an outer + hole pair;
/// * closed strand with a lattice net displacement: a one-period strip
///   polygon along the periodic lift (`p_0` → `p_0 + net_disp`) with the
///   seam joins at both ends; the union of its lattice translates is the
///   infinite periodic ribbon.
fn canon_strand_fill(s: &CStrand, d: f64) -> Option<CanonFill> {
    let n = s.pts.len();
    if n < 2 {
        return None;
    }
    if !s.closed {
        let (left, right) = canon_offset_open(&s.lifts, d);
        if left.is_empty() {
            return None;
        }
        let mut ring = left;
        ring.extend(right.into_iter().rev());
        return Some(canon_fill_from_pair(ring, None));
    }
    let delta = s.net_disp;
    if delta.length() <= 1e-9 {
        let mut left = Vec::new();
        let mut right = Vec::new();
        for i in 0..n {
            let prev = s.lifts[(i + n - 1) % n];
            let v = s.lifts[i];
            let next = s.lifts[(i + 1) % n];
            for (l, r) in canon_join_points(prev, v, next, d) {
                left.push(l);
                right.push(r);
            }
        }
        return Some(canon_fill_from_pair(left, Some(right)));
    }
    // One-period strip from vertex 0 to vertex 0 + delta.
    let mut left = Vec::new();
    let mut right = Vec::new();
    let start_jp = canon_join_points(s.lifts[n - 1] - delta, s.lifts[0], s.lifts[1], d);
    if let Some(&(l, r)) = start_jp.last() {
        left.push(l);
        right.push(r);
    }
    for i in 1..n {
        let prev = s.lifts[i - 1];
        let v = s.lifts[i];
        let next = if i + 1 < n {
            s.lifts[i + 1]
        } else {
            s.lifts[0] + delta
        };
        for (l, r) in canon_join_points(prev, v, next, d) {
            left.push(l);
            right.push(r);
        }
    }
    let end_jp = canon_join_points(s.lifts[n - 1], s.lifts[0] + delta, s.lifts[1] + delta, d);
    if let Some((l, r)) = end_jp.first().copied() {
        left.push(l);
        right.push(r);
    }
    let mut ring = left;
    ring.extend(right.into_iter().rev());
    Some(canon_fill_from_pair(ring, None))
}

/// Is a canonical open-strand foot `p` strictly inside ANY foreign band
/// fill copy (lattice translated mod the torus)? The fill of the same
/// torus strand at the same plane copy (shift 0) is excluded (it is the
/// foot's own band); every other strand and every other lattice translate
/// of the same strand is foreign. Candidate lattice shifts are bounded by
/// the fill's own lattice-coefficient extent around the foot (so this is
/// a finite, exact periodic containment test).
fn canon_foot_covered(
    p: Vec2,
    own_strand: usize,
    fills: &[Option<CanonFill>],
    tor: &TorusGraph,
) -> bool {
    let l1 = tor.l1;
    let l2 = tor.l2;
    let det = l1.cross(l2);
    if det.abs() < 1e-15 {
        return false;
    }
    let coeff = |q: Vec2| -> (f64, f64) {
        (
            (q.x * l2.y - q.y * l2.x) / det,
            (l1.x * q.y - l1.y * q.x) / det,
        )
    };
    let cp = coeff(p);
    for (j, f) in fills.iter().enumerate() {
        let Some(fill) = f else { continue };
        let (lo, hi) = fill.bbox;
        let corners = [
            Vec2::new(lo.x, lo.y),
            Vec2::new(hi.x, lo.y),
            Vec2::new(hi.x, hi.y),
            Vec2::new(lo.x, hi.y),
        ];
        let mut c1min = f64::INFINITY;
        let mut c1max = f64::NEG_INFINITY;
        let mut c2min = f64::INFINITY;
        let mut c2max = f64::NEG_INFINITY;
        for q in corners {
            let (c1, c2) = coeff(q);
            c1min = c1min.min(c1);
            c1max = c1max.max(c1);
            c2min = c2min.min(c2);
            c2max = c2max.max(c2);
        }
        let i_lo = (cp.0 - c1max).floor() as i64;
        let i_hi = (cp.0 - c1min).ceil() as i64;
        let j_lo = (cp.1 - c2max).floor() as i64;
        let j_hi = (cp.1 - c2min).ceil() as i64;
        for i in i_lo..=i_hi {
            for k in j_lo..=j_hi {
                if j == own_strand && i == 0 && k == 0 {
                    continue; // the foot's own plane copy
                }
                let t = l1 * (i as f64) + l2 * (k as f64);
                let q = p - t;
                if q.x < lo.x || q.x > hi.x || q.y < lo.y || q.y > hi.y {
                    continue;
                }
                if strictly_inside_fill(q, &fill.ring, fill.hole.as_ref()) {
                    return true;
                }
            }
        }
    }
    false
}

/// Canonical flush/caps per fundamental cell: every open torus strand has
/// two ends in the plane; each end's two side feet (the offset side
/// endpoints of [`canon_offset_open`]) are tested against the periodic
/// union of all foreign band fills ([`canon_foot_covered`]). An end with
/// at least one covered foot is a flush join (trimmed under a host band);
/// otherwise it keeps its butt cap. Returns `(flush, caps)` summed over
/// every torus strand copy per cell.
fn canon_flush_caps(tor: &TorusGraph, strands: &[CStrand], band_w: f64) -> (usize, usize) {
    let d = band_w / 2.0;
    let fills: Vec<Option<CanonFill>> = strands
        .iter()
        .map(|s| canon_strand_fill(s, d))
        .collect();
    let mut flush = 0usize;
    let mut caps = 0usize;
    for (si, s) in strands.iter().enumerate() {
        if s.closed {
            continue;
        }
        let n = s.pts.len();
        if n < 2 {
            caps += 2;
            continue;
        }
        let (left, right) = canon_offset_open(&s.lifts, d);
        if left.is_empty() {
            caps += 2;
            continue;
        }
        let feet0 = (left[0], right[0]);
        let feet1 = (*left.last().unwrap(), *right.last().unwrap());
        for (f1, f2) in [feet0, feet1] {
            let covered = canon_foot_covered(f1, si, &fills, tor)
                || canon_foot_covered(f2, si, &fills, tor);
            if covered {
                flush += 1;
            } else {
                caps += 1;
            }
        }
    }
    (flush, caps)
}

/// The canonical census of a periodic bands pattern (built once from the
/// torus graph of the canonical walls): counts, regime, canonical band
/// width, torus classes, the torus graph/walk kept for the local strand →
/// canonical class mapping.
#[derive(Debug)]
struct CanonCensus {
    counts: CanonicalCounts,
    mode: BandsMode,
    band_w: f64,
    tor: TorusGraph,
    tor_strands: Vec<CStrand>,
    at: Vec<Vec<(usize, usize)>>,
    classes: Vec<u8>,
}

/// Build the canonical census from the canonical wall set and the world
/// lattice `(l1, l2)`. `walls` is the crossing-split canonical wall set
/// (the census graph); `raw_walls` is the same canonical ring's edge map
/// BEFORE the crossing split, used ONLY for the default band-width
/// anchor ([`bands_default_band_w`]: [`BAND_EDGE_RATIO`] ×
/// [`mean_edge_length`], falling back to 0.1 for an empty wall set): the
/// SAME documented law and wall-map quantity as the window-local path,
/// evaluated on the fixed canonical ring so the width cannot drift with
/// the view. `explicit_band_w` is the user's `--band-width` override
/// (used verbatim).
fn build_canonical_census(
    walls: &[Wall],
    raw_walls: &[Wall],
    l1: Vec2,
    l2: Vec2,
    explicit_band_w: Option<f64>,
) -> Option<CanonCensus> {
    let tor = build_torus_graph(walls, l1, l2);
    if tor.vpos.is_empty() {
        return None;
    }
    let (tor_strands, at) = walk_torus(&tor);
    if tor_strands.is_empty() {
        return None;
    }
    let (crossings, _syn_counts, _n_j2) = torus_crossings(&tor, &tor_strands, &at);
    let (comp, ok) = torus_parity_consistent(&tor_strands, &crossings);
    let classes = torus_classes(&tor_strands);
    // Canonical width anchor: the documented `bands_default_band_w` law
    // (`BAND_EDGE_RATIO` × mean base-edge length, same function as the
    // window-local path) applied to the canonical RAW ring wall set
    // instead of the window's edge map. The canonical ring is a fixed
    // function of the lattice and params (never the view), so the anchor
    // is view-invariant. (The torus-folded edge measure is a different
    // quantity — lattice-image folding over-counts stops/edges — so the
    // anchor uses the planar raw ring, exactly the documented law.)
    let band_w = explicit_band_w.unwrap_or_else(|| bands_default_band_w(raw_walls));
    // Woven crossing census: a crossing counts as woven (break geometry
    // exists) exactly when the break law would emit a break at it —
    // non-tangential directions, and the cover-law clamp policy did not
    // skip it: a break whose `t_cover` exceeds `BREAK_CLAMP_BUDGET · cap`
    // (the nearest neighbouring crossing cap along the OVER strand) is
    // drawn continuous. This
    // mirrors [`break_at`] on the canonical torus geometry (the same
    // band_w, the same cover law, the copies' own arc distances), so the
    // canonical count is the pattern's own per-cell quantity.
    let (seed, _local_fb) = solve_component_parity(&crossings, tor_strands.len());
    let d = band_w / 2.0;
    let lh = LINE_FRAC * band_w / 2.0;
    let hu = d + lh;
    let mut woven = 0usize;
    let mut fallback = 0usize;
    for &(v, s1, p1, s2, p2) in &crossings {
        let Some(vi1) = tor_visit_at(&tor_strands, s1, v, p1) else { continue };
        let Some(vi2) = tor_visit_at(&tor_strands, s2, v, p2) else { continue };
        let sin = vi1.dir.cross(vi2.dir).abs();
        if sin < 1e-3 {
            continue; // tangential/degenerate break refusal: drawn continuous
        }
        let cos = vi1.dir.dot(vi2.dir);
        let t_cover = (hu + d * cos.abs()) / sin;
        let fb_comp = !ok[comp[s1]];
        let over1 = if fb_comp {
            let (f1, f2) = (fa(vi1.dir.y, vi1.dir.x), fa(vi2.dir.y, vi2.dir.x));
            f1 > f2 || (f1 == f2 && s1 < s2)
        } else {
            seed[s1] ^ (p1 & 1 == 1)
        };
        let vo = if over1 { vi1 } else { vi2 };
        let cap = vo.dprev.min(vo.dnext);
        if cap.is_finite() && cap > 0.0 && BREAK_CLAMP_BUDGET * cap < t_cover {
            continue; // cover-law clamp skip: drawn continuous
        }
        woven += 1;
        if fb_comp {
            fallback += 1;
        }
    }
    let (flush, caps) = canon_flush_caps(&tor, &tor_strands, band_w);
    let counts = CanonicalCounts {
        strands: tor_strands.len(),
        woven,
        flush,
        caps,
        crossings: crossings.len(),
        fallback,
    };
    let mode = if woven > 0 {
        BandsMode::Interlace
    } else {
        BandsMode::Flat
    };
    Some(CanonCensus {
        counts,
        mode,
        band_w,
        tor,
        tor_strands,
        at,
        classes,
    })
}

/// Map every local (clipped, split) strand to its canonical torus strand
/// by voting over its edge segments: each segment's folded endpoint keys
/// and oriented world displacement key lookup the torus edge it belongs
/// to; that edge is traversed by exactly one torus strand. Majority vote
/// (ties: lowest torus strand index); a strand with no matching segment
/// falls back to its folded vertex classes' visit votes. Returns the
/// local strand's canonical class (`classes[torus_strand]`), 0 if nothing
/// matches.
fn map_local_classes_canon(
    m: &WallMap,
    strands: &[Strand],
    c: &CanonCensus,
) -> Vec<u8> {
    // Torus edge lookup by (u_key, v_key, quantized oriented displacement).
    let mut edge_lookup: BTreeMap<((i64, i64), (i64, i64), (i64, i64)), usize> =
        BTreeMap::new();
    for (eid, e) in c.tor.edges.iter().enumerate() {
        let ku = c.tor.vert_keys[e.u];
        let kv = c.tor.vert_keys[e.v];
        let dq = key_pt(e.disp);
        edge_lookup.entry((ku, kv, dq)).or_insert(eid);
    }
    let mut edge_strand: Vec<Option<usize>> = vec![None; c.tor.edges.len()];
    for (si, s) in c.tor_strands.iter().enumerate() {
        for &eid in &s.edges {
            if edge_strand[eid].is_none() {
                edge_strand[eid] = Some(si);
            }
        }
    }
    let vote_best = |votes: &BTreeMap<usize, usize>| -> Option<usize> {
        let mut best: Option<(usize, usize)> = None; // (count, strand)
        for (&tsi, &cnt) in votes {
            match best {
                None => best = Some((cnt, tsi)),
                Some((bc, btsi)) => {
                    if cnt > bc || (cnt == bc && tsi < btsi) {
                        best = Some((cnt, tsi));
                    }
                }
            }
        }
        best.map(|(_, tsi)| tsi)
    };
    let mut out = Vec::with_capacity(strands.len());
    for s in strands {
        let n = s.pts.len();
        let mut votes: BTreeMap<usize, usize> = BTreeMap::new();
        if n >= 2 {
            let seg_count = if s.closed { n } else { n - 1 };
            for k in 0..seg_count {
                let a = s.pts[k];
                let b = s.pts[(k + 1) % n];
                let pa = m.pts[a];
                let pb = m.pts[b];
                let fa = canon_fold(pa, c.tor.l1, c.tor.l2);
                let fb = canon_fold(pb, c.tor.l1, c.tor.l2);
                let ka = key_pt(fa);
                let kb = key_pt(fb);
                if ka == kb {
                    continue;
                }
                let (ku, kv, d) = if ka <= kb {
                    (ka, kb, pb - pa)
                } else {
                    (kb, ka, pa - pb)
                };
                let dq = key_pt(d);
                let eid_opt = edge_lookup.get(&(ku, kv, dq)).copied().or_else(|| {
                    // Round-7 rim map fallback: a wall clipped at the region
                    // border has an endpoint that is NOT a pattern vertex, so
                    // its folded-edge key misses the torus lookup. The segment
                    // still lies on a canonical wall; fold its midpoint and
                    // find the torus edge lift containing it (nearest within
                    // MAP_TOL, direction parallel, length ≤ edge length).
                    let mid = (pa + pb) * 0.5;
                    let fm = canon_fold(mid, c.tor.l1, c.tor.l2);
                    let dl = d.length();
                    let mut best: Option<(f64, usize)> = None;
                    const MAP_TOL: f64 = 2e-3;
                    for (e2i, e2) in c.tor.edges.iter().enumerate() {
                        if dl <= 0.0 || dl > e2.len * 1.25 + 1e-6 {
                            continue;
                        }
                        let e2dir = e2.dir;
                        let cross = d.x * e2dir.y - d.y * e2dir.x;
                        if cross.abs() / dl > 1e-3 {
                            continue;
                        }
                        let a0 = c.tor.vpos[e2.u];
                        let b0 = a0 + e2.disp;
                        let ab = b0 - a0;
                        let l2 = ab.length();
                        if l2 <= 0.0 {
                            continue;
                        }
                        for (i, j) in [(0i64, 0i64), (-1, 0), (0, -1), (1, 0), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
                            let p = fm + c.tor.l1 * (i as f64) + c.tor.l2 * (j as f64);
                            let t = ((p - a0).dot(ab) / (l2 * l2)).clamp(0.0, 1.0);
                            let q = a0 + ab * t;
                            let dist = (p - q).length();
                            if dist <= MAP_TOL {
                                if best.map_or(true, |(bd, _)| dist < bd) {
                                    best = Some((dist, e2i));
                                }
                                break;
                            }
                        }
                    }
                    best.map(|(_, ei)| ei)
                });
                if let Some(eid) = eid_opt {
                    if let Some(tsi) = edge_strand[eid] {
                        *votes.entry(tsi).or_insert(0) += 1;
                    }
                }
            }
        }
        let mut tsi = vote_best(&votes);
        if tsi.is_none() {
            // Vertex-class membership fallback.
            let mut vvotes: BTreeMap<usize, usize> = BTreeMap::new();
            for &v in &s.pts {
                let f = canon_fold(m.pts[v], c.tor.l1, c.tor.l2);
                if let Some(&vi) = c.tor.vevery.get(&key_pt(f)) {
                    for &(s2, _) in &c.at[vi] {
                        *vvotes.entry(s2).or_insert(0) += 1;
                    }
                }
            }
            tsi = vote_best(&vvotes);
        }
        let cls = tsi.map(|t| c.classes[t]).unwrap_or(0);
        out.push(cls);
    }
    out
}

/// The bounding box of the lattice combinations `i·l1 + j·l2` for
/// `i, j ∈ [-1, 1]` — the canonical k=1 ring around the fundamental cell
/// (convergence: the torus census over this ring equals the k=2 ring on
/// every gate card; every interior crossing sees both strands' full local
/// history).
fn canonical_kring_bbox(l1: Vec2, l2: Vec2) -> BBox {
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
    BBox::new(lo, hi)
}

/// Split every wall at EVERY interior proper crossing (the canonical
/// wall-set split, with no region gate: the canonical ring is the whole
/// pattern graph). The region passed to [`split_walls_at_crossings`] just
/// covers all wall endpoints.
fn split_all_crossings(walls: &[Wall]) -> Vec<Wall> {
    if walls.is_empty() {
        return Vec::new();
    }
    let mut lo = Vec2::new(f64::INFINITY, f64::INFINITY);
    let mut hi = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    for w in walls {
        for p in [w.a, w.b] {
            lo.x = lo.x.min(p.x);
            lo.y = lo.y.min(p.y);
            hi.x = hi.x.max(p.x);
            hi.y = hi.y.max(p.y);
        }
    }
    let region = BBox::new(lo, hi).padding(1.0);
    split_walls_at_crossings(walls, region)
}

/// Round-7 canonical bands entry: the hybrid "canonical decisions + local
/// clipped geometry" plan for a tiling.
///
/// * **Periodic cards** (`result.periodic` is `Some([l1, l2])`): the
///   pattern graph is generated once from the canonical k=1 ring
///   ([`canonical_kring_bbox`]), split at all crossings and folded onto
///   the lattice torus ([`build_canonical_census`]). The torus census
///   supplies the region-invariant design decisions: the weave regime,
///   the per-cell layering/census counts (strands, woven crossings, flush
///   joins, caps, crossings, polar fallback), the canonical band width
///   anchor ([`bands_default_band_w`] on the canonical raw ring's mean
///   base-edge length × [`BAND_EDGE_RATIO`]),
///   and the canonical strand classes (mapped onto the local clipped
///   strands by edge/vertex voting). The rendered geometry is still the
///   local clipped plan ([`plan_decoration_bands_with_canon`]): walls
///   clipped to the padded region, crossings split, breaks woven, T-ends
///   trimmed to the fixpoint.
/// * **Non-periodic cards** fall back to the region-local plan with the
///   same stray/trim fixes (no canonical census; verdict/counts local).
///
/// An explicit `--band-width` override wins over the canonical anchor
/// and is used verbatim (the canonical census still computes with that
/// width so its counts stay the pattern's own); absent, the canonical
/// anchor replaces the window's edge-map width.
pub fn plan_decoration_bands_for_tiling(
    tiling: &dyn Tiling,
    params: &ParamSet,
    result: &TilingResult,
    region: &BBox,
    explicit_band_w: Option<f64>,
) -> Result<DecorationPlan, DecorationError> {
    if let Some(bw) = explicit_band_w {
        if !bw.is_finite() || bw <= 0.0 {
            return Err(DecorationError {
                style: "strapwork-bands",
                reason: format!("band width must be a positive finite number, got {bw}"),
                medallion: None,
            });
        }
    }
    let padded = region.padding(-1e-9);
    let local_walls = edge_walls(&result.tiles);
    if let Some([l1, l2]) = result.periodic {
        if l1.length() > 0.0 && l2.length() > 0.0 {
            let canon_region = canonical_kring_bbox(l1, l2);
            let cres = tiling.generate(params, &Query { region: canon_region });
            if cres.message.is_none() && !cres.tiles.is_empty() {
                let canon_walls_raw = edge_walls(&cres.tiles);
                let canon_walls = split_all_crossings(&canon_walls_raw);
                if let Some(census) =
                    build_canonical_census(
                        &canon_walls,
                        &canon_walls_raw,
                        l1,
                        l2,
                        explicit_band_w,
                    )
                {
                    let bw = explicit_band_w.unwrap_or(census.band_w);
                    return plan_decoration_bands_with_canon(
                        &local_walls,
                        bw,
                        &padded,
                        Some(&census),
                    );
                }
            }
        }
    }
    // Region-local fallback (non-periodic cards; or a periodic generator
    // that refused the canonical ring): current behaviour with the clip
    // and trim fixes, no canonical channel.
    let bw = explicit_band_w.unwrap_or_else(|| bands_default_band_w(&local_walls));
    plan_decoration_bands_with_canon(&local_walls, bw, &padded, None)
}

/// v6 D1: split the band-centerline walls at their interior PROPER
/// crossings, so every pass-through crossing becomes a map vertex.
///
/// The edge map only knows vertices where wall ENDPOINTS meet: straight
/// straps that cross MID-SEGMENT were never vertices, so the crossings
/// census (phase 2 of [`plan_decoration_bands`]) could not see them and
/// the flat regime rendered them as raw overdraw (the round-5 defect #2:
/// "when some of the straps intersect, their lines cross"). Splitting
/// every piece at its interior crossings turns each pass-through into a
/// degree-4 [`VKind::Joint`] vertex — the straight pieces' darts pair
/// antiparallel by construction — so the census, the per-component parity
/// and the break geometry see the crossing in BOTH regimes.
///
/// Proper crossings only (both parameters strictly interior, outside
/// [`CROSS_SPLIT_EPS`]): an endpoint landing on another piece's interior
/// is a T-CONTACT — the vertex treatment's territory (the phase-3 flush
/// trim), not a pass-through — and parallel/collinear overlaps carry no
/// crossing. Crossings outside `region` are skipped (the core census is
/// region-gated, and window-rim fragments would only add rim vertices).
///
/// Deterministic: the pair loop runs in wall index order; each piece's cut
/// list is sorted by parameter (stable sort, insertion order on ties); the
/// rebuild emits each piece's fragments in parameter order. Fragments that
/// quantize to one grid key are dropped by [`build_map_with`] itself.
fn split_walls_at_crossings(walls: &[Wall], region: BBox) -> Vec<Wall> {
    let n = walls.len();
    let mut boxes: Vec<(Vec2, Vec2)> = Vec::with_capacity(n);
    for w in walls {
        boxes.push((
            Vec2::new(w.a.x.min(w.b.x), w.a.y.min(w.b.y)),
            Vec2::new(w.a.x.max(w.b.x), w.a.y.max(w.b.y)),
        ));
    }
    let mut cuts: Vec<Vec<(f64, Vec2)>> = vec![Vec::new(); n];
    for i in 0..n {
        for j in i + 1..n {
            if boxes[i].1.x < boxes[j].0.x
                || boxes[j].1.x < boxes[i].0.x
                || boxes[i].1.y < boxes[j].0.y
                || boxes[j].1.y < boxes[i].0.y
            {
                continue; // bboxes disjoint: no crossing
            }
            let (p, d) = (walls[i].a, walls[i].b - walls[i].a);
            let (q, e) = (walls[j].a, walls[j].b - walls[j].a);
            let den = d.cross(e);
            if den.abs() < 1e-12 {
                continue; // parallel or collinear
            }
            let qp = q - p;
            let t = qp.cross(e) / den;
            let u = qp.cross(d) / den;
            if !(CROSS_SPLIT_EPS < t && t < 1.0 - CROSS_SPLIT_EPS)
                || !(CROSS_SPLIT_EPS < u && u < 1.0 - CROSS_SPLIT_EPS)
            {
                continue; // endpoint-on-interior (T-contact) or vertex hit
            }
            let x = p + d * t;
            if !region.contains_point(x) {
                continue; // outside the view core
            }
            cuts[i].push((t, x));
            cuts[j].push((u, x));
        }
    }
    let n_cuts: usize = cuts.iter().map(Vec::len).sum();
    let mut out: Vec<Wall> = Vec::with_capacity(n + n_cuts);
    for (i, w) in walls.iter().enumerate() {
        let mut cs = std::mem::take(&mut cuts[i]);
        cs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut prev = w.a;
        for &(_, x) in &cs {
            if x == prev {
                continue; // the same grid point arrived from two pairs
            }
            out.push(Wall { a: prev, b: x });
            prev = x;
        }
        out.push(Wall { a: prev, b: w.b });
    }
    out
}

/// Distance between two line angles on the circle mod π — always in
/// [0, π/2]. The [0, π) representative has a fold seam at 0/π (a direction
/// at −ε folds to ≈ π, its collinear twin at +ε to ≈ 0), so line-identity
/// comparisons must use this wrap-aware distance, never a raw difference.
fn line_angle_dist(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % std::f64::consts::PI;
    d.min(std::f64::consts::PI - d)
}

/// Round-7 weave fix — synthetic binary crossings at Joint vertices with
/// k≥3 strand passes. The bands census weaves only 2-strand X pass-throughs
/// (the `==2` rule); a Joint vertex crossed by k≥3 passes records k visits
/// and no crossing, so the never-weave Hankin cards (hankin-3-6-3-6's 450
/// quadruple points, the 3-3-4-3-4 / 4-6-12 / 3-12-12 triple points) render
/// FLAT. This helper splits each k≥3 joint into ⌊k/2⌋ canonical binary
/// crossings the existing census+break+parity machinery weaves.
///
/// **Pairing rule (canonical, deterministic):** the k visit travel directions
/// are sorted by polar angle (tie-break: strand index, then visit position),
/// then paired greedily in that canonical order — each pass takes the MOST
/// PERPENDICULAR available partner (round-8 max-|cross| preference; see
/// below) among the unpaired, non-self, non-tangential (`|cross| ≥ 1e-3`)
/// passes; a leftover stays unpaired (continuous). Strict consecutive
/// pairing (1,2),(3,4),… FAILS on the double-wall joints (e.g. 3-6-3-6's
/// `[0°,0°,120°,300°]`: consecutive pairs (0°,0°) and (120°,300°) are both
/// tangential → 230/900 crossable); the greedy skip-tangential rule weaves
/// all 900/900 (probe-verified, s=1.0). Self-pairs (two visits of the SAME
/// strand) are skipped, mirroring the census's `s1 == s2` rule. The pairing
/// is a pure function of the visit directions (sorted), independent of the
/// `at[v]` enumeration order.
///
/// **Round-8 max-perpendicular preference (user-approved):** the round-7
/// greedy bound each pass to the FIRST non-tangential candidate, which on
/// dense joints paired passes at near-tangential angles while far more
/// perpendicular partners sat unpaired — the §2(v) sub-optimal frames
/// (chosen crossing < max-available − 1°): motifs 178/200 (89%),
/// hankin-3-12-12 274/382 (72%), rosette 242/596 (41%), hex-motifs
/// 98/188 (52%); control 4-6-12 0/488 (already optimal everywhere). Round-8:
/// each pass now prefers the MAX-|cross| (most perpendicular) available
/// partner among the canonical candidates; canonical-earliest wins ties
/// (1e-9 tolerance absorbs float noise on genuinely equal angles), so the
/// total order — and the enumeration-order independence — is intact. Where
/// greedy was already optimal the preference is a no-op (4-6-12 unchanged);
/// where it was sub-optimal the pairing moves to the perpendicular extreme.
///
/// **Collinear dedupe:** pairs sharing BOTH geometric lines (the
/// double-wall joints pair the same X twice — 3-6-3-6's `[0°,0°,120°,300°]`
/// yields (0°,120°) and (0°,300°), the same line-pair because 300° ≡ 120°
/// mod 180°) collapse to ONE crossing — the keeper is the pair with the
/// greatest strand-index sum. Emitting both would draw two identical break
/// constructions and the second patch would stomp the first in another
/// class colour (probe §I, s=1.0: all 450 of 3-6-3-6's joints are this
/// shape; 900 pairs → 450 geometric crossings). The line-angle fold is
/// discontinuous at the 0/π seam (a direction at −ε folds to ≈ π, at +ε to
/// ≈ 0), so the comparison is SWAP-AWARE: a pair's members may sit in
/// opposite slots of two signatures describing the same X (measured on
/// hankin-3-6-3-6: 28 of 450 joints, swap-matched component deltas
/// ≤ 9e-16 rad — float noise, not distinct lines).
///
/// Returns crossing tuples `(v, s1, p1, s2, p2)` — the SAME shape the J2
/// census emits — so they flow through [`solve_component_parity`] and the
/// break emitter unchanged. The break POINT is displaced along the under
/// strand at emission time (see [`JOINT_BREAK_SHIFT`]); the pairing itself
/// is displacement-free.
fn joint_synthetic_crossings(
    m: &WallMap,
    strands: &[Strand],
    at: &[Vec<(usize, usize)>],
) -> Vec<(usize, usize, usize, usize, usize)> {
    joint_synthetic_crossings_n(m.pts.len(), strands, at)
}

/// [`joint_synthetic_crossings`] over an explicit vertex count — the
/// canonical torus census reuses the exact same pairing/dedupe law.
fn joint_synthetic_crossings_n(
    n_vertices: usize,
    strands: &[Strand],
    at: &[Vec<(usize, usize)>],
) -> Vec<(usize, usize, usize, usize, usize)> {
    let mut out = Vec::new();
    for v in 0..n_vertices {
        let visits = &at[v];
        if visits.len() < 3 {
            continue;
        }
        // Travel dir of one visit (strand, pos) at v — exact (vtx, pos)
        // lookup (a strand can pass through v more than once).
        let dir_of = |s: usize, p: usize| -> Vec2 {
            strands[s]
                .visits
                .iter()
                .find(|vi| vi.vtx == v && vi.pos == p)
                .map(|vi| vi.dir)
                .unwrap_or(Vec2::new(1.0, 0.0))
        };
        // Canonical angular order: polar angle of the travel dir, tie-break
        // (strand, pos) — total, independent of the at[v] enumeration order.
        let mut ord: Vec<(f64, usize, usize)> = visits
            .iter()
            .map(|&(s, p)| {
                let dir = dir_of(s, p);
                (fa(dir.y, dir.x), s, p)
            })
            .collect();
        ord.sort_by(|a, b| {
            a.0.partial_cmp(&b.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.1.cmp(&b.1))
                .then(a.2.cmp(&b.2))
        });
        // Greedy skip-tangential pairing.
        let mut taken = vec![false; ord.len()];
        // Each pair carries its UNORDERED line-pair signature (the two line
        // angles in [0, π), min-first) for the collinear dedupe below.
        let line_of = |t: Vec2| -> f64 {
            let a = fa(t.y, t.x);
            if a >= std::f64::consts::PI {
                a - std::f64::consts::PI
            } else {
                a
            }
        };
        let mut pairs: Vec<((f64, f64), (usize, usize, usize, usize, usize))> =
            Vec::new();
        for i in 0..ord.len() {
            if taken[i] {
                continue;
            }
            let (s1, p1) = (ord[i].1, ord[i].2);
            let t1 = dir_of(s1, p1);
            // Round-8 max-perpendicular preference: among the unpaired,
            // non-self, non-tangential candidates take the MAX-|cross|
            // partner, not the canonical-first one (see the fn doc). Ties
            // keep the canonical-earliest j (1e-9 tolerance: float noise on
            // genuinely equal angles must not flip a choice); the scan
            // order is the canonical angular order, so the result is a pure
            // function of the visit directions.
            let mut found: Option<(usize, f64)> = None;
            for j in (i + 1)..ord.len() {
                if taken[j] || ord[j].1 == s1 {
                    continue; // already paired, or a self-pair (same strand)
                }
                let t2 = dir_of(ord[j].1, ord[j].2);
                let c = t1.cross(t2).abs();
                if c < 1e-3 {
                    continue; // tangential: skip
                }
                match found {
                    None => found = Some((j, c)),
                    Some((_, bc)) if c > bc + 1e-9 => found = Some((j, c)),
                    _ => {}
                }
            }
            if let Some((j, _)) = found {
                taken[i] = true;
                taken[j] = true;
                let t2 = dir_of(ord[j].1, ord[j].2);
                let (l1, l2) = (line_of(t1), line_of(t2));
                let sig = if l1 <= l2 { (l1, l2) } else { (l2, l1) };
                pairs.push((sig, (v, s1, p1, ord[j].1, ord[j].2)));
            }
        }
        // Round-7 weave fix — collinear double-wall dedupe. The greedy pairs
        // at a double-wall joint (3-6-3-6's degree-8 quadruple points:
        // `[0°,0°,120°,300°]`) can describe the SAME geometric X twice: the
        // pairs (0°,120°) and (0°,300°) share both lines (300° ≡ 120° mod
        // 180°). Two such crossings emit geometrically IDENTICAL break
        // constructions — collinear under-strands displace to ONE point and
        // the over-window `|n·p| ≤ hi` is sign-invariant — and the second
        // patch stomps the first wherever the two pairs' over classes differ.
        // Keep ONE crossing per distinct unordered line-pair at the vertex:
        // the keeper is the pair with the greatest strand-index sum (ties:
        // the lexicographically greatest tuple) — a total order, independent
        // of the enumeration. Line identity tolerance 1e-6 rad: float noise
        // on collinear wall directions is ~1e-16, while distinct lines at
        // these joints sit ≥ 30° apart.
        pairs.sort_by(|a, b| {
            let (sa, sb) = (a.1 .1 + a.1 .3, b.1 .1 + b.1 .3);
            sb.cmp(&sa)
                .then(b.1 .1.cmp(&a.1 .1))
                .then(b.1 .2.cmp(&a.1 .2))
                .then(b.1 .3.cmp(&a.1 .3))
                .then(b.1 .4.cmp(&a.1 .4))
        });
        let mut kept: Vec<(f64, f64)> = Vec::new();
        for (sig, cross) in &pairs {
            // SWAP-AWARE line identity: the [0, π) fold is discontinuous at
            // the 0/π seam (a direction at −ε folds to ≈ π, its collinear
            // twin at +ε to ≈ 0), so two pairs describing the SAME X can
            // carry their members in opposite slots — measured on
            // hankin-3-6-3-6, 28 of 450 joints (e.g. sigs (0°, 60°) vs
            // (60°, ~180°); swap-matched deltas ≤ 9e-16 rad). Both slot
            // orders are tried; the 1e-6 tolerance stays — matched
            // components are float-noise apart, and two genuinely distinct
            // lines at a joint sit ≥ 1e-3 rad apart (the pairing rule's own
            // tangential scale).
            let dup = kept.iter().any(|&k| {
                (line_angle_dist(sig.0, k.0) < 1e-6 && line_angle_dist(sig.1, k.1) < 1e-6)
                    || (line_angle_dist(sig.0, k.1) < 1e-6
                        && line_angle_dist(sig.1, k.0) < 1e-6)
            });
            if !dup {
                kept.push(*sig);
                out.push(*cross);
            }
        }
    }
    out
}

// ── The strand-class law (round-7 defect 5): direction arms ───────────
//
// The class law the bands palette reads. The rank law it replaces (both
// the local union-find form and the torus census form) derived a
// strand's class from the crossing census — which component it interlocked
// with, ranked by first appearance. The census is a function of the
// view's CLIPPED wall map: panning re-clipped the walls, re-connected
// strands, and re-ranked every component, so band colours flipped
// mid-pan (measured: 72–100% rim flip rates, the round-7 research
// report `.scratch/round7-colors/REPORT.md` §2.2).
//
// The shipped law reads only each strand's OWN untrimmed centreline:
// its dominant travel direction (mod π) binned on a FIXED absolute
// angle grid — no census, no crossings, no neighbours, nothing the
// window can perturb. Arm = bin mod 3 feeds the unchanged palette law
// ([`crate::svg::band_paint_rgb`]: 0 ochre, 1 lapis, ≥2 bone).
//
// Grid choice (probe-measured, `.scratch/round7-colors-fix/fams/`):
// bin boundaries sit at ODD multiples of 11.25° (bin width 22.5°).
// Every wall-family angle of the strap cards' full-period censuses
// (rosette: multiples of 22.5°; 4612: multiples of 30°; khatam:
// multiples of 22.5°) lands ≥3.75° from any boundary — orders of
// magnitude beyond the float noise of a collinear family (~1e-4°) —
// so a strap's arm is a property of its direction alone, identical in
// every window, under every pan, trim and cut.
//
// TWO SURFACES, ONE LAW. Periodic cards ride the canonical torus
// census ([`torus_classes`]): the law reads each torus strand's
// UNTRIMMED plane-lift centreline ([`CStrand::lifts`], the walk's own
// accumulated displacements — the canonical ring is view-independent,
// so the class is too), and the local render inherits it through
// [`map_local_classes_canon`]'s edge votes. Non-periodic cards (and
// periodic cards whose census refused) ride the LOCAL surface
// ([`strand_classes`]): the same law over the clipped, split strands'
// centrelines — cut-tolerant because a direction is read off the
// strand's LONGEST straight run, so a rim stub's arm is its
// continuation's arm. The rank law's crossing unions are gone from
// BOTH surfaces; the crossing network still drives parity, breaks and
// the woven/flush census unchanged ([`solve_component_parity`],
// [`torus_parity_consistent`] take no class input).
//
// Split pieces (bandsplit stage 2) each read their OWN centreline: a
// straight strap's pieces stay collinear (same arm, no seam), while a
// bent strap's pieces legitimately differ at the bend — the direction
// reading IS the variety the research measured. The rank law's
// [`SplitSet::groups`] pre-union is retired with it.
const CLASS_BIN_W: f64 = std::f64::consts::PI / 8.0; // 22.5° bins
const CLASS_BIN_OFF: f64 = std::f64::consts::PI / 16.0; // boundaries at odd multiples of 11.25°
const CLASS_N_BINS: usize = 8;

/// Run-grouping tolerance (radians, physical): consecutive centreline
/// edges whose directions (mod π) differ from the run's anchor by at
/// most this belong to the same straight run — the dominant-direction
/// rule for bent strands. The strap cards' families are ≥15° apart, so
/// any tolerance well under that gives identical grouping; 2° keeps the
/// run's own jitter (offset-curve wobble ~1e-3°) comfortably inside.
const CLASS_RUN_TOL: f64 = 2.0 * std::f64::consts::PI / 180.0;

/// Minority floor: the dominant run must carry at least this fraction
/// of the strand's total centreline length; below it no direction
/// dominates (a near-isotropic strand) and the class is 0.
const CLASS_MIXED_FRAC: f64 = 0.25;

/// Length-tie tolerance (fraction of the strand's total centreline
/// length). Equal-length runs are the norm on symmetric cards (a
/// parallelogram loop's four sides, a star point's spikes), and the
/// same physical length computed through two windows' tile arithmetic
/// differs by ~1e-16 relative — strict float comparison then decides
/// the winner by NOISE, window-dependently. Runs within this tolerance
/// of the maximal length count as tied; the tie resolves GEOMETRICALLY
/// (smallest physical angle), never by walk order. Distinct physical
/// run lengths on these cards differ by orders of magnitude more than
/// the tolerance (pattern scales ~1 vs noise ~1e-16); 1e-9 sits
/// comfortably between.
const CLASS_TIE_EPS: f64 = 1e-9;

/// Wrap tolerance (radians) for the tie-break angle canonicalisation.
/// The 0°/180° family straddles the mod-π cut: a run traversed as −x
/// reports an anchor ~π−1e-16 where its twin reports ~+1e-16, and
/// `rem_euclid(π)` keeps π−ε at π−ε — the geometric tie-break would
/// then flip on noise (measured: rosette pieces 6/13 under the y-slide
/// with the raw angle). Angles within this of π map to 0 first. Real
/// families sit ≥15° (0.26 rad) from the cut; 1e-6 rad keeps the
/// smoothing far below any real family separation and far above the
/// ~1e-15 anchor noise.
const CLASS_WRAP_EPS: f64 = 1e-6;

/// The arm of a physical direction θ (radians, any range) on the fixed
/// bin grid: reduce mod π (band directions are unoriented), floor onto
/// the bin grid, arm = bin mod 3.
fn class_bin_arm(theta: f64) -> u8 {
    let theta = theta.rem_euclid(std::f64::consts::PI);
    // theta ∈ [0, π) ⇒ (theta + off)/w ∈ [0.5, 8.5): the cast is safe.
    let bin = ((theta + CLASS_BIN_OFF) / CLASS_BIN_W).floor() as usize % CLASS_N_BINS;
    (bin % 3) as u8
}

/// Circular distance between two physical directions (radians, any
/// range), mod π: the smallest angle between them as UNORIENTED lines.
fn phys_dir_dist(a: f64, b: f64) -> f64 {
    let mut d = (a - b).abs() % std::f64::consts::PI;
    if d > 0.5 * std::f64::consts::PI {
        d = std::f64::consts::PI - d;
    }
    d
}

/// One centreline edge's length-weighted double-angle contribution:
/// |e|·(cos 2θ, sin 2θ) = ((dx²−dy²), 2dx·dy)/|e|, plus the edge's
/// physical direction atan2(dy, dx). The double angle makes every
/// contribution invariant to edge reversal — directions are mod π.
/// None for a degenerate (zero-length) edge.
fn edge_dir2(dx: f64, dy: f64) -> Option<(f64, f64, f64, f64)> {
    let len = (dx * dx + dy * dy).sqrt();
    if !(len > 0.0) {
        return None;
    }
    Some(((dx * dx - dy * dy) / len, 2.0 * dx * dy / len, len, dy.atan2(dx)))
}

/// The dominant travel direction of one strand centreline: the
/// length-weighted double-angle resultant of the strand's LONGEST
/// straight run ([`CLASS_RUN_TOL`]-grouped, mod-π circular; a closed
/// strand's head and tail runs merge when compatible). Length ties
/// (within [`CLASS_TIE_EPS`]) resolve GEOMETRICALLY — smallest physical
/// angle — so the result never depends on the walk's start vertex or
/// direction (both window-dependent).
///
/// `net_disp` is the closed strand's seam displacement (a torus
/// strand's lattice net displacement; [`Vec2::ZERO`] for planar loops
/// and open strands, whose last edge simply ends).
///
/// Returns (double-angle resultant, dominant run length, total
/// centreline length). Straight strands: the run is the whole strand,
/// so trimming/cutting shortens the run but never turns it — the
/// cut-tolerance the old rank law lacked. Bent strands: the longest
/// run names the arm.
fn strand_dominant_run(pts: &[Vec2], closed: bool, net_disp: Vec2) -> ((f64, f64), f64, f64) {
    if pts.len() < 2 {
        return ((0.0, 0.0), 0.0, 0.0);
    }
    let (runs, total) = centreline_runs(pts, closed, net_disp);
    if runs.is_empty() {
        return ((0.0, 0.0), 0.0, 0.0);
    }
    // Longest run; ties within CLASS_TIE_EPS·total resolve GEOMETRICALLY
    // — the tied run with the smallest canonical physical angle. The walk
    // start (and direction) is window-dependent — the tile enumeration
    // moves it — so an order-based tiebreak flips classes on float noise
    // among equal-length runs (measured: khatam parallelogram loops,
    // rosette three-way run ties). The run SET is window-invariant
    // (grouping tolerance ≫ noise; the closed-strand seam merge only
    // rotates the run cycle), so the smallest-angle choice is too — with
    // the comparison key the run's REVERSAL-INVARIANT resultant direction
    // (not the first edge's anchor, which flips with walk direction),
    // canonicalised across the mod-π cut by CLASS_WRAP_EPS.
    let lmax = runs.iter().map(|r| r.3).fold(f64::NEG_INFINITY, f64::max);
    let mut best = 0usize;
    let mut best_ang = f64::MAX;
    for (j, r) in runs.iter().enumerate() {
        if r.3 >= lmax - CLASS_TIE_EPS * total {
            let a = canon_tie_angle(r.1, r.2);
            if a < best_ang {
                best_ang = a;
                best = j;
            }
        }
    }
    // best is always set: lmax is attained by some run.
    ((runs[best].1, runs[best].2), runs[best].3, total)
}

/// Canonical tie-break angle of a run direction: the physical angle of
/// the run's double-angle resultant (reversal-invariant), mod π, with
/// the mod-π cut smoothed by [`CLASS_WRAP_EPS`].
fn canon_tie_angle(sx: f64, sy: f64) -> f64 {
    let a = (sy.atan2(sx) * 0.5).rem_euclid(std::f64::consts::PI);
    if a > std::f64::consts::PI - CLASS_WRAP_EPS {
        a - std::f64::consts::PI
    } else {
        a
    }
}

/// The centreline's run table: (anchor physical angle, resultant sx,
/// resultant sy, run length, start edge index) + total length. Edges
/// group into maximal runs of consecutive edges whose directions (mod π)
/// stay within [`CLASS_RUN_TOL`] of the run's FIRST edge (anchor-relative
/// — drift never accumulates); a closed strand's head and tail runs merge
/// when compatible (the walk start may sit mid-straight-section). The
/// closed strand's seam edge runs from the last point to the first PLUS
/// `net_disp` (a torus strand's one-period strip closes across its
/// lattice net displacement; [`Vec2::ZERO`] for planar loops).
fn centreline_runs(
    pts: &[Vec2],
    closed: bool,
    net_disp: Vec2,
) -> (Vec<(f64, f64, f64, f64, usize)>, f64) {
    let n = pts.len();
    let n_edges = if closed { n } else { n - 1 };
    let mut edges: Vec<(f64, f64, f64, f64)> = Vec::with_capacity(n_edges);
    for i in 0..n_edges {
        let p = pts[i];
        let q = if i + 1 == n {
            pts[0] + net_disp
        } else {
            pts[i + 1]
        };
        if let Some(e) = edge_dir2(q.x - p.x, q.y - p.y) {
            edges.push(e);
        }
    }
    if edges.is_empty() {
        return (Vec::new(), 0.0);
    }
    // Runs: (anchor physical angle, sx, sy, run length, start index).
    let mut runs: Vec<(f64, f64, f64, f64, usize)> = Vec::new();
    let mut k = 0;
    while k < edges.len() {
        let (sx0, sy0, len0, a0) = edges[k];
        let (mut sx, mut sy, mut rl) = (sx0, sy0, len0);
        let mut k2 = k + 1;
        while k2 < edges.len() && phys_dir_dist(edges[k2].3, a0) <= CLASS_RUN_TOL {
            let (ex, ey, el, _) = edges[k2];
            sx += ex;
            sy += ey;
            rl += el;
            k2 += 1;
        }
        runs.push((a0, sx, sy, rl, k));
        k = k2;
    }
    // Cyclic merge of the head and tail runs when compatible (closed
    // strands wrap: one straight ring edge may straddle the walk start).
    if closed && runs.len() >= 2 {
        let last = runs.len() - 1;
        if phys_dir_dist(runs[last].0, runs[0].0) <= CLASS_RUN_TOL {
            let (_, sx, sy, rl, _) = runs.remove(0);
            let r = &mut runs[last - 1];
            r.1 += sx;
            r.2 += sy;
            r.3 += rl;
        }
    }
    let total: f64 = runs.iter().map(|r| r.3).sum();
    (runs, total)
}

/// The shared class kernel (BOTH surfaces): one strand centreline → its
/// palette arm via [`strand_dominant_run`] + [`class_bin_arm`].
/// Degenerate centreline, or no direction dominating the strand
/// (mixed): class 0 — the palette's first arm. The floor carries the
/// tie tolerance too: a dominant run that sits EXACTLY on the fraction
/// (a 4-side parallelogram loop — each side 25%) must not flip to class
/// 0 on 1e-16 noise.
fn class_from_centreline(pts: &[Vec2], closed: bool, net_disp: Vec2) -> u8 {
    let (dir2, run_len, total) = strand_dominant_run(pts, closed, net_disp);
    if !(run_len > 0.0)
        || run_len + CLASS_TIE_EPS * total < CLASS_MIXED_FRAC * total
    {
        return 0;
    }
    // dir2 = |run|·(cos 2θ, sin 2θ) ⇒ θ = atan2(sy, sx)/2.
    class_bin_arm(dir2.1.atan2(dir2.0) * 0.5)
}

/// Strand classes for the bands palette (D3; round-7 defect 5 law) —
/// the LOCAL/FALLBACK surface of the shared direction-arm law: each
/// strand's class is the arm of its dominant travel direction on the
/// fixed absolute angle grid ([`class_from_centreline`]), read off the
/// strand's own CLIPPED, split centreline over the view's wall map.
/// Pattern-global and cut-tolerant: the class is a function of the
/// strand's own geometry, so panning the view, trimming ends, or
/// cutting at the window edge never flips it (the rim-stub case: a
/// stub's direction IS its continuation's direction). Periodic cards
/// ride the canonical torus surface ([`torus_classes`]) instead — same
/// law, view-independent centreline; this path serves non-periodic
/// cards and periodic cards whose census refused. Deterministic: pure
/// geometry over the walk's own points, no census, no RNG, no window
/// input.
fn strand_classes(m: &WallMap, strands: &[Strand]) -> Vec<u8> {
    strands
        .iter()
        .map(|s| {
            let pts: Vec<Vec2> = s.pts.iter().map(|&v| m.pts[v]).collect();
            class_from_centreline(&pts, s.closed, Vec2::ZERO)
        })
        .collect()
}

/// Signed shoelace area (2·area) of a quad given as four corners in
/// order; positive = counter-clockwise in the standard math orientation.
fn quad_signed_area2(q: &[Vec2; 4]) -> f64 {
    let mut a = 0.0;
    for i in 0..4 {
        let p = q[i];
        let r = q[(i + 1) % 4];
        a += p.x * r.y - r.x * p.y;
    }
    a
}

/// Gate tooling for the bands vertex-splitting job (bandsplit, 2026-12-17):
/// the IDEAL band union of the bands substrate, emitted as per-segment rung
/// quads in canonical CCW orientation.
///
/// The pipeline is [`plan_decoration_bands`]'s phase 1, minus the trim and
/// plan assembly: [`split_walls_at_crossings`] → [`build_map_with`]
/// (`OddMode::Pair`) → [`walk_strands`] → [`offset_pts_at`]
/// (`JoinLaw::Classic`), then one quad per consecutive offset-point pair —
/// the rung `(l[i], l[j], r[j], r[i])`, `j = i+1` (wrapping at `j = 0` for
/// closed strands). [`offset_pts_at`] pushes BOTH sides at every centerline
/// vertex, so the left/right rings stay index-aligned and the rung pairing
/// is exact — including at a self-contact vertex visited twice by one
/// strand (each visit carries its own rungs).
///
/// The union of these quads IS the physical strap region: each quad is the
/// band segment between two consecutive centerline vertices, mitre corners
/// included (a rung chord is exactly the ring-polyline edge the renderer
/// draws). With no evenodd/nonzero subtleties: every quad is emitted
/// counter-clockwise, so a nonzero fill of the whole set rasterizes the
/// UNION exactly (overlaps wind ±2, singles ±1, nothing ever cancels).
/// Self-overlapping rings (the vertex-splitting defect class) keep full
/// quad coverage where the evenodd fill carves lenses — the gate's whole
/// point. Unlike a winding-based reading, the union stays LOCAL: a
/// multi-winding closed strand contributes its swept strap, never the
/// winding interior between its windings.
///
/// Pre-trim caveat (accepted, measured): the phase-3 trim hides a trimmed
/// foot strictly inside a host band, so the ideal over-claims exactly the
/// trimmed foot strips; those pixels render band-colored there (the host
/// fill covers them), so the gate's coverage check sees no violation. If a
/// future trim ever leaves a foot exposed, the gate will flag it — which is
/// the honest verdict, not a probe artefact.
///
/// STAGE-2 COUPLING: the emitter re-runs the strand pipeline, so any change
/// to it MUST be factored into a shared helper that both
/// [`plan_decoration_bands`] and this emitter call — the two may never
/// diverge. The vertex splitting IS that shared helper
/// ([`split_repeated_vertices`]): both call sites run it between the walk
/// and the offset, so the ideal's rung union and the render's rings stay in
/// lockstep at split vertices (a straight Joint pass-through offsets to the
/// same normal within the pairing tolerance, so the piece feet coincide with
/// the parent's mitre there).
///
/// Deterministic and side-effect-free; it changes no render byte. Quads
/// whose bounding box lies wholly outside `region` are dropped (the view
/// clips them anyway) to bound the emitter's output on dense cards.
pub fn bands_ideal_quads(walls: &[Wall], band_w: f64, region: &BBox) -> Vec<[Vec2; 4]> {
    // STAGE-2 COUPLING (round-7 stray root fix): clip walls exactly as
    // [`plan_decoration_bands`] does, so ideal and render never diverge.
    let walls = clip_walls_to_region(walls, region);
    let split = split_walls_at_crossings(&walls, *region);
    let m = build_map_with(&split, OddMode::Pair);
    if m.pts.is_empty() {
        return Vec::new();
    }
    let (walked, _at) = walk_strands(&m);
    // STAGE-2 COUPLING: the vertex splitter is the SAME helper
    // [`plan_decoration_bands`] runs — ideal and render may never diverge.
    let split = split_repeated_vertices(&m, &walked);
    let d = band_w / 2.0;
    let mut quads: Vec<[Vec2; 4]> = Vec::new();
    for s in &split.strands {
        let (l, r) = offset_pts_at(&m, s, d, JoinLaw::Classic);
        let n = l.len();
        if n < 2 || r.len() != n {
            continue; // degenerate strand (the offset law guarantees alignment otherwise)
        }
        let last = if s.closed { n } else { n - 1 };
        for i in 0..last {
            let j = (i + 1) % n;
            let mut q: [Vec2; 4] = [l[i], l[j], r[j], r[i]];
            if !q.iter()
                .flat_map(|p| [p.x, p.y])
                .all(|v| v.is_finite())
            {
                continue; // the renderers' own non-finite guard
            }
            if quad_signed_area2(&q) < 0.0 {
                q = [q[0], q[3], q[2], q[1]]; // canonical CCW
            }
            // View clip: drop quads wholly outside the region.
            let (mut lo_x, mut lo_y) = (f64::INFINITY, f64::INFINITY);
            let (mut hi_x, mut hi_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
            for p in &q {
                lo_x = lo_x.min(p.x);
                lo_y = lo_y.min(p.y);
                hi_x = hi_x.max(p.x);
                hi_y = hi_y.max(p.y);
            }
            if hi_x < region.min.x
                || lo_x > region.max.x
                || hi_y < region.min.y
                || lo_y > region.max.y
            {
                continue;
            }
            quads.push(q);
        }
    }
    quads
}

/// The strapwork-bands plan (strapwork bands v2, vertex treatment v5):
/// thick ribbons along the wall-map strands — NOT the face mosaic of
/// the Fill style. The plan paints no faces, so the base tiling stays
/// visible between the bands (the GUI canvas keeps its base layer; the
/// SVG export's paper shows through), and the side lines + band fills +
/// interlace breaks are the same fused-wall-map plumbing the strict
/// styles use.
///
/// # The wall split (v6 D1 — crossings censused in BOTH regimes)
///
/// Before the map is built, [`split_walls_at_crossings`] cuts every wall
/// at its interior PROPER crossings (both parameters strictly interior):
/// a straight strap that crosses another MID-SEGMENT was never a map
/// vertex, so the census could not see it and the flat regime rendered
/// the crossing as raw stroke overdraw (round-5 defect #2). After the
/// split every pass-through is a degree-4 [`VKind::Joint`] vertex — the
/// census, the per-component parity and the break machinery weave it in
/// BOTH regimes. T-contacts (an endpoint landing on another piece's
/// interior) and parallel/collinear overlaps are not pass-throughs:
/// they stay the vertex treatment's territory. The split rides the bands
/// path ONLY — [`bands_spine_segments`] and the strict decoration paths
/// keep the raw edge walls untouched.
///
/// # The two regimes (v6 law — the weave census, never a gate refusal)
///
/// * **Full interlace** ([`BandsMode::Interlace`]): the map WEAVES — at
///   least one X pass-through generated an over/under break. Every
///   2-strand crossing (a [`VKind::Joint`] vertex crossed by exactly two
///   distinct passes) carries a break where the geometry allows
///   ([`break_at`]: transversal, well-conditioned). The over/under comes
///   from the alternation parity ([`parity_seeds`] law: x[s1] ^ x[s2] =
///   ((p1 ^ p2) & 1) == 0, over at position i is x[s] ^ (i & 1)) solved
///   per crossing COMPONENT — a contradictory component takes the
///   deterministic polar-angle fallback instead of refusing the whole
///   weave (the greater polar angle over, exact ties to the lower strand
///   index — the odd-pairing tie-break's normalisation;
///   [`DecorationPlan::bands_fallback`] counts the generated breaks, the
///   verdict rides the rider).
/// * **Flat bands** ([`BandsMode::Flat`]): the map carries NO woven
///   crossings — every crossing tangential or the map crossing-free
///   (the common edge-graph case: T-junctions and odd junctions are the
///   vertex treatment's territory, not crossings). The bands still
///   render: side lines + band fills per strand (the Outline plumbing)
///   with NO breaks. A censused pass-through whose break geometry
///   [`break_at`] refuses (tangential strip, degenerate patch) keeps its
///   census count and rides the verdict as the continuous rider
///   ([`DecorationPlan::bands_crossings`] minus the breaks) — "· N
///   crossings drawn continuous (no break geometry)" — so the flat
///   verdict never again claims "no crossings" while crossings exist.
///
/// # The vertex treatment (v5 D1 — zero orphan stroke tips)
///
/// The junctions that are NOT crossings get the three-way treatment:
///
/// * **X pass-throughs** (2-strand crossings): interlace breaks — above.
/// * **T-ends** (open strand ends strictly inside a foreign band fill):
///   the stub's side polylines are TRIMMED FLUSH under the host — each
///   side truncated at the first UNION-EXIT crossing walking inward from
///   the foot (the first host-border crossing whose point is outside the
///   whole host union — overlapping hosts can put a single host's border
///   inside a neighbour, so the walk continues past those), the band ring
///   rebuilt across the cut; the host band stays unbroken and nothing
///   protrudes. The trim runs to a FIXPOINT against the rebuilt geometry:
///   a cut clean against one pass's host union can land inside a REBUILT
///   foreign fill, so passes repeat until no open endpoint lies strictly
///   inside a foreign fill (bounded; a stall deletes the offending
///   strand). A side whose polyline never exits the host union (the
///   strand is swallowed whole by it), or a cut pair that crosses over
///   (the start cut past the far cut), DELETES the strand — the renderers
///   skip deleted geometry. [`DecorationPlan::bands_flush`] counts the
///   flush-joined ends.
/// * **Corners / dangling ends**: corners stay mitred (the offset law
///   joins them — a turn is a join, never a break); ends no host covers
///   keep the square butt cap ([`DecorationPlan::bands_caps`]) — the
///   M393 "documented square cap" vocabulary.
///
/// An end whose two feet straddle the treatment asymmetrically (one foot
/// trimmed flush, one dangling) counts as a FLUSH join — the host governs
/// the end; the surviving foot never lies strictly inside a foreign fill.
///
/// # Odd-junction treatment (bands v3, W2)
///
/// Odd-degree vertices are no longer [`VKind::Bad`] dead ends on the
/// bands map: the most-nearly-opposite darts pair (the rule documented
/// on [`build_map_with`] — minimum straight-through deviation, ties to
/// the greater polar angle, then canonical adjacency order), the vertex
/// becomes [`VKind::OddPair`], and strands flow through the pairs. One
/// leftover dart per odd vertex stays unpaired — a TRUE dangling end,
/// butt-capped (a stub strand flowing from the other end). So a 3-valent
/// vertex yields one flowing pair + one cap, a 5-valent one two pairs +
/// one cap, and the caps collapse from O(wall-map edges) to O(true
/// dangling ends). OddPair vertices are not Joints: they record no
/// visits, carry no parity constraint and no break — breaks stay at the
/// 4-valent crossings. The leftover darts' ends are exactly the v5
/// vertex treatment's territory: a leftover end under a host band trims
/// flush, a leftover end no host covers caps.
///
/// # Byte identity
///
/// The strict [`plan_decoration`] / [`plan_decoration_general`] paths
/// are untouched (they keep [`build_map`] — [`OddMode::Strict`], odd
/// degree ≥ 3 → [`VKind::Bad`] as before): every strict plan carries
/// `bands: None`, empty class lists and zero bands counts, so the
/// renderers' strict outputs are byte-identical by construction.
///
/// `region` IS consulted (v6 D1): [`split_walls_at_crossings`] clips the
/// split to the view core — window-rim fragments would only add rim
/// vertices — but the regime itself is still derived from the weave
/// census, never gated on the view.
pub fn plan_decoration_bands(
    walls: &[Wall],
    band_w: f64,
    region: &BBox,
) -> Result<DecorationPlan, DecorationError> {
    plan_decoration_bands_with_canon(walls, band_w, region, None)
}

/// The canonical hybrid entry's local-geometry core: identical to
/// [`plan_decoration_bands`] when `canon` is `None` (strict byte-identity
/// by construction). With a canonical census the local clipped geometry
/// is still built here (ribbons, breaks, trim fixpoint, trim patches),
/// but the strand classes come from the canonical torus strands (mapped
/// per local strand) and the returned plan's verdict/counts/regime carry
/// the canonical census ([`DecorationPlan::bands_canonical`]).
fn plan_decoration_bands_with_canon(
    walls: &[Wall],
    band_w: f64,
    region: &BBox,
    canon: Option<&CanonCensus>,
) -> Result<DecorationPlan, DecorationError> {
    if !band_w.is_finite() || band_w <= 0.0 {
        return Err(DecorationError {
            style: "strapwork-bands",
            reason: format!("band width must be a positive finite number, got {band_w}"),
            medallion: None,
        });
    }
    let line_w = LINE_FRAC * band_w;
    let mut plan = DecorationPlan {
        band_w,
        line_w,
        ..Default::default()
    };
    // Round-7 stray root fix: clip the walls to the plan region first so
    // no strand foot / trim slab can reach far off-canvas. The crossing
    // split then rides the clipped map (still region-gated).
    let walls = clip_walls_to_region(walls, region);
    // v6 D1: the census rides the SPLIT map — interior proper crossings of
    // the edge map become Joint vertices, so both regimes weave them.
    let split = split_walls_at_crossings(&walls, *region);
    let m = build_map_with(&split, OddMode::Pair);
    if m.pts.is_empty() {
        // The strict paths' empty-map contract: no strands, no verdict —
        // except a canonical plan still carries its pattern verdict.
        if let Some(c) = canon {
            apply_canonical_verdict(&mut plan, c);
        }
        return Ok(plan);
    }
    let (walked, _at0) = walk_strands(&m);
    // Bandsplit stage 2: cut every strand at EVERY occurrence of EVERY
    // repeated vertex — the self-contact lenses are evenodd artefacts of
    // one ring through a vertex twice. The pieces' rings are simple where
    // the parent's carved a hole; the synthesised cut-end visits keep the
    // census weaving the contact; each piece reads its OWN centreline
    // under the direction-arm class law ([`SplitSet::groups`]' rank-law
    // pre-union is retired with the law). Zero-repeat cards: identity
    // (byte-identical).
    let split = split_repeated_vertices(&m, &walked);
    let mut strands = split.strands;
    let at = split.at;
    // Window-edge cap honesty: stub-terminated arcs stop capping the
    // break law (see [`mark_clip_stub_caps`]).
    mark_clip_stub_caps(&mut strands, &m, region);
    let d = band_w / 2.0;
    let lh = line_w / 2.0;
    // Round-7 weave fix: synthetic binary crossings at the k≥3 Joint
    // vertices (the never-weave Hankin cards). Computed once, so the
    // census and the break emitter agree on the same pairs.
    let synthetic = joint_synthetic_crossings(&m, &strands, &at);
    let classes = match canon {
        Some(c) => map_local_classes_canon(&m, &strands, c),
        None => strand_classes(&m, &strands),
    };
    // TEMPORARY bandv7 instrumentation (removed before commit)
    if std::env::var_os("BANDV7_TRACE").is_some() {
        eprintln!("[b7] strands={}", strands.len());
        for (si, s) in strands.iter().enumerate() {
            let p0 = m.pts[s.pts[0]];
            let p1 = m.pts[*s.pts.last().unwrap()];
            eprintln!(
                "[b7] strand {si}: closed={} nv={} p0=({:.4},{:.4}) pN=({:.4},{:.4})",
                s.closed,
                s.pts.len(),
                p0.x,
                p0.y,
                p1.x,
                p1.y
            );
        }
    }

    // Phase 1 — the ribbon plumbing: two side lines + one band fill per
    // strand. Join law: [`JoinLaw::Classic`] — the mitre/clamp law the
    // strict decoration paths pin. [`JoinLaw::CollisionBevel`] is
    // threaded through [`offset_pts_at`] but deliberately NOT wired
    // here: the bandsimple census (2026-12-17, all 294 cards) measured
    // it firing on ZERO edges of the non-simple defect cards (their
    // ring crossings are topological — strand orbits pass through
    // self-coincident centerline vertices where every join is a Noop,
    // so no mitre exists to bevel) while wiring it registry-wide
    // REGRESSES 67 cards (proper crossings 38 526 → 142 152, nine
    // perfectly-simple cards broken by bevel foot-foldback). Wiring it
    // is the one-word change at this call site; the evidence lives in
    // the job's REPORT.
    let mut sides: Vec<(Vec<Vec2>, bool)> = Vec::with_capacity(2 * strands.len());
    let mut fills: Vec<(Vec<Vec2>, Option<Vec<Vec2>>)> = Vec::with_capacity(strands.len());
    for s in &strands {
        let (l, r) = offset_pts_at(&m, s, d, JoinLaw::Classic);
        sides.push((l.clone(), s.closed));
        sides.push((r.clone(), s.closed));
        if s.closed {
            let (outer, hole) = if poly_area(&l) >= poly_area(&r) {
                (l, Some(r))
            } else {
                (r, Some(l))
            };
            fills.push((outer, hole));
        } else {
            // Open strand: the ring closes across the two feet — the
            // square-cap vocabulary; phase 3 may cut the ends flush
            // under a host band.
            let mut ring = l;
            ring.extend(r.into_iter().rev());
            fills.push((ring, None));
        }
    }
    // Round-9 Bad-junction wedge joins: at a pure Bad multi-wall junction
    // (all incident darts unpaired) clip every incident band to its
    // angular wedge between neighbouring wall bisectors, so the junction
    // is an angular partition (zero overlap, zero gap) instead of
    // butt-capped strips that bleed and get mutilated by the trim pass.
    for (si, s) in strands.iter().enumerate() {
        if s.closed || s.pts.len() < 2 {
            continue;
        }
        let (mut l, mut r) = (sides[2 * si].0.clone(), sides[2 * si + 1].0.clone());
        let start_clipped = wedge_clip_end(&m, s, d, true, &mut l, &mut r);
        let end_clipped = wedge_clip_end(&m, s, d, false, &mut l, &mut r);
        if start_clipped || end_clipped {
            let mut ring = l.clone();
            ring.extend(r.iter().rev().copied());
            let ring = dedupe_ring(ring);
            sides[2 * si].0 = l;
            sides[2 * si + 1].0 = r;
            fills[si] = (ring, None);
        }
    }

    // Phase 2 — the crossings: per-component alternation parity with the
    // polar-angle fallback; a break at every 2-strand X pass-through the
    // geometry allows.
    //
    // The crossing census: vertices crossed by exactly two DISTINCT
    // strand passes. Only [`VKind::Joint`] vertices (degree ≥ 4, straight
    // pairing) record visits — OddPair/Bad/Exit/Corner junctions carry no
    // crossing and no break: they are the vertex treatment's territory
    // (phase 3). Self-crossings (s1 == s2) carry no break either — the
    // two passes are one band; the alternation is degenerate there and
    // the break geometry would see parallel directions anyway.
    let mut crossings: Vec<(usize, usize, usize, usize, usize)> = Vec::new();
    for v in 0..m.pts.len() {
        if at[v].len() != 2 || m.deg(v) < 4 {
            continue;
        }
        let (s1, p1) = at[v][0];
        let (s2, p2) = at[v][1];
        if s1 == s2 {
            continue;
        }
        crossings.push((v, s1, p1, s2, p2));
    }
    // Round-7 weave fix: append the synthetic k≥3 joint crossings. They flow
    // through the SAME parity solve and break emitter as the J2 X's.
    let n_j2 = crossings.len();
    // Per-crossing count of SURVIVING synthetic crossings at each vertex —
    // the displacement gate: ≥2 distinct geometric X's at one joint means
    // the break quads overlap near v and must separate; a single-crossing
    // joint keeps its break VERTEX-CENTRED (displacement there has no
    // separation benefit and misregisters the patch by δ·sinθ ⊥ the over
    // band — every registry card is single-crossing after the collinear
    // dedupe: k=3 joints and 3-6-3-6's double-wall k=4 joints).
    let mut syn_counts: std::collections::BTreeMap<usize, usize> =
        std::collections::BTreeMap::new();
    for &(vv, _, _, _, _) in &synthetic {
        *syn_counts.entry(vv).or_insert(0) += 1;
    }
    let syn_at_v: Vec<usize> =
        synthetic.iter().map(|&(vv, _, _, _, _)| syn_counts[&vv]).collect();
    crossings.extend_from_slice(&synthetic);
    plan.bands_crossings = crossings.len();
    // The constraint graph over strands: at a crossing exactly one pass
    // is over ⇒ x[s1] ^ x[s2] = w with w = ((p1 ^ p2) & 1) == 0 (the
    // [`parity_seeds`] alternation law — the strict path's, solved per
    // COMPONENT here instead of globally: a contradictory component takes
    // the deterministic polar-angle fallback for all its crossings
    // instead of refusing the whole weave).
    let (seed, fallback) = solve_component_parity(&crossings, strands.len());
    // Continuous-crossing side trims (the under-ink fix): every clamped
    // crossing records the pair to cut — (lower, higher, crossing point)
    // for the J2 exact-pair path, (under, TOP) for the unified
    // top-over-all joints; the side trim runs after phase 3
    // (post-compaction) — see [`trim_side_continuous`]. Window-edge
    // T-junctions (within the band margin of the clipped region) keep the
    // phase-3 foot treatment.
    let mut cont_clamps: Vec<ContinuousClamp> = Vec::new();
    let trimmed_region = region.padding(-(CONTINUOUS_TRIM_REGION_MARGIN * band_w));
    // The breaks: at every 2-strand crossing the geometry allows, the
    // over/under from the component's parity seed — or the polar-angle
    // fallback where the component contradicts (the greater polar angle
    // over, exact ties to the lower strand index; the same normalisation
    // as the odd-pairing tie-break).
    let mut handled_multi: HashSet<usize> = HashSet::new();
    for (ci, &(v, s1, p1, s2, p2)) in crossings.iter().enumerate() {
        // Unified multi-pass joint treatment (round-8 follow-up): a Joint
        // vertex carrying ANY surviving synthetic crossing has >=3 visits
        // (the synthetic census pairs k>=3 visits; a k=3 joint keeps only
        // its single most-perpendicular pair after the collinear dedupe,
        // so the UNPAIRED visit used to be ignored — its fill/side ink
        // crossed the paired patch unwoven and the patch was sized for the
        // pair only). Treat the WHOLE joint — every visit at `at[v]`,
        // including the unpaired ones — as ONE top-over-all weave: pick a
        // deterministic TOP pass (canonical line-angle order, travel-
        // direction-independent), cut every other pass where it passes
        // under the top footprint, and paint ONE top cover patch + ONE set
        // of top over lines. The erase quads are vertex-centred (no
        // displacement/overlap) and the single patch covers their union
        // (tmax = max cover length over every under visit). Self-visits
        // (same strand) and tangential passes relative to the top are
        // skipped; the line-angle sort tie-breaks deterministically.
        if ci >= n_j2 && syn_at_v[ci - n_j2] >= 1 {
            if !handled_multi.insert(v) {
                continue;
            }
            let mut vis: Vec<(&Visit, usize, usize)> = Vec::new();
            for &(ss, pp) in &at[v] {
                if let Some(vi) = strands[ss].visits.iter().find(|vi| vi.vtx == v && vi.pos == pp) {
                    vis.push((vi, ss, pp));
                }
            }
            // Top selection: greatest LINE angle (mod pi, independent of
            // strand traversal direction); near-collinear angles within
            // 1e-6 rad tie-break by higher class (view-invariant canonical
            // mapping), then direction components and local ids.
            let line_angle = |vi: &Visit| -> f64 {
                let a = fa(vi.dir.y, vi.dir.x);
                if a >= std::f64::consts::PI { a - std::f64::consts::PI } else { a }
            };
            vis.sort_by(|a, b| {
                let la = line_angle(a.0);
                let lb = line_angle(b.0);
                if (la - lb).abs() > 1e-6 {
                    lb.partial_cmp(&la).unwrap_or(std::cmp::Ordering::Equal)
                } else {
                    classes[b.1].cmp(&classes[a.1])
                        .then(b.0.dir.x.partial_cmp(&a.0.dir.x).unwrap_or(std::cmp::Ordering::Equal))
                        .then(b.0.dir.y.partial_cmp(&a.0.dir.y).unwrap_or(std::cmp::Ordering::Equal))
                        .then(a.1.cmp(&b.1))
                        .then(a.2.cmp(&b.2))
                }
            });
            if vis.len() < 2 {
                continue;
            }
            let (vo, top_s, _top_p) = vis[0];
            let mut quads: Vec<Vec<Vec2>> = Vec::new();
            let mut tmax = 0.0_f64;
            for &(vu, us, _up) in vis.iter().skip(1) {
                if us == top_s {
                    continue;
                }
                match break_at_detailed(m.pts[v], m.pts[v], vu, vo, d, lh) {
                    BreakOutcome::Break(quad, patch, _lines) => {
                        let t = (patch[1] - patch[0]).length() / 2.0;
                        if t > tmax {
                            tmax = t;
                        }
                        quads.push(quad);
                    }
                    BreakOutcome::Clamped => {
                        // Clamp-skipped under pass at the unified joint:
                        // drawn continuous, so the under strand's side ink
                        // crosses the top footprint uncut. Record the
                        // continuous side trim exactly like the J2
                        // exact-pair path (same sin floor, same
                        // trimmed-region guard — window-edge junctions keep
                        // the phase-3 foot treatment). The UNDER strand is
                        // `lo`: its side lines are what the top band covers;
                        // the top axis rides the TOP strand's travel
                        // direction. (The J2 path records plan-order pairs;
                        // here the woven over/under IS the top/under
                        // relation the trim must cut.)
                        let sin = vu.dir.cross(vo.dir).abs();
                        let p = m.pts[v];
                        if sin >= CONTINUOUS_TRIM_MIN_SIN && trimmed_region.contains_point(p) {
                            cont_clamps.push(ContinuousClamp {
                                lo: us,
                                hi: top_s,
                                p,
                                t_o: vo.dir,
                            });
                        }
                    }
                    BreakOutcome::Tangential => {}
                }
            }
            if tmax > 0.0 {
                for q in quads {
                    plan.break_quads.push(q);
                }
                let t_o = vo.dir;
                let n_o = Vec2::new(-t_o.y, t_o.x);
                let hu = d + lh;
                let pc = m.pts[v];
                let patch = vec![
                    pc + t_o * (-tmax) + n_o * (-hu),
                    pc + t_o * tmax + n_o * (-hu),
                    pc + t_o * tmax + n_o * hu,
                    pc + t_o * (-tmax) + n_o * hu,
                ];
                let lines = [
                    (pc + t_o * (-tmax) + n_o * d, pc + t_o * tmax + n_o * d),
                    (pc + t_o * (-tmax) - n_o * d, pc + t_o * tmax - n_o * d),
                ];
                let mut clipped = lines;
                for (li, sign) in [(0usize, 1.0f64), (1, -1.0)] {
                    let side_idx = 2 * top_s + if sign > 0.0 { 0 } else { 1 };
                    if let Some(seg) = clipped_over_line_to_side(
                        pc, t_o, n_o, &sides[side_idx].0, d, sign, tmax,
                    ) {
                        clipped[li] = seg;
                    }
                }
                plan.break_patch.push(patch);
                plan.over_lines.push(clipped);
                plan.patch_classes.push(classes[top_s]);
                // Fallback provenance: count the group's synthetic crossing
                // records whose component is in the polar-angle fallback.
                for &(vv, ss1, _, _, _) in &synthetic {
                    if vv == v && fallback[ss1] {
                        plan.bands_fallback += 1;
                    }
                }
            }
            continue;
        }
        // Exact (vtx, pos) visit lookup — identical to the J2 vtx-only find
        // (a J2 strand visits v exactly once) and correct for synthetic pairs
        // where a strand can pass through v more than once.
        let vi1 = strands[s1]
            .visits
            .iter()
            .find(|vi| vi.vtx == v && vi.pos == p1)
            .unwrap();
        let vi2 = strands[s2]
            .visits
            .iter()
            .find(|vi| vi.vtx == v && vi.pos == p2)
            .unwrap();
        let over1 = if fallback[s1] {
            let (f1, f2) = (fa(vi1.dir.y, vi1.dir.x), fa(vi2.dir.y, vi2.dir.x));
            f1 > f2 || (f1 == f2 && s1 < s2)
        } else {
            seed[s1] ^ (p1 & 1 == 1)
        };
        let (vu, vo, over_idx) = if over1 {
            (vi2, vi1, s1)
        } else {
            (vi1, vi2, s2)
        };
        // J2 crossings stay vertex-centred (byte-identical). The round-7
        // displacement gate for joints carrying ≥2 synthetic crossings is
        // retired: every synthetic crossing now rides the unified top-over-all
        // treatment above (one vertex-centred quad set + one patch per joint,
        // with the patch covering the whole union), so this exact-pair path
        // only sees the vertex-centred J2 X's.
        let center = m.pts[v];
        match break_at_detailed(center, m.pts[v], vu, vo, d, lh) {
            BreakOutcome::Break(quad, patch, lines) => {
                plan.break_quads.push(quad);
                plan.break_patch.push(patch);
                // Round-9 stray-over-line fix: clip each over line to the over
                // strand's true side-polyline reach through the crossing.
                let pc = m.pts[v];
                let t_o = vo.dir;
                let n_o = Vec2::new(-t_o.y, t_o.x);
                let half_t = (lines[0].1 - lines[0].0).length() / 2.0;
                let mut clipped = lines;
                for (li, sign) in [(0usize, 1.0f64), (1, -1.0)] {
                    let side_idx = 2 * over_idx + if sign > 0.0 { 0 } else { 1 };
                    if let Some(seg) = clipped_over_line_to_side(
                        pc, t_o, n_o, &sides[side_idx].0, d, sign, half_t,
                    ) {
                        clipped[li] = seg;
                    }
                }
                plan.over_lines.push(clipped);
                plan.patch_classes.push(classes[over_idx]);
                if fallback[s1] {
                    plan.bands_fallback += 1;
                }
            }
            BreakOutcome::Clamped => {
                // Clamp-skipped crossing: drawn continuous, so the lower
                // strand's dark side stroke crosses the higher band's fill
                // uncut. Record the plan-order pair for the continuous side
                // trim (interior crossings at a readable angle only:
                // window-edge junctions stay with phase 3, and a shallow
                // chord 2·(d+lh)/sin would shred the under side lines).
                let sin = vu.dir.cross(vo.dir).abs();
                let p = m.pts[v];
                if s1 != s2 && sin >= CONTINUOUS_TRIM_MIN_SIN && trimmed_region.contains_point(p) {
                    let (lo, hi, t_o) = if s1 < s2 {
                        (s1, s2, vi2.dir)
                    } else {
                        (s2, s1, vi1.dir)
                    };
                    cont_clamps.push(ContinuousClamp { lo, hi, p, t_o });
                }
            }
            BreakOutcome::Tangential => {}
        }
    }
    // The regime (v6 law): the map weaves iff at least one break generated;
    // flat only when the census carries no crossable crossing (crossing-free,
    // or every pass-through drawn continuous). Parity provenance rides the
    // verdict as the fallback rider, never as a treatment gap (v6 D1/D2).
    plan.bands = Some(if plan.break_quads.is_empty() {
        BandsMode::Flat
    } else {
        BandsMode::Interlace
    });

    // Phase 3 — the vertex treatment: T-end trims (v5 D1; v7 corrected
    // law). Every open strand end: candidates = the foreign band fills
    // that STRICTLY contain the foot (even-odd PIP with holes + the
    // border margin — the acceptance metric's own test, so the trim and
    // the metric agree by construction). No candidates → a true dangling
    // end: the square butt cap stays. Candidates → a T-end: each side
    // polyline is truncated at the first UNION-EXIT crossing walking
    // inward from the foot — the first host-border crossing whose point
    // is strictly inside NO foreign fill (overlapping hosts: a single
    // host's border can land inside a neighbour, so the walk continues
    // past those) — and the band ring rebuilt across the cut: the host
    // band stays unbroken, nothing protrudes (zero orphan stroke tips).
    //
    // The v7 BIJECTION FLOOR (the M397 regression lesson): a trim is an
    // END treatment only. It shortens a side polyline at its feet and
    // rebuilds the ring across the two cuts; it must never fragment a
    // ribbon into disjoint/degenerate pieces nor delete a strand whose
    // spine still carries base edges — every base edge keeps exactly one
    // band spine (the registry's bijection invariant, enforced HERE, in
    // the fixpoint, not only in the wall-level probe). The two failure
    // shapes of the old law — a side that never exits the host union, and
    // a cut pair that crosses over (the strand swallowed whole) — no
    // longer delete: the affected end keeps its butt cap (honest verdict:
    // the end counts as a cap, never a flush join). Only a strand with
    // ZERO spine segments (an open strand of < 2 vertices — it carries no
    // base edge and has no ribbon) may be dropped.
    //
    // The trim runs to a FIXPOINT: each pass rebuilds the fills it
    // trims, so a cut that is clean against one pass's host union can
    // land strictly inside a REBUILT foreign fill (the cascade the
    // registry-wide orphan census caught on 30 cards). Re-run the pass
    // against the previous pass's FINAL geometry until no open side-ring
    // endpoint lies strictly inside a foreign fill — the acceptance
    // metric's own test. Bounded rounds; a strand still violating after
    // the final round keeps its geometry UNLESS it carries no base edge
    // (the floor: a base-edge-carrying strand is never deleted — the
    // zero-tip invariant yields to the bijection invariant on that
    // pathological shape, and the registry census shows the shape does
    // not occur on any card once the far-end walk direction is correct).
    // Stage 3: the ORIGINAL (pre-trim) sides — the trim-exposure check
    // rebuilds each trimmed end's removed slab from the original feet;
    // the fixpoint only ever shortens, so the final cut points (below)
    // locate the slab's inner boundary on these original segments.
    let orig_sides: Vec<(Vec<Vec2>, bool)> = sides.clone();
    let mut cur_sides = sides;
    let mut cur_fills = fills;
    let (n_side_cap, n_fill_cap) = (cur_sides.len(), cur_fills.len());
    let mut alive = vec![true; strands.len()];
    let mut ever_trimmed = vec![[false; 2]; strands.len()];
    // Stage 3: the LAST cut point of every (strand, side, end) across all
    // rounds — the caller merges each round's cuts over this (a later
    // round re-cutting an end walks strictly deeper, so its cut OVERWRITES
    // the earlier one; an end a later round leaves alone keeps its last
    // cut — the trim only ever shortens). The trim-exposure check
    // rebuilds each trimmed end's removed slab from the ORIGINAL sides +
    // these final cut points.
    let mut final_cuts: Vec<[[Option<Vec2>; 2]; 2]> =
        vec![[[None, None], [None, None]]; strands.len()];
    for round in 0..BAND_TRIM_MAX_ROUNDS {
        let (next_sides, next_fills, deleted_now, round_cuts) = {
            let fill_boxes: Vec<(Vec2, Vec2)> = cur_fills.iter().map(fill_bbox).collect();
            // The crossing stream for the union-exit trim: EVERY ring
            // (outer + holes) of the current ALIVE substrate — a cut may
            // only fire where the side is outside the whole host union,
            // so crossings with non-candidate hosts are part of the walk
            // too; a dead strand's rings are no boundary at all (the
            // final plan does not carry them).
            let mut stream_rings: Vec<&[Vec2]> = Vec::new();
            let mut stream_boxes: Vec<(Vec2, Vec2)> = Vec::new();
            let mut stream_owners: Vec<(usize, bool)> = Vec::new(); // TEMP b7
            for (bi, fill) in cur_fills.iter().enumerate() {
                if !alive[bi] {
                    continue;
                }
                let (lo, hi) = ring_bbox(&fill.0);
                stream_rings.push(&fill.0);
                stream_boxes.push((lo, hi));
                stream_owners.push((bi, false)); // TEMP b7
                if let Some(h) = &fill.1 {
                    let (lo, hi) = ring_bbox(h);
                    stream_rings.push(h);
                    stream_boxes.push((lo, hi));
                    stream_owners.push((bi, true)); // TEMP b7
                }
            }
            trim_pass_once(
                &cur_sides,
                &cur_fills,
                &fill_boxes,
                &stream_rings,
                &stream_boxes,
                &stream_owners,
                &alive,
                &mut ever_trimmed,
            )
        }; // the substrate borrows end here
        if std::env::var_os("BANDV7_TRACE").is_some() {
            let del: Vec<usize> = (0..deleted_now.len())
                .filter(|&si| deleted_now[si])
                .collect();
            eprintln!("[b7] round {round}: deleted_now={del:?}");
        }
        for si in 0..strands.len() {
            if deleted_now[si] {
                alive[si] = false;
            }
        }
        // Stage 3: merge this round's cuts into the final-cut tracker (an
        // end cut this round overwrites its earlier cut; an end left alone
        // keeps its last cut).
        for si in 0..strands.len() {
            if !alive[si] {
                continue;
            }
            for st in 0..2 {
                for ei in 0..2 {
                    if let Some(pt) = round_cuts[si][st][ei] {
                        final_cuts[si][st][ei] = Some(pt);
                    }
                }
            }
        }
        cur_sides = next_sides;
        cur_fills = next_fills;
        let violations = orphan_ends(&cur_sides, &cur_fills, &alive);
        if std::env::var_os("BANDV7_TRACE").is_some() {
            eprintln!("[b7] round {round}: violations={violations:?}");
        }
        if violations.is_empty() {
            break; // converged: no open endpoint inside a foreign fill
        }
        if round + 1 == BAND_TRIM_MAX_ROUNDS {
            // Safety net: still-violating strands are dropped so no
            // degenerate ring or stray tip reaches the renderers (the
            // deletions are visually lossless — swallowed geometry adds
            // nothing but overdrawn strokes).
            for (si, _) in violations {
                alive[si] = false;
            }
        }
    }
    // Stage 3 — the trim-exposure coverage check (the acceptance
    // metric's blind spot): the fixpoint's metric tests the side
    // ENDPOINTS against the foreign fills, never whether the REMOVED
    // slab stays covered. A cascade (a host whose own foot trimmed
    // away) or a host that only partially covers a slab can leave the
    // slab covered by NO surviving fill — paper inside the ideal strap
    // union (the gate's cov FAIL class). Rebuild every trimmed end's
    // removed slab and grid-sample it against the FINAL alive fills;
    // an exposed slab rides as a bottom-layer patch in the strand's own
    // class (the renderers paint it UNDER every band fill: a host's ink
    // always wins overlaps — no colour seam, no polygon boolean).
    plan.trim_patches = trim_exposure_patches(
        &orig_sides,
        &final_cuts,
        &ever_trimmed,
        &alive,
        &cur_fills,
        &classes,
        band_w / 6.0,
    );
    // Continuous-crossing side trim (the under-ink fix): runs AFTER the
    // phase-3 fixpoint so the cut endpoints are tested against the FINAL
    // fills (the trim's own acceptance predicate) and never disturb the
    // foot treatment. For every recorded clamp-skipped crossing, the plan-
    // lower strand's two side polylines are cut across the over band's
    // stroke-spanning strip (see `trim_side_continuous` and
    // `ContinuousClamp`); every surviving fragment is attributed to its
    // strand in `side_owners`.
    let mut side_clamps: Vec<Vec<(Vec2, Vec2)>> = vec![Vec::new(); strands.len()];
    for c in &cont_clamps {
        if c.lo < strands.len() && c.hi < strands.len() && c.lo != c.hi {
            let v = &mut side_clamps[c.lo];
            // Dedupe: a strand visiting the same joint twice (both passes
            // clamped) would record the identical pair twice; the trim's
            // interval merge would absorb it, but keep the stream exact.
            if !v.iter().any(|&(q, t)| {
                (q.x - c.p.x).abs() < 1e-12
                    && (q.y - c.p.y).abs() < 1e-12
                    && (t.x - c.t_o.x).abs() < 1e-12
                    && (t.y - c.t_o.y).abs() < 1e-12
            }) {
                v.push((c.p, c.t_o));
            }
        }
    }
    let cont_stream = if side_clamps.iter().any(|v| !v.is_empty()) {
        let fill_boxes: Vec<(Vec2, Vec2)> = cur_fills.iter().map(fill_bbox).collect();
        let mut rings: Vec<&[Vec2]> = Vec::new();
        let mut boxes: Vec<(Vec2, Vec2)> = Vec::new();
        let mut owners: Vec<usize> = Vec::new();
        for (bi, fill) in cur_fills.iter().enumerate() {
            if !alive[bi] {
                continue;
            }
            let (lo, hi) = ring_bbox(&fill.0);
            rings.push(&fill.0);
            boxes.push((lo, hi));
            owners.push(bi);
            if let Some(h) = &fill.1 {
                let (lo, hi) = ring_bbox(h);
                rings.push(h);
                boxes.push((lo, hi));
                owners.push(bi);
            }
        }
        Some((fill_boxes, rings, boxes, owners))
    } else {
        None
    };
    // Shallow-vs-deep treatment metadata for the continuous side trim:
    // parallel to `side_clamps` (same dedupe key and order), each entry
    // carries the over strand (a fill slot) and the crossing sine. The
    // sine is re-read from the strands' visits at the crossing point
    // instead of threading a field through `ContinuousClamp` (so the
    // record stays the plan-order pair the sibling landing dedupes on
    // `(p, t_o)`). A self-visiting strand can carry several visits at
    // one vertex; the MINIMUM sine is conservative — if any pass at the
    // joint is shallow the pair takes the hazard treatment, which never
    // shreds the side lines.
    let side_meta: Vec<Vec<(usize, f64)>> = {
        let mut meta: Vec<Vec<(usize, f64)>> = vec![Vec::new(); strands.len()];
        let mut keys: Vec<Vec<(Vec2, Vec2)>> = vec![Vec::new(); strands.len()];
        for c in &cont_clamps {
            if c.lo >= strands.len() || c.hi >= strands.len() || c.lo == c.hi {
                continue;
            }
            let ks = &mut keys[c.lo];
            if ks.iter().any(|&(q, t)| {
                (q.x - c.p.x).abs() < 1e-12
                    && (q.y - c.p.y).abs() < 1e-12
                    && (t.x - c.t_o.x).abs() < 1e-12
                    && (t.y - c.t_o.y).abs() < 1e-12
            }) {
                continue;
            }
            ks.push((c.p, c.t_o));
            let mut sin_min = f64::INFINITY;
            for vi in &strands[c.lo].visits {
                if (m.pts[vi.vtx] - c.p).length() <= 1e-9 {
                    let s = vi.dir.cross(c.t_o).abs();
                    if s < sin_min {
                        sin_min = s;
                    }
                }
            }
            let sin = if sin_min.is_finite() { sin_min } else { 0.0 };
            meta[c.lo].push((c.hi, sin));
        }
        meta
    };
    // Rendered fill geometry for the shallow-clamp hazard path, built
    // once per plan when any recorded clamp is shallow (the deep strip
    // path keeps the raw stream and its byte-identical output).
    let has_shallow_clamp = side_meta
        .iter()
        .any(|v| v.iter().any(|&(_, sin)| sin < CONTINUOUS_TRIM_DEEP_MIN_SIN));
    let render = if has_shallow_clamp {
        Some(render_fills(&cur_fills, &alive, &strands))
    } else {
        None
    };
    let mut out_sides: Vec<(Vec<Vec2>, bool)> = Vec::with_capacity(n_side_cap);
    let mut out_owners: Vec<usize> = Vec::with_capacity(n_side_cap);
    let mut out_fills: Vec<(Vec<Vec2>, Option<Vec<Vec2>>)> = Vec::with_capacity(n_fill_cap);
    let mut out_holes: Vec<Vec<Vec<Vec2>>> = Vec::with_capacity(n_fill_cap);
    let mut out_classes: Vec<u8> = Vec::with_capacity(n_fill_cap);
    for (si, s) in strands.iter().enumerate() {
        if !alive[si] {
            continue; // deleted: the renderers skip deleted geometry
        }
        if side_clamps[si].is_empty() {
            out_sides.push(cur_sides[2 * si].clone());
            out_owners.push(si);
            out_sides.push(cur_sides[2 * si + 1].clone());
            out_owners.push(si);
        } else {
            let (fill_boxes, rings, boxes, owners) = cont_stream
                .as_ref()
                .expect("stream built when any side has clamps");
            for side_i in 0..2 {
                let (ring, closed) = &cur_sides[2 * si + side_i];
                let frags = trim_side_continuous(
                    ring,
                    *closed,
                    si,
                    &side_clamps[si],
                    &side_meta[si],
                    d,
                    lh,
                    &cur_fills,
                    fill_boxes,
                    &alive,
                    rings,
                    boxes,
                    owners,
                    render.as_ref(),
                );
                for (r, c) in frags {
                    out_sides.push((r, c));
                    out_owners.push(si);
                }
            }
        }
        let mut fill = cur_fills[si].clone();
        let mut holes: Vec<Vec<Vec2>> = Vec::new();
        // Open fills: a raw `left + rev(right)` ring can self-intersect
        // (mitre spikes colliding across narrow necks); regularize it to
        // the boundary loops of its even-odd region (one outer component
        // plus subtractive holes / any disjoint odd component), so the
        // canvas ear-clipper never meets a non-simple ring and SVG/GUI
        // agree. Simple rings are untouched (`regularize_open_ring`
        // returns None).
        if !s.closed && fill.1.is_none() {
            if let Some((outer, hs)) = regularize_open_ring(&fill.0) {
                fill = (outer, None);
                holes = hs;
            }
        }
        out_fills.push(fill);
        out_holes.push(holes);
        out_classes.push(classes[si]);
        if !s.closed {
            // The verdict's treatment counts: an end trimmed in ANY
            // round is a flush join; an untrimmed end keeps its butt cap.
            for &t in &ever_trimmed[si] {
                if t {
                    plan.bands_flush += 1;
                } else {
                    plan.bands_caps += 1;
                }
            }
        }
    }
    plan.side_lines = out_sides;
    plan.side_owners = out_owners;
    plan.band_fills = out_fills;
    plan.band_holes = out_holes;
    plan.band_classes = out_classes;
    if let Some(c) = canon {
        apply_canonical_verdict(&mut plan, c);
    }
    Ok(plan)
}

/// Apply a canonical census as the plan's pattern verdict: the regime,
/// the per-cell layering/census counts and the canonical channel. The
/// local geometry counts in the plan fields are replaced by the canonical
/// design-object counts so every field channel agrees on the verdict.
fn apply_canonical_verdict(plan: &mut DecorationPlan, c: &CanonCensus) {
    plan.bands = Some(c.mode);
    plan.bands_canonical = Some(c.counts);
    plan.bands_crossings = c.counts.crossings;
    plan.bands_fallback = c.counts.fallback;
    plan.bands_flush = c.counts.flush;
    plan.bands_caps = c.counts.caps;
}

/// One TRIM PASS of the phase-3 fixpoint: every alive open strand's feet
/// are tested against the current substrate (the acceptance metric's own
/// test — strictly inside a foreign ALIVE fill), and each covered foot is
/// cut at the first union-exit crossing of the current rings, the side
/// polyline and the fill ring rebuilt across the cut. Returns the
/// next-round sides + fills, the per-strand deletion flags, and the
/// per-end cut points this round produced (strand-parallel; per end:
/// (left-side, right-side) cut — `None` when that side's foot was not
/// cut this round; a later round re-cutting an end OVERWRITES its entry
/// in the caller's merge). The deletion shapes (side never exits the
/// host union; cut pair crosses over; degenerate side) are visually
/// lossless: the strand's ribbon is swallowed by the surviving union or
/// degenerate beyond repair, so removing it leaves no visible gap (the
/// A/B coverage acceptance pins this). `ever_trimmed` accumulates the
/// per-end trim flags across rounds — the verdict's flush-join count.
/// Slots of dead/closed strands carry through (index-aligned with
/// `strands`; the final compaction drops the dead ones).
fn trim_pass_once(
    sides: &[(Vec<Vec2>, bool)],
    fills: &[(Vec<Vec2>, Option<Vec<Vec2>>)],
    fill_boxes: &[(Vec2, Vec2)],
    stream_rings: &[&[Vec2]],
    stream_boxes: &[(Vec2, Vec2)],
    stream_owners: &[(usize, bool)],
    alive: &[bool],
    ever_trimmed: &mut Vec<[bool; 2]>,
) -> (
    Vec<(Vec<Vec2>, bool)>,
    Vec<(Vec<Vec2>, Option<Vec<Vec2>>)>,
    Vec<bool>,
    Vec<[[Option<Vec2>; 2]; 2]>,
) {
    let n = alive.len();
    let mut out_sides: Vec<(Vec<Vec2>, bool)> = Vec::with_capacity(2 * n);
    let mut out_fills: Vec<(Vec<Vec2>, Option<Vec<Vec2>>)> = Vec::with_capacity(n);
    let mut deleted_now = vec![false; n];
    let mut all_cuts: Vec<[[Option<Vec2>; 2]; 2]> = Vec::with_capacity(n);
    for si in 0..n {
        if !alive[si] || sides[2 * si].1 {
            // Dead (carried through) or closed (no feet — never trimmed,
            // never capped): the slot passes through untouched.
            out_sides.push(sides[2 * si].clone());
            out_sides.push(sides[2 * si + 1].clone());
            out_fills.push(fills[si].clone());
            all_cuts.push([[None, None], [None, None]]);
            continue;
        }
        let l = &sides[2 * si].0;
        let r = &sides[2 * si + 1].0;
        let mut deleted = false;
        let mut l_new: Vec<Vec2> = Vec::new();
        let mut r_new: Vec<Vec2> = Vec::new();
        let mut strand_cuts: [[Option<Vec2>; 2]; 2] = [[None, None], [None, None]];
        let b7 = std::env::var_os("BANDV7_TRACE").is_some(); // TEMP b7
        for (si_tag, (side, out)) in [(l, &mut l_new), (r, &mut r_new)].into_iter().enumerate() {
            let side_tag = ['l', 'r'][si_tag]; // TEMP b7
            let k = side.len();
            if k < 2 {
                deleted = true; // defensive: degenerate side
                if b7 {
                    eprintln!("[b7] strand {si} side {side_tag}: DEGENERATE (k={k})");
                }
                break;
            }
            let mut cuts: [Option<(usize, f64, Vec2)>; 2] = [None, None]; // TEMP b7: +t
            let feet = [(0usize, side[0], true), (1, *side.last().unwrap(), false)];
            for (ei, foot, start_end) in feet {
                // Does ANY alive foreign fill strictly contain the foot?
                // (bbox prefilter, then the exact test — the acceptance
                // metric's own test, so trim and metric agree.) No →
                // the end truly dangles: the butt cap stays. Yes → T-end:
                // trim at the first union-exit crossing below.
                let mut any = false;
                let mut cands: Vec<usize> = Vec::new(); // TEMP b7
                for (bi, fill) in fills.iter().enumerate() {
                    if bi == si || !alive[bi] {
                        continue;
                    }
                    let (lo, hi) = fill_boxes[bi];
                    if foot.x < lo.x || foot.x > hi.x || foot.y < lo.y || foot.y > hi.y {
                        continue;
                    }
                    if strictly_inside_fill(foot, &fill.0, fill.1.as_ref()) {
                        any = true;
                        cands.push(bi); // TEMP b7
                        break;
                    }
                }
                if !any {
                    continue; // a true dangling end: the butt cap stays
                }
                if b7 {
                    eprintln!(
                        "[b7] strand {si} side {side_tag} end {ei}: foot=({:.4},{:.4}) candidates={cands:?}",
                        foot.x, foot.y
                    );
                }
                ever_trimmed[si][ei] = true;
                match first_border_crossing(
                    side,
                    start_end,
                    stream_rings,
                    stream_boxes,
                    stream_owners, // TEMP b7
                    fills,
                    fill_boxes,
                    alive,
                    si,
                ) {
                    Some(c) => {
                        if b7 {
                            eprintln!(
                                "[b7] strand {si} side {side_tag} end {ei}: CUT seg={} t={:.4} pt=({:.4},{:.4})",
                                c.0, c.1, c.2.x, c.2.y
                            );
                        }
                        cuts[ei] = Some(c);
                    }
                    None => {
                        if b7 {
                            eprintln!("[b7] strand {si} side {side_tag} end {ei}: NEVER-EXITS → delete");
                        }
                        deleted = true; // the side never exits the host union
                        break;
                    }
                }
            }
            if deleted {
                break;
            }
            let (cut0, cut1) = (cuts[0], cuts[1]);
            match (cut0, cut1) {
                (Some((a, ta, ts)), Some((b, tb, te))) => {
                    if a > b || (a == b && ta >= tb) {
                        if b7 {
                            eprintln!("[b7] strand {si} side {side_tag}: CUTS-CROSS a={a} ta={ta:.4} b={b} tb={tb:.4} k={k} -> delete");
                        }
                        deleted = true; // the cuts cross over: delete
                        break;
                    }
                    if b7 {
                        eprintln!("[b7] strand {si} side {side_tag}: rebuild a={a} b={b} k={k}");
                    }
                    strand_cuts[si_tag][0] = Some(ts);
                    strand_cuts[si_tag][1] = Some(te);
                    out.push(ts);
                    out.extend_from_slice(&side[a + 1..=b]);
                    out.push(te);
                }
                (Some((a, _ta, ts)), None) => {
                    if b7 {
                        eprintln!("[b7] strand {si} side {side_tag}: rebuild start-cut a={a} k={k}");
                    }
                    strand_cuts[si_tag][0] = Some(ts);
                    out.push(ts);
                    out.extend_from_slice(&side[a + 1..]);
                }
                (None, Some((b, _tb, te))) => {
                    if b7 {
                        eprintln!("[b7] strand {si} side {side_tag}: rebuild end-cut b={b} k={k}");
                    }
                    strand_cuts[si_tag][1] = Some(te);
                    out.extend_from_slice(&side[..=b]);
                    out.push(te);
                }
                (None, None) => out.extend_from_slice(side),
            }
        }
        if deleted {
            deleted_now[si] = true;
            // Carry the stale slot through; the compaction drops it.
            out_sides.push(sides[2 * si].clone());
            out_sides.push(sides[2 * si + 1].clone());
            out_fills.push(fills[si].clone());
            all_cuts.push([[None, None], [None, None]]);
            continue;
        }
        all_cuts.push(strand_cuts);
        let ring = {
            let mut ring = l_new.clone();
            ring.extend(r_new.iter().rev().copied());
            (dedupe_ring(ring), None)
        };
        out_sides.push((l_new, false));
        out_sides.push((r_new, false));
        out_fills.push(ring);
    }
    (out_sides, out_fills, deleted_now, all_cuts)
}

/// The acceptance metric, verbatim: the open side-ring endpoints that lie
/// strictly inside a foreign ALIVE fill — BOTH endpoints of every open
/// ring (`sides` ring `2*si + ei` belongs to strand `si`; closed rings
/// have no endpoints, rings shorter than 2 carry none to check). One
/// `(strand, end)` pair per violating side — the fixpoint's convergence
/// check (the pass re-cuts both feet of a flagged side).
fn orphan_ends(
    sides: &[(Vec<Vec2>, bool)],
    fills: &[(Vec<Vec2>, Option<Vec<Vec2>>)],
    alive: &[bool],
) -> Vec<(usize, usize)> {
    let fill_boxes: Vec<(Vec2, Vec2)> = fills.iter().map(fill_bbox).collect();
    let mut out = Vec::new();
    for si in 0..alive.len() {
        if !alive[si] {
            continue;
        }
        for ei in 0..2 {
            let (ring, closed) = &sides[2 * si + ei];
            if *closed || ring.len() < 2 {
                continue;
            }
            let mut violated = false;
            for tip in [ring[0], *ring.last().unwrap()] {
                for (bi, fill) in fills.iter().enumerate() {
                    if bi == si || !alive[bi] {
                        continue;
                    }
                    let (lo, hi) = fill_boxes[bi];
                    if tip.x < lo.x || tip.x > hi.x || tip.y < lo.y || tip.y > hi.y {
                        continue;
                    }
                    if strictly_inside_fill(tip, &fill.0, fill.1.as_ref()) {
                        violated = true;
                        break;
                    }
                }
                if violated {
                    break;
                }
            }
            if violated {
                out.push((si, ei));
            }
        }
    }
    out
}

// ───────────────────────── v5 vertex-treatment helpers ─────────────────────

/// The v5 component parity solver. Given the crossing census
/// `(v, s1, p1, s2, p2)` over `n_strands` strands, solve the alternation
/// parity per CONNECTED COMPONENT of the strand constraint graph: at a
/// crossing exactly one pass is over ⇒ `x[s1] ^ x[s2] = w` with
/// `w = ((p1 ^ p2) & 1) == 0` (the [`parity_seeds`] law). A component
/// whose constraints form an unsatisfiable system (an odd number of
/// ≠-edges around a cycle) is CONTRADICTORY: every member strand comes
/// back with [`fallback`] set — all its crossings take the deterministic
/// polar-angle fallback (the caller's `fa` comparison) instead of a
/// seed. Components are solved independently (a contradiction in one
/// never taints another); strand 0's component seeds from `false` (the
/// BFS root order is the strand-index order — deterministic).
/// Returns `(seed, fallback)`, each indexed by strand.
fn solve_component_parity(
    crossings: &[(usize, usize, usize, usize, usize)],
    n_strands: usize,
) -> (Vec<bool>, Vec<bool>) {
    let mut adj: Vec<Vec<(usize, bool)>> = vec![Vec::new(); n_strands];
    for &(_, s1, p1, s2, p2) in crossings {
        let w = ((p1 ^ p2) & 1) == 0;
        adj[s1].push((s2, w));
        adj[s2].push((s1, w));
    }
    let mut seed = vec![false; n_strands];
    let mut seen = vec![false; n_strands];
    let mut fallback = vec![false; n_strands];
    for root in 0..n_strands {
        if seen[root] {
            continue;
        }
        seen[root] = true;
        let mut stack = vec![root];
        let mut members = Vec::new();
        let mut clash = false;
        while let Some(a) = stack.pop() {
            members.push(a);
            for &(b, w) in &adj[a] {
                let want = seed[a] ^ w;
                if !seen[b] {
                    seen[b] = true;
                    seed[b] = want;
                    stack.push(b);
                } else if seed[b] != want {
                    clash = true;
                }
            }
        }
        if clash {
            for &a in &members {
                fallback[a] = true;
            }
        }
    }
    (seed, fallback)
}

/// The v5 D1 strictness margin: a foot counts as strictly inside a host
/// fill only when it is farther than this from the fill's border (world
/// units). The flush trims end side strokes exactly ON the host border,
/// so their endpoints sit at ~1e-15 from it — the margin keeps float
/// noise from reading as protrusion, while a real protrusion (a butt-cap
/// foot a full offset depth into the host) is orders of magnitude above
/// it. The acceptance metric (the registry orphan-stroke-tip probe) runs
/// the same constant, so the trim's candidate test and the metric agree
/// by construction.
const TRIM_TIP_EPS: f64 = 1e-9;

/// The phase-3 fixpoint bound: trim rounds against the rebuilt geometry.
/// The first pass trims the feet against the phase-1 substrate; the
/// repair rounds clean up the cascade the rebuilds expose (a cut clean
/// against one pass's host union can land inside a REBUILT foreign
/// fill). Empirically one or two rounds suffice; the bound is a stall
/// guard — the safety net deletes any strand still violating after it,
/// so the zero-tip invariant holds unconditionally.
const BAND_TRIM_MAX_ROUNDS: usize = 8;

/// Even-odd point-in-polygon over one ring (ray cast, +x direction) —
/// the renderer's fill rule.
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

/// Stage 3 — the trim-exposure patches (the plan's
/// [`DecorationPlan::trim_patches`]).
///
/// The trim's acceptance metric tests the side ENDPOINTS against the
/// foreign fills, never whether the REMOVED slab stays covered: a
/// fixpoint cascade (a host whose own foot was trimmed away) or a host
/// that only partially covers a slab can leave the slab covered by NO
/// surviving fill — paper inside the ideal strap union (the gate's cov
/// FAIL class, proven on the motifs/honeycomb/khatam/hex-two-point
/// cells). For every alive open strand end trimmed in any round this
/// rebuilds the removed slab — the band region between the ORIGINAL
/// foot and the FINAL cut rung — and grid-samples it against the final
/// alive foreign fills (raw even-odd PIP, no border margin: a point on
/// a host border counts as covered). A slab with any exposed sample is
/// EXPOSED and gets the whole slab patched, in the strand's own class:
/// every renderer paints the patches UNDER all band fills, so a host's
/// ink always wins wherever the host overlaps the slab (no colour seam,
/// no polygon boolean — only the genuinely uncovered region shows).
/// Deterministic; empty on every plan whose trims all stayed covered
/// (the common case — unpatched renders are byte-identical).
fn trim_exposure_patches(
    orig_sides: &[(Vec<Vec2>, bool)],
    final_cuts: &[[[Option<Vec2>; 2]; 2]],
    ever_trimmed: &[ [bool; 2] ],
    alive: &[bool],
    final_fills: &[(Vec<Vec2>, Option<Vec<Vec2>>)],
    classes: &[u8],
    step: f64,
) -> Vec<(Vec<Vec2>, u8)> {
    let fill_boxes: Vec<(Vec2, Vec2)> = final_fills.iter().map(fill_bbox).collect();
    let mut patches = Vec::new();
    for si in 0..alive.len() {
        if !alive[si] {
            continue;
        }
        let (orig_l, closed_l) = &orig_sides[2 * si];
        let orig_r = &orig_sides[2 * si + 1].0;
        if *closed_l {
            continue; // closed strands have no feet — never trimmed
        }
        for ei in 0..2 {
            if !ever_trimmed[si][ei] {
                continue; // an untrimmed end removed no slab
            }
            let Some(slab) = trimmed_slab(orig_l, orig_r, &final_cuts[si], ei) else {
                continue; // defensive: no honest slab (cuts lie on the
                // original segments by construction — a miss here would
                // be a pipeline divergence, not a geometry shape)
            };
            if slab_exposed(&slab, si, alive, final_fills, &fill_boxes, step) {
                patches.push((slab, classes[si]));
            }
        }
    }
    patches
}

/// The removed slab polygon of one trimmed open-strand end: the band
/// region between the ORIGINAL foot rung and the FINAL cut rung.
/// `cuts` is the strand's per-side final-cut pair (`[left, right]`,
/// each `(start_cut, end_cut)`); an end whose side kept its butt (no
/// cut — the feet are tested independently) contributes its ORIGINAL
/// foot as the rung corner. The slab boundary follows the ORIGINAL side
/// polylines from the foot to the cut points: every cut point lies on
/// an original segment (a round's cut walks inward from the previous
/// round's cut, and a rebuilt side is a sub-polyline of the original),
/// so the first segment within [`TRIM_TIP_EPS`] of the cut is its home.
fn trimmed_slab(
    orig_l: &[Vec2],
    orig_r: &[Vec2],
    cuts: &[[Option<Vec2>; 2]; 2],
    ei: usize,
) -> Option<Vec<Vec2>> {
    if orig_l.len() < 2 || orig_r.len() < 2 {
        return None; // degenerate sides never reach the fixpoint alive
    }
    let (kl, kr) = (orig_l.len() - 1, orig_r.len() - 1);
    let foot_l = if ei == 0 { orig_l[0] } else { orig_l[kl] };
    let foot_r = if ei == 0 { orig_r[0] } else { orig_r[kr] };
    let cut_l = cuts[0][ei].unwrap_or(foot_l);
    let cut_r = cuts[1][ei].unwrap_or(foot_r);
    let jl = seg_on_polyline(cut_l, orig_l)?;
    let jr = seg_on_polyline(cut_r, orig_r)?;
    let mut slab: Vec<Vec2> = Vec::new();
    if ei == 0 {
        // foot → cut along the left, rung, cut → foot along the right.
        slab.extend_from_slice(&orig_l[..=jl]);
        slab.push(cut_l);
        slab.push(cut_r);
        for j in (0..=jr).rev() {
            slab.push(orig_r[j]);
        }
    } else {
        // cut → foot along the left, foot rung, foot → cut along the
        // right, rung back to the start.
        slab.push(cut_l);
        for j in jl + 1..=kl {
            slab.push(orig_l[j]);
        }
        for j in (jr + 1..=kr).rev() {
            slab.push(orig_r[j]);
        }
        slab.push(cut_r);
    }
    Some(slab)
}

/// The index of the first segment of `ring` whose distance to `p` is
/// within [`TRIM_TIP_EPS`] — the segment a cut point (a lerp of an
/// original segment, so the distance is float noise) lies on.
fn seg_on_polyline(p: Vec2, ring: &[Vec2]) -> Option<usize> {
    if ring.len() < 2 {
        return None;
    }
    for j in 0..ring.len() - 1 {
        if dist_pt_seg(p, ring[j], ring[j + 1]) <= TRIM_TIP_EPS {
            return Some(j);
        }
    }
    None
}

/// Is the slab EXPOSED — a grid point inside it (spacing `step`,
/// origins at the bbox min + step/2 so the grid never lands on a
/// vertex) lies in NO alive foreign fill? Raw even-odd PIP with holes
/// XORed and NO border margin (the coverage reading: a point on a host
/// border counts as covered — the border is ink/stroke territory). The
/// first exposed point short-circuits: one is enough to patch the
/// whole slab (the patch is bottom-layer; only genuine exposure shows).
fn slab_exposed(
    slab: &[Vec2],
    si: usize,
    alive: &[bool],
    final_fills: &[(Vec<Vec2>, Option<Vec<Vec2>>)],
    fill_boxes: &[(Vec2, Vec2)],
    step: f64,
) -> bool {
    if slab.len() < 3 || !(step > 0.0) || !step.is_finite() {
        return false; // nothing to sample (degenerate slab) / bad step
    }
    let (mut lo_x, mut lo_y) = (f64::INFINITY, f64::INFINITY);
    let (mut hi_x, mut hi_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &p in slab {
        if !p.x.is_finite() || !p.y.is_finite() {
            return false; // the renderers' own non-finite guard
        }
        lo_x = lo_x.min(p.x);
        lo_y = lo_y.min(p.y);
        hi_x = hi_x.max(p.x);
        hi_y = hi_y.max(p.y);
    }
    let mut x = lo_x + 0.5 * step;
    while x < hi_x {
        let mut y = lo_y + 0.5 * step;
        while y < hi_y {
            let q = Vec2::new(x, y);
            if pip_ring(q, slab) {
                let mut covered = false;
                for (bi, fill) in final_fills.iter().enumerate() {
                    if bi == si || !alive[bi] {
                        continue; // own fill (trimmed away) / dead substrate
                    }
                    let (blo, bhi) = fill_boxes[bi];
                    if q.x < blo.x || q.x > bhi.x || q.y < blo.y || q.y > bhi.y {
                        continue;
                    }
                    let mut inside = pip_ring(q, &fill.0);
                    if let Some(h) = &fill.1 {
                        inside ^= pip_ring(q, h);
                    }
                    if inside {
                        covered = true;
                        break;
                    }
                }
                if !covered {
                    return true;
                }
            }
            y += step;
        }
        x += step;
    }
    false
}

/// Is `p` strictly inside the band fill `(outer, hole)` (even-odd, the
/// renderer's fill rule; holes XORed) AND at least [`TRIM_TIP_EPS`] from
/// its border? The v5 D1 candidate test — the same test the acceptance
/// metric runs on side-stroke endpoints.
fn strictly_inside_fill(p: Vec2, outer: &[Vec2], hole: Option<&Vec<Vec2>>) -> bool {
    let mut inside = pip_ring(p, outer);
    if let Some(h) = hole {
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
    if let Some(h) = hole {
        let m = h.len();
        for i in 0..m {
            dmin = dmin.min(dist_pt_seg(p, h[i], h[(i + 1) % m]));
        }
    }
    dmin > TRIM_TIP_EPS
}

/// The fill's bounding box (the trim's cheap foot prefilter).
fn fill_bbox(fill: &(Vec<Vec2>, Option<Vec<Vec2>>)) -> (Vec2, Vec2) {
    let (mut lo_x, mut lo_y) = (f64::INFINITY, f64::INFINITY);
    let (mut hi_x, mut hi_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &p in fill.0.iter().chain(fill.1.iter().flatten()) {
        lo_x = lo_x.min(p.x);
        lo_y = lo_y.min(p.y);
        hi_x = hi_x.max(p.x);
        hi_y = hi_y.max(p.y);
    }
    (Vec2::new(lo_x, lo_y), Vec2::new(hi_x, hi_y))
}

/// One ring's bounding box (the union-exit trim's segment prefilter).
fn ring_bbox(ring: &[Vec2]) -> (Vec2, Vec2) {
    let (mut lo_x, mut lo_y) = (f64::INFINITY, f64::INFINITY);
    let (mut hi_x, mut hi_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for &p in ring {
        lo_x = lo_x.min(p.x);
        lo_y = lo_y.min(p.y);
        hi_x = hi_x.max(p.x);
        hi_y = hi_y.max(p.y);
    }
    (Vec2::new(lo_x, lo_y), Vec2::new(hi_x, hi_y))
}

/// The first UNION-EXIT crossing of the polyline `pts` walking inward
/// from its foot end: the first border crossing of any ring in
/// `rings` whose point is NOT strictly inside any foreign ALIVE fill
/// (`fills`/`boxes`, skipping the strand's own fill `skip` and every
/// deleted strand's slot). Scanning
/// runs away from the foot (start end: segment 0 = pts[0]→pts[1] first;
/// far end: the last segment first); within a segment, crossings are
/// visited in order from the foot. A crossing that lands strictly
/// inside a DIFFERENT foreign fill is rejected (overlapping hosts: the
/// first candidate border is not the union border) and the walk
/// continues. Returns (segment index, point) — the crossing lies on
/// `pts[i] → pts[i+1]` — or `None` when the polyline never reaches a
/// point outside the host union (the side is swallowed whole).
fn first_border_crossing(
    pts: &[Vec2],
    start_end: bool,
    rings: &[&[Vec2]],
    ring_boxes: &[(Vec2, Vec2)],
    owners: &[(usize, bool)], // TEMP b7
    fills: &[(Vec<Vec2>, Option<Vec<Vec2>>)],
    fill_boxes: &[(Vec2, Vec2)],
    alive: &[bool],
    skip: usize,
) -> Option<(usize, f64, Vec2)> {
    let b7 = std::env::var_os("BANDV7_TRACE").is_some(); // TEMP b7
    let k = pts.len();
    if k < 2 || rings.is_empty() {
        return None;
    }
    let order: Vec<usize> = if start_end {
        (0..k - 1).collect()
    } else {
        (0..k - 1).rev().collect()
    };
    for &i in &order {
        let (p0, p1) = (pts[i], pts[i + 1]);
        let d1 = p1 - p0;
        let slo = Vec2::new(p0.x.min(p1.x), p0.y.min(p1.y));
        let shi = Vec2::new(p0.x.max(p1.x), p0.y.max(p1.y));
        // All crossings on this segment, in order from the foot.
        let mut hits: Vec<(f64, Vec2, usize)> = Vec::new(); // TEMP b7: +ring idx
        for (ri, ring) in rings.iter().enumerate() {
            let n = ring.len();
            if n < 2 {
                continue;
            }
            let (rlo, rhi) = ring_boxes[ri];
            if shi.x < rlo.x || slo.x > rhi.x || shi.y < rlo.y || slo.y > rhi.y {
                continue; // ring bbox misses the segment
            }
            for j in 0..n {
                let (q0, q1) = (ring[j], ring[(j + 1) % n]);
                let d2 = q1 - q0;
                let den = d1.cross(d2);
                if den.abs() < 1e-12 {
                    continue; // parallel — no unique crossing
                }
                let r = q0 - p0;
                let t = r.cross(d2) / den;
                let u = r.cross(d1) / den;
                if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                    hits.push((t, p0 + d1 * t, ri));
                }
            }
        }
        hits.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        if !start_end {
            // bandv7 FIX: a far-end walk traverses each segment from
            // t=1 (the foot) toward t=0, so the hits on a segment must
            // be visited in DESCENDING t. The segment order was already
            // reversed; the within-segment order was not — the far-end
            // cut landed near the polyline's OTHER end, collapsing
            // ribbons into slivers (the M397 pattern-view regression).
            hits.reverse();
        }
        for (t, pt, ri) in hits {
            // Union-exit test: reject the crossing when it stays
            // strictly inside another foreign fill (the acceptance
            // metric's own test, so trim and metric agree).
            let mut clean = true;
            let mut rejector = usize::MAX; // TEMP b7
            for (bi, fill) in fills.iter().enumerate() {
                if bi == skip || !alive[bi] {
                    continue;
                }
                let (lo, hi) = fill_boxes[bi];
                if pt.x < lo.x || pt.x > hi.x || pt.y < lo.y || pt.y > hi.y {
                    continue;
                }
                if strictly_inside_fill(pt, &fill.0, fill.1.as_ref()) {
                    clean = false;
                    rejector = bi; // TEMP b7
                    break;
                }
            }
            if b7 {
                let (ow, oh) = owners[ri];
                eprintln!(
                    "[b7]   walk seg {i}: hit ring owner={ow} hole={oh} pt=({:.4},{:.4}) {}",
                    pt.x,
                    pt.y,
                    if clean {
                        "CLEAN -> cut".to_string()
                    } else {
                        format!("reject (inside foreign fill {rejector})")
                    }
                );
            }
            if clean {
                return Some((i, t, pt));
            }
        }
    }
    None
}

// ───────── v8 continuous-crossing side trim (the under-ink fix) ─────────

/// Parameterized side polyline for the continuous-crossing trim. An open
/// polyline covers `[0, len]` with segments `pts[i] → pts[i+1]`; a closed
/// ring's segments wrap (`pts[n-1] → pts[0]`) and its arclength is cyclic
/// modulo `len`. `cum[i]` is the cumulative length at vertex `i`, with
/// `cum[nseg] == len` (`nseg = n − 1` open, `n` closed).
struct SidePoly<'a> {
    pts: &'a [Vec2],
    closed: bool,
    cum: Vec<f64>,
    len: f64,
}

impl<'a> SidePoly<'a> {
    fn new(pts: &'a [Vec2], closed: bool) -> Self {
        let n = pts.len();
        let nseg = if closed { n } else { n.saturating_sub(1) };
        let mut cum = Vec::with_capacity(nseg + 1);
        cum.push(0.0);
        for i in 0..nseg {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            cum.push(cum[i] + (b - a).length());
        }
        let len = cum[nseg];
        Self {
            pts,
            closed,
            cum,
            len,
        }
    }

    fn nseg(&self) -> usize {
        self.cum.len() - 1
    }

    fn seg(&self, i: usize) -> (Vec2, Vec2) {
        let n = self.pts.len();
        (self.pts[i], self.pts[(i + 1) % n])
    }

    /// Point at unwrapped arclength `s`: open clamped to `[0, len]`,
    /// closed taken modulo `len`.
    fn at(&self, s: f64) -> Vec2 {
        if self.len <= 0.0 {
            return self.pts[0];
        }
        let s = if self.closed {
            s.rem_euclid(self.len)
        } else {
            s.clamp(0.0, self.len)
        };
        let i = self
            .cum
            .partition_point(|&c| c <= s)
            .saturating_sub(1)
            .min(self.nseg() - 1);
        let den = self.cum[i + 1] - self.cum[i];
        let t = if den > 0.0 {
            ((s - self.cum[i]) / den).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (a, b) = self.seg(i);
        a + (b - a) * t
    }

    /// Original vertices whose unwrapped arclength lies strictly inside
    /// `(a, b)` (closed rings repeat every `len`), in traversal order.
    fn vertices_between(&self, a: f64, b: f64) -> Vec<Vec2> {
        const TOL: f64 = 1e-12;
        let reps: &[i32] = if self.closed { &[-1, 0, 1] } else { &[0] };
        let mut hits: Vec<(f64, Vec2)> = Vec::new();
        for &r in reps {
            let off = r as f64 * self.len;
            for (k, &p) in self.pts.iter().enumerate() {
                let pos = self.cum[k] + off;
                if pos > a + TOL && pos < b - TOL {
                    hits.push((pos, p));
                }
            }
        }
        hits.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
        hits.into_iter().map(|(_, p)| p).collect()
    }

    /// The sub-polyline of the unwrapped arc `[a, b]` (endpoints included,
    /// original interior vertices kept, consecutive duplicates dropped).
    fn sub(&self, a: f64, b: f64) -> Vec<Vec2> {
        const TOL: f64 = 1e-12;
        let mut out: Vec<Vec2> = Vec::new();
        out.push(self.at(a));
        for p in self.vertices_between(a, b) {
            if (p - *out.last().unwrap()).length() > TOL {
                out.push(p);
            }
        }
        let pb = self.at(b);
        if (pb - *out.last().unwrap()).length() > TOL {
            out.push(pb);
        }
        out
    }
}

/// All border-crossing arclength events of the side polyline `poly` with
/// the foreign alive fill rings in the union stream (`stream_rings` /
/// `stream_boxes` / `stream_owners`; the owner's own rings are skipped).
/// Events are in `[0, len]` (a closed ring's wrap lands at `0`/`len`).
fn side_ring_events(
    poly: &SidePoly<'_>,
    stream_rings: &[&[Vec2]],
    stream_boxes: &[(Vec2, Vec2)],
    stream_owners: &[usize],
    owner: usize,
) -> Vec<f64> {
    let mut events: Vec<f64> = Vec::new();
    for i in 0..poly.nseg() {
        let (p0, p1) = poly.seg(i);
        let d1 = p1 - p0;
        let slo = Vec2::new(p0.x.min(p1.x), p0.y.min(p1.y));
        let shi = Vec2::new(p0.x.max(p1.x), p0.y.max(p1.y));
        for (ri, ring) in stream_rings.iter().enumerate() {
            if stream_owners[ri] == owner {
                continue;
            }
            let n = ring.len();
            if n < 2 {
                continue;
            }
            let (rlo, rhi) = stream_boxes[ri];
            if shi.x < rlo.x || slo.x > rhi.x || shi.y < rlo.y || slo.y > rhi.y {
                continue;
            }
            for j in 0..n {
                let (q0, q1) = (ring[j], ring[(j + 1) % n]);
                let d2 = q1 - q0;
                let den = d1.cross(d2);
                if den.abs() < 1e-12 {
                    continue;
                }
                let r = q0 - p0;
                let t = r.cross(d2) / den;
                let u = r.cross(d1) / den;
                if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                    events.push(poly.cum[i] + t * (poly.cum[i + 1] - poly.cum[i]));
                }
            }
        }
    }
    events.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    events.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    events
}

/// The trim/acceptance predicate: `pt` lies strictly inside NO foreign
/// ALIVE fill (the phase-3 [`first_border_crossing`] union-exit test —
/// the same test the registry orphan-stroke-tip metric runs, so a cut
/// endpoint accepted here cannot be flagged there).
fn point_clean_of_foreign_fills(
    pt: Vec2,
    fills: &[(Vec<Vec2>, Option<Vec<Vec2>>)],
    fill_boxes: &[(Vec2, Vec2)],
    alive: &[bool],
    owner: usize,
) -> bool {
    for (bi, fill) in fills.iter().enumerate() {
        if bi == owner || !alive[bi] {
            continue;
        }
        let (lo, hi) = fill_boxes[bi];
        if pt.x < lo.x || pt.x > hi.x || pt.y < lo.y || pt.y > hi.y {
            continue;
        }
        if strictly_inside_fill(pt, &fill.0, fill.1.as_ref()) {
            return false;
        }
    }
    true
}

/// Solve `c0 + c1·t ≤ 0` on `[lo, hi]`: the interval where a linear
/// function is non-positive (`None` when it never is, or is all of
/// `[lo, hi]` — the boundary of a half-plane clipped to a segment).
fn linear_le(c0: f64, c1: f64, lo: f64, hi: f64) -> Option<(f64, f64)> {
    if c1.abs() <= 1e-15 {
        return if c0 <= 0.0 { Some((lo, hi)) } else { None };
    }
    let root = -c0 / c1;
    if c1 > 0.0 {
        // t ≤ root
        if root < lo - 1e-15 {
            None
        } else {
            Some((lo, root.min(hi)))
        }
    } else {
        // t ≥ root
        if root > hi + 1e-15 {
            None
        } else {
            Some((root.max(lo), hi))
        }
    }
}

/// Parameters `t ∈ [0, 1]` on the segment `a + t·(b−a)` where the point
/// lies within `r` of `center` (`|w + t·v|² ≤ r²`).
fn seg_disk_t(a: Vec2, v: Vec2, qa: f64, center: Vec2, r: f64) -> Option<(f64, f64)> {
    let w = a - center;
    let qb = 2.0 * v.dot(w);
    let qc = w.dot(w) - r * r;
    let disc = qb * qb - 4.0 * qa * qc;
    if disc < 0.0 {
        return None;
    }
    let sq = disc.sqrt();
    let t0 = (-qb - sq) / (2.0 * qa);
    let t1 = (-qb + sq) / (2.0 * qa);
    let lo = t0.max(0.0);
    let hi = t1.min(1.0);
    if hi > lo {
        Some((lo, hi))
    } else {
        None
    }
}

/// Parameters `t ∈ [0, 1]` on the side segment `a→b` whose point lies in
/// the capsule of radius `r` around the fill-ring edge `e0→e1` — the
/// Minkowski dilation of the edge by the stroke half-width `lh` (the
/// slab between the edge endpoints' perpendiculars clipped to the edge,
/// plus the two end disks). Up to three t-intervals.
fn seg_capsule_t(a: Vec2, b: Vec2, e0: Vec2, e1: Vec2, r: f64, out: &mut Vec<(f64, f64)>) {
    let v = b - a;
    let qa = v.dot(v);
    if qa < 1e-24 {
        return;
    }
    let e = e1 - e0;
    let l2 = e.dot(e);
    if l2 < 1e-24 {
        if let Some(iv) = seg_disk_t(a, v, qa, e0, r) {
            out.push(iv);
        }
        return;
    }
    let el = l2.sqrt();
    let u = Vec2::new(e.x / el, e.y / el);
    let n = Vec2::new(-u.y, u.x);
    let w = a - e0;
    let f0 = w.dot(n);
    let f1 = v.dot(n);
    let g0 = w.dot(u);
    let g1 = v.dot(u);
    let f_hi = linear_le(f0 - r, f1, 0.0, 1.0); // f ≤ r
    let f_lo = linear_le(-f0 - r, -f1, 0.0, 1.0); // -f ≤ r
    let g_hi = linear_le(g0 - el, g1, 0.0, 1.0); // g ≤ el
    let g_lo = linear_le(-g0, -g1, 0.0, 1.0); // 0 ≤ g
    if let (Some(a1), Some(a2), Some(a3), Some(a4)) = (f_hi, f_lo, g_hi, g_lo) {
        let lo = a1.0.max(a2.0).max(a3.0).max(a4.0);
        let hi = a1.1.min(a2.1).min(a3.1).min(a4.1);
        if hi > lo {
            out.push((lo, hi));
        }
    }
    for c in [e0, e1] {
        if let Some(iv) = seg_disk_t(a, v, qa, c, r) {
            out.push(iv);
        }
    }
}

/// Rendered fill geometry for the shallow-clamp hazard path: the output
/// loop's regularization (open self-intersecting fills → boundary loops:
/// outer plus extra holes) applied ahead of the trim, so the hazard
/// region and the union-exit predicate measure the RENDERED fill — the
/// geometry the orphan-stroke-tip metric checks — rather than the raw
/// self-crossing ring (whose stray internal edges would poison the
/// border-distance test and let a cut end stop inside the rendered fill).
/// Cloned rings; built only when the plan carries a shallow clamp.
struct RenderFills {
    /// Per strand slot: (outer ring, hole rings); dead slots are empty.
    fills: Vec<(Vec<Vec2>, Vec<Vec<Vec2>>)>,
    fill_boxes: Vec<(Vec2, Vec2)>,
    /// Flattened rendered-ring stream (all alive fills' outer + holes).
    pool: Vec<Vec<Vec2>>,
    boxes: Vec<(Vec2, Vec2)>,
    owners: Vec<usize>,
}

fn render_fills(
    fills: &[(Vec<Vec2>, Option<Vec<Vec2>>)],
    alive: &[bool],
    strands: &[Strand],
) -> RenderFills {
    let mut out = RenderFills {
        fills: Vec::with_capacity(fills.len()),
        fill_boxes: Vec::with_capacity(fills.len()),
        pool: Vec::new(),
        boxes: Vec::new(),
        owners: Vec::new(),
    };
    for bi in 0..fills.len() {
        if !alive[bi] {
            out.fills.push((Vec::new(), Vec::new()));
            out.fill_boxes.push((Vec2::new(f64::INFINITY, f64::INFINITY), Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY)));
            continue;
        }
        let (ref outer0, ref hole0) = fills[bi];
        let (outer, holes): (Vec<Vec2>, Vec<Vec<Vec2>>) =
            if !strands[bi].closed && hole0.is_none() {
                match regularize_open_ring(outer0) {
                    Some((o, hs)) => (o, hs),
                    None => (outer0.clone(), Vec::new()),
                }
            } else {
                (outer0.clone(), hole0.iter().cloned().collect())
            };
        let mut lo_pt = Vec2::new(f64::INFINITY, f64::INFINITY);
        let mut hi_pt = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in outer.iter().chain(holes.iter().flatten()) {
            lo_pt.x = lo_pt.x.min(p.x);
            lo_pt.y = lo_pt.y.min(p.y);
            hi_pt.x = hi_pt.x.max(p.x);
            hi_pt.y = hi_pt.y.max(p.y);
        }
        out.fill_boxes.push((lo_pt, hi_pt));
        // Push this fill's rendered rings into the flattened stream.
        let (rlo, rhi) = ring_bbox(&outer);
        out.pool.push(outer.clone());
        out.boxes.push((rlo, rhi));
        out.owners.push(bi);
        for h in &holes {
            let (rlo, rhi) = ring_bbox(h);
            out.pool.push(h.clone());
            out.boxes.push((rlo, rhi));
            out.owners.push(bi);
        }
        out.fills.push((outer, holes));
    }
    out
}

/// Raw even-odd containment against a rendered fill (outer XOR holes).
fn rendered_contains(pt: Vec2, outer: &[Vec2], holes: &[Vec<Vec2>]) -> bool {
    let mut inside = pip_ring(pt, outer);
    for h in holes {
        inside ^= pip_ring(pt, h);
    }
    inside
}

/// The trim/acceptance predicate over RENDERED fills: `pt` lies strictly
/// inside NO foreign ALIVE rendered fill (outer XOR holes, with the
/// border distance taken to all of the fill's rendered rings).
fn point_clean_of_rendered_fills(
    pt: Vec2,
    rendered: &RenderFills,
    alive: &[bool],
    owner: usize,
) -> bool {
    for (bi, (outer, holes)) in rendered.fills.iter().enumerate() {
        if bi == owner || !alive[bi] {
            continue;
        }
        let (lo, hi) = rendered.fill_boxes[bi];
        if pt.x < lo.x || pt.x > hi.x || pt.y < lo.y || pt.y > hi.y {
            continue;
        }
        let mut inside = pip_ring(pt, outer);
        for h in holes {
            inside ^= pip_ring(pt, h);
        }
        if !inside {
            continue;
        }
        let mut dmin = f64::INFINITY;
        let n = outer.len();
        for i in 0..n {
            dmin = dmin.min(dist_pt_seg(pt, outer[i], outer[(i + 1) % n]));
        }
        for h in holes {
            let m = h.len();
            for i in 0..m {
                dmin = dmin.min(dist_pt_seg(pt, h[i], h[(i + 1) % m]));
            }
        }
        if dmin > TRIM_TIP_EPS {
            return false;
        }
    }
    true
}

/// Union-exit scan outward from `from` over border-crossing events
/// `events`, stopping at the first event whose point is `clean`. Only the
/// events one full cycle away are candidates for a closed ring; an open
/// polyline's remaining end is the terminal candidate.
fn scan_union_exit<F: Fn(Vec2) -> bool>(
    poly: &SidePoly<'_>,
    closed: bool,
    events: &[f64],
    clean: &F,
    from: f64,
    rightward: bool,
) -> Option<f64> {
    let len = poly.len;
    let reach = if closed {
        len
    } else if rightward {
        len - from
    } else {
        from
    };
    let mut cand: Vec<f64> = Vec::new();
    let shifts: &[f64] = if closed { &[-len, 0.0, len] } else { &[0.0] };
    for &e in events {
        for &sh in shifts {
            let v = e + sh;
            let ok = if rightward {
                v > from + 1e-12 && v <= from + reach + 1e-12
            } else {
                v < from - 1e-12 && v >= from - reach - 1e-12
            };
            if ok {
                cand.push(v);
            }
        }
    }
    cand.sort_by(|a, b| {
        if rightward {
            a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
        } else {
            b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal)
        }
    });
    cand.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    for v in cand {
        if clean(poly.at(v)) {
            return Some(v);
        }
    }
    None
}

/// Extend a cut end at unwrapped arclength `v` outward to a clean point:
/// `v` itself when clean, else the first union-exit event, else the
/// polyline end (wrapped once for a closed ring).
fn extend_cut_end<F: Fn(Vec2) -> bool>(
    poly: &SidePoly<'_>,
    closed: bool,
    events: &[f64],
    clean: &F,
    v: f64,
    rightward: bool,
) -> f64 {
    let len = poly.len;
    if clean(poly.at(v)) {
        v
    } else if let Some(w) = scan_union_exit(poly, closed, events, clean, v, rightward) {
        w
    } else if closed {
        if rightward {
            v + len
        } else {
            v - len
        }
    } else if rightward {
        len
    } else {
        0.0
    }
}

/// Continuous-crossing side trim (the under-ink fix) for ONE side
/// polyline `ring` of strand `owner`: `clamps` are that strand's recorded
/// clamp-skipped crossings as `(p, t_o)` — crossing point and over-axis
/// unit direction (the higher strand's travel direction).
///
/// At a clamp-skipped crossing no erase quad and no over patch exist, and
/// the side strokes paint AFTER every fill: the lower strand's dark side
/// stroke runs raw across the higher band's fill. The trim cuts the
/// lower strand's side polyline with one of two treatments, chosen by the
/// crossing angle sine in `clamp_meta` (parallel to `clamps`: the over
/// strand's fill slot and the crossing sine):
///
/// * **deep** (`sin ≥ CONTINUOUS_TRIM_DEEP_MIN_SIN`): the byte-identical
///   chord cut inside the higher band's stroke-spanning strip
///   `|lat_o| ≤ d + lh` (so the round cap of the cut stroke end sinks
///   dark-on-dark into the higher band's own side stroke);
/// * **shallow** (`sin < CONTINUOUS_TRIM_DEEP_MIN_SIN`): the fill-hazard
///   cut — only the side ink whose stroke actually touches the over
///   band's fill, i.e. the points inside the fill OR within the stroke
///   half-width `lh` of its ring (the capsule around every fill-ring
///   edge and the fill interior itself). The deep chord at a shallow
///   crossing is `2·(d+lh)/sin ≥ 6.7·(d+lh)` and shreds the side lines;
///   the hazard region is exactly the exposed ink, so nothing outside the
///   fill is cut except the stroke shell needed to seat the cut ends.
///
/// Each cut end then walks outward to the first UNION-EXIT border
/// crossing of the foreign alive fills (the phase-3 trim's own law, so
/// every new fragment endpoint is clean for the orphan-stroke-tip
/// metric). Events are found in the polyline's arclength parameter;
/// intervals from several clamps (both treatments) are merged before
/// cutting.
///
/// Returns the surviving fragments in traversal order: an untouched
/// polyline keeps its `closed` flag; a cut polyline's fragments are open;
/// a polyline swallowed by the foreign union yields none. Deterministic
/// and plan-order driven (the plan-lower strand is the under pass — the
/// same order the fills paint in).
fn trim_side_continuous(
    ring: &[Vec2],
    closed: bool,
    owner: usize,
    clamps: &[(Vec2, Vec2)],
    clamp_meta: &[(usize, f64)],
    d: f64,
    lh: f64,
    fills: &[(Vec<Vec2>, Option<Vec<Vec2>>)],
    fill_boxes: &[(Vec2, Vec2)],
    alive: &[bool],
    stream_rings: &[&[Vec2]],
    stream_boxes: &[(Vec2, Vec2)],
    stream_owners: &[usize],
    render: Option<&RenderFills>,
) -> Vec<(Vec<Vec2>, bool)> {
    if clamps.is_empty() || ring.len() < 2 {
        return vec![(ring.to_vec(), closed)];
    }
    let poly = SidePoly::new(ring, closed);
    let len = poly.len;
    if !(len > 1e-12) {
        return vec![(ring.to_vec(), closed)];
    }
    let hu = d + lh;
    let events_all = side_ring_events(&poly, stream_rings, stream_boxes, stream_owners, owner);
    let clean = |pt: Vec2| point_clean_of_foreign_fills(pt, fills, fill_boxes, alive, owner);
    let mut intervals: Vec<(f64, f64)> = Vec::new();
    let mut whole = false;
    // Shallow clamps: the union of over fills whose fill-hazard applies.
    let mut shallow_his: Vec<usize> = Vec::new();
    for (idx, &(p, t_o)) in clamps.iter().enumerate() {
        let (hi_idx, sin) = clamp_meta
            .get(idx)
            .copied()
            .unwrap_or((usize::MAX, 0.0));
        if sin < CONTINUOUS_TRIM_DEEP_MIN_SIN {
            if hi_idx < fills.len()
                && alive[hi_idx]
                && hi_idx != owner
                && !shallow_his.contains(&hi_idx)
            {
                shallow_his.push(hi_idx);
            }
            continue;
        }
        let n_o = Vec2::new(-t_o.y, t_o.x);
        // Nearest arclength on this side polyline to the crossing point.
        let mut best = (f64::INFINITY, 0usize, 0.0f64);
        for i in 0..poly.nseg() {
            let (a, b) = poly.seg(i);
            let ab = b - a;
            let l2 = ab.dot(ab);
            let t = if l2 > 0.0 {
                ((p - a).dot(ab) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let q = a + ab * t;
            let dist = (q - p).length();
            if dist < best.0 {
                best = (dist, i, t);
            }
        }
        let s_star = poly.cum[best.1] + best.2 * (poly.cum[best.1 + 1] - poly.cum[best.1]);
        // Strip-boundary events |lat_o| = hu along the polyline (lat_o is
        // linear on each straight segment).
        let mut cuts: Vec<f64> = Vec::new();
        for i in 0..poly.nseg() {
            let (a, b) = poly.seg(i);
            let la = (a - p).dot(n_o);
            let lb = (b - p).dot(n_o);
            let den = lb - la;
            if den.abs() <= 1e-15 {
                continue;
            }
            for target in [-hu, hu] {
                let t = (target - la) / den;
                if t > 0.0 && t < 1.0 {
                    cuts.push(poly.cum[i] + t * (poly.cum[i + 1] - poly.cum[i]));
                }
            }
        }
        cuts.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
        cuts.dedup_by(|x, y| (*x - *y).abs() < 1e-9);
        // Candidate inside-strip intervals: a closed ring's wrap interval
        // ends at cuts[0] + len; an open polyline includes its two ends;
        // no boundary event at all means the polyline is wholly in/out.
        let mut cands: Vec<(f64, f64)> = Vec::new();
        if cuts.is_empty() {
            let lat = (poly.at(s_star) - p).dot(n_o).abs();
            if lat <= hu {
                cands.push((0.0, len));
            }
        } else if closed {
            for k in 0..cuts.len() {
                let c0 = cuts[k];
                let c1 = if k + 1 < cuts.len() {
                    cuts[k + 1]
                } else {
                    cuts[0] + len
                };
                cands.push((c0, c1));
            }
        } else {
            let mut bounds = vec![0.0];
            bounds.extend_from_slice(&cuts);
            bounds.push(len);
            for k in 0..bounds.len() - 1 {
                cands.push((bounds[k], bounds[k + 1]));
            }
        }
        // Pick the inside-strip interval nearest `s_star` (cyclic distance).
        let mut chosen: Option<(f64, f64)> = None;
        let mut best_dist = f64::INFINITY;
        for (c0, c1) in cands {
            if c1 - c0 <= 1e-12 {
                continue;
            }
            let pm = poly.at(0.5 * (c0 + c1));
            if (pm - p).dot(n_o).abs() > hu + 1e-9 {
                continue;
            }
            let mut d_cyc = f64::INFINITY;
            let shifts: &[f64] = if closed { &[-len, 0.0, len] } else { &[0.0] };
            for &sh in shifts {
                let (a, b) = (c0 + sh, c1 + sh);
                let dd = if s_star < a {
                    a - s_star
                } else if s_star > b {
                    s_star - b
                } else {
                    0.0
                };
                if dd < d_cyc {
                    d_cyc = dd;
                }
            }
            if d_cyc < best_dist {
                best_dist = d_cyc;
                chosen = Some((c0, c1));
            }
        }
        let Some((c0, c1)) = chosen else { continue };
        if c1 - c0 >= len - 1e-9 {
            continue; // wholly inside the opposing strip: leave the side
        }
        let lhs = extend_cut_end(&poly, closed, &events_all, &clean, c0, false);
        let rhs = extend_cut_end(&poly, closed, &events_all, &clean, c1, true);
        if rhs - lhs >= len - 1e-9 {
            whole = true;
            break;
        }
        let l = lhs.rem_euclid(len);
        let r = l + (rhs - lhs);
        if r <= len + 1e-9 {
            intervals.push((l, r.min(len)));
        } else {
            intervals.push((l, len));
            intervals.push((0.0, (r - len).min(len)));
        }
    }
    // Shallow-clamp fill-hazard treatment: the side polyline is cut where
    // its stroke (radius lh) can touch the over band's RENDERED fill — the
    // fill interior OR the capsule around any fill-ring edge — merged,
    // then each cut end walks outward to the foreign-fill union border.
    if !whole && !shallow_his.is_empty() {
        let rendered = render.expect("rendered fills built when a shallow clamp is present");
        let mut hi_rings: Vec<&[Vec2]> = Vec::new();
        let mut hi_boxes: Vec<(Vec2, Vec2)> = Vec::new();
        let mut hi_owners: Vec<usize> = Vec::new();
        for &hi_idx in &shallow_his {
            let (outer, holes) = &rendered.fills[hi_idx];
            let (lo, hi_b) = ring_bbox(outer);
            hi_rings.push(outer.as_slice());
            hi_boxes.push((lo, hi_b));
            hi_owners.push(hi_idx);
            for h in holes {
                let (lo, hi_b) = ring_bbox(h);
                hi_rings.push(h.as_slice());
                hi_boxes.push((lo, hi_b));
                hi_owners.push(hi_idx);
            }
        }
        // Raw fill-interior intervals: ring-crossing events against the
        // over fills' rendered rings; a piece is inside when its midpoint
        // is in any over fill (even-odd outer XOR holes).
        let hazard_events = side_ring_events(&poly, &hi_rings, &hi_boxes, &hi_owners, owner);
        let mut hz_raw: Vec<(f64, f64)> = Vec::new();
        let mut bounds: Vec<f64> = Vec::with_capacity(hazard_events.len() + 2);
        bounds.push(0.0);
        bounds.extend_from_slice(&hazard_events);
        bounds.push(len);
        for k in 0..bounds.len().saturating_sub(1) {
            let (a, b) = (bounds[k], bounds[k + 1]);
            if b - a <= 1e-12 {
                continue;
            }
            let pm = poly.at(0.5 * (a + b));
            let inside_any = shallow_his.iter().any(|&hi_idx| {
                let (outer, holes) = &rendered.fills[hi_idx];
                rendered_contains(pm, outer, holes)
            });
            if inside_any {
                hz_raw.push((a, b));
            }
        }
        // Capsule intervals around every over fill's rendered ring edges
        // (the stroke-width shell: side ink within lh of the fill boundary
        // would paint over the fill, so it is exposed ink too).
        let mut caps_t: Vec<(f64, f64)> = Vec::new();
        for ring in hi_rings.iter() {
            let n = ring.len();
            if n < 2 {
                continue;
            }
            for j in 0..n {
                let (e0, e1) = (ring[j], ring[(j + 1) % n]);
                let elo = Vec2::new(e0.x.min(e1.x), e0.y.min(e1.y));
                let ehi = Vec2::new(e0.x.max(e1.x), e0.y.max(e1.y));
                for i in 0..poly.nseg() {
                    let (a, b) = poly.seg(i);
                    // Cheap edge/side bounding-box reject (expanded by lh).
                    if b.x.max(a.x) + lh < elo.x
                        || a.x.min(b.x) - lh > ehi.x
                        || b.y.max(a.y) + lh < elo.y
                        || a.y.min(b.y) - lh > ehi.y
                    {
                        continue;
                    }
                    caps_t.clear();
                    seg_capsule_t(a, b, e0, e1, lh, &mut caps_t);
                    for &(t0, t1) in &caps_t {
                        if t1 - t0 <= 1e-15 {
                            continue;
                        }
                        let s0 = poly.cum[i] + t0 * (poly.cum[i + 1] - poly.cum[i]);
                        let s1 = poly.cum[i] + t1 * (poly.cum[i + 1] - poly.cum[i]);
                        if s1 - s0 > 1e-12 {
                            hz_raw.push((s0.min(len), s1.min(len)));
                        }
                    }
                }
            }
        }
        // Merge the hazard intervals (touching within 1e-9) before the
        // union-exit extension walks each end to a clean border point,
        // tested against the rendered fill union (the orphan-tip metric's
        // own geometry).
        hz_raw.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut hz: Vec<(f64, f64)> = Vec::new();
        for (l0, r0) in hz_raw {
            let l0 = l0.clamp(0.0, len);
            let r0 = r0.clamp(0.0, len);
            if r0 - l0 <= 1e-12 {
                continue;
            }
            if let Some(last) = hz.last_mut() {
                if l0 <= last.1 + 1e-9 {
                    last.1 = last.1.max(r0);
                    continue;
                }
            }
            hz.push((l0, r0));
        }
        let all_h_rings: Vec<&[Vec2]> = rendered.pool.iter().map(|r| r.as_slice()).collect();
        let h_events_all =
            side_ring_events(&poly, &all_h_rings, &rendered.boxes, &rendered.owners, owner);
        let clean_h = |pt: Vec2| point_clean_of_rendered_fills(pt, &rendered, alive, owner);
        for (a, b) in hz {
            let lhs = extend_cut_end(&poly, closed, &h_events_all, &clean_h, a, false);
            let rhs = extend_cut_end(&poly, closed, &h_events_all, &clean_h, b, true);
            if rhs - lhs >= len - 1e-9 {
                whole = true;
                break;
            }
            let l = lhs.rem_euclid(len);
            let r = l + (rhs - lhs);
            if r <= len + 1e-9 {
                intervals.push((l, r.min(len)));
            } else {
                intervals.push((l, len));
                intervals.push((0.0, (r - len).min(len)));
            }
        }
    }
    if whole {
        return Vec::new();
    }
    if intervals.is_empty() {
        return vec![(ring.to_vec(), closed)];
    }
    intervals.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (l, r) in intervals {
        let l = l.clamp(0.0, len);
        let r = r.clamp(0.0, len);
        if r - l <= 1e-12 {
            continue;
        }
        if let Some(last) = merged.last_mut() {
            if l <= last.1 + 1e-9 {
                last.1 = last.1.max(r);
                continue;
            }
        }
        merged.push((l, r));
    }
    if merged.is_empty() {
        return vec![(ring.to_vec(), closed)];
    }
    if merged.len() == 1 && merged[0].0 <= 1e-9 && merged[0].1 >= len - 1e-9 {
        return Vec::new();
    }
    let mut out: Vec<(Vec<Vec2>, bool)> = Vec::new();
    if closed {
        let m = merged.len();
        for k in 0..m {
            let a = merged[k].1;
            let b = if k + 1 < m {
                merged[k + 1].0
            } else {
                merged[0].0 + len
            };
            if b - a > 1e-9 {
                let frag = poly.sub(a, b);
                if frag.len() >= 2 {
                    out.push((frag, false));
                }
            }
        }
    } else {
        let mut prev = 0.0;
        for &(l, r) in &merged {
            if l - prev > 1e-9 {
                let frag = poly.sub(prev, l);
                if frag.len() >= 2 {
                    out.push((frag, false));
                }
            }
            prev = r;
        }
        if len - prev > 1e-9 {
            let frag = poly.sub(prev, len);
            if frag.len() >= 2 {
                out.push((frag, false));
            }
        }
    }
    if out.is_empty() {
        return Vec::new();
    }
    out
}

/// Preconditions for interlace (§3.7.3): the core map must be 2/4-valent
/// with straight pairing (Kaplan's regime), every core crossing crossed by
/// exactly two strand passes, and the alternation system must be
/// consistent. Each failure is an honest error — the audit showed these
/// are real properties of the angle, not numerical noise.
fn check_interlace(
    m: &WallMap,
    core: &[bool],
    at: &[Vec<(usize, usize)>],
    style: Decoration,
    med: Option<&MedallionContext<'_>>,
) -> Result<(), DecorationError> {
    let n = m.pts.len();
    // degree-1 exits or ray end-caps in the core
    let opens: Vec<usize> = (0..n)
        .filter(|&v| core[v] && matches!(m.kind[v], VKind::Exit | VKind::Corner))
        .collect();
    if !opens.is_empty() {
        let w = m.pts[opens[0]];
        return Err(deco_err_w(med, style, format!(
            "{n0} open wall end(s) inside the view (degree-1 exits or ray \
             end-caps, e.g. at ({x:.3}, {y:.3})) — strands do not close into \
             a weave at this angle; generic contact angles give open strands, \
             a classic angle (e.g. 45° on squares, 60° on hexagonal hosts) \
             is required",
            n0 = opens.len(),
            x = w.x,
            y = w.y
        ), w));
    }
    let odds: Vec<usize> = (0..n)
        .filter(|&v| core[v] && m.deg(v) % 2 == 1 && m.deg(v) >= 3)
        .collect();
    if !odds.is_empty() {
        let w = m.pts[odds[0]];
        return Err(deco_err(style, format!(
            "{} odd-degree vertex/vertices inside the view (e.g. at ({:.3}, {:.3})) \
             — interlace needs 2- and 4-valent crossings only",
            odds.len(),
            w.x,
            w.y
        )));
    }
    let bads: Vec<usize> = (0..n)
        .filter(|&v| core[v] && m.kind[v] == VKind::Bad)
        .collect();
    if !bads.is_empty() {
        let w = m.pts[bads[0]];
        return Err(deco_err(style, format!(
            "{} crossing(s) whose wall pieces do not pair into straight strands \
             inside the view (e.g. at ({:.3}, {:.3}))",
            bads.len(),
            w.x,
            w.y
        )));
    }
    let not2: Vec<usize> = (0..n)
        .filter(|&v| {
            core[v] && m.kind[v] == VKind::Joint && m.deg(v) >= 4 && at[v].len() != 2
        })
        .collect();
    if !not2.is_empty() {
        let w = m.pts[not2[0]];
        return Err(deco_err(style, format!(
            "{} crossing(s) are not crossed by exactly two strands inside the \
             view (e.g. at ({:.3}, {:.3})) — multi-strand crossings have no \
             total over/under order",
            not2.len(),
            w.x,
            w.y
        )));
    }
    Ok(())
}

/// Solve the strand-seed bits: at a crossing where strands s1, s2 meet at
/// positions p1, p2, exactly one is over ⇒ `x[s1] ^ x[s2] = 1 ^ (p1&1) ^
/// (p2&1)`; a self-crossing requires the two passes to differ. Over at
/// position i on strand s is then `x[s] ^ (i & 1)` — alternation holds by
/// construction.
fn parity_seeds(
    m: &WallMap,
    strands: &[Strand],
    at: &[Vec<(usize, usize)>],
    style: Decoration,
) -> Result<Vec<bool>, DecorationError> {
    let mut uf = ParityUf::new(strands.len());
    for v in 0..m.pts.len() {
        if m.deg(v) < 4 || at[v].len() != 2 {
            continue;
        }
        let (s1, p1) = at[v][0];
        let (s2, p2) = at[v][1];
        if s1 == s2 {
            if (p1 ^ p2) & 1 == 0 {
                let w = m.pts[v];
                return Err(deco_err(
                    style,
                    format!(
                        "a strand crosses itself in phase at ({:.3}, {:.3}) — \
                         over/under cannot alternate consistently",
                        w.x, w.y
                    ),
                ));
            }
            continue;
        }
        if !uf.unite(s1, s2, ((p1 ^ p2) & 1) == 0) {
            return Err(deco_err(
                style,
                "strand parity is inconsistent: the over/under alternation closes \
                 into a contradiction — this is a property of the substrate and \
                 angle, not a numerical failure"
                    .to_string(),
            ));
        }
    }
    let mut seeds = Vec::with_capacity(strands.len());
    for s in 0..strands.len() {
        seeds.push(uf.find(s).1);
    }
    Ok(seeds)
}

/// Round-9 stray-over-line fix: clip one over-line segment of half-length
/// `half_t` along `t_o` starting at `pc + n_o·(sign·d)` to the actual
/// over-band side polyline reach through the crossing. The side line is
/// the contiguous collinear run of `side_poly` containing the crossing
/// (projection 0); a corner mitre vertex caps the straight run, so the
/// over line can never protrude past a near corner into the face/band
/// interior as a butt-capped stray stroke. Returns `None` when no
/// collinear side run is found (caller keeps the original segment).
fn clipped_over_line_to_side(
    pc: Vec2,
    t_o: Vec2,
    n_o: Vec2,
    side_poly: &[Vec2],
    d: f64,
    sign: f64,
    half_t: f64,
) -> Option<(Vec2, Vec2)> {
    let n = side_poly.len();
    if n < 2 {
        return None;
    }
    let line_lat = sign * d;
    // Collinearity tolerance in world units: offset arithmetic keeps the
    // straight side run machine-precision collinear; 1e-5 absorbs any
    // float noise on long runs without admitting a real corner turn.
    let tol = 1e-5;
    let mut on = vec![false; n];
    let mut ts = vec![0.0f64; n];
    for i in 0..n {
        let rel = side_poly[i] - pc;
        let lat = rel.dot(n_o);
        let t = rel.dot(t_o);
        if (lat - line_lat).abs() <= tol {
            on[i] = true;
            ts[i] = t;
        }
    }
    // Open side polylines have n-1 segments; collect those whose both
    // endpoints lie on the line and whose projection interval covers or
    // touches the crossing (t = 0).
    let eps0 = 1e-6;
    let mut covering: Vec<usize> = Vec::new();
    let m_segs = n - 1;
    for i in 0..m_segs {
        let (ta, tb) = (ts[i], ts[i + 1]);
        if on[i] && on[i + 1] && ta.min(tb) <= eps0 && ta.max(tb) >= -eps0 {
            covering.push(i);
        }
    }
    if covering.is_empty() {
        return None;
    }
    // Walk outward from every covering segment along contiguous collinear
    // segments, keeping the union of their vertex projections.
    let mut tmin = f64::INFINITY;
    let mut tmax = f64::NEG_INFINITY;
    for &si in &covering {
        let mut lo = si;
        while lo > 0 && on[lo - 1] && on[lo] {
            lo -= 1;
        }
        let mut hi = si;
        while hi + 1 < m_segs && on[hi + 1] && on[hi + 2] {
            hi += 1;
        }
        for k in lo..=hi + 1 {
            tmin = tmin.min(ts[k]);
            tmax = tmax.max(ts[k]);
        }
    }
    if !tmin.is_finite() || !tmax.is_finite() {
        return None;
    }
    let a_t = (-half_t).max(tmin);
    let b_t = half_t.min(tmax);
    if a_t > b_t + 1e-9 {
        return None;
    }
    let a = pc + t_o * a_t + n_o * line_lat;
    let b = pc + t_o * b_t + n_o * line_lat;
    Some((a, b))
}

/// The break at one crossing: under-strand direction `vu`, over-strand
/// direction `vo`, the erase quad centred at `center` (the crossing point —
/// `m.pts[v]` for a J2 X, or the displaced point for a round-7 synthetic k≥3
/// joint crossing), and `over_anchor` a point on the TRUE over-axis (the over
/// band's centre line through the crossing vertex, `m.pts[v]`).
///
/// Round-8 cover fix: the patch and the over lines are built about the
/// projection of `center` onto the over axis (`over_anchor + t_o·((center −
/// over_anchor)·t_o)`), so a displaced break — whose erase quad rides the
/// under strand — still paints the over band exactly on the true over band;
/// for a vertex-centred break (`center == over_anchor`) the projection is the
/// identity and the construction is unchanged. Erase quad = under strip ∩
/// (over footprint inset by the break gap); patch = the over band segment
/// covering it at the cover-law length; over lines = the over strand's side
/// lines redrawn through the patch.
///
/// One clamp-skipped crossing recorded in phase 2 for the continuous
/// side trim: `lo` is the strand whose side lines the trim cuts — the J2
/// exact-pair path records the plan-order-lower strand (its fills and
/// side lines paint first — under), the unified top-over-all joint
/// records the woven UNDER strand (the one whose ink the top patch
/// covers); `hi` is its partner (J2: the plan-order-higher strand,
/// unified: the TOP strand), `p` the crossing point on the over axis,
/// and `t_o` the over-axis unit direction (the higher/TOP strand's
/// travel direction at the crossing).
#[derive(Clone, Copy)]
struct ContinuousClamp {
    lo: usize,
    hi: usize,
    p: Vec2,
    t_o: Vec2,
}

/// The outcome distinguishes the two skip reasons the continuous-crossing
/// side trim cares about: a [`BreakOutcome::Clamped`] crossing has the
/// geometry for a break but not the length (`t_cover` exceeds the budget
/// inside `cap`) and is drawn continuous with under-ink crossing the over
/// fill; a [`BreakOutcome::Tangential`] crossing is degenerate (sin below
/// 1e-3 or a collinear frame) and is left continuous as before.
enum BreakOutcome {
    /// A woven break: (erase quad, over patch, over-line segments).
    Break(Vec<Vec2>, Vec<Vec2>, [(Vec2, Vec2); 2]),
    /// Tangential or degenerate crossing (never a clamp-skip) — draw continuous.
    Tangential,
    /// Clamp-skipped crossing (`t_cover > BREAK_CLAMP_BUDGET · cap`) —
    /// [`plan_decoration_bands_with_canon`] records these for the
    /// continuous-crossing side trim.
    Clamped,
}

fn break_at(
    center: Vec2,
    over_anchor: Vec2,
    vu: &Visit,
    vo: &Visit,
    d: f64,
    lh: f64,
) -> Option<(Vec<Vec2>, Vec<Vec2>, [(Vec2, Vec2); 2])> {
    match break_at_detailed(center, over_anchor, vu, vo, d, lh) {
        BreakOutcome::Break(quad, patch, lines) => Some((quad, patch, lines)),
        _ => None,
    }
}

fn break_at_detailed(
    center: Vec2,
    over_anchor: Vec2,
    vu: &Visit,
    vo: &Visit,
    d: f64,
    lh: f64,
) -> BreakOutcome {
    let (t_u, t_o) = (vu.dir, vo.dir);
    let sin = t_u.cross(t_o).abs();
    let cos = t_u.dot(t_o);
    if sin < 1e-3 {
        return BreakOutcome::Tangential; // tangential crossing: draw continuous
    }
    let gap = BREAK_GAP * d;
    let hu = d + lh; // under-strip half-width (covers the side-line stroke)
    let hi = d - gap; // inset over-band footprint half-width
    let n_u = Vec2::new(-t_u.y, t_u.x);
    let n_o = Vec2::new(-t_o.y, t_o.x);
    // Solve [n_u; n_o] p = (A, B) for the strip intersection corners.
    let det = n_u.x * n_o.y - n_o.x * n_u.y;
    if det.abs() < 1e-6 {
        return BreakOutcome::Tangential;
    }
    let solve = |a: f64, b: f64| Vec2::new((a * n_o.y - b * n_u.y) / det, (b * n_u.x - a * n_o.x) / det);
    let q = center;
    let quad = vec![
        q + solve(hu, hi),
        q + solve(hu, -hi),
        q + solve(-hu, -hi),
        q + solve(-hu, hi),
    ];
    // Over patch: the GOVERNING COVER LAW. The patch must reach far enough
    // along the over strand to cover the under side-line ink that falls
    // inside the over-band footprint |n_o·(p−q)| ≤ d; the obligation is
    // maximised at the outer ink edge u = ±(d + lh) = ±hu:
    //
    //     t_cover = (hu + d·|cos θ|)/sin θ,   hu = d + lh.
    //
    // (Round-8 fix: the shipped law (hi + hu·|cos|)/sin + ½·gap swapped hu/hi
    // against both obligations — patch ⊇ erase quad needs (hu + hi·|cos|)/sin,
    // ink ⊆ patch needs (hu + d·|cos|)/sin, and hi ≤ d makes the latter govern
    // — and ran short of t_cover at EVERY crossing angle θ ∈ (0°, 90°].)
    let t_cover = (hu + d * cos.abs()) / sin;
    // Clamp policy (round-8, option (a); round-9 budget 0.48): the cap keeps
    // the patch well inside the neighbouring crossings along the over strand,
    // but a patch clamped BELOW the cover law re-opens the very artifact it
    // guards against (a break that cannot cover is worse than no break). When
    // `t_cover > BREAK_CLAMP_BUDGET · cap`, SKIP the break — draw that crossing
    // continuous, the same degenerate treatment as a tangential crossing.
    // A stub-terminated arc is ∞ ([`mark_clip_stub_caps`]): the window edge
    // carries no neighbouring crossing to collide with, and a patch
    // protruding past it leaves the view — `is_finite` drops that side.
    let cap = vo.dprev.min(vo.dnext);
    if cap.is_finite() && cap > 0.0 && BREAK_CLAMP_BUDGET * cap < t_cover {
        return BreakOutcome::Clamped;
    }
    let t = t_cover;
    if t <= 0.0 {
        return BreakOutcome::Tangential;
    }
    // Re-register the patch + over lines about the projection of `center`
    // onto the true over axis (a displaced break's quad rides the under
    // strand; the over band it covers does not move).
    let pc = over_anchor + t_o * (center - over_anchor).dot(t_o);
    let patch = vec![
        pc + t_o * (-t) + n_o * (-hu),
        pc + t_o * t + n_o * (-hu),
        pc + t_o * t + n_o * hu,
        pc + t_o * (-t) + n_o * hu,
    ];
    let lines = [
        (pc + t_o * (-t) + n_o * d, pc + t_o * t + n_o * d),
        (pc + t_o * (-t) - n_o * d, pc + t_o * t - n_o * d),
    ];
    BreakOutcome::Break(quad, patch, lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Polygon;

    fn pt(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn tile(pts: &[(f64, f64)]) -> Tile {
        Tile { family: crate::tiling::FamilyTag::None, reflected: false,
            proto: 0,
            poly: Polygon::from_slice(&pts.iter().map(|&(x, y)| pt(x, y)).collect::<Vec<_>>()),
            seed: 0, level: 0,
        }
    }

    /// `n × n` unit-square host.
    fn square_grid(n: i64) -> Vec<Tile> {
        let mut v = Vec::new();
        for i in 0..n {
            for j in 0..n {
                let (x, y) = (i as f64, j as f64);
                v.push(tile(&[
                    (x, y),
                    (x + 1.0, y),
                    (x + 1.0, y + 1.0),
                    (x, y + 1.0),
                ]));
            }
        }
        v
    }

    fn key(w: &Wall) -> SegKey {
        key_seg(w.a, w.b)
    }

    /// Distance from `p` to segment `ab`.
    fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f64 {
        let e = b - a;
        let t = ((p - a).dot(e) / e.dot(e)).clamp(0.0, 1.0);
        (p - (a + e * t)).length()
    }

    #[test]
    fn square_grid_at_45_gives_median_chords() {
        // δ = 45° on the square grid: each square carries the four
        // midpoint-to-midpoint chords of its inscribed diamond, shared
        // midpoint pairs dedupe, so 2×2 tiles yield 16 pieces of length
        // √½ with endpoints exactly on edge midpoints.
        let ws = walls(&square_grid(2), 45.0);
        assert_eq!(ws.len(), 16, "walls: {ws:?}");
        for w in &ws {
            assert!(
                (w.length() - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-12,
                "bad wall {w:?} len {}",
                w.length()
            );
        }
    }

    #[test]
    fn walls_meet_host_edges_at_midpoints() {
        // Midpoint-crossing invariant: on the regular (square, δ = 45°)
        // host every wall endpoint is the midpoint of some host edge —
        // walls cross substrate edges exactly at midpoints by construction.
        let tiles = square_grid(2);
        for w in walls(&tiles, 45.0) {
            for p in [w.a, w.b] {
                let is_midpoint = tiles.iter().any(|t| {
                    let q = &t.poly.pts;
                    (0..q.len()).any(|i| (p - (q[i] + q[(i + 1) % q.len()]) * 0.5).length() < 1e-9)
                });
                assert!(is_midpoint, "endpoint {p} is not an edge midpoint: {w:?}");
            }
        }
    }

    #[test]
    fn walls_never_exit_their_tile() {
        // Termination behavior at δ = 30° on the square grid: no wall
        // leaves its host tile (both endpoints contained — squares are
        // convex), and every endpoint is either on a tile edge (boundary
        // exit or midpoint) or an interior crossing where strands meet
        // (endpoint multiplicity ≥ 4: each crossing splits two strands
        // into four piece-ends). A non-midpoint boundary exit occurs.
        let tiles = square_grid(2);
        let ws = walls(&tiles, 30.0);
        assert!(!ws.is_empty());
        let mut mult: std::collections::BTreeMap<(i64, i64), usize> = Default::default();
        for w in &ws {
            for p in [w.a, w.b] {
                *mult.entry(key_pt(p)).or_default() += 1;
            }
        }
        let mut saw_boundary_exit = false;
        for w in &ws {
            let host = tiles
                .iter()
                .find(|t| t.poly.contains(w.a) && t.poly.contains(w.b))
                .unwrap_or_else(|| panic!("wall {w:?} escapes every tile"));
            for p in [w.a, w.b] {
                let q = &host.poly.pts;
                let d = (0..q.len())
                    .map(|i| seg_dist(p, q[i], q[(i + 1) % q.len()]))
                    .fold(f64::INFINITY, f64::min);
                if d < 1e-9 {
                    let is_mid = (0..q.len())
                        .any(|i| (p - (q[i] + q[(i + 1) % q.len()]) * 0.5).length() < 1e-9);
                    let is_vertex = q.iter().any(|v| (*v - p).length() < 1e-9);
                    if !is_mid && !is_vertex {
                        saw_boundary_exit = true;
                    }
                } else {
                    assert!(
                        mult[&key_pt(p)] >= 4,
                        "interior endpoint {p} of {w:?} is not a strand crossing"
                    );
                }
            }
        }
        assert!(saw_boundary_exit, "no ray ended at a non-midpoint boundary point");
    }

    #[test]
    fn walls_are_deterministic() {
        let tiles = square_grid(2);
        let a = walls(&tiles, 50.0);
        let b = walls(&tiles, 50.0);
        assert_eq!(a.len(), b.len());
        for (x, y) in a.iter().zip(&b) {
            assert_eq!(x, y, "walls must be bit-identical across calls");
        }
    }

    #[test]
    fn degenerate_tiles_are_skipped() {
        // < 3 vertices, collinear "tiles" and zero-area loops emit nothing…
        let junk = vec![
            tile(&[(0.0, 0.0), (1.0, 0.0)]),
            tile(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)]),
            tile(&[]),
        ];
        assert!(walls(&junk, 60.0).is_empty());
        // …and a zero-length edge (duplicated vertex) contributes no rays:
        // the split-edge triangle must yield exactly the plain triangle's walls.
        let tri = tile(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
        let dup = tile(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
        let w_tri = walls(&[tri], 60.0);
        let w_dup = walls(&[dup], 60.0);
        assert_eq!(w_tri.len(), w_dup.len());
        let mut k1: Vec<_> = w_tri.iter().map(key).collect();
        let mut k2: Vec<_> = w_dup.iter().map(key).collect();
        k1.sort();
        k2.sort();
        assert_eq!(k1, k2);
    }

    // ------------------------------------------------------------ decoration --

    use Decoration::*;

    /// The n×n square host spans [0,n]²; its margin-1 core (the gated
    /// region — all unshared-edge artefacts sit on the boundary ring).
    fn sq_core4(n: i64) -> BBox {
        BBox::new(pt(1.0, 1.0), pt(n as f64 - 1.0, n as f64 - 1.0))
    }

    /// The same core for a host translated by λ = (1, 0).
    fn sq_core4_shift(n: i64) -> BBox {
        BBox::new(pt(2.0, 1.0), pt(n as f64, n as f64 - 1.0))
    }

    /// Core rect for the sheared n=3 triangle host (rhombus
    /// [0,3.5+1]×[0,3h] shrunk one unit off every bbox side; a unit
    /// margin excludes all rim end-caps only while n ≤ 3).
    fn tri_core(n: i64, dx: f64) -> BBox {
        let h = 3.0f64.sqrt() / 2.0;
        BBox::new(
            pt(dx + 1.0, 1.0),
            pt(n as f64 + 0.5 * n as f64 - 1.0, n as f64 * h - 1.0),
        )
    }

    fn join_corners(prev: Vec2, v: Vec2, next: Vec2, d: f64) -> (Vec2, Vec2) {
        match join_geometry(prev, v, next, d) {
            Join::Mitre(cl, cr) => (cl, cr),
            _ => panic!("expected a mitre join"),
        }
    }

    /// Pins ported from the Python spike (spike_mitre.py), 1e-9.
    #[test]
    fn mitre_join_pins_match_spike() {
        use std::f64::consts::{FRAC_PI_3, FRAC_PI_4, FRAC_PI_6};
        let d = 0.1;
        // (a) right-angle L: (0,0)->(1,0)->(1,1), θ = 90°.
        let (cl, cr) = join_corners(pt(0.0, 0.0), pt(1.0, 0.0), pt(1.0, 1.0), d);
        assert!((cl.x - (1.0 - d)).abs() < 1e-9 && (cl.y - d).abs() < 1e-9, "cl {cl}");
        assert!((cr.x - (1.0 + d)).abs() < 1e-9 && (cr.y + d).abs() < 1e-9, "cr {cr}");
        let l = d / (FRAC_PI_4).sin(); // l = d / sin(θ/2)
        assert!(((cl - pt(1.0, 0.0)).length() - l).abs() < 1e-12);
        assert!(((cr - pt(1.0, 0.0)).length() - l).abs() < 1e-12);
        // (b) θ = 120°: rays V→prev at 180°, V→next at 60°; corners on the
        // bisector at l = d/sin(60°), each at distance d from line 1 (the
        // x axis, the incoming strip's line).
        let (cl, cr) = join_corners(
            pt(-1.0, 0.0),
            pt(0.0, 0.0),
            pt(FRAC_PI_3.cos(), FRAC_PI_3.sin()),
            d,
        );
        let l120 = d / FRAC_PI_3.sin();
        assert!((cl.length() - l120).abs() < 1e-12, "cl {cl}");
        assert!((cr.length() - l120).abs() < 1e-12, "cr {cr}");
        assert!((cl.y.abs() - d).abs() < 1e-9, "cl {cl}");
        assert!((cr.y.abs() - d).abs() < 1e-9, "cr {cr}");
        // (c) θ = 60° sharp corner: prev at −30°, next at +30° — the outer
        // (left) mitre behind V at −2d, the inner (right) one at +2d.
        let (cl, cr) = join_corners(
            pt(FRAC_PI_6.cos(), -FRAC_PI_6.sin()),
            pt(0.0, 0.0),
            pt(FRAC_PI_6.cos(), FRAC_PI_6.sin()),
            d,
        );
        assert!((cl.x + 2.0 * d).abs() < 1e-9 && cl.y.abs() < 1e-9, "cl {cl}");
        assert!((cr.x - 2.0 * d).abs() < 1e-9 && cr.y.abs() < 1e-9, "cr {cr}");
        // (d) collinear: no-op.
        assert!(matches!(
            join_geometry(pt(0.0, 0.0), pt(1.0, 0.0), pt(2.0, 0.0), d),
            Join::Noop
        ));
        // (e) mirrored L (rays at 180° and 270°).
        let (cl, cr) = join_corners(pt(-1.0, 0.0), pt(0.0, 0.0), pt(0.0, -1.0), d);
        assert!((cl.x - d).abs() < 1e-9 && (cl.y - d).abs() < 1e-9, "cl {cl}");
        assert!((cr.x + d).abs() < 1e-9 && (cr.y + d).abs() < 1e-9, "cr {cr}");
        // (f) clamp: a near-hairpin just past θ_crit bevels with all four
        // feet at distance exactly d from V…
        let thh = 2.0 * (1.0 / (MITRE_CLAMP * 1.0000001)).asin();
        match join_geometry(
            pt(-(thh / 2.0).cos(), (thh / 2.0).sin()),
            pt(0.0, 0.0),
            pt(-(thh / 2.0).cos(), -(thh / 2.0).sin()),
            d,
        ) {
            Join::Bevel(f1l, f1r, f2l, f2r) => {
                for f in [f1l, f1r, f2l, f2r] {
                    assert!((f.length() - d).abs() < 1e-12, "foot {f} not at d");
                }
            }
            _ => panic!("near-hairpin join must clamp to a bevel"),
        }
        // …and just under the clamp it is still a mitre.
        let thm = 2.0 * (1.0 / (MITRE_CLAMP * 0.9999999)).asin();
        assert!(matches!(
            join_geometry(
                pt(-(thm / 2.0).cos(), (thm / 2.0).sin()),
                pt(0.0, 0.0),
                pt(-(thm / 2.0).cos(), -(thm / 2.0).sin()),
                d
            ),
            Join::Mitre(_, _)
        ));
    }

    /// Hand-built map + open strand on a synthetic polyline (no tiling
    /// needed) so band geometry can be pinned analytically.
    fn chain(strand_pts: &[(f64, f64)]) -> (WallMap, Strand) {
        let pts: Vec<Vec2> = strand_pts.iter().map(|&(x, y)| pt(x, y)).collect();
        let n = pts.len();
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
        for i in 0..n - 1 {
            adj[i].push(i + 1);
            adj[i + 1].push(i);
        }
        let pairs = adj
            .iter()
            .map(|a| vec![None; a.len()])
            .collect::<Vec<_>>();
        let m = WallMap {
            pts,
            adj,
            pairs,
            kind: vec![VKind::Straight2; n],
        };
        let s = Strand {
            pts: (0..n).collect(),
            closed: false,
            visits: Vec::new(),
        };
        (m, s)
    }

    fn band_outline_test(strand_pts: &[(f64, f64)], d: f64) -> Vec<Vec2> {
        let (m, s) = chain(strand_pts);
        let (l, r) = offset_pts(&m, &s, d);
        let mut ring = l;
        ring.extend(r.into_iter().rev());
        ring
    }

    #[test]
    fn band_areas_pinned_to_exact_values() {
        let d = 0.1;
        // Straight band: rectangle of width 2d and length 3.
        let a = poly_area(&band_outline_test(&[(0.0, 0.0), (3.0, 0.0)], d));
        assert!((a - 3.0 * 2.0 * d).abs() < 1e-12, "straight area {a}");
        // Right-angle L of two length-3 segments: outer mitre triangle and
        // inner cut cancel exactly at θ = 90° ⇒ 12d (spike pin).
        let a = poly_area(&band_outline_test(
            &[(0.0, 0.0), (3.0, 0.0), (3.0, 3.0)],
            d,
        ));
        assert!((a - 12.0 * d).abs() < 1e-12, "L area {a}");
    }

    #[test]
    fn clamped_hairpin_band_stays_within_d() {
        let d = 0.1;
        let hair = band_outline_test(&[(0.0, 0.0), (3.0, 0.0), (2.999, 1e-6)], d);
        assert!(!hair.is_empty());
        let dseg = |p: Vec2, a: Vec2, b: Vec2| {
            let e = b - a;
            let t = ((p - a).dot(e) / e.dot(e)).clamp(0.0, 1.0);
            (p - (a + e * t)).length()
        };
        for p in &hair {
            let dist = dseg(*p, pt(0.0, 0.0), pt(3.0, 0.0))
                .min(dseg(*p, pt(3.0, 0.0), pt(2.999, 1e-6)));
            assert!(dist <= d + 1e-12, "outline vertex {p} escapes to {dist}");
        }
    }

    // ------------------------------------------------- collision join law ----

    /// The classic law is the byte-pinned default: `offset_pts` and
    /// `offset_pts_at(.., Classic)` agree exactly, and a configuration
    /// where no strand edge collides is left untouched by
    /// [`JoinLaw::CollisionBevel`] too. That inertness is what keeps
    /// every non-firing card byte-identical under the law — the
    /// 2026-12-17 census measured the defect cards firing ZERO edges
    /// (their ring crossings are topological Noop-vertex contacts),
    /// while the firing cards regressed (see [`JoinLaw`]'s note).
    #[test]
    fn collision_bevel_is_inert_when_no_edge_collides() {
        // Open "⊓" strand: two right-angle corners (reach = d each) across a
        // LONG edge. rsum = 2d = 1.0 < L = 4 ⇒ no edge fires, so the
        // collision law must be a bit-identical no-op.
        let d = 0.5;
        let (m, s) = chain(&[(0.0, 0.0), (0.0, 1.0), (4.0, 1.0), (4.0, 0.0)]);
        let classic = offset_pts(&m, &s, d);
        let collision = offset_pts_at(&m, &s, d, JoinLaw::CollisionBevel);
        assert_eq!(classic, collision, "no collision ⇒ law must be a no-op");
        let coords: Vec<Vec2> = s.pts.iter().map(|&k| m.pts[k]).collect();
        assert!(
            !collision_bevel_flags(&coords, d, s.closed).iter().any(|&b| b),
            "long-edge corner must not flag"
        );
    }

    /// The firing condition, pinned well on both sides of the threshold: for
    /// a strand edge with endpoint-corner reaches r_i, r_j and length L, both
    /// corners bevel iff r_i + r_j > L (strict). Right-angle corners have
    /// reach = d, so the two interior corners of the "⊓" below (reach d each,
    /// rsum = 2d = 1.0) fire iff 1.0 > L. Open-strand endpoints carry no join
    /// (reach 0), so only the interior pair can ever flag.
    #[test]
    fn collision_bevel_flags_pin_the_reach_condition() {
        let d = 0.5;
        let u = |l: f64| -> Vec<Vec2> {
            vec![pt(0.0, 0.0), pt(0.0, 1.0), pt(l, 1.0), pt(l, 0.0)]
        };
        // L = 1.5 > rsum = 1.0 ⇒ inert.
        assert!(!collision_bevel_flags(&u(1.5), d, false).iter().any(|&b| b));
        // L = 0.5 < rsum = 1.0 ⇒ the two interior corners (indices 1, 2) bevel.
        assert_eq!(
            collision_bevel_flags(&u(0.5), d, false),
            vec![false, true, true, false]
        );
    }

    /// A flagged corner emits the bevel feet — each at distance exactly d from
    /// the vertex — where the classic law emits the mitre point at
    /// l = d/sin(θ/2) (= d√2 for a right angle). Pins the join-law switch
    /// itself, independent of the flag census.
    #[test]
    fn collision_bevel_switches_mitre_to_feet() {
        let d = 0.5;
        // Right-angle corner at the origin: legs along +y (prev) and +x (next).
        let (prev, v, next) = (pt(0.0, 1.0), pt(0.0, 0.0), pt(1.0, 0.0));
        match join_geometry_at(prev, v, next, d, false) {
            Join::Mitre(cl, cr) => {
                let l = d * std::f64::consts::SQRT_2;
                assert!((cl.length() - l).abs() < 1e-12, "mitre |cl| = {}", cl.length());
                assert!((cr.length() - l).abs() < 1e-12, "mitre |cr| = {}", cr.length());
            }
            other => {
                let _ = other;
                panic!("classic right-angle corner must mitre");
            }
        }
        match join_geometry_at(prev, v, next, d, true) {
            Join::Bevel(f1l, f1r, f2l, f2r) => {
                for f in [f1l, f1r, f2l, f2r] {
                    assert!((f.length() - d).abs() < 1e-12, "bevel foot {f} not at d");
                }
            }
            other => {
                let _ = other;
                panic!("forced corner must bevel");
            }
        }
    }

    /// Closed-ring wiring: under [`JoinLaw::CollisionBevel`] a colliding edge
    /// bevels BOTH endpoint corners (the ring gains the two extra feet per
    /// side that a bevel emits), whereas the same ring under Classic keeps the
    /// mitre. A thin rectangle (short vertical edges ε, right-angle corners,
    /// reach = d) fires on every corner once 2d > ε.
    #[test]
    fn collision_bevel_fires_on_both_corners_of_a_colliding_edge() {
        let d = 0.5;
        // Thin rectangle 10 × 0.1: every corner is a right angle (reach d);
        // each short edge has rsum = 2d = 1.0 > ε = 0.1 ⇒ all four flag.
        let rect = [(0.0, 0.0), (10.0, 0.0), (10.0, 0.1), (0.0, 0.1)];
        let (m, mut s) = chain(&rect);
        s.closed = true;
        let coords: Vec<Vec2> = s.pts.iter().map(|&k| m.pts[k]).collect();
        assert_eq!(
            collision_bevel_flags(&coords, d, true),
            vec![true, true, true, true]
        );
        // The collision ring therefore has strictly more points than the
        // classic ring: each of the 4 flagged corners emits 2 feet per side
        // instead of 1 mitre per side, so the LEFT ring grows 4 → 8 (+4).
        let classic = offset_pts(&m, &s, d);
        let collision = offset_pts_at(&m, &s, d, JoinLaw::CollisionBevel);
        assert_eq!(classic.0.len(), 4, "classic closed ring: 1 mitre/side");
        assert_eq!(
            collision.0.len() - classic.0.len(),
            4,
            "closed ring must gain 1 extra foot/side per flagged corner"
        );
        assert_eq!(collision.1.len(), collision.0.len(), "sides stay paired");
    }

    // ------------------------------------------------------------- styles ----

    fn point_in_poly(p: Vec2, poly: &[Vec2]) -> bool {
        let mut inside = false;
        let n = poly.len();
        for i in 0..n {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            if (a.y > p.y) != (b.y > p.y) {
                let x = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
                if p.x < x {
                    inside = !inside;
                }
            }
        }
        inside
    }

    fn centroid(poly: &[Vec2]) -> Vec2 {
        let mut s = pt(0.0, 0.0);
        for p in poly {
            s += *p;
        }
        s / poly.len() as f64
    }

    #[test]
    fn fill_square45_colouring_is_valid_and_translation_invariant() {
        let ws = walls(&square_grid(4), 45.0);
        let plan = plan_decoration(&ws, 0.12, Fill, &sq_core4(4)).expect("fill on square@45");
        assert!(!plan.faces.is_empty());
        let mut classes = [0usize; 2];
        for (_, c) in &plan.faces {
            classes[*c as usize] += 1;
        }
        assert!(classes[0] > 0 && classes[1] > 0, "both classes {classes:?}");
        // Adjacency check: faces sharing an edge (rounded endpoint pair)
        // must be in opposite classes.
        let mut owners: BTreeMap<((i64, i64), (i64, i64)), Vec<usize>> = BTreeMap::new();
        for (fi, (poly, _)) in plan.faces.iter().enumerate() {
            let n = poly.len();
            for i in 0..n {
                let (a, b) = (poly[i], poly[(i + 1) % n]);
                let (ka, kb) = (key_pt(a), key_pt(b));
                let k = if ka <= kb { (ka, kb) } else { (kb, ka) };
                owners.entry(k).or_default().push(fi);
            }
        }
        for fs in owners.values() {
            for &x in fs {
                for &y in fs {
                    if x != y {
                        assert_ne!(
                            plan.faces[x].1, plan.faces[y].1,
                            "adjacent faces share an edge but carry one colour"
                        );
                    }
                }
            }
        }
        // Translation invariance: the face at p and the face at p + (1, 0)
        // (a host lattice vector of the square grid) carry one class.
        let mut checked = 0;
        for (poly, c) in &plan.faces {
            let q = centroid(poly) + pt(1.0, 0.0);
            for (poly2, c2) in &plan.faces {
                if point_in_poly(q, poly2) {
                    assert_eq!(c, c2, "class differs under translation by (1,0)");
                    checked += 1;
                    break;
                }
            }
        }
        assert!(checked >= plan.faces.len() / 2, "checked {checked} faces");
    }

    #[test]
    fn interlace_square45_one_over_alternation_and_fold() {
        let ws = walls(&square_grid(4), 45.0);
        let m = build_map(&ws);
        let (strands, at) = walk_strands(&m);
        let seeds = parity_seeds(&m, &strands, &at, Interlace).expect("parity");
        // Exactly one strand over at every two-pass crossing, and the
        // alternation equation holds at each: over_i = x_s ^ (pos & 1).
        let mut crossings = 0;
        for v in 0..m.pts.len() {
            if at[v].len() == 2 && m.deg(v) >= 4 {
                crossings += 1;
                let (s1, p1) = at[v][0];
                let (s2, p2) = at[v][1];
                let o1 = seeds[s1] ^ ((p1 & 1) == 1);
                let o2 = seeds[s2] ^ ((p2 & 1) == 1);
                assert_ne!(o1, o2, "crossing {v} must have exactly one over");
            }
        }
        assert_eq!(crossings, 24, "X-joints on a 4×4 square host");
        // Crossings are visited in consecutive order along each strand.
        for s in &strands {
            for (i, v) in s.visits.iter().enumerate() {
                assert_eq!(v.pos, i);
            }
        }
        // The plan agrees: one break + patch + over-lines per crossing.
        let plan = plan_decoration(&ws, 0.12, Interlace, &sq_core4(4)).expect("interlace");
        assert_eq!(plan.break_quads.len(), crossings);
        assert_eq!(plan.break_patch.len(), crossings);
        assert_eq!(plan.over_lines.len(), crossings);
        // The hard obligation at patch level: the assignment is invariant
        // under the host lattice translation λ = (1, 0) — fold the plan and
        // compare before/after. Break patches encode WHICH strand is over
        // (their long axis is the over direction), so this pins parity, not
        // just geometry.
        let mut shifted_tiles = square_grid(4);
        for t in &mut shifted_tiles {
            for p in &mut t.poly.pts {
                p.x += 1.0;
            }
        }
        let plan2 =
            plan_decoration(&walls(&shifted_tiles, 45.0), 0.12, Interlace, &sq_core4_shift(4))
                .expect("shifted");
        let rk = |v: Vec2, dx: f64| ((v.x - dx) * 1e7, (v.y * 1e7));
        let mut map_a: Vec<((f64, f64), Vec<(f64, f64)>)> = Vec::new();
        for (q, p) in plan.break_quads.iter().zip(&plan.break_patch) {
            let c = centroid(q);
            if c.x >= 2.0 && c.x <= 2.99 && c.y >= 1.0 && c.y <= 3.0 {
                map_a.push(((c.x, c.y), p.iter().map(|v| rk(*v, 0.0)).collect()));
            }
        }
        let mut map_b: Vec<((f64, f64), Vec<(f64, f64)>)> = Vec::new();
        for (q, p) in plan2.break_quads.iter().zip(&plan2.break_patch) {
            let c = centroid(q);
            if c.x >= 3.0 && c.x <= 3.99 && c.y >= 1.0 && c.y <= 3.0 {
                map_b.push(((c.x - 1.0, c.y), p.iter().map(|v| rk(*v, 1.0)).collect()));
            }
        }
        assert!(!map_a.is_empty(), "fold overlap region empty");
        let near = |a: f64, b: f64| (a - b).abs() < 1e-4;
        for (c, pa) in &map_a {
            let mut hit = false;
            for (c2, pb) in &map_b {
                if !near(c.0, c2.0) || !near(c.1, c2.1) {
                    continue;
                }
                assert_eq!(pa.len(), pb.len());
                for (a, b) in pa.iter().zip(pb) {
                    assert!(near(a.0, b.0) && near(a.1, b.1), "patch mismatch at {c:?}");
                }
                hit = true;
            }
            assert!(hit, "no translated counterpart for crossing at {c:?}");
        }
    }

    /// Triangular host: δ = 60° is its classic angle (audit: fold=True).
    /// The rhombic patch is sheared, so a margin-1.0 bbox window only keeps
    /// all ray end-caps out of the core while n ≤ 3 (shear per row is
    /// 0.5 world units); n = 3 still leaves a core with crossing interior.
    fn triangle_grid(n: i64) -> Vec<Tile> {
        let h = 3.0f64.sqrt() / 2.0;
        let v = |i: i64, j: i64| pt(i as f64 + 0.5 * j as f64, h * j as f64);
        let mut out = Vec::new();
        for j in 0..n {
            for i in 0..n {
                out.push(tile(&[
                    (v(i, j).x, v(i, j).y),
                    (v(i + 1, j).x, v(i + 1, j).y),
                    (v(i, j + 1).x, v(i, j + 1).y),
                ]));
                out.push(tile(&[
                    (v(i + 1, j).x, v(i + 1, j).y),
                    (v(i + 1, j + 1).x, v(i + 1, j + 1).y),
                    (v(i, j + 1).x, v(i, j + 1).y),
                ]));
            }
        }
        out
    }

    #[test]
    fn interlace_triangle60_solves_and_folds() {
        let ws = walls(&triangle_grid(3), 60.0);
        let plan = plan_decoration(&ws, 0.12, Interlace, &tri_core(3, 0.0)).expect("interlace on triangle@60");
        assert!(!plan.break_quads.is_empty());
        assert_eq!(plan.break_quads.len(), plan.break_patch.len());
        // Lattice translation λ = (1, 0) fold on the break pattern.
        let mut shifted = triangle_grid(3);
        for t in &mut shifted {
            for p in &mut t.poly.pts {
                p.x += 1.0;
            }
        }
        let plan2 =
            plan_decoration(&walls(&shifted, 60.0), 0.12, Interlace, &tri_core(3, 1.0))
                .expect("shifted tri");
        let mut found = 0;
        for (q, p) in plan.break_quads.iter().zip(&plan.break_patch) {
            let c = centroid(q);
            // Overlap of the two patches minus margins (x ∈ [2, 3] of the
            // unshifted plan is well inside both host windows).
            if !(2.05..=2.95).contains(&c.x) || !(1.0..=2.4).contains(&c.y) {
                continue;
            }
            let mut hit = false;
            for (q2, p2) in plan2.break_quads.iter().zip(&plan2.break_patch) {
                let c2 = centroid(q2);
                if (c2.x - c.x - 1.0).abs() > 1e-6 || (c2.y - c.y).abs() > 1e-6 {
                    continue;
                }
                let near = |a: f64, b: f64| (a - b).abs() < 1e-4;
                assert_eq!(p.len(), p2.len());
                let ok = p.iter().zip(p2).all(|(a, b)| {
                    near(a.x, b.x - 1.0) && near(a.y, b.y)
                });
                assert!(ok, "folded patches differ at crossing {c}");
                hit = true;
                found += 1;
            }
            assert!(hit, "crossing at {c} vanished under translation");
        }
        assert!(found >= 4, "fold overlap checked {found} crossings");
    }

    #[test]
    fn interlace_and_fill_gate_generic_delta() {
        // δ = 30° on the square host: rays end at non-midpoint boundary
        // points (the audit's exit1/d2c regime) — fill and interlace must
        // refuse with honest, style-named errors.
        let ws = walls(&square_grid(3), 30.0);
        let e = plan_decoration(&ws, 0.12, Fill, &sq_core4(3)).expect_err("fill at generic δ");
        assert!(e.to_string().contains("'fill'"), "{e}");
        let e = plan_decoration(&ws, 0.12, Interlace, &sq_core4(3)).expect_err("interlace at generic δ");
        assert!(e.to_string().contains("'interlace'"), "{e}");
        // Outline always renders (offset curves need no preconditions).
        let plan = plan_decoration(&ws, 0.12, Outline, &sq_core4(3)).expect("outline at generic δ");
        assert!(!plan.side_lines.is_empty());
    }

    // ------------------------------------------------- generalised fill (D2) --

    /// A hand-built wall segment (test-module convenience).
    fn wall(a: (f64, f64), b: (f64, f64)) -> Wall {
        Wall { a: pt(a.0, a.1), b: pt(b.0, b.1) }
    }

    /// Two unit squares sharing the edge x = 1 (a 2×1 domino outline +
    /// the shared edge). The shared-edge endpoints (1,0) and (1,1) have
    /// degree 3 — the canonical non-Eulerian pair; every other vertex
    /// is degree 2 with no end-cap, so odd-degree is the ONLY strict
    /// refusal this map takes.
    fn domino_walls() -> Vec<Wall> {
        vec![
            wall((0.0, 0.0), (1.0, 0.0)),
            wall((1.0, 0.0), (2.0, 0.0)),
            wall((2.0, 0.0), (2.0, 1.0)),
            wall((2.0, 1.0), (1.0, 1.0)),
            wall((1.0, 1.0), (0.0, 1.0)),
            wall((0.0, 1.0), (0.0, 0.0)),
            wall((1.0, 0.0), (1.0, 1.0)), // the shared edge
        ]
    }

    /// The planar K4 embedding (tetrahedron): outer triangle
    /// (0,0),(1,0),(0.5,√3/2) with the centroid joined to all three
    /// corners. Four vertices of degree 3 (all odd); four faces — three
    /// bounded triangles whose dual is itself a triangle (an odd cycle
    /// AMONG BOUNDED faces, so the forced merge is visible in the
    /// output) plus the outer face.
    fn k4_walls() -> Vec<Wall> {
        let h = 3.0f64.sqrt() / 2.0; // √3/2, the triangle height
        let c = (0.5, h / 3.0); // centroid
        vec![
            wall((0.0, 0.0), (1.0, 0.0)),
            wall((1.0, 0.0), (0.5, h)),
            wall((0.5, h), (0.0, 0.0)),
            wall(c, (0.0, 0.0)),
            wall(c, (1.0, 0.0)),
            wall(c, (0.5, h)),
        ]
    }

    /// Two polygons share an edge iff they share ≥ 2 distinct vertices
    /// (the test polygons are convex with no vertex-only touching).
    fn shares_edge(a: &[Vec2], b: &[Vec2]) -> bool {
        let mut n = 0;
        for &pa in a {
            for &pb in b {
                if (pa - pb).length() < 1e-9 {
                    n += 1;
                    break;
                }
            }
        }
        n >= 2
    }

    /// The byte-identity contract: on an Eulerian map (square host at
    /// δ = 90 — the strict gate accepts it) the general entry delegates
    /// to the strict pipeline verbatim: the WHOLE plan is structurally
    /// equal and the general flag stays false.
    #[test]
    fn general_fill_eulerian_delegates_to_strict_verbatim() {
        let ws = walls(&square_grid(4), 90.0);
        let strict = plan_decoration(&ws, 0.12, Fill, &sq_core4(4)).expect("strict fill");
        let general =
            plan_decoration_general(&ws, 0.12, Fill, &sq_core4(4)).expect("general fill");
        assert_eq!(strict, general, "Eulerian maps must delegate byte-identically");
        assert!(!general.general_fill);
        assert!(!strict.faces.is_empty(), "the battery host must actually fill");
    }

    /// The generalised fill renders the square host at a generic angle
    /// where the strict gate refuses (δ = 30: ray end-caps), and it is
    /// deterministic and two-toned.
    #[test]
    fn general_fill_renders_generic_angle_square_host() {
        let ws = walls(&square_grid(4), 30.0);
        let e = plan_decoration(&ws, 0.12, Fill, &sq_core4(4)).expect_err("strict still refuses");
        assert!(e.to_string().contains("'fill'"), "{e}");
        let a =
            plan_decoration_general(&ws, 0.12, Fill, &sq_core4(4)).expect("general fill at generic δ");
        let b =
            plan_decoration_general(&ws, 0.12, Fill, &sq_core4(4)).expect("general fill again");
        assert_eq!(a, b, "the generalised fill is a pure function of the wall set");
        assert!(a.general_fill, "a non-Eulerian render carries the honest flag");
        assert!(!a.faces.is_empty());
        assert!(a.faces.iter().all(|(_, c)| *c <= 1), "two tones only");
    }

    /// The domino map: strict refuses (2 odd-degree vertices), the
    /// generalised fill renders both bounded faces in DIFFERENT tones.
    /// The odd dual cycle (square–square–background) runs through the
    /// UNPAINTED background face, so ignoring the background resolves
    /// it and NO visible merge is needed — the visible colouring stays
    /// proper (this is the paint-set rule at work). Deterministic.
    #[test]
    fn general_fill_domino_odd_vertices_resolve_properly() {
        let ws = domino_walls();
        let region = BBox::new(pt(-0.5, -0.5), pt(2.5, 1.5));
        let e = plan_decoration(&ws, 0.1, Fill, &region)
            .expect_err("strict refuses the odd-degree domino");
        assert!(e.to_string().contains("odd-degree"), "{e}");
        let plan = plan_decoration_general(&ws, 0.1, Fill, &region)
            .expect("general fill on the domino");
        assert!(plan.general_fill);
        // The area filter keeps bounded faces only: the two squares.
        assert_eq!(plan.faces.len(), 2, "the two squares (outer face is rim-excluded)");
        let mut tones: std::collections::BTreeSet<u8> = Default::default();
        for (_, c) in &plan.faces {
            tones.insert(*c);
        }
        assert_eq!(tones.len(), 2, "the visible colouring stays proper (2 tones)");
        let again = plan_decoration_general(&ws, 0.1, Fill, &region).expect("again");
        assert_eq!(plan, again);
    }

    /// K4: the odd dual cycle lives among the three BOUNDED faces, so
    /// the forced merge is visible — exactly two of the three bounded
    /// faces share a tone and are edge-adjacent (their band boundary
    /// vanishes; the documented semantic cost), the third differs.
    /// Order-robust: the bounded-face dual is symmetric, so the property
    /// holds for whichever bounded face seeds the BFS.
    #[test]
    fn general_fill_k4_visible_bounded_merge() {
        let ws = k4_walls();
        let region = BBox::new(pt(-0.5, -0.5), pt(1.5, 2.0));
        let e = plan_decoration(&ws, 0.1, Fill, &region)
            .expect_err("strict refuses the odd-degree K4");
        assert!(e.to_string().contains("odd-degree"), "{e}");
        let plan = plan_decoration_general(&ws, 0.1, Fill, &region)
            .expect("general fill on K4");
        assert!(plan.general_fill);
        assert_eq!(plan.faces.len(), 3, "the three bounded triangles");
        let mut by_tone: std::collections::BTreeMap<u8, Vec<&Vec<Vec2>>> = Default::default();
        for (poly, c) in &plan.faces {
            by_tone.entry(*c).or_default().push(poly);
        }
        assert_eq!(by_tone.len(), 2, "both tones present");
        let pair = by_tone.values().find(|v| v.len() == 2).expect("one tone covers two faces");
        assert!(
            shares_edge(&pair[0], &pair[1]),
            "the merged pair must be the edge-adjacent bounded faces"
        );
        let again = plan_decoration_general(&ws, 0.1, Fill, &region).expect("again");
        assert_eq!(plan, again);
    }

    /// Degree-1 exits are bridges: a disjoint floating segment adds two
    /// degree-1 vertices (strict refuses them as odd-degree) but they
    /// carry no dual edge and impose NO colouring constraint — the
    /// generalised fill renders the triangle's bounded face exactly as
    /// the bare triangle does.
    #[test]
    fn general_fill_degree_one_exits_are_bridges() {
        let tri = vec![
            wall((0.0, 0.0), (1.0, 0.0)),
            wall((1.0, 0.0), (0.5, 1.0)),
            wall((0.5, 1.0), (0.0, 0.0)),
        ];
        let region = BBox::new(pt(-0.5, -0.5), pt(3.5, 4.5));
        let bare = plan_decoration_general(&tri, 0.1, Fill, &region)
            .expect("bare triangle (end-caps) renders");
        let mut ws = tri.clone();
        ws.push(wall((1.0, 2.0), (3.0, 4.0))); // disjoint: two degree-1 exits
        let e = plan_decoration(&ws, 0.1, Fill, &region)
            .expect_err("strict refuses once the exits are odd too");
        assert!(e.to_string().contains("odd-degree"), "{e}");
        let plan = plan_decoration_general(&ws, 0.1, Fill, &region)
            .expect("general fill tolerates the bridge exits");
        assert!(plan.general_fill);
        assert_eq!(
            plan.faces, bare.faces,
            "bridges are invisible to the fill (no dual edge, no face, no colour change)"
        );
        assert_eq!(plan.faces.len(), 1, "the triangle's bounded face");
    }

    /// Degree-2 end-caps (corners) are even: the face traversal closes
    /// through them, so a bare triangle (three end-caps, no odd vertex)
    /// renders under the generalised fill where the strict gate refuses
    /// with the end-cap message.
    #[test]
    fn general_fill_corner_endcaps_close_faces() {
        let ws = vec![
            wall((0.0, 0.0), (1.0, 0.0)),
            wall((1.0, 0.0), (0.5, 1.0)),
            wall((0.5, 1.0), (0.0, 0.0)),
        ];
        let region = BBox::new(pt(-0.5, -0.5), pt(1.5, 1.5));
        let e = plan_decoration(&ws, 0.1, Fill, &region).expect_err("strict refuses the end-caps");
        assert!(e.to_string().contains("ray ends on a host edge"), "{e}");
        let plan = plan_decoration_general(&ws, 0.1, Fill, &region)
            .expect("general fill closes the faces through the end-caps");
        assert!(plan.general_fill);
        assert_eq!(plan.faces.len(), 1, "the triangle's bounded face");
        assert!(plan.faces[0].1 <= 1);
    }

    /// The other styles delegate to the strict pipeline unchanged — the
    /// general entry only generalises Fill.
    #[test]
    fn general_fill_other_styles_delegate_strict() {
        let ws = walls(&square_grid(3), 30.0);
        for style in [Outline, Interlace, OutlineInterlace] {
            let strict = plan_decoration(&ws, 0.12, style, &sq_core4(3));
            let general = plan_decoration_general(&ws, 0.12, style, &sq_core4(3));
            match (strict, general) {
                (Ok(a), Ok(b)) => assert_eq!(a, b, "{style:?} delegation"),
                (Err(x), Err(y)) => assert_eq!(x.to_string(), y.to_string(), "{style:?} refusal"),
                _ => panic!("{style:?}: strict/general outcome mismatch"),
            }
        }
    }
    // ─────────────────────────────────────────────────── bands v2 (D1–D4) ──

    /// The class law (round-7 defect 5): the law reads only the strand's own untrimmed
    /// centreline, never the window, the census, or the neighbours
    /// (pattern-global by construction). Two runs of one plan agree.
    #[test]
    fn class_law_direction_arms_and_translation_invariance() {
        let s2 = 3.0 * std::f64::consts::FRAC_1_SQRT_2;
        let cases: &[((f64, f64), (f64, f64), u8)] = &[
            ((0.0, 0.0), (3.0, 0.0), 0), //   0° → bin 0 → arm 0
            ((0.0, 0.0), (s2, s2), 2),   //  45° → bin 2 → arm 2
            ((0.0, 0.0), (0.0, 3.0), 1), //  90° → bin 4 → arm 1
        ];
        for &((ax, ay), (bx, by), want) in cases {
            let ws = vec![wall((ax, ay), (bx, by))];
            let region = BBox::new(pt(-1.0, -1.0), pt(5.0, 5.0));
            let plan = plan_decoration_bands(&ws, 0.12, &region).expect("a straight strap bands");
            assert_eq!(
                plan.band_classes,
                vec![want],
                "the {want} arm for direction ({ax},{ay})→({bx},{by})"
            );
            // Determinism: the same plan twice.
            let again = plan_decoration_bands(&ws, 0.12, &region).expect("the rerun bands");
            assert_eq!(again.band_classes, plan.band_classes, "determinism");
            // Translation invariance: the same strap 7.3/-2.9 away.
            let ws2 = vec![wall((ax + 7.3, ay - 2.9), (bx + 7.3, by - 2.9))];
            let region2 = BBox::new(pt(6.0, -4.0), pt(13.0, 2.0));
            let plan2 =
                plan_decoration_bands(&ws2, 0.12, &region2).expect("the translated strap bands");
            assert_eq!(
                plan2.band_classes,
                vec![want],
                "translation invariance at ({ax},{ay})→({bx},{by})"
            );
        }
    }

    /// Bent strands: the LONGEST run names the arm. The horizontal L
    /// (long leg 4, short leg 1) carries the 0° arm (0); the rotated L
    /// carries the 90° arm (1) — strictly ordered runs, no tie.
    #[test]
    fn class_law_bent_strand_longest_run() {
        let region = BBox::new(pt(-1.0, -1.0), pt(6.0, 6.0));
        let ws = vec![wall((0.0, 0.0), (4.0, 0.0)), wall((4.0, 0.0), (4.0, 1.0))];
        let plan = plan_decoration_bands(&ws, 0.12, &region).expect("the L bands");
        assert_eq!(plan.band_classes, vec![0], "the long leg's arm dominates");
        let ws = vec![wall((0.0, 0.0), (0.0, 4.0)), wall((0.0, 4.0), (1.0, 4.0))];
        let plan = plan_decoration_bands(&ws, 0.12, &region).expect("the rotated L bands");
        assert_eq!(plan.band_classes, vec![1], "the long leg's arm dominates");
    }

    /// Directionally mixed strands take class 0: the 6-step staircase
    /// alternates 0°/90° every edge — six runs of 1/6 of the length
    /// each, below the 25% minority floor. No arm dominates; the
    /// palette's first arm is the honest reading.
    #[test]
    fn class_law_mixed_strand_class_zero() {
        let ws = vec![
            wall((0.0, 0.0), (1.0, 0.0)),
            wall((1.0, 0.0), (1.0, 1.0)),
            wall((1.0, 1.0), (2.0, 1.0)),
            wall((2.0, 1.0), (2.0, 2.0)),
            wall((2.0, 2.0), (3.0, 2.0)),
            wall((3.0, 2.0), (3.0, 3.0)),
        ];
        let region = BBox::new(pt(-1.0, -1.0), pt(5.0, 5.0));
        let plan = plan_decoration_bands(&ws, 0.12, &region).expect("the staircase bands");
        assert_eq!(plan.band_classes, vec![0], "no run carries 25% of the length");
        let again = plan_decoration_bands(&ws, 0.12, &region).expect("the rerun bands");
        assert_eq!(again.band_classes, plan.band_classes, "determinism");
    }

    /// Length ties resolve GEOMETRICALLY (smallest angle), never by walk
    /// order — the walk's start vertex/direction is window-dependent, and
    /// strict float comparison of equal-length runs decided by 1e-16 noise
    /// (the lattice-slide flip the fix removes). Two tied runs (45° and 0°,
    /// 50% each): the 0° arm wins — forward AND reversed traversal alike.
    #[test]
    fn class_law_length_ties_resolve_geometrically() {
        let s2 = std::f64::consts::FRAC_1_SQRT_2;
        let region = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0));
        let ws = vec![wall((0.0, 0.0), (s2, s2)), wall((s2, s2), (s2 + 1.0, s2))];
        let plan = plan_decoration_bands(&ws, 0.12, &region).expect("the L bands");
        assert_eq!(plan.band_classes, vec![0], "tied runs: smallest angle (0°) wins");
        let rev = vec![wall((s2 + 1.0, s2), (s2, s2)), wall((s2, s2), (0.0, 0.0))];
        let plan = plan_decoration_bands(&rev, 0.12, &region).expect("the reversed L bands");
        assert_eq!(plan.band_classes, vec![0], "reversal invariance");
        // The parallelogram loop (khatam's exact shape): four equal runs
        // alternating 112.5°/157.5°, each EXACTLY 25% of the centreline —
        // the mixed floor carries the tie tolerance (an exactly-25% run is
        // NOT mixed), the tie resolves to 112.5° -> bin 5 -> arm 2.
        let a = 112.5_f64.to_radians().cos();
        let b = 112.5_f64.to_radians().sin();
        let c = 157.5_f64.to_radians().cos();
        let d = 157.5_f64.to_radians().sin();
        let v1 = (a, b);
        let v2 = (a + c, b + d);
        let v3 = (c, d);
        let region = BBox::new(pt(-2.0, -1.0), pt(1.0, 2.0));
        let ws = vec![
            wall((0.0, 0.0), v1),
            wall(v1, v2),
            wall(v2, v3),
            wall(v3, (0.0, 0.0)),
        ];
        let plan = plan_decoration_bands(&ws, 0.12, &region).expect("the parallelogram bands");
        assert_eq!(
            plan.band_classes,
            vec![2],
            "four-way 25% tie: 112.5° (bin 5) -> arm 2, not mixed"
        );
    }

    /// The canonical torus surface (round-7 canonical plan): the SAME law
    /// reads each torus strand's UNTRIMMED plane-lift centreline, closed
    /// across its lattice net displacement ([`torus_classes`]). A straight
    /// periodic strap reads its direction's arm however the walk entered
    /// it — seam continuation collinear, reversed traversal, and a
    /// mid-run walk start whose head/tail runs merge across the wrap.
    #[test]
    fn class_law_torus_centrelines_and_seam() {
        let cstrand = |lifts: Vec<Vec2>, net_disp: Vec2| CStrand {
            pts: Vec::new(),
            lifts,
            closed: true,
            visits: Vec::new(),
            edges: Vec::new(),
            net_disp,
            net_coeff: (0, 0),
        };
        // 0° strap, seam closes collinear: arm 0.
        let s = torus_classes(&[cstrand(vec![pt(0.0, 0.0), pt(1.0, 0.0)], pt(2.0, 0.0))]);
        assert_eq!(s, vec![0], "the 0° periodic strap reads arm 0");
        // 90° strap: arm 1.
        let s = torus_classes(&[cstrand(vec![pt(0.0, 0.0), pt(0.0, 1.0)], pt(0.0, 2.0))]);
        assert_eq!(s, vec![1], "the 90° periodic strap reads arm 1");
        // Reversed traversal + seam wrap: the −x leg and the +x seam are
        // one physical direction (mod π) — one run, arm 0.
        let s = torus_classes(&[cstrand(vec![pt(1.0, 0.0), pt(0.0, 0.0)], pt(2.0, 0.0))]);
        assert_eq!(s, vec![0], "reversal invariance across the seam");
    }

    /// The square@45 weave under the bands entry: FULL INTERLACE — the
    /// crossing gates AND the parity system both close (the same pair
    /// the strict Interlace arm runs), so the bands carry breaks at the
    /// crossings; faces stay EMPTY (the base tiling stays visible
    /// between the bands); two side lines per strand; the two ±45° wall
    /// families weave the direction arms 2/0 (round-7 defect 5 — the
    /// rank law's one-class reading is retired); the verdict counts the
    /// breaks; the plan is deterministic.
    #[test]
    fn bands_square45_full_interlace() {
        let ws = walls(&square_grid(4), 45.0);
        let plan = plan_decoration_bands(&ws, 0.12, &sq_core4(4)).expect("bands on square@45");
        assert_eq!(plan.bands, Some(BandsMode::Interlace));
        assert!(plan.faces.is_empty(), "bands paint no faces — the base shows between them");
        assert!(!plan.band_fills.is_empty(), "the strands carry band fills");
        assert_eq!(
            plan.side_lines.len(),
            2 * plan.band_fills.len(),
            "two side lines per strand"
        );
        assert_eq!(plan.band_classes.len(), plan.band_fills.len(), "one class per band");
        assert_eq!(
            plan.band_holes.len(),
            plan.band_fills.len(),
            "one extra-hole list per band fill"
        );
        assert!(
            plan.band_holes.iter().all(|h| h.is_empty()),
            "this clean weave needs no subtractive holes"
        );
        // The direction-arm class law (round-7 defect 5): the square@45
        // weave runs in the ±45° wall families — 45° → bin 2 → arm 2,
        // 135° (mod π) → bin 6 → arm 0 — so the weave alternates the two
        // arms (measured at the rebased tip; the sequence is the plan's
        // own deterministic walk order). The rank law's "single weave =
        // one class" premise is falsified BY DESIGN: the arms are the
        // variety the law exists to carry.
        assert_eq!(
            plan.band_classes,
            vec![2, 0, 2, 0, 2, 0, 2, 0],
            "the ±45° families carry arms 2/0: classes {:?}, patch classes {:?}",
            plan.band_classes,
            plan.patch_classes
        );
        assert!(!plan.break_quads.is_empty(), "the closed parity carries over/under breaks");
        assert_eq!(plan.break_patch.len(), plan.break_quads.len());
        assert_eq!(plan.over_lines.len(), plan.break_quads.len());
        assert_eq!(
            plan.patch_classes.len(),
            plan.break_patch.len(),
            "one class per over patch"
        );
        // Closed strands carry (outer, hole) rings of EQUAL length — the
        // pairing the GUI canvas's quad-strip triangulation relies on.
        for (outer, hole) in &plan.band_fills {
            if let Some(ho) = hole {
                assert_eq!(
                    outer.len(),
                    ho.len(),
                    "the offset feet stay index-paired for the quad strip"
                );
            }
        }
        // The verdict: the layering facts ("interlace bands — N strands ·
        // N woven crossings · N flush joins · N caps"), cross-checked
        // against the plan.
        let note = bands_annotation(&plan).expect("the interlace verdict");
        let woven: usize = note
            .split(" woven crossings")
            .next()
            .and_then(|head| head.rsplit('·').next())
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or_else(|| panic!("bad verdict {note:?}"));
        assert_eq!(
            woven,
            plan.break_quads.len(),
            "the verdict counts the woven crossings"
        );
        // Determinism: the same walls and region reproduce the plan.
        let again = plan_decoration_bands(&ws, 0.12, &sq_core4(4)).expect("determinism");
        assert_eq!(plan, again, "the bands plan is deterministic");
    }

    // ─────────────────────── bandsplit gate tooling (ideal quads) ──

    /// Crossing-number point-in-polygon (ray cast to +x): the test's own
    /// containment oracle — independent of the emitter's bookkeeping.
    fn pip_crossing(p: Vec2, poly: &[Vec2]) -> bool {
        let mut inside = false;
        let n = poly.len();
        for i in 0..n {
            let a = poly[i];
            let b = poly[(i + 1) % n];
            if (a.y > p.y) != (b.y > p.y) {
                let x_at = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
                if p.x < x_at {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// The ideal-quad emitter re-runs the bands phase-1 pipeline and its
    /// union covers every in-view centerline edge midpoint (the physical
    /// strap definition — the quad strip must contain the spine it
    /// offsets), emits canonical CCW quads only, is deterministic, and the
    /// view clip drops far-region quads while keeping every in-view quad.
    #[test]
    fn bands_ideal_quads_cover_the_centerlines() {
        let ws = walls(&square_grid(4), 45.0);
        let region = sq_core4(4);
        let quads = bands_ideal_quads(&ws, 0.12, &region);
        assert!(!quads.is_empty(), "the square@45 weave emits rung quads");
        for q in &quads {
            assert!(
                quad_signed_area2(q) >= 0.0,
                "every emitted quad is canonical CCW"
            );
        }
        // Containment: re-run the pipeline (in-module) and check every
        // in-view centerline edge midpoint lies in the emitted union.
        let split = split_walls_at_crossings(&ws, region);
        let m = build_map_with(&split, OddMode::Pair);
        let (strands, _at) = walk_strands(&m);
        assert!(!strands.is_empty(), "the substrate walks strands");
        let mut checked = 0usize;
        for s in &strands {
            let n = s.pts.len();
            if n < 2 {
                continue;
            }
            let last = if s.closed { n } else { n - 1 };
            for i in 0..last {
                let a = m.pts[s.pts[i]];
                let b = m.pts[s.pts[(i + 1) % n]];
                let mid = Vec2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                // The split does not clip wall endpoints: strands run past
                // the view, and the emitter's region filter drops their
                // wholly-outside quads. Only in-view midpoints are checked.
                if mid.x < region.min.x
                    || mid.x > region.max.x
                    || mid.y < region.min.y
                    || mid.y > region.max.y
                {
                    continue;
                }
                assert!(
                    quads.iter().any(|q| pip_crossing(mid, &q.to_vec())),
                    "centerline edge midpoint ({:.4}, {:.4}) is inside the ideal union",
                    mid.x,
                    mid.y
                );
                checked += 1;
            }
        }
        assert!(checked > 0, "the substrate carries centerline edges");
        // Determinism.
        let again = bands_ideal_quads(&ws, 0.12, &region);
        assert_eq!(quads, again, "the emitter is deterministic");
        // View clip: a far region emits nothing; a superset region keeps
        // every in-view quad.
        let far = BBox::new(pt(100.0, 100.0), pt(101.0, 101.0));
        assert!(
            bands_ideal_quads(&ws, 0.12, &far).is_empty(),
            "the far region clips everything away"
        );
        let huge = BBox::new(pt(-100.0, -100.0), pt(100.0, 100.0));
        assert!(
            bands_ideal_quads(&ws, 0.12, &huge).len() >= quads.len(),
            "the huge region keeps every in-view quad"
        );
    }

    /// A closed strand (one square loop) emits exactly one rung quad per
    /// centerline edge — the wrap seam included — all strictly CCW, the
    /// loop's edge midpoints covered, and the quad areas summing to the
    /// annulus the plan fills (the exact tiling of a simple loop band).
    #[test]
    fn bands_ideal_quads_closed_loop_wraps() {
        let o = pt(0.0, 0.0);
        let ws = vec![
            Wall {
                a: o,
                b: pt(4.0, 0.0),
            },
            Wall {
                a: pt(4.0, 0.0),
                b: pt(4.0, 4.0),
            },
            Wall {
                a: pt(4.0, 4.0),
                b: pt(0.0, 4.0),
            },
            Wall {
                a: pt(0.0, 4.0),
                b: o,
            },
        ];
        let region = BBox::new(pt(-1.0, -1.0), pt(5.0, 5.0));
        let quads = bands_ideal_quads(&ws, 0.4, &region);
        assert_eq!(quads.len(), 4, "one rung quad per loop edge (wrap included)");
        for q in &quads {
            assert!(quad_signed_area2(q) > 0.0, "the loop quads are CCW");
        }
        // The loop's four edge midpoints are covered.
        let split = split_walls_at_crossings(&ws, region);
        let m = build_map_with(&split, OddMode::Pair);
        let (strands, _at) = walk_strands(&m);
        let closed: Vec<_> = strands.iter().filter(|s| s.closed).collect();
        assert_eq!(closed.len(), 1, "the loop walks as ONE closed strand");
        let s = closed[0];
        let n = s.pts.len();
        assert_eq!(n, 4, "the loop has four vertices");
        for i in 0..n {
            let a = m.pts[s.pts[i]];
            let b = m.pts[s.pts[(i + 1) % n]];
            let mid = Vec2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            assert!(
                quads.iter().any(|q| pip_crossing(mid, &q.to_vec())),
                "loop edge midpoint ({:.4}, {:.4}) is covered",
                mid.x,
                mid.y
            );
        }
        // The annulus area invariant: the rung quads tile the loop band
        // exactly — their areas sum to |outer| − |hole| of the plan's fill.
        let plan = plan_decoration_bands(&ws, 0.4, &region).expect("bands on the loop");
        let (outer, hole) = &plan.band_fills[0];
        let hole = hole.as_ref().expect("the closed loop carries a hole");
        let q_area: f64 = quads.iter().map(|q| quad_signed_area2(q) / 2.0).sum();
        let want = (poly_area(outer) - poly_area(hole)).abs();
        assert!(
            (q_area - want).abs() <= 1e-9 * want.max(1.0),
            "annulus area {want} vs quad strip {q_area}"
        );
    }

    // ------------------------------------------------- vertex splitting ----

    /// Find a map vertex by coordinates (hand-built-map convenience).
    fn vtx(m: &WallMap, x: f64, y: f64) -> usize {
        m.pts
            .iter()
            .position(|p| (p.x - x).abs() < 1e-9 && (p.y - y).abs() < 1e-9)
            .unwrap_or_else(|| panic!("no map vertex at ({x}, {y})"))
    }

    /// The open figure-eight: the strand S–A–X–C–B–X–D–E passes through
    /// the degree-4 joint X twice. The splitter cuts at every occurrence
    /// of X: the head [S,A,X] and tail [X,D,E] stay open with synthetic
    /// visits at the cut ends (the parent's slot positions carried over),
    /// the middle loop [X,C,B,X] becomes a true closed ring stored WITHOUT
    /// the duplicated endpoint (the parent's cycle convention). The
    /// census at X keeps exactly two passes from DISTINCT strands, so the
    /// contact weaves instead of carving an evenodd lens in one ring.
    #[test]
    fn split_open_figure_eight() {
        let ws = vec![
            wall((-4.0, 0.0), (-2.0, 0.0)),
            wall((-2.0, 0.0), (0.0, 0.0)),
            wall((0.0, 0.0), (2.0, 0.0)),
            wall((2.0, 0.0), (0.0, 3.0)),
            wall((0.0, 3.0), (0.0, 0.0)),
            wall((0.0, 0.0), (0.0, -3.0)),
            wall((0.0, -3.0), (4.0, 0.0)),
        ];
        let m = build_map(&ws);
        let (strands, _at) = walk_strands(&m);
        assert_eq!(strands.len(), 1, "the walls walk as one open strand");
        let split = split_repeated_vertices(&m, &strands);
        assert_eq!(split.groups, vec![vec![0, 1, 2]], "three pieces, one group");
        let (s, a, x, c, b, d, e) = (
            vtx(&m, -4.0, 0.0),
            vtx(&m, -2.0, 0.0),
            vtx(&m, 0.0, 0.0),
            vtx(&m, 2.0, 0.0),
            vtx(&m, 0.0, 3.0),
            vtx(&m, 0.0, -3.0),
            vtx(&m, 4.0, 0.0),
        );
        // Head: open, one synthetic visit at the cut (parent slot 0).
        let h = &split.strands[0];
        assert!(!h.closed);
        assert_eq!(h.pts, vec![s, a, x]);
        assert_eq!(h.visits.len(), 1);
        assert_eq!(h.visits[0].vtx, x);
        assert_eq!(h.visits[0].pos, 0);
        assert!((h.visits[0].dprev - 4.0).abs() < 1e-12, "dprev = |SA|+|AX|");
        assert_eq!(h.visits[0].dnext, 0.0, "the cut end carries no arc beyond");
        // Middle: the closed ring without the duplicated endpoint vertex.
        let lp = &split.strands[1];
        assert!(lp.closed);
        assert_eq!(lp.pts, vec![x, c, b]);
        assert!(lp.visits.is_empty(), "the loop piece carries no synthetic");
        // Tail: open, one synthetic visit at the cut (parent slot 1).
        let t = &split.strands[2];
        assert!(!t.closed);
        assert_eq!(t.pts, vec![x, d, e]);
        assert_eq!(t.visits.len(), 1);
        assert_eq!(t.visits[0].vtx, x);
        assert_eq!(t.visits[0].pos, 1);
        assert_eq!(t.visits[0].dprev, 0.0, "the cut end carries no arc behind");
        assert!((t.visits[0].dnext - 8.0).abs() < 1e-12, "dnext = |XD|+|DE|");
        // Census: X keeps exactly two passes from distinct strands → woven.
        assert_eq!(split.at[x].len(), 2);
        assert_ne!(split.at[x][0].0, split.at[x][1].0);
        // Offsets stay finite on every piece (no NaN mitres at the cuts).
        for s in &split.strands {
            let (l, r) = offset_pts(&m, s, 0.1);
            assert!(
                l.iter().chain(r.iter()).all(|p| p.x.is_finite() && p.y.is_finite()),
                "piece offsets are finite"
            );
        }
    }

    /// The closed figure-eight: two loops through the joint X in ONE
    /// closed strand. The splitter cuts the cycle into two closed ring
    /// pieces (each ending-vertex shared with X), the synthetic visits
    /// land on the DEPARTING pieces (each arriving piece is a loop at X),
    /// and the census at X keeps its two passes from distinct strands.
    #[test]
    fn split_closed_figure_eight() {
        let ws = vec![
            wall((0.0, 0.0), (2.0, 0.0)),
            wall((2.0, 0.0), (0.0, 2.0)),
            wall((0.0, 2.0), (0.0, 0.0)),
            wall((0.0, 0.0), (0.0, -2.0)),
            wall((0.0, -2.0), (-2.0, 0.0)),
            wall((-2.0, 0.0), (0.0, 0.0)),
        ];
        let m = build_map(&ws);
        let (strands, _at) = walk_strands(&m);
        assert_eq!(strands.len(), 1, "the walls walk as one closed strand");
        assert!(strands[0].closed);
        let split = split_repeated_vertices(&m, &strands);
        assert_eq!(split.groups, vec![vec![0, 1]], "two pieces, one group");
        let (x, a, b, c, d) = (
            vtx(&m, 0.0, 0.0),
            vtx(&m, -2.0, 0.0),
            vtx(&m, 0.0, 2.0),
            vtx(&m, 2.0, 0.0),
            vtx(&m, 0.0, -2.0),
        );
        // Both pieces are closed rings WITHOUT duplicated endpoints.
        // The synthetic visits carry the parent's slot positions (0 and
        // 1 — one per piece, the two passes through X).
        let mut poss = Vec::new();
        for p in &split.strands {
            assert!(p.closed, "every piece is a closed ring");
            assert!(
                p.pts.windows(2).all(|w| w[0] != w[1]),
                "no consecutive duplicate vertices"
            );
            assert_eq!(p.visits.len(), 1, "one synthetic visit per ring");
            assert_eq!(p.visits[0].vtx, x);
            assert_eq!(p.visits[0].dprev, 0.0, "the seam visit starts the arc");
            poss.push(p.visits[0].pos);
        }
        poss.sort_unstable();
        assert_eq!(poss, vec![0, 1], "the parent's two slot positions survive");
        // The two rings are the two loops (each contains X plus two
        // corners), in cut order.
        let mut found = [false; 2];
        for p in &split.strands {
            let set: std::collections::BTreeSet<usize> = p.pts.iter().copied().collect();
            if set == [x, b, c].into_iter().collect() {
                found[0] = true;
            } else if set == [x, a, d].into_iter().collect() {
                found[1] = true;
            } else {
                panic!("unexpected piece vertices {set:?}");
            }
        }
        assert!(found[0] && found[1], "both loops present");
        // Census: X keeps exactly two passes from distinct strands.
        assert_eq!(split.at[x].len(), 2);
        assert_ne!(split.at[x][0].0, split.at[x][1].0);
        for s in &split.strands {
            let (l, r) = offset_pts(&m, s, 0.1);
            assert!(
                l.iter().chain(r.iter()).all(|p| p.x.is_finite() && p.y.is_finite()),
                "ring offsets are finite"
            );
        }
    }

    /// Three passes through one joint (the at3 residual): the strand
    /// S–X–C–B–X–F–G–X–H–E visits the degree-6 joint X three times. Each
    /// pass keeps exactly one census entry (the middle and tail pieces
    /// carry the synthesised visits; the first loop piece carries none),
    /// so the census multiplicity survives the split: at[X] has THREE
    /// entries — the census's ≥3 skip keeps the contact continuous (the
    /// accepted residual, not a woven crossing).
    #[test]
    fn split_three_occurrences_keep_census_multiplicity() {
        let ws = vec![
            wall((-3.0, 0.0), (0.0, 0.0)),
            wall((0.0, 0.0), (2.0, 0.0)),
            wall((2.0, 0.0), (2.0, 2.0)),
            wall((2.0, 2.0), (0.0, 0.0)),
            wall((0.0, 0.0), (-1.0, -1.0)),
            wall((-1.0, -1.0), (0.0, -2.0)),
            wall((0.0, -2.0), (0.0, 0.0)),
            wall((0.0, 0.0), (0.0, 2.0)),
            wall((0.0, 2.0), (0.0, 4.0)),
        ];
        let m = build_map(&ws);
        let (strands, _at) = walk_strands(&m);
        assert_eq!(strands.len(), 1, "the walls walk as one open strand");
        let split = split_repeated_vertices(&m, &strands);
        assert_eq!(split.groups, vec![vec![0, 1, 2, 3]], "four pieces, one group");
        let (s, x, c, b, f, g, h, e) = (
            vtx(&m, -3.0, 0.0),
            vtx(&m, 0.0, 0.0),
            vtx(&m, 2.0, 0.0),
            vtx(&m, 2.0, 2.0),
            vtx(&m, -1.0, -1.0),
            vtx(&m, 0.0, -2.0),
            vtx(&m, 0.0, 2.0),
            vtx(&m, 0.0, 4.0),
        );
        // Head: open [S,X] with the synthetic at its cut end (slot 0).
        let h0 = &split.strands[0];
        assert!(!h0.closed);
        assert_eq!(h0.pts, vec![s, x]);
        assert_eq!(h0.visits.len(), 1);
        assert_eq!((h0.visits[0].vtx, h0.visits[0].pos), (x, 0));
        assert!((h0.visits[0].dprev - 3.0).abs() < 1e-12);
        assert_eq!(h0.visits[0].dnext, 0.0);
        // First loop: closed [X,C,B], no visits (both its cuts' passes
        // were carried by the arriving/departing pieces).
        let l1 = &split.strands[1];
        assert!(l1.closed);
        assert_eq!(l1.pts, vec![x, c, b]);
        assert!(l1.visits.is_empty());
        // Second loop: closed [X,F,G], synthetic slot 1 at the seam.
        let l2 = &split.strands[2];
        assert!(l2.closed);
        assert_eq!(l2.pts, vec![x, f, g]);
        assert_eq!(l2.visits.len(), 1);
        assert_eq!((l2.visits[0].vtx, l2.visits[0].pos), (x, 1));
        assert_eq!(l2.visits[0].dprev, 0.0);
        // Tail: open [X,H,E], synthetic slot 2 at the cut end.
        let t = &split.strands[3];
        assert!(!t.closed);
        assert_eq!(t.pts, vec![x, h, e]);
        assert_eq!(t.visits.len(), 1);
        assert_eq!((t.visits[0].vtx, t.visits[0].pos), (x, 2));
        assert_eq!(t.visits[0].dprev, 0.0);
        assert!((t.visits[0].dnext - 4.0).abs() < 1e-12, "|XH|+|HE|");
        // Census multiplicity survives: THREE entries at X (the ≥3 skip).
        assert_eq!(split.at[x].len(), 3);
        let ids: std::collections::BTreeSet<usize> =
            split.at[x].iter().map(|&(si, _)| si).collect();
        assert_eq!(ids.len(), 3, "three distinct strands pass X");
        for s in &split.strands {
            let (l, r) = offset_pts(&m, s, 0.1);
            assert!(
                l.iter().chain(r.iter()).all(|p| p.x.is_finite() && p.y.is_finite()),
                "piece offsets are finite"
            );
        }
    }

    /// Zero repeats: the splitter is the IDENTITY — same strand count,
    /// same pts/closed/visits, empty groups, identical census (the
    /// byte-identity mechanism for the zero-repeat cards).
    #[test]
    fn split_zero_repeat_is_identity() {
        let ws = vec![
            wall((-3.0, 0.0), (-1.0, 0.0)),
            wall((-1.0, 0.0), (1.0, 0.0)),
            wall((1.0, 0.0), (3.0, 0.0)),
            wall((10.0, 10.0), (11.0, 10.0)),
            wall((11.0, 10.0), (11.0, 11.0)),
            wall((11.0, 11.0), (10.0, 11.0)),
            wall((10.0, 11.0), (10.0, 10.0)),
        ];
        let m = build_map(&ws);
        let (strands, at) = walk_strands(&m);
        assert_eq!(strands.len(), 2, "one open line + one closed loop");
        let split = split_repeated_vertices(&m, &strands);
        assert!(split.groups.is_empty(), "no strand revisits a vertex");
        assert_eq!(split.strands.len(), strands.len());
        for (p, q) in split.strands.iter().zip(&strands) {
            assert_eq!(p.pts, q.pts);
            assert_eq!(p.closed, q.closed);
            assert_eq!(p.visits.len(), q.visits.len());
            for (a, b) in p.visits.iter().zip(&q.visits) {
                assert_eq!(
                    (a.vtx, a.pos, a.dprev, a.dnext),
                    (b.vtx, b.pos, b.dprev, b.dnext)
                );
            }
        }
        assert_eq!(split.at, at, "the rebuilt census is the parent census");
    }

    /// The generic-δ square host (δ = 30°: rays end at non-midpoint
    /// boundary points — the exit1/d2c regime the STRICT gates refuse):
    /// the bands entry does NOT refuse. The view region is the inner
    /// `sq_core4(3)` core; the round-7 stray clip cuts the base walls to
    /// that region BEFORE the map/walk, so EVERY strand end of this host
    /// sits on the clip border — the census's 8 X pass-throughs each ride
    /// a 2-visit strand whose over side carries one stub arc and one
    /// genuine 0.366 neighbour arc (the chord lattice admits only 30°
    /// and 90° crossings; hu = 1.16·d at LINE_FRAC = 0.16).
    ///
    /// The stub arcs no longer cap the break law
    /// ([`mark_clip_stub_caps`], the 132-joint window-edge artifact
    /// class): the cap is the min of the two arcs, so the stub side drops
    /// out (∞) and the genuine 0.366 neighbour governs. The two crossing
    /// families split on the round-8 cover law against 0.48·0.366 =
    /// 0.176: the four 90° crossings (t_cover = hu = 0.0696) WEAVE —
    /// four erase quads + patches + over line sets, regime Interlace —
    /// while the four 30° crossings (t_cover = 0.2431) still clamp-skip:
    /// a full patch there would run into the neighbouring crossing's
    /// patch (0.243 + 0.243 > 0.366), the clamp policy's home case. The
    /// four clamped crossings are the interior ones (the cont_clamps
    /// gate keeps the window-edge junctions out of the continuous side
    /// trim): each cuts BOTH side polylines of its plan-lower strand
    /// across the over strip — 8 of the 16 sides split, 24 surviving
    /// fragments, attributed by the parallel `side_owners`. The vertex
    /// treatment still trims the T-end stubs flush and caps the dangling
    /// ends; caps + flush joins account for every end of every SURVIVING
    /// open strand (two per strand — deleted strands contribute nothing).
    /// (Re-derived 2026-12-27 with the stub-cap fix: before it every
    /// rim crossing's cap was the ~CLIP_PAD·√2 stub arc, all 8 clamped,
    /// regime Flat; the M404 rebase had it Flat under the round-8
    /// clamp-skip, and pre-round-8 it was Interlace with 8 clamped
    /// patches emitted.)
    #[test]
    fn bands_generic_delta_stubs_weave_dense_clamps_continuous() {
        let ws = walls(&square_grid(3), 30.0);
        let plan =
            plan_decoration_bands(&ws, 0.12, &sq_core4(3)).expect("bands render the generic δ");
        eprintln!("bandv5 δ=30 summary={:?}", plan_summary(&plan));
        eprintln!("bandv5 δ=30 crossings={} note={:?}", plan.bands_crossings, bands_annotation(&plan));
        assert_eq!(
            plan.bands,
            Some(BandsMode::Interlace),
            "the four 90° stub-cap crossings weave: the regime is no longer Flat"
        );
        assert!(plan.faces.is_empty(), "bands paint no faces");
        assert_eq!(
            plan.break_quads.len(),
            4,
            "the four 90° crossings emit erase quads (t_cover = hu = 0.0696 ≤ 0.48·0.366); \
             pre-fix all 8 were stub-clamped"
        );
        assert_eq!(plan.bands_crossings, 8, "the census keeps the 8 X pass-throughs");
        assert!(!plan.band_fills.is_empty(), "the strands still carry band fills");
        // v8 continuous-crossing side trim (the under-ink fix): clamp-
        // skipped crossings are drawn continuous, so the plan-lower
        // strand's dark side stroke ran raw across the plan-higher
        // band's fill. Those crossings cut the lower strand's side
        // polylines across the over band's stroke-spanning strip and
        // walk each cut end out to the foreign-fill union border — the
        // surviving side lines are FRAGMENTS (24 entries over the 8
        // strands' 16 original sides; the 4 interior clamps' 8 lower
        // sides split once each), attributed to their strands by the
        // parallel `side_owners`. The count is UNCHANGED by the stub-cap
        // fix: the 4 crossings that flipped to woven were window-edge
        // junctions the cont_clamps gate never recorded; the 4 clamped
        // ones are the same interior genuine-cap clamps as before (their
        // cap is now the real 0.366 neighbour, not the stub arc).
        assert_eq!(
            plan.side_lines.len(),
            24,
            "the clamped crossings' side trim splits the lower strands' sides into fragments"
        );
        assert_eq!(
            plan.side_owners.len(),
            plan.side_lines.len(),
            "one owner per side entry, parallel to side_lines"
        );
        assert!(
            plan.side_owners.iter().all(|&o| o < plan.band_fills.len()),
            "every side fragment belongs to a surviving band fill"
        );
        assert_eq!(plan.band_classes.len(), plan.band_fills.len(), "one class per band");
        assert_eq!(
            plan.band_holes.len(),
            plan.band_fills.len(),
            "one extra-hole list per band fill"
        );
        assert_eq!(plan.break_patch.len(), plan.break_quads.len());
        assert_eq!(plan.over_lines.len(), plan.break_quads.len());
        assert!(plan.bands_caps + plan.bands_flush > 0, "the open ends are treated");
        let open_rings = plan.band_fills.iter().filter(|(_, h)| h.is_none()).count();
        assert_eq!(
            plan.bands_caps + plan.bands_flush,
            open_rings * 2,
            "caps + flush joins account for every surviving open end"
        );
        let note = bands_annotation(&plan).expect("the verdict");
        assert!(
            note.starts_with("interlace bands — "),
            "the verdict names the regime: {note:?}"
        );
        let continuous = plan.bands_crossings - plan.break_quads.len();
        assert!(
            note.contains(&format!(
                "· {continuous} crossings drawn continuous (no break geometry)"
            )),
            "the continuous rider names every skipped crossing: {note:?}"
        );
        let woven: usize = note
            .split(" woven crossings")
            .next()
            .and_then(|head| head.rsplit('·').next())
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or_else(|| panic!("bad verdict {note:?}"));
        assert_eq!(woven, plan.break_quads.len(), "the verdict counts the woven crossings");
        // Determinism: the same walls and region reproduce the plan.
        let again = plan_decoration_bands(&ws, 0.12, &sq_core4(3)).expect("determinism");
        assert_eq!(plan, again, "the bands plan is deterministic");
    }

    /// A test-side plan summary (the census numbers the bands tests
    /// print for the report).
    fn plan_summary(plan: &DecorationPlan) -> (&'static str, usize, usize, usize, usize, usize) {
        (
            match plan.bands {
                Some(BandsMode::Interlace) => "Interlace",
                Some(BandsMode::Flat) => "Flat",
                None => "None",
            },
            plan.band_fills.len(),
            plan.side_lines.len(),
            plan.break_quads.len(),
            plan.bands_flush,
            plan.bands_caps,
        )
    }

    /// An invalid band width is the same honest refusal the strict paths
    /// emit — style-named ("strapwork-bands"), reason-named, no SVG.
    #[test]
    fn bands_reject_invalid_width_honestly() {
        let ws = walls(&square_grid(2), 45.0);
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let e = plan_decoration_bands(&ws, bad, &sq_core4(2))
                .expect_err("a non-positive or non-finite width must refuse");
            assert_eq!(e.style, "strapwork-bands", "the refusal names the style: {e}");
            assert!(
                e.reason.contains("positive finite"),
                "the refusal names the requirement: {e}"
            );
        }
    }

    /// Shallow clamp-skipped crossings (sin below the strip floor
    /// [`CONTINUOUS_TRIM_DEEP_MIN_SIN`]): the continuous side trim records
    /// them (the recording floor is the tangential bound) but must NOT cut
    /// the deep strip chord — at sin = sin(16°) ≈ 0.2756 on the δ = 8°
    /// square host, the chord `2·(d+lh)/sin` would shred the under band's
    /// sides. The fill-hazard treatment cuts only the side ink whose stroke
    /// can touch the over band's fill, so the plan gains the few hazard
    /// fragments and leaves no under-side ink visible inside a higher-order
    /// fill (the defect class: 438 sampled hits at the strip-only floor).
    #[test]
    fn bands_shallow_clamp_uses_fill_hazard_trim() {
        let ws = walls(&square_grid(3), 8.0);
        let region = BBox::new(pt(0.5, 0.5), pt(2.5, 2.5));
        let band_w = 0.12;
        let plan =
            plan_decoration_bands(&ws, band_w, &region).expect("bands render the δ=8° host");
        assert_eq!(plan.bands, Some(BandsMode::Flat));
        assert!(plan.break_quads.is_empty(), "no break geometry: every crossing is clamp-skipped");
        assert_eq!(plan.bands_crossings, 28, "the census keeps the 28 pass-throughs");
        assert_eq!(plan.band_fills.len(), 8, "8 strands");
        // Four shallow crossings (sin 16° < 0.3) add their hazard fragments
        // on top of the deep strip cuts: 24 strip-only rings → 28.
        assert_eq!(
            plan.side_lines.len(),
            28,
            "shallow clamp trims add hazard fragments (24 strip-only rings → 28)"
        );
        assert_eq!(plan.side_owners.len(), plan.side_lines.len());
        assert!(plan.side_owners.iter().all(|&o| o < plan.band_fills.len()));
        assert_eq!(plan.band_classes.len(), plan.band_fills.len());
        assert_eq!(plan.band_holes.len(), plan.band_fills.len());
        assert_eq!(plan.bands_caps + plan.bands_flush, 16, "every open end is treated");
        // No surviving side-line ink lies inside a HIGHER-order band fill
        // (the fills painted after the side's own band; the visible
        // under-ink class). Dense grid sampling on every fragment.
        let step = 0.004;
        let nfills = plan.band_fills.len();
        let mut visible_hi = 0usize;
        for (ri, (ring, closed)) in plan.side_lines.iter().enumerate() {
            let si = plan.side_owners.get(ri).copied().unwrap_or(ri / 2);
            let m = ring.len();
            let segs = if *closed { m } else { m.saturating_sub(1) };
            for k in 0..segs {
                let (a, b) = (ring[k], ring[(k + 1) % m]);
                let seg_len = (b - a).length();
                if seg_len <= 0.0 {
                    continue;
                }
                let ns = (seg_len / step).ceil().max(1.0) as usize;
                for i in 0..=ns {
                    let p = a + (b - a) * (i as f64 / ns as f64);
                    for bi in (si + 1)..nfills {
                        let (outer, hole) = &plan.band_fills[bi];
                        if strictly_inside_fill(p, outer, hole.as_ref()) {
                            visible_hi += 1;
                            break;
                        }
                    }
                }
            }
        }
        assert_eq!(visible_hi, 0, "no under-side ink inside a higher-order fill");
        // No orphan tips: every open side fragment endpoint lies strictly
        // inside NO foreign fill (the D1 acceptance metric).
        for (ri, (ring, closed)) in plan.side_lines.iter().enumerate() {
            if *closed || ring.len() < 2 {
                continue;
            }
            let si = plan.side_owners.get(ri).copied().unwrap_or(ri / 2);
            for tip in [ring[0], *ring.last().unwrap()] {
                for (bi, (outer, hole)) in plan.band_fills.iter().enumerate() {
                    if bi == si {
                        continue;
                    }
                    assert!(
                        !strictly_inside_fill(tip, outer, hole.as_ref()),
                        "orphan side tip s{si}@({:.4},{:.4}) strictly inside fill {bi}",
                        tip.x,
                        tip.y
                    );
                }
            }
        }
        let again = plan_decoration_bands(&ws, band_w, &region).expect("determinism");
        assert_eq!(plan, again, "the bands plan is deterministic");
    }

    /// The empty-map contract, shared with the strict paths: no walls ⇒
    /// an empty plan with NO verdict (nothing to annotate).
    #[test]
    fn bands_empty_map_carries_no_verdict() {
        let region = BBox::new(pt(-1.0, -1.0), pt(1.0, 1.0));
        let plan = plan_decoration_bands(&[], 0.1, &region).expect("an empty map is not an error");
        assert_eq!(plan.bands, None, "no verdict without a map");
        assert!(bands_annotation(&plan).is_none());
        assert!(plan.band_fills.is_empty() && plan.side_lines.is_empty());
        assert_eq!(plan.bands_caps, 0);
        assert_eq!(plan.bands_flush, 0);
        assert_eq!(plan.bands_fallback, 0);
    }

    /// The byte-identity contract at the plan level (D2): every STRICT
    /// plan carries NO bands verdict — `bands: None`, empty class lists,
    /// zero caps — so the renderers' strict behaviour is gated off by
    /// construction and the strict outputs stay byte-identical.
    #[test]
    fn strict_plans_carry_no_bands_verdict() {
        // The generic map (outline-only regime) and the clean map (every
        // style renders) — neither strict plan may carry a verdict.
        let generic = walls(&square_grid(3), 30.0);
        let clean = walls(&square_grid(4), 45.0);
        let mut rendered = 0;
        for (ws, region, label) in [
            (&generic, sq_core4(3), "generic"),
            (&clean, sq_core4(4), "clean"),
        ] {
            for style in [Fill, Outline, Interlace, OutlineInterlace] {
                if let Ok(plan) = plan_decoration(ws, 0.12, style, &region) {
                    rendered += 1;
                    assert_eq!(plan.bands, None, "{style:?} on {label}: no verdict");
                    assert!(plan.band_classes.is_empty(), "{style:?} on {label}");
                    assert!(plan.patch_classes.is_empty(), "{style:?} on {label}");
                    assert_eq!(plan.bands_caps, 0, "{style:?} on {label}");
                    assert!(bands_annotation(&plan).is_none(), "{style:?} on {label}");
                }
            }
        }
        assert!(rendered >= 5, "the loop must actually render strict plans: {rendered}");
        // The generalised fill (M393) likewise carries no bands verdict —
        // it is the retired face-mosaic vocabulary, not the bands path.
        let plan = plan_decoration_general(&generic, 0.12, Fill, &sq_core4(3))
            .expect("the general fill renders the generic map");
        assert_eq!(plan.bands, None, "the general fill is not a bands plan");
        assert!(bands_annotation(&plan).is_none());
    }

    /// The verdict strings, pinned exactly (the single shared source —
    /// the SVG comment, the GUI canvas note and the TUI stderr note all
    /// read `bands_annotation`, so they can never drift). The v5 D3
    /// format: the LAYERING FACTS (strands · woven crossings · flush
    /// joins · caps), with the polar-fallback rider when a contradictory
    /// crossing component fell back.
    #[test]
    fn bands_annotation_strings_and_mode_names() {
        assert_eq!(BandsMode::Interlace.name(), "interlace");
        assert_eq!(BandsMode::Flat.name(), "flat");
        let mut plan = DecorationPlan::default();
        assert!(bands_annotation(&plan).is_none(), "no verdict without a mode");
        plan.bands = Some(BandsMode::Interlace);
        assert_eq!(
            bands_annotation(&plan).as_deref(),
            Some("interlace bands — 0 strands · 0 woven crossings · 0 flush joins · 0 caps")
        );
        plan.break_quads = vec![vec![]; 3];
        assert_eq!(
            bands_annotation(&plan).as_deref(),
            Some("interlace bands — 0 strands · 3 woven crossings · 0 flush joins · 0 caps")
        );
        plan.bands_caps = 2;
        assert_eq!(
            bands_annotation(&plan).as_deref(),
            Some("interlace bands — 0 strands · 3 woven crossings · 0 flush joins · 2 caps")
        );
        // The fallback rider rides the end when a contradictory component
        // took the polar-angle fallback.
        plan.bands_fallback = 1;
        assert_eq!(
            bands_annotation(&plan).as_deref(),
            Some(
                "interlace bands — 0 strands · 3 woven crossings · 0 flush joins · 2 caps · 1 polar-fallback crossings"
            )
        );
        plan.bands = Some(BandsMode::Flat);
        plan.break_quads = vec![];
        plan.bands_fallback = 0;
        assert_eq!(
            bands_annotation(&plan).as_deref(),
            Some("flat bands — 0 strands · 0 woven crossings · 0 flush joins · 2 caps")
        );
        plan.bands_caps = 0;
        plan.band_fills = vec![(Vec::new(), None)];
        assert_eq!(
            bands_annotation(&plan).as_deref(),
            Some("flat bands — 1 strands · 0 woven crossings · 0 flush joins · 0 caps")
        );
    }

    // ───────────────────────────────────── strapwork-bands v4/v5 (edge walls) ──

    /// D1 — `edge_walls` is the base-polygon edge network: shared edges
    /// deduped endpoint-canonical on the 1e-6 grid, degenerate
    /// zero-length edges dropped, rim edges kept, deterministic
    /// (key-ordered) output that is invariant to the tile order.
    #[test]
    fn edge_walls_dedup_rim_degeneracy_and_order() {
        // 2×2 unit squares: 16 raw edges, 12 unique (the 4 interior
        // edges are each shared by two tiles and collapse).
        let ws = edge_walls(&square_grid(2));
        assert_eq!(ws.len(), 12, "unique-edge count: {ws:?}");
        // Every wall IS a base edge (endpoints coincide with two tile
        // vertices — no derived geometry anywhere).
        let tiles = square_grid(2);
        for w in &ws {
            let on_vertex = |p: Vec2| {
                tiles.iter().any(|t| {
                    t.poly.pts.iter().any(|q| (q.x - p.x).abs() < 1e-12 && (q.y - p.y).abs() < 1e-12)
                })
            };
            assert!(on_vertex(w.a) && on_vertex(w.b), "wall off the base grid: {w:?}");
        }
        // Determinism: repeated calls identical…
        assert_eq!(edge_walls(&tiles), ws);
        // …and invariant to the tile order (the canonical key order
        // decides the output, not the input permutation).
        let mut rev = tiles.clone();
        rev.reverse();
        assert_eq!(edge_walls(&rev), ws, "tile-order invariance");
        // Rim kept as-is: a single square (all four edges rim) yields 4.
        let one = vec![tile(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])];
        assert_eq!(edge_walls(&one).len(), 4, "rim edges kept");
        // Degenerate edges dropped: a loop with a repeated vertex (one
        // zero-length edge) yields the 4 real edges, nothing else.
        let dup = vec![tile(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])];
        assert_eq!(edge_walls(&dup).len(), 4, "zero-length edge dropped");
        // Degenerate tiles (n < 3) contribute nothing.
        assert!(edge_walls(&[tile(&[(0.0, 0.0), (1.0, 0.0)])]).is_empty());
        assert!(edge_walls(&[]).is_empty());
    }

    /// D1 — the vertex-treatment rule on the edge graph, pinned
    /// structurally: the square-grid interior vertices are 4-valent
    /// PASS-THROUGHs (two straight pairs → [`VKind::Joint`]), the strands
    /// run straight through them, and every interior crossing carries
    /// exactly two strand passes (the crossing semantics the break
    /// machinery keys on — unchanged from the wall map). The pure turns
    /// (the boundary corners) join: the outer boundary is ONE closed
    /// strand walking the whole rim, corner by corner.
    #[test]
    fn edge_walls_vertex_treatment_passthroughs_and_turns() {
        let ws = edge_walls(&square_grid(3));
        let m = build_map_with(&ws, OddMode::Pair);
        // The interior vertices (1,1),(1,2),(2,1),(2,2): 4-valent Joints
        // with straight pairing — the pass-through rule. (square_grid(3)
        // spans [0,3]²; its interior vertices are the 4 grid points with
        // both coordinates in the open interval (1,3).)
        let interior: Vec<usize> = (0..m.pts.len())
            .filter(|&v| {
                let p = m.pts[v];
                (1.0..3.0).contains(&p.x) && (1.0..3.0).contains(&p.y)
            })
            .collect();
        assert_eq!(interior.len(), 4, "the 3×3 grid has 4 interior vertices");
        for &v in &interior {
            assert_eq!(m.deg(v), 4, "interior vertex is 4-valent");
            assert_eq!(m.kind[v], VKind::Joint, "straight pairing succeeds → Joint");
        }
        // The strands: the 4 interior grid lines (2 horizontal + 2
        // vertical, each open, capped at the boundary's unpaired darts)
        // + the outer boundary ring (the pure turns JOIN into one closed
        // strand — no cap, no break: a turn is a join, never a break).
        let (strands, at) = walk_strands(&m);
        let closed: Vec<&Strand> = strands.iter().filter(|s| s.closed).collect();
        assert_eq!(closed.len(), 1, "one closed strand: the boundary ring");
        let ring = closed[0];
        assert_eq!(ring.pts.len(), 12, "the ring walks all 12 rim edges");
        assert!(ring.visits.is_empty(), "corners are turns, not crossings");
        // Every interior vertex is a genuine 2-pass crossing.
        for &v in &interior {
            assert_eq!(at[v].len(), 2, "interior vertex crossed by exactly 2 strands");
        }
        // The open strands: 4 grid lines × 2 butt caps = 8.
        let open: Vec<&Strand> = strands.iter().filter(|s| !s.closed).collect();
        assert_eq!(open.len(), 4, "the 4 interior grid lines");
        for s in &open {
            assert_eq!(s.visits.len(), 2, "each grid line crosses 2 interior vertices");
        }
        // The plan closes the loop: the bands plan on the edge walls is
        // Ok, the verdict is honest, and the default width law reads the
        // EDGE scale (mean base-edge length, bands v8) while the strand
        // spine stays a diagnostic metric. Mean-spine derivation on this
        // host (structure verified by full strand dump — see
        // .scratch/bandv4/REPORT.md): 4 open grid-line strands × 3 unit
        // runs (run-out + Joint-to-Joint + run-out) = 12 unit runs, plus
        // the closed joint-less boundary ring = 1 run, over 13 runs. The
        // ring run is 11 unit segments + the closing rim edge (1) = 12 —
        // the total is the ideal 24/13. The closing edge is
        // `seg(s.pts[np-1], s.pts[0])`: the v5 fix for the bandv4-flagged
        // follow-up — the pre-v5 code passed STRAND POSITIONS to a
        // closure expecting MAP indices (`seg(np - 1, 0)`), which on
        // this map measured dist(map[0], map[11]) = √13 instead of the
        // rim edge 1, and on any map whose closed strand walks more
        // vertices than the map holds (a self-crossing cycle — e.g.
        // tetrakis-square's default view) indexed OUT OF BOUNDS and
        // panicked.
        let region = BBox::new(pt(-1.0, -1.0), pt(4.0, 4.0));
        let bw = bands_default_band_w(&ws);
        let edge = mean_edge_length(&ws).expect("edge map has walls");
        assert!(
            (bw - BAND_EDGE_RATIO * edge).abs() < 1e-12,
            "the width law rides the mean base edge: {bw} vs {edge}"
        );
        let spine = mean_strap_spine(&ws).expect("edge map has strands");
        let run_sum = 24.0; // 12 grid-line runs + 12 ring segments (11 + the closing rim edge)
        assert!(
            (spine - run_sum / 13.0).abs() < 1e-12,
            "mean edge spine (diagnostic): {spine}"
        );
        let plan = plan_decoration_bands(&ws, bw, &region).expect("bands on the edge graph");
        assert!(plan.bands.is_some(), "the bands verdict is present");
        assert_eq!(
            plan.band_fills.len(),
            strands.len(),
            "one band fill per strand"
        );
        // The honest edge annotation reads the same counts.
        let note = edge_bands_annotation(&plan).expect("the edge verdict");
        let regime = bands_annotation(&plan).expect("the regime verdict");
        assert!(note.starts_with("edge bands (base polygon edges) — "), "{note}");
        assert!(note.contains(&format!("{} strands", strands.len())), "{note}");
        assert!(note.contains(&regime.split(" — ").nth(1).unwrap().to_string()), "{note} vs {regime}");
    }

    /// D3 — `edge_bands_annotation` pins: the source-tagged surface note,
    /// both regimes, the capped-ends rider, and the None contract
    /// (strict plans / empty maps carry no verdict). The v5 D3 format:
    /// the source tag + regime, then the SAME layering facts as
    /// [`bands_annotation`] (the shared `bands_layering_facts`), with
    /// the polar-fallback rider.
    #[test]
    fn edge_bands_annotation_strings() {
        let mut plan = DecorationPlan::default();
        assert!(edge_bands_annotation(&plan).is_none(), "no verdict without a mode");
        plan.bands = Some(BandsMode::Interlace);
        assert_eq!(
            edge_bands_annotation(&plan).as_deref(),
            Some("edge bands (base polygon edges) — interlace, 0 strands · 0 woven crossings · 0 flush joins · 0 caps")
        );
        plan.band_fills = vec![(Vec::new(), None); 7];
        plan.break_quads = vec![vec![]; 3];
        assert_eq!(
            edge_bands_annotation(&plan).as_deref(),
            Some("edge bands (base polygon edges) — interlace, 7 strands · 3 woven crossings · 0 flush joins · 0 caps")
        );
        plan.bands_caps = 2;
        assert_eq!(
            edge_bands_annotation(&plan).as_deref(),
            Some("edge bands (base polygon edges) — interlace, 7 strands · 3 woven crossings · 0 flush joins · 2 caps")
        );
        plan.bands_fallback = 1;
        assert_eq!(
            edge_bands_annotation(&plan).as_deref(),
            Some("edge bands (base polygon edges) — interlace, 7 strands · 3 woven crossings · 0 flush joins · 2 caps · 1 polar-fallback crossings")
        );
        plan.bands = Some(BandsMode::Flat);
        plan.break_quads = vec![];
        plan.bands_caps = 0;
        plan.bands_fallback = 0;
        plan.bands_flush = 5;
        assert_eq!(
            edge_bands_annotation(&plan).as_deref(),
            Some("edge bands (base polygon edges) — flat (no woven crossings), 7 strands · 0 woven crossings · 5 flush joins · 0 caps")
        );
    }

    /// The bands-v8 default: the base-edge ratio constant applied to the
    /// wall set's mean base-edge length — so the rendered width:edge
    /// proportion IS the constant at any host scale or contact angle,
    /// and dense patterns with short edges get proportionally narrower
    /// ribbons. The empty/degenerate wall host falls back to the
    /// historical 0.1 (inert: no walls ⇒ no bands).
    #[test]
    fn bands_default_width_is_the_edge_scale_proportion() {
        // The constant sits in the measured approved-card window
        // [0.143, 0.162] (pic-4-8-8 0.158, pic-3-6-3-6 0.157,
        // pic-3-12-12 0.143, kisrhombille 0.162, kuniform-n13 0.149) —
        // the reviewed ribbon weights. 0.16 is the rounded centre.
        assert!(
            (BAND_EDGE_RATIO - 0.16).abs() < 1e-12,
            "the landed constant: {BAND_EDGE_RATIO}"
        );
        assert!(
            BAND_EDGE_RATIO >= 0.143 && BAND_EDGE_RATIO <= 0.162,
            "the constant is inside the approved-card window: {BAND_EDGE_RATIO}"
        );
        // The law reproduces exactly on a real map: bw / mean-edge ==
        // the constant (the width:edge proportion holds by construction).
        let ws = walls(&square_grid(3), 45.0);
        let bw = bands_default_band_w(&ws);
        let edge = mean_edge_length(&ws).expect("the square map has edges");
        assert!(
            (bw / edge - BAND_EDGE_RATIO).abs() < 1e-12,
            "{bw} / {edge}"
        );
        // Zoom-invariance: scaling every wall coordinate by 2× doubles
        // both the mean edge length and the default width — the
        // proportion is scale-free (the same look at any view scale).
        let big: Vec<Wall> = ws
            .iter()
            .map(|w| Wall {
                a: w.a * 2.0,
                b: w.b * 2.0,
            })
            .collect();
        let bw2 = bands_default_band_w(&big);
        assert!((bw2 - 2.0 * bw).abs() < 1e-9, "{bw2} vs {bw}");
        assert!(
            (bw2 / mean_edge_length(&big).unwrap() - BAND_EDGE_RATIO).abs() < 1e-12,
            "the proportion is scale-free"
        );
        // Wall-order and permutation invariance follows from the plain
        // arithmetic mean; reversed walls produce the same width.
        let mut rev = ws.clone();
        rev.reverse();
        assert!((bands_default_band_w(&rev) - bw).abs() < 1e-12);
        // The empty host: the documented inert fallback.
        assert!((bands_default_band_w(&[]) - 0.1).abs() < 1e-15);
        // Degenerate walls (endpoints collapsing on the map's 1e-6 key
        // grid) are skipped exactly as build_map_with skips them, so a
        // sub-grid stub cannot drag the mean down.
        let mut with_degenerate = ws.clone();
        with_degenerate.push(Wall {
            a: pt(0.0, 0.0),
            b: pt(1e-9, -2e-9),
        });
        assert!(
            (bands_default_band_w(&with_degenerate) - bw).abs() < 1e-12,
            "a sub-grid degenerate wall must not move the edge scale"
        );
    }

    // ─────────────── bands v3, W2 — odd-junction pairing ───────────────

    /// Locate the slot of the arm from vertex `o` toward `target`
    /// (geometrically — adjacency slot order is canonical but the test
    /// must not depend on merge indices).
    fn arm_slot(m: &WallMap, o: usize, target: Vec2) -> usize {
        let p0 = m.pts[o];
        let want = unit(target - p0);
        (0..m.deg(o))
            .find(|&i| (unit(m.pts[m.adj[o][i]] - p0) - want).length() < 1e-9)
            .unwrap_or_else(|| panic!("no arm of vertex {o} points toward {target:?}"))
    }

    /// A 3-valent odd junction: the two nearly-opposite darts pair and
    /// the strand FLOWS through the vertex; the one leftover dart is a
    /// true dangling end. The bands plan on the same walls demonstrates
    /// the cap collapse AND the v5 vertex treatment: the strict
    /// treatment isolates every arm end into its own butt-capped stub
    /// (3 stubs, 6 caps — the O junction alone collects three), the
    /// bands map merges the flowing pair into one strand, and the
    /// leftover's end UNDER the host band trims FLUSH (the host governs
    /// the junction): 2 strands, 3 caps (the three arm tips) + 1 flush
    /// join (the stub's end under the host).
    #[test]
    fn bands_odd_pairing_three_valent_flows_and_collapses_caps() {
        // O at the origin, arms to A=(-5,0), B=(5,0), C=(0,5): the
        // antiparallel A/B arms pair (dev 0), C (90° off both) is the
        // leftover.
        let walls = vec![
            Wall { a: pt(-5.0, 0.0), b: pt(0.0, 0.0) },
            Wall { a: pt(5.0, 0.0), b: pt(0.0, 0.0) },
            Wall { a: pt(0.0, 5.0), b: pt(0.0, 0.0) },
        ];
        let m = build_map_with(&walls, OddMode::Pair);
        let o = (0..m.pts.len())
            .find(|&v| m.deg(v) == 3)
            .expect("the T-junction is the only 3-valent vertex");
        assert_eq!(m.kind[o], VKind::OddPair, "the odd junction pairs, not Bad");
        let (ia, ib, ic) = (
            arm_slot(&m, o, pt(-5.0, 0.0)),
            arm_slot(&m, o, pt(5.0, 0.0)),
            arm_slot(&m, o, pt(0.0, 5.0)),
        );
        assert_eq!(m.pairs[o][ia], Some(m.adj[o][ib]), "A pairs with B");
        assert_eq!(m.pairs[o][ib], Some(m.adj[o][ia]), "B pairs with A");
        assert_eq!(m.pairs[o][ic], None, "the perpendicular arm is the leftover");
        assert!(
            (0..m.deg(o)).filter(|&i| m.pairs[o][i].is_none()).count() == 1,
            "3-valent: exactly one leftover dart"
        );
        // The bands plan: the A–O–B strand flows through the junction;
        // only the C arm dangles. No X pass-through exists (O is an
        // OddPair, not a Joint) — the map is FLAT, and the vertex
        // treatment trims the stub's end under the host flush.
        let region = BBox::new(pt(-6.0, -1.0), pt(6.0, 6.0));
        let plan = plan_decoration_bands(&walls, 0.1, &region).expect("the T-map bands");
        assert_eq!(plan.bands, Some(BandsMode::Flat), "no X pass-through: no weave");
        assert_eq!(plan.bands_caps, 3, "the three arm tips cap");
        assert_eq!(plan.bands_flush, 1, "the stub's end under the host trims flush");
        let (strands, _) = walk_strands(&m);
        assert_eq!(strands.len(), 2, "A–O–B + the C–O stub");
        let flowing = strands
            .iter()
            .find(|s| s.pts.len() == 3)
            .expect("the flowing A–O–B strand");
        assert!(flowing.pts.contains(&o), "the strand passes through O");
        assert_ne!(flowing.pts.first(), Some(&o), "O is interior, not an end");
        assert_ne!(flowing.pts.last(), Some(&o));
        // The trim geometry: identify the host (its sides span the full
        // arm length) and the stub; the stub's junction end must
        // terminate ON the host band's border (the flush cut), and no
        // side endpoint may lie strictly inside a foreign fill (the
        // orphan metric, at unit scale).
        let host_idx = (0..plan.band_fills.len())
            .find(|&bi| {
                plan.side_lines[2 * bi]
                    .0
                    .iter()
                    .any(|p| (p.x + 5.0).abs() < 1e-9)
            })
            .expect("the host strand spans to the A arm tip");
        let stub_idx = 1 - host_idx;
        let host = &plan.band_fills[host_idx];
        for side in [&plan.side_lines[2 * stub_idx].0, &plan.side_lines[2 * stub_idx + 1].0] {
            let ends = [*side.first().expect("the stub's sides survive the trim"), *side.last().unwrap()];
            // The junction end: one endpoint is the flush cut — exactly
            // ON the host band's border ring.
            let on_border = ends.iter().any(|&p| {
                (0..host.0.len()).any(|i| {
                    dist_pt_seg(p, host.0[i], host.0[(i + 1) % host.0.len()]) < 1e-9
                })
            });
            assert!(
                on_border,
                "the stub's junction end trims flush onto the host border: {side:?}"
            );
            // The orphan metric: no stub-side endpoint strictly inside
            // a foreign fill.
            for &p in &ends {
                for (bi, fill) in plan.band_fills.iter().enumerate() {
                    if bi == stub_idx {
                        continue;
                    }
                    assert!(
                        !strictly_inside_fill(p, &fill.0, fill.1.as_ref()),
                        "no orphan stroke tips: {p:?} inside band {bi}"
                    );
                }
            }
        }
        // The strict (pre-v3) treatment of the same walls: O is Bad,
        // every dart unpaired, each arm isolated into its own stub.
        let ms = build_map(&walls);
        assert_eq!(ms.kind[o], VKind::Bad, "the strict map keeps O Bad");
        let (old, _) = walk_strands(&ms);
        assert_eq!(old.len(), 3, "the strict map isolates every arm end");
        assert!(old.iter().all(|s| !s.closed));
        assert_eq!(old.len() * 2, 6, "the strict cap count: 6");
        assert!(plan.bands_caps + plan.bands_flush < 6, "the v5 treatment: 6 → 4 ends");
    }

    /// v6 D1: mid-segment proper crossings are censused and woven in
    /// BOTH regimes — the wall-split step turns the interior crossing of
    /// two straight straps into a Joint vertex, so the census sees a
    /// 2-strand pass-through and the break machinery weaves it (the
    /// flat-regime overdraw of round-5 defect #2, fixed at the root: the
    /// census could never see a crossing that was not a map vertex).
    #[test]
    fn bands_split_weaves_mid_segment_crossings() {
        let walls = [
            Wall {
                a: pt(-5.0, 0.0),
                b: pt(5.0, 0.0),
            },
            Wall {
                a: pt(0.0, -5.0),
                b: pt(0.0, 5.0),
            },
        ];
        let region = BBox::new(pt(-6.0, -6.0), pt(6.0, 6.0));
        let plan = plan_decoration_bands(&walls, 0.5, &region).expect("the cross bands");
        assert_eq!(plan.bands_crossings, 1, "the interior crossing is censused");
        assert_eq!(plan.bands, Some(BandsMode::Interlace), "the map weaves");
        assert_eq!(plan.break_quads.len(), 1, "one erase quad at the crossing");
        assert_eq!(plan.break_patch.len(), 1, "one over-strand patch");
        assert_eq!(plan.over_lines.len(), 1, "the over strand's sides redrawn");
        assert_eq!(plan.bands_fallback, 0, "a single crossing's parity closes");
        let note = bands_annotation(&plan).expect("the annotation");
        assert!(note.contains("1 woven crossings"), "{note}");
        assert!(!note.contains("continuous"), "{note}");
        // Determinism: the same walls plan identically (split included).
        let again = plan_decoration_bands(&walls, 0.5, &region).expect("determinism");
        assert_eq!(plan.break_quads, again.break_quads);
        assert_eq!(plan.band_fills, again.band_fills);
        assert_eq!(bands_annotation(&again).expect("again"), note);
    }

    /// v6 D1: a T-CONTACT (an endpoint on another piece's interior) is
    /// not a pass-through — the split leaves it to the vertex treatment
    /// (the flush trim), and the census counts no crossing.
    #[test]
    fn bands_t_contact_is_not_a_pass_through() {
        let walls = [
            Wall {
                a: pt(-5.0, 0.0),
                b: pt(5.0, 0.0),
            },
            Wall {
                a: pt(0.0, -5.0),
                b: pt(0.0, 0.0),
            },
        ];
        let region = BBox::new(pt(-6.0, -6.0), pt(6.0, 6.0));
        let plan = plan_decoration_bands(&walls, 0.5, &region).expect("the T bands");
        assert_eq!(plan.bands_crossings, 0, "a T-contact is not a crossing");
        assert_eq!(plan.bands, Some(BandsMode::Flat), "no weave, flush trim");
        assert_eq!(plan.break_quads.len(), 0, "no break at a T-contact");
    }

    /// v6 D1/D2: the continuous rider — a pass-through the break geometry
    /// refuses (tangential strips, sin θ below the break gate) keeps its
    /// census count and rides the verdict as "· N crossings drawn
    /// continuous (no break geometry)": the flat regime never again
    /// claims "no crossings" while crossings exist. The fallback rider
    /// pins with it (parity provenance, v5 D1).
    #[test]
    fn bands_continuous_and_fallback_riders_pin() {
        let walls = [
            Wall {
                a: pt(-5.0, 0.0),
                b: pt(5.0, 0.0),
            },
            Wall {
                a: pt(-5.0, -1e-4),
                b: pt(5.0, 1e-4),
            },
        ];
        let region = BBox::new(pt(-6.0, -6.0), pt(6.0, 6.0));
        let plan = plan_decoration_bands(&walls, 0.5, &region).expect("the near-parallel bands");
        assert_eq!(plan.bands_crossings, 1, "the shallow crossing is censused");
        assert_eq!(plan.break_quads.len(), 0, "sin θ below the gate: no break");
        assert_eq!(plan.bands, Some(BandsMode::Flat), "no weave without a break");
        let note = bands_annotation(&plan).expect("the annotation");
        assert!(
            note.contains("1 crossings drawn continuous (no break geometry)"),
            "{note}"
        );
        assert!(!note.contains("polar-fallback"), "{note}");
        // The edge channel carries the same facts + the same riders.
        let edge = edge_bands_annotation(&plan).expect("the edge annotation");
        assert!(
            edge.contains("1 crossings drawn continuous (no break geometry)"),
            "{edge}"
        );
        // A contradictory component's fallback count rides the same
        // verdict (mutate the plan, the annotation-channel precedent).
        let mut mut_plan = plan;
        mut_plan.bands_fallback = 1;
        mut_plan.bands_crossings = 3;
        mut_plan.break_quads.push(vec![
            pt(0.0, 0.0),
            pt(1.0, 0.0),
            pt(1.0, 1.0),
            pt(0.0, 1.0),
        ]);
        let note = bands_annotation(&mut_plan).expect("the annotated plan");
        assert!(note.contains("· 1 polar-fallback crossings"), "{note}");
        assert!(note.contains("· 2 crossings drawn continuous"), "{note}");
        let edge = edge_bands_annotation(&mut_plan).expect("the edge annotation");
        assert!(edge.contains("· 1 polar-fallback crossings"), "{edge}");
        assert!(edge.contains("· 2 crossings drawn continuous"), "{edge}");
    }

    /// The component parity solver (v5 D1), at unit level: a consistent
    /// system seeds; a CONTRADICTORY component (an odd number of ≠-edges
    /// around a cycle) flags every member for the polar-angle fallback;
    /// components are solved independently; an even ≠-cycle stays
    /// consistent. The constraint: x[s1] ^ x[s2] = w with
    /// w = ((p1 ^ p2) & 1) == 0 — same-parity visit positions demand the
    /// strands DIFFER (w = true), differing parity demands they be EQUAL.
    #[test]
    fn solve_component_parity_consistent_and_contradictory() {
        // A single crossing, w = true (p1 = p2 = 0): x0 ≠ x1.
        let (seed, fallback) = solve_component_parity(&[(0, 0, 0, 1, 0)], 2);
        assert_ne!(seed[0], seed[1], "one crossing: the strands differ");
        assert!(!fallback[0] && !fallback[1], "consistent: no fallback");
        // The contradictory triangle: three strands pairwise crossing with
        // all-≠ constraints (an odd cycle) — unsatisfiable, so the WHOLE
        // component falls back.
        let (seed, fallback) = solve_component_parity(
            &[(0, 0, 0, 1, 0), (1, 1, 0, 2, 0), (2, 2, 0, 0, 0)],
            3,
        );
        assert!(
            fallback[0] && fallback[1] && fallback[2],
            "the odd ≠-cycle contradicts: every member falls back ({fallback:?})"
        );
        let _ = seed;
        // A contradictory triangle PLUS a consistent pair (the pair's
        // w = false: equal): the pair keeps its seed — components are
        // independent.
        let (seed, fallback) = solve_component_parity(
            &[
                (0, 0, 0, 1, 0),
                (1, 1, 0, 2, 0),
                (2, 2, 0, 0, 0),
                (3, 3, 0, 4, 1), // w = ((0^1)&1)==0 → false: x3 = x4
            ],
            5,
        );
        assert!(fallback[0] && fallback[1] && fallback[2], "the triangle falls back");
        assert!(!fallback[3] && !fallback[4], "the pair does not");
        assert_eq!(seed[3], seed[4], "the pair's equality constraint holds");
        // The even ≠-cycle (a square of ≠-edges) is consistent: 2-colour.
        let (seed, fallback) = solve_component_parity(
            &[
                (0, 0, 0, 1, 0),
                (1, 1, 0, 2, 0),
                (2, 2, 0, 3, 0),
                (3, 3, 0, 0, 0),
            ],
            4,
        );
        assert!(
            !fallback.iter().any(|&f| f),
            "the even cycle is 2-colourable: no fallback"
        );
        assert_ne!(seed[0], seed[1]);
        assert_eq!(seed[0], seed[2]);
        assert_ne!(seed[0], seed[3]);
    }

    // ─────────────────── round-7 weave fix: k≥3 joint surgery ───────────────

    /// A synthetic visit at `vtx` travelling at polar angle `deg`.
    fn synth_visit(vtx: usize, pos: usize, deg: f64) -> Visit {
        let r = deg.to_radians();
        Visit {
            vtx,
            pos,
            dir: pt(r.cos(), r.sin()),
            dprev: 10.0,
            dnext: 10.0,
        }
    }

    /// A minimal wall map of `n_pts` dummy points — the pairing helper only
    /// reads `pts.len()` and the (strand, visit) census, never the adjacency.
    fn synth_map(n_pts: usize) -> WallMap {
        WallMap {
            pts: (0..n_pts).map(|i| pt(i as f64, 0.0)).collect(),
            adj: vec![Vec::new(); n_pts],
            pairs: vec![Vec::new(); n_pts],
            kind: vec![VKind::Exit; n_pts],
        }
    }

    fn synth_strand(visits: Vec<Visit>) -> Strand {
        Strand {
            pts: vec![visits[0].vtx],
            closed: false,
            visits,
        }
    }

    /// A visit at polar angle `deg` with a huge arc distance, so the
    /// cap-clamp never fires — the cover-law tests isolate the law itself.
    fn law_visit(vtx: usize, deg: f64) -> Visit {
        let r = deg.to_radians();
        Visit {
            vtx,
            pos: 0,
            dir: pt(r.cos(), r.sin()),
            dprev: 1e6,
            dnext: 1e6,
        }
    }

    /// Distance from point `p` to the segment `a..b`.
    fn dist_seg(p: Vec2, a: Vec2, b: Vec2) -> f64 {
        let ab = b - a;
        let l2 = ab.dot(ab);
        if l2 <= 0.0 {
            return (p - a).length();
        }
        let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
        (p - (a + ab * t)).length()
    }

    /// The worst registration residual of one break's over lines: sample the
    /// middle half of each segment and measure the distance to the NEAREST
    /// side-line polyline segment; the residual is the worst (max) such
    /// nearest-distance over all samples. A registered break sits ≈0 on the
    /// over band's walls; the round-7 displaced break floated off by 2d·sinθ ⊥.
    fn over_line_registration(plan: &DecorationPlan, lines: &[(Vec2, Vec2)], d: f64) -> f64 {
        let mut worst = 0.0f64;
        for (a, b) in lines {
            for i in 0..33u32 {
                let t = 0.25 + 0.5 * (i as f64) / 32.0;
                let p = *a + (*b - *a) * t;
                let mut nearest = f64::INFINITY;
                for (ring, closed) in &plan.side_lines {
                    let n = ring.len();
                    if n < 2 {
                        continue;
                    }
                    let mut j = 1;
                    while j < n {
                        nearest = nearest.min(dist_seg(p, ring[j - 1], ring[j]));
                        j += 1;
                    }
                    if *closed {
                        nearest = nearest.min(dist_seg(p, ring[n - 1], ring[0]));
                    }
                }
                worst = worst.max(nearest);
            }
        }
        let _ = d;
        worst
    }

    /// Round-8 cover-law gate (mutation-checked, §6.4.1): for every angle in
    /// the set the emitted patch half-length must MEET the governing cover law
    ///
    ///     t_cover = (hu + d·|cos θ|)/sin θ,   hu = d + lh,
    ///
    /// and the patch must contain the whole erase quad (obligation (a),
    /// t_need_A = (hu + hi·|cos|)/sin ≤ t_cover). Reverting the round-7
    /// hu/hi swap (t = (hi + hu·|cos|)/sin + ½·gap) makes the length assertion
    /// fail at EVERY row — the shipped law runs short of t_cover for all
    /// θ ∈ (0°, 90°].
    #[test]
    fn break_at_patch_length_meets_the_cover_law() {
        let d = 0.5;
        let lh = 0.04;
        let hu = d + lh;
        let hi = d - BREAK_GAP * d;
        for &deg in &[15.0f64, 30.0, 45.0, 60.0, 75.0, 90.0] {
            let th = deg.to_radians();
            let sin = th.sin().abs();
            let cos = th.cos().abs();
            let t_cover = (hu + d * cos) / sin;
            let vu = law_visit(0, 0.0); // under: +x
            let vo = law_visit(1, deg); // over: at θ
            let (quad, patch, _lines) =
                break_at(Vec2::ZERO, Vec2::ZERO, &vu, &vo, d, lh)
                    .expect("a non-tangential break at every test angle");
            // t_emit = the patch half-length along t_o (edge patch[0]→[1]).
            let t_emit = (patch[1] - patch[0]).length() / 2.0;
            assert!(
                t_emit >= t_cover - 1e-9,
                "θ={deg}°: t_emit={t_emit:.6} < t_cover={t_cover:.6} — cover law violated"
            );
            // The patch is exactly the cover law (no margin, no clamp bite at
            // law_visit's huge cap).
            assert!(
                (t_emit - t_cover).abs() < 1e-9,
                "θ={deg}°: t_emit={t_emit:.6} != t_cover={t_cover:.6}"
            );
            // Obligation (a): every erase-quad corner lies inside the patch.
            let v01 = patch[1] - patch[0];
            let v12 = patch[2] - patch[1];
            let t_o = pt(v01.x / v01.length(), v01.y / v01.length());
            let n_o = pt(v12.x / v12.length(), v12.y / v12.length());
            let hu_emit = v12.length() / 2.0;
            for c in &quad {
                assert!(
                    c.dot(n_o).abs() <= hu_emit + 1e-9 && c.dot(t_o).abs() <= t_emit + 1e-9,
                    "θ={deg}°: erase-quad corner {c:?} escapes the patch (t_need_A={:.6})",
                    (hu + hi * cos) / sin
                );
            }
        }
    }

    /// Round-8 clamp policy option (a): when the cap would clamp the patch
    /// BELOW the cover law, the break is SKIPPED (drawn continuous) rather
    /// than emitted short — a break that cannot cover is worse than no break.
    #[test]
    fn break_at_dense_cap_skips_the_break() {
        let d = 0.5;
        let lh = 0.04;
        let hu = d + lh;
        let vu = Visit { vtx: 0, pos: 0, dir: pt(1.0, 0.0), dprev: 0.1, dnext: 0.1 };
        // 90°: t_cover = hu/sin = 0.54. A dense neighbour (cap = 0.1) gives
        // 0.48·cap = 0.048 < 0.54 ⇒ the break is skipped.
        let vo_dense = Visit { vtx: 1, pos: 0, dir: pt(0.0, 1.0), dprev: 0.1, dnext: 0.1 };
        assert!(
            break_at(Vec2::ZERO, Vec2::ZERO, &vu, &vo_dense, d, lh).is_none(),
            "dense cap below the cover law skips the break (continuous)"
        );
        // The same crossing with a generous cap (0.48·cap = 4.8 > 0.54) emits.
        let vo_open = Visit { vtx: 1, pos: 0, dir: pt(0.0, 1.0), dprev: 10.0, dnext: 10.0 };
        assert!(
            break_at(Vec2::ZERO, Vec2::ZERO, &vu, &vo_open, d, lh).is_some(),
            "generous cap emits the break"
        );
        // An open strand (dnext = NaN) never clamps: cap = dprev = 10 ⇒ emit.
        let vo_nan = Visit { vtx: 1, pos: 0, dir: pt(0.0, 1.0), dprev: 10.0, dnext: f64::NAN };
        assert!(
            break_at(Vec2::ZERO, Vec2::ZERO, &vu, &vo_nan, d, lh).is_some(),
            "open strand (NaN dnext) emits"
        );
        // The emitted patch meets the cover law (the skip is the ONLY clamp
        // effect; there is never a short patch).
        let (_, patch, _) =
            break_at(Vec2::ZERO, Vec2::ZERO, &vu, &vo_open, d, lh).expect("emits");
        let t_emit = (patch[1] - patch[0]).length() / 2.0;
        assert!(t_emit >= hu - 1e-9, "the emitted patch meets the cover law: {t_emit} ≥ {hu}");
    }

    /// Window-edge cap honesty (the 132-joint artifact class, measured
    /// 2026-12-27): a strand ending on the CLIP border is a stub, not a
    /// strap end — its arc must not cap the break law. Scenario 1: region
    /// [-3,3]²; the 45° diagonal D crosses the deg-6 joint J = (-3,0) on
    /// the left border with BOTH ends clipped to border stubs (the NW stub
    /// sits 7.07e-4 from J, the SE stub the mirror). The vertical V and
    /// the anti-diagonal A cross at J. The top pass is D (greatest line
    /// angle); pre-fix its first visit's dprev (and last visit's dnext) ran
    /// to the stub arc, so cap = CLIP_PAD·√2 ≈ 7.07e-4 and BOTH unders were
    /// clamp-skipped — raw under-ink across the top fill (the artifact;
    /// 110/132 real window-edge joints exposed it at 3200px). Post-fix
    /// both arcs are ∞: the cap is unbounded and the weave emits at the
    /// cover law. Scenario 2 (contrast, same joint shape): the top pass
    /// ends at a GENUINE interior exit 0.127 past the joint — that cap
    /// still clamps (0.48·0.127 = 0.061 < both t_covers): the fix narrows
    /// the clamp to stubs, it does not abolish it.
    #[test]
    fn bands_clip_stub_ends_do_not_cap_the_break() {
        let region = BBox::new(pt(-3.0, -3.0), pt(3.0, 3.0));
        let d = 0.06;
        let lh = LINE_FRAC * (2.0 * d) / 2.0;
        let hu = d + lh;
        // -- scenario 1: both ends of the top pass are clip stubs --
        // D: (-3.5, 0.5) → (3.5, -6.5) clips to stub (-3.0005, 0.0005) → J
        // → stub (0.0005, -3.0005); V and A cross at J = (-3, 0).
        let ws = vec![
            Wall { a: pt(-3.5, 0.5), b: pt(3.5, -6.5) },
            Wall { a: pt(-3.0, -2.0), b: pt(-3.0, 2.0) },
            Wall { a: pt(-3.5, -0.5), b: pt(0.0, 3.0) },
        ];
        let plan = plan_decoration_bands(&ws, 2.0 * d, &region).expect("bands on the stub joint");
        assert_eq!(
            plan.break_quads.len(),
            2,
            "both unders at the stub joint get erase quads (pre-fix: 0 — both clamp-skipped)"
        );
        assert_eq!(plan.break_patch.len(), 1, "ONE unified top patch covers the union");
        assert_eq!(plan.over_lines.len(), 1, "ONE set of top over lines");
        assert_eq!(plan.bands, Some(BandsMode::Interlace), "the stub joint weaves");
        // Patch half-length = the cover law at the V×D crossing (sin = |cos|
        // = 1/√2); the A×D crossing (t_cover = hu) rides inside the union.
        let t_cover = (hu + d * std::f64::consts::FRAC_1_SQRT_2) * std::f64::consts::SQRT_2;
        let t_emit = (plan.break_patch[0][1] - plan.break_patch[0][0]).length() / 2.0;
        assert!(
            (t_emit - t_cover).abs() < 1e-9,
            "patch half-length = cover law: {t_emit} vs {t_cover}"
        );
        // The patch's backward end protrudes PAST the NW stub — outside the
        // region: that is exactly why the stub side never caps (the view
        // clips it away).
        let xmin = plan.break_patch[0].iter().fold(f64::INFINITY, |a, p| a.min(p.x));
        assert!(
            xmin < region.min.x - CLIP_PAD,
            "the patch protrudes past the stub, outside the rendered view: xmin={xmin}"
        );

        // -- scenario 2 (contrast): a genuine dense end still clamps --
        // D3 ends at the genuine exit (-2.99, 0.09), 0.09·√2 = 0.1273 past
        // J' = (-2.9, 0); the cap is real: 0.48·0.1273 = 0.0611 < both
        // t_covers (hu = 0.0696 and 0.1584) → both unders clamp-skip.
        let ws2 = vec![
            Wall { a: pt(-2.99, 0.09), b: pt(0.1, -3.0) },
            Wall { a: pt(-2.9, -2.0), b: pt(-2.9, 2.0) },
            Wall { a: pt(-3.4, -0.5), b: pt(0.1, 3.0) },
        ];
        let plan2 =
            plan_decoration_bands(&ws2, 2.0 * d, &region).expect("bands on the genuine joint");
        assert!(
            plan2.break_quads.is_empty(),
            "a genuine interior exit 0.127 past the joint still clamps (round-8 policy)"
        );
        assert_eq!(plan2.bands, Some(BandsMode::Flat), "no break anywhere: flat regime");
    }

    /// Round-8 follow-up (multi-pass joint unification) at the PLAN level:
    /// a k=4 joint is ONE top-over-all weave — the deterministic TOP pass
    /// (greatest line angle mod pi: the 135° diagonal, arm 0) cuts the other
    /// three passes at vertex-centred erase quads, ONE patch covers their
    /// union in the TOP strand's class, and the top over lines register ON
    /// the true over axis (residual ≤ 0.05·d; no displaced/floated patch).
    #[test]
    fn bands_k4_joint_top_over_all_patches_register() {
        let r = 2.0 * std::f64::consts::FRAC_1_SQRT_2;
        let ws = vec![
            Wall { a: pt(-2.0, 0.0), b: pt(2.0, 0.0) },
            Wall { a: pt(-r, -r), b: pt(r, r) },
            Wall { a: pt(0.0, -2.0), b: pt(0.0, 2.0) },
            Wall { a: pt(-r, r), b: pt(r, -r) },
        ];
        let region = BBox::new(pt(-3.0, -3.0), pt(3.0, 3.0));
        let d = 0.06;
        let plan = plan_decoration_bands(&ws, 2.0 * d, &region).expect("bands on the k4 cross");
        assert_eq!(plan.break_quads.len(), 3, "the top pass cuts all three other passes");
        assert_eq!(plan.break_patch.len(), 1, "ONE unified top patch (no overlapping patches)");
        assert_eq!(plan.over_lines.len(), 1, "ONE set of top over lines");
        assert_eq!(plan.patch_classes.len(), 1, "one patch class, parallel to patches");
        let cen = |q: &Vec<Vec2>| q.iter().fold(Vec2::ZERO, |acc, p| acc + *p) * 0.25;
        // All erase quads are vertex-centred (no M403/M404 displacement needed
        // once the joint is rendered as one top-over-all weave).
        for q in &plan.break_quads {
            assert!(cen(q).length() < 1e-9, "vertex-centred erase quad: {:?}", cen(q));
        }
        assert!(cen(&plan.break_patch[0]).length() < 1e-9, "patch centred on the joint vertex");
        // Top selection = greatest line angle mod pi: the 135° diagonal is
        // arm 0 (ochre); the patch class must continue the TOP strap, not the
        // under passes (the round-8 over_idx inversion bug pinned here).
        assert_eq!(plan.patch_classes, vec![0], "patch continues the top strand's class");
        for lines in &plan.over_lines {
            let worst = over_line_registration(&plan, lines, d);
            assert!(
                worst <= 0.05 * d,
                "top over lines register on the over axis (residual {worst:.6} > 0.05·d = {:.6})",
                0.05 * d
            );
        }
    }

    /// Regression pin for the round-8 over_idx inversion: at a single
    /// 2-strand crossing the break patch must carry the OVER strand's class
    /// (so the short cover stretch continues the color of the top strap, not
    /// the strap underneath). Horizontal = arm 0, vertical = arm 1; the
    /// patch's long edge is the over axis, so its class must match that axis.
    #[test]
    fn bands_patch_class_continues_the_over_strand() {
        let ws = vec![
            Wall { a: pt(-2.0, 0.0), b: pt(2.0, 0.0) },
            Wall { a: pt(0.0, -2.0), b: pt(0.0, 2.0) },
        ];
        let region = BBox::new(pt(-3.0, -3.0), pt(3.0, 3.0));
        let d = 0.05;
        let plan = plan_decoration_bands(&ws, 2.0 * d, &region).expect("bands on the X");
        assert_eq!(plan.break_patch.len(), 1, "single crossing carries one patch");
        assert_eq!(plan.patch_classes.len(), 1, "one class per patch");
        let e = plan.break_patch[0][1] - plan.break_patch[0][0]; // edge along over axis
        let line_angle = {
            let a = fa(e.y, e.x);
            if a >= std::f64::consts::PI { a - std::f64::consts::PI } else { a }
        };
        let over_is_horizontal = line_angle < 0.01 || (std::f64::consts::PI - line_angle).abs() < 0.01;
        let expected = if over_is_horizontal { 0u8 } else { 1u8 };
        assert!(
            over_is_horizontal || (line_angle - std::f64::consts::FRAC_PI_2).abs() < 0.01,
            "the patch long axis is an over-band axis (angle {line_angle})"
        );
        assert_eq!(
            plan.patch_classes[0], expected,
            "the patch class is the OVER strand's class, never the under strand's"
        );
    }

    /// Determinism under the round-8 fix: `break_at` is a pure function of its
    /// inputs (the cover law, the clamp skip and the re-registration introduce
    /// no hidden state), and the bands pipeline over a displaced k≥2 joint is
    /// byte-identical across three consecutive runs.
    #[test]
    fn break_at_and_bands_plan_are_deterministic_under_the_round8_fix() {
        let vu = law_visit(0, 0.0);
        let vo = law_visit(1, 45.0);
        let a = break_at(pt(1.0, 2.0), pt(1.0, 2.0), &vu, &vo, 0.5, 0.04);
        let b = break_at(pt(1.0, 2.0), pt(1.0, 2.0), &vu, &vo, 0.5, 0.04);
        assert_eq!(a, b, "break_at is deterministic (same inputs ⇒ same geometry)");
        // A displaced joint through the full pipeline, three runs.
        let r = 2.0 * std::f64::consts::FRAC_1_SQRT_2;
        let ws = vec![
            Wall { a: pt(-2.0, 0.0), b: pt(2.0, 0.0) },
            Wall { a: pt(-r, -r), b: pt(r, r) },
            Wall { a: pt(0.0, -2.0), b: pt(0.0, 2.0) },
            Wall { a: pt(-r, r), b: pt(r, -r) },
        ];
        let region = BBox::new(pt(-3.0, -3.0), pt(3.0, 3.0));
        let p1 = plan_decoration_bands(&ws, 0.12, &region).expect("run 1");
        let p2 = plan_decoration_bands(&ws, 0.12, &region).expect("run 2");
        let p3 = plan_decoration_bands(&ws, 0.12, &region).expect("run 3");
        assert_eq!(p1, p2, "the bands plan is deterministic (runs 1–2)");
        assert_eq!(p2, p3, "the bands plan is deterministic (runs 2–3)");
    }

    /// The greedy skip-tangential pairing rule on the shapes the real cards
    /// carry: the double-wall joints (consecutive pairing fails there), the
    /// self-pair skip, the k<3 gate, and the enumeration-order independence
    /// (the pairing is a function of the visit directions alone). Round-8:
    /// every pinned output here is UNCHANGED by the max-perpendicular
    /// preference — (a)'s two candidate partners tie at |cross| = sin 120°
    /// (canonical-earliest wins), (b)'s only non-tangential partner is the
    /// unique candidate, (c)'s k=5 pairs tie at sin 72° per step — so the
    /// test doubles as the regression pin that the preference only moves
    /// genuinely SUB-OPTIMAL pairings (see the max-perp test below).
    #[test]
    fn joint_synthetic_crossings_greedy_rule() {
        // (a) The 3-6-3-6 double-wall shape [0°, 0°, 120°, 300°]: the two
        //     parallel passes are tangential to EACH OTHER, so consecutive
        //     pairing (0°,0°)+(120°,300°) yields nothing crossable; greedy
        //     skips the tangent first pass and weaves — and the collinear
        //     dedupe collapses the two pairs (which share BOTH lines: 300° ≡
        //     120° mod 180°, the same geometric X) to ONE crossing, the
        //     keeper being the greatest strand-index sum (1+3 > 0+2).
        let m = synth_map(1);
        let strands = vec![
            synth_strand(vec![synth_visit(0, 0, 0.0)]),
            synth_strand(vec![synth_visit(0, 0, 0.0)]),
            synth_strand(vec![synth_visit(0, 0, 120.0)]),
            synth_strand(vec![synth_visit(0, 0, 300.0)]),
        ];
        let at = vec![vec![(0, 0), (1, 0), (2, 0), (3, 0)]];
        let out = joint_synthetic_crossings(&m, &strands, &at);
        assert_eq!(out, vec![(0, 1, 0, 3, 0)]);
        // The same joints with the census enumerated in reverse order: the
        // canonical angular sort makes the pairing order-independent.
        let at_rev = vec![vec![(3, 0), (2, 0), (1, 0), (0, 0)]];
        assert_eq!(
            joint_synthetic_crossings(&m, &strands, &at_rev),
            out,
            "the pairing is independent of the at[v] enumeration order"
        );

        // (b) The self-pair skip: a strand visiting the joint twice (the
        //     at0_same self-contact shape). The first pass's only non-tangent
        //     candidates are its OWN second visit (skipped) and a near-parallel
        //     pass (tangential, skipped) — it stays unpaired, and the parallel
        //     pass pairs with the self-contact strand's OTHER visit.
        let m = synth_map(1);
        let strands = vec![
            synth_strand(vec![synth_visit(0, 0, 0.0), synth_visit(0, 1, 90.0)]),
            synth_strand(vec![synth_visit(0, 0, 0.0005)]),
        ];
        let at = vec![vec![(0, 0), (1, 0), (0, 1)]];
        let out = joint_synthetic_crossings(&m, &strands, &at);
        assert_eq!(out, vec![(0, 1, 0, 0, 1)]);
        assert!(
            !out.iter().any(|&(_, s1, _, s2, _)| s1 == s2),
            "no self-pairs: {out:?}"
        );

        // (c) k < 3 gates out (J2 vertices keep their census crossing);
        //     a k=5 joint leaves exactly one unpaired pass (⌊5/2⌋ = 2 pairs).
        let m = synth_map(2);
        let strands = vec![
            synth_strand(vec![synth_visit(0, 0, 0.0)]),
            synth_strand(vec![synth_visit(0, 0, 90.0)]),
            synth_strand(vec![synth_visit(1, 0, 0.0)]),
            synth_strand(vec![synth_visit(1, 0, 90.0)]),
        ];
        let at = vec![vec![(0, 0), (1, 0)], vec![(2, 0), (3, 0)]];
        assert!(joint_synthetic_crossings(&m, &strands, &at).is_empty());
        let strands5 = vec![
            synth_strand(vec![synth_visit(0, 0, 0.0)]),
            synth_strand(vec![synth_visit(0, 0, 72.0)]),
            synth_strand(vec![synth_visit(0, 0, 144.0)]),
            synth_strand(vec![synth_visit(0, 0, 216.0)]),
            synth_strand(vec![synth_visit(0, 0, 288.0)]),
        ];
        let at5 = vec![vec![(0, 0), (1, 0), (2, 0), (3, 0), (4, 0)], Vec::new()];
        let out5 = joint_synthetic_crossings(&m, &strands5, &at5);
        assert_eq!(out5.len(), 2, "⌊5/2⌋ pairs: {out5:?}");
        let paired: std::collections::BTreeSet<usize> =
            out5.iter().flat_map(|&(_, s1, _, s2, _)| [s1, s2]).collect();
        assert_eq!(paired.len(), 4, "four distinct strands paired");
        assert!(!paired.contains(&4), "the leftover pass stays unpaired");
    }

    /// Round-8 max-perpendicular pairing preference (user-approved §3(v)
    /// change): where the round-7 canonical greedy bound a pass to its FIRST
    /// non-tangential candidate — a near-tangential partner while far more
    /// perpendicular passes sat unpaired — the pairing now prefers the
    /// MAX-|cross| (most perpendicular) available partner. Fixture: four
    /// passes at [0°, 10°, 90°, 100°] through one vertex. Greedy would pair
    /// {0°,10°} + {90°,100°} (both crossings at 10° — sin ≈ 0.17, the
    /// sub-optimal class the §2(v) audit counted); max-sin pairs
    /// {0°,90°} + {10°,100°} (both at the 90° maximum). MUTATION-CHECKED:
    /// reverting the preference makes the exact-output assertion fail.
    #[test]
    fn joint_synthetic_crossings_prefers_max_perpendicular_pair() {
        let m = synth_map(1);
        let strands = vec![
            synth_strand(vec![synth_visit(0, 0, 0.0)]),
            synth_strand(vec![synth_visit(0, 0, 10.0)]),
            synth_strand(vec![synth_visit(0, 0, 90.0)]),
            synth_strand(vec![synth_visit(0, 0, 100.0)]),
        ];
        let at = vec![vec![(0, 0), (1, 0), (2, 0), (3, 0)]];
        let out = joint_synthetic_crossings(&m, &strands, &at);
        // The max-sin pairing: {s1@10°, s3@100°} (strand sum 4, first after
        // the dedupe sort) and {s0@0°, s2@90°} (sum 2). The round-7 greedy
        // would have emitted [(0, 2, 0, 3, 0), (0, 0, 0, 1, 0)] instead.
        assert_eq!(
            out,
            vec![(0, 1, 0, 3, 0), (0, 0, 0, 2, 0)],
            "each pass takes its most perpendicular partner"
        );
        // Mirror the §2(v) audit's sub-optimality definition on the emitted
        // pairings: the chosen crossing angle of every emitted crossing must
        // equal the max available over all C(4,2) line pairs (within float
        // noise — the audit's 1° threshold is orders of magnitude wider).
        let ang_of = |s: usize, p: usize| -> f64 {
            let dir = strands[s].visits.iter().find(|vi| vi.pos == p).unwrap().dir;
            let a = dir.y.atan2(dir.x);
            if a < 0.0 {
                a + std::f64::consts::PI
            } else {
                a
            }
        };
        let cross_angle = |a: f64, b: f64| -> f64 {
            let mut c = (a - b).abs() % std::f64::consts::PI;
            if c > std::f64::consts::PI / 2.0 {
                c = std::f64::consts::PI - c;
            }
            c
        };
        let lines = [0usize, 1, 2, 3]
            .iter()
            .map(|&s| ang_of(s, 0))
            .collect::<Vec<_>>();
        let mut mx = 0.0f64;
        for i in 0..lines.len() {
            for j in (i + 1)..lines.len() {
                mx = mx.max(cross_angle(lines[i], lines[j]));
            }
        }
        for &(_, s1, p1, s2, p2) in &out {
            let chosen = cross_angle(ang_of(s1, p1), ang_of(s2, p2));
            assert!(
                chosen >= mx - 1e-9,
                "chosen crossing {chosen:.6} rad is sub-optimal vs max {mx:.6} rad"
            );
        }
        // Determinism + reversal-invariance: the preference keeps the total
        // canonical order, so the enumeration order of at[v] cannot move it.
        let at_rev = vec![vec![(3, 0), (2, 0), (1, 0), (0, 0)]];
        assert_eq!(
            joint_synthetic_crossings(&m, &strands, &at_rev),
            out,
            "the max-sin pairing is independent of the at[v] enumeration order"
        );
        let out_again = joint_synthetic_crossings(&m, &strands, &at);
        assert_eq!(out_again, out, "the max-sin pairing is deterministic");
    }

    /// The collinear dedupe is seam- and swap-aware: the [0, π) line-angle
    /// fold is discontinuous at 0/π — a travel direction an epsilon below
    /// the +x axis (fa = 2π) folds to π while its collinear twin at +ε
    /// folds to 0 — so two pairs describing the SAME X can carry their line
    /// members in OPPOSITE slots. Measured on hankin-3-6-3-6 (28 of 450
    /// joints, e.g. sigs (0°, 60°) vs (60°, ~180°); swap-matched component
    /// deltas ≤ 9e-16 rad). Both slot orders must be tried; genuinely
    /// distinct line pairs at one joint stay distinct.
    #[test]
    fn joint_synthetic_crossings_dedupe_is_seam_and_swap_aware() {
        let m = synth_map(1);
        // The joint-v92 shape: visits at 60°, 180°, 240°, ~360°(−). The
        // 180° direction (−1, −0.0) has fa = π exactly and folds to 0; the
        // (1, −1e-300) direction has fa = 2π exactly and folds to π — the
        // two horizontal passes land on OPPOSITE sides of the fold seam.
        let strands = vec![
            synth_strand(vec![synth_visit(0, 0, 60.0)]),
            synth_strand(vec![Visit {
                vtx: 0,
                pos: 0,
                dir: pt(-1.0, -0.0),
                dprev: 10.0,
                dnext: 10.0,
            }]),
            synth_strand(vec![synth_visit(0, 0, 240.0)]),
            synth_strand(vec![Visit {
                vtx: 0,
                pos: 0,
                dir: pt(1.0, -1e-300),
                dprev: 10.0,
                dnext: 10.0,
            }]),
        ];
        let at = vec![vec![(0, 0), (1, 0), (2, 0), (3, 0)]];
        let out = joint_synthetic_crossings(&m, &strands, &at);
        // Greedy pairs (60°,180°) [lines {60°,0°}, sig (0°,60°), sum 1] and
        // (240°,360°−) [lines {60°,π}, sig (60°,π), sum 5] — the SAME
        // geometric X; the greater-strand-sum pair (2,3) is the keeper.
        assert_eq!(
            out,
            vec![(0, 2, 0, 3, 0)],
            "the seam-split pairs dedupe to ONE crossing"
        );
        let at_rev = vec![vec![(3, 0), (2, 0), (1, 0), (0, 0)]];
        assert_eq!(
            joint_synthetic_crossings(&m, &strands, &at_rev),
            out,
            "enumeration-order independence survives the seam fix"
        );
        // Genuinely distinct line pairs at one joint are BOTH kept (the
        // swap-aware match must not over-merge). Round-8 DELIBERATE UPDATE:
        // under the max-perpendicular preference the pairs are {45°,135°}
        // and {0°,90°} (each pass takes its most perpendicular partner),
        // not the round-7 greedy {0°,45°}+{90°,135°} — the dedupe behaviour
        // under test (distinct pairs both kept, greater strand sum first)
        // is unchanged; sums 1+3=4 > 0+2=2 order the output.
        let strands2 = vec![
            synth_strand(vec![synth_visit(0, 0, 0.0)]),
            synth_strand(vec![synth_visit(0, 0, 45.0)]),
            synth_strand(vec![synth_visit(0, 0, 90.0)]),
            synth_strand(vec![synth_visit(0, 0, 135.0)]),
        ];
        let out2 = joint_synthetic_crossings(&m, &strands2, &at);
        assert_eq!(
            out2,
            vec![(0, 1, 0, 3, 0), (0, 0, 0, 2, 0)],
            "distinct line pairs both weave (greater strand sum first)"
        );
    }

    /// Round-8 cover fix — DELIBERATE UPDATE of the round-7
    /// `break_at_centre_displacement_is_rigid` (kept, not deleted; renamed to
    /// match the new contract). Round-7 translated quad + patch + over lines
    /// rigidly by the displacement, which floated the patch/over lines off the
    /// true over band by δ·sinθ ⊥ (the class-D misregistration). Round-8: the
    /// ERASE QUAD still rides the displaced centre (M403's separation intent —
    /// the two k≥3 quads stay apart), but the PATCH and OVER LINES are
    /// re-registered onto the projection of the centre onto the TRUE over
    /// axis, so the over band is painted exactly where it runs.
    #[test]
    fn break_at_displaced_centre_rides_quad_and_re_registers_patch() {
        let d = 0.5;
        let lh = 0.04;
        let cen = |q: &[Vec2]| q.iter().fold(Vec2::ZERO, |acc, p| acc + *p) * 0.25;
        // --- 90° crossing: under +x, over +y. The displacement along +x is
        // PERPENDICULAR to the over axis, so the over-axis projection of the
        // displaced centre is the centre itself: the patch/over lines do not
        // move at all, only the quad rides the displacement.
        let vu = synth_visit(0, 0, 0.0); // under: +x
        let vo = synth_visit(1, 0, 90.0); // over: +y
        let anchor = pt(3.0, -2.0);
        let (q0, p0, l0) = break_at(anchor, anchor, &vu, &vo, d, lh).expect("a 90° break");
        let delta = pt(JOINT_BREAK_SHIFT * d, 0.0); // δ·d along the under direction
        let (q1, p1, l1) =
            break_at(anchor + delta, anchor, &vu, &vo, d, lh).expect("the displaced break");
        for i in 0..4 {
            assert!(
                (q1[i] - q0[i] - delta).length() < 1e-12,
                "quad corner {i} rides the displaced centre"
            );
            assert!(
                (p1[i] - p0[i]).length() < 1e-12,
                "patch corner {i} re-registers onto the over axis (δ ⊥ t_o ⇒ no shift at 90°)"
            );
        }
        for (a, b) in l0.iter().zip(&l1) {
            assert!((b.0 - a.0).length() < 1e-12, "over line re-registers (90°)");
            assert!((b.1 - a.1).length() < 1e-12, "over line re-registers (90°)");
        }
        // The quad centroid IS the centre, so the displacement moves the erase
        // footprint by exactly δ along the under strand — the two k≥3 break
        // quads can no longer coincide (M403 separation intent intact).
        assert!(
            (cen(&q1) - cen(&q0) - delta).length() < 1e-12,
            "the erase footprint moves by exactly δ along the under strand"
        );

        // --- Oblique 45° crossing: the displacement has a component along
        // the over axis. The patch/over lines shift by exactly the projected
        // component δ·cosθ along t_o; the quad still rides the full δ.
        let r = std::f64::consts::FRAC_1_SQRT_2;
        let vu2 = synth_visit(0, 0, 0.0); // under: +x
        let vo2 = synth_visit(1, 0, 45.0); // over: (r, r)
        let anchor2 = pt(1.0, 1.0);
        let (qa, pa, _) = break_at(anchor2, anchor2, &vu2, &vo2, d, lh).expect("a 45° break");
        let delta2 = pt(JOINT_BREAK_SHIFT * d, 0.0);
        let (qb, pb, _) = break_at(anchor2 + delta2, anchor2, &vu2, &vo2, d, lh)
            .expect("the displaced 45° break");
        let t_o = pt(r, r);
        let proj = delta2.dot(t_o); // δ·cos45° — the over-axis shift
        for i in 0..4 {
            assert!(
                (qb[i] - qa[i] - delta2).length() < 1e-12,
                "quad corner {i} rides the full displacement"
            );
            assert!(
                (pb[i] - pa[i] - t_o * proj).length() < 1e-12,
                "patch corner {i} shifts by the over-axis projection δ·cosθ"
            );
        }
        // The re-registered patch centre is the projection of the displaced
        // centre onto the over axis — NOT the displaced centre itself.
        let pc_disp = cen(&pb);
        let expect_pc = anchor2 + t_o * proj;
        assert!(
            (pc_disp - expect_pc).length() < 1e-12,
            "patch centroid = over-axis projection of the displaced centre"
        );
        // …and the quad centroid is the displaced centre (it rides the under
        // strand), distinct from the patch centroid by the float the
        // re-registration removes.
        let qc_disp = cen(&qb);
        assert!(
            (qc_disp - (anchor2 + delta2)).length() < 1e-12,
            "quad centroid = displaced centre"
        );
        assert!(
            (qc_disp - pc_disp).length() > 1e-9,
            "quad and patch centroids differ (the re-registration offset)"
        );
    }

    /// The k=4 joint through the full bands pipeline (round-8 follow-up):
    /// four walls crossing at one point become FOUR passes (a Joint, k=4);
    /// the synthetic census still records two unordered line-pairs, but the
    /// RENDER is ONE unified top-over-all weave: the deterministic top pass
    /// (greatest line angle mod pi, 135°) cuts the other three passes at
    /// vertex-centred erase quads, with ONE patch and ONE top over-line set
    /// (no overlapping patches, no unwoven over/over crossing, no multiple
    /// outlines). Deterministic.
    #[test]
    fn bands_k4_joint_top_over_all_weave() {
        let r = 2.0 * std::f64::consts::FRAC_1_SQRT_2;
        let ws = vec![
            Wall { a: pt(-2.0, 0.0), b: pt(2.0, 0.0) },
            Wall { a: pt(-r, -r), b: pt(r, r) },
            Wall { a: pt(0.0, -2.0), b: pt(0.0, 2.0) },
            Wall { a: pt(-r, r), b: pt(r, -r) },
        ];
        let region = BBox::new(pt(-3.0, -3.0), pt(3.0, 3.0));
        let d = 0.06; // band_w/2
        let plan = plan_decoration_bands(&ws, 2.0 * d, &region).expect("bands on the k4 cross");
        assert_eq!(plan.bands_crossings, 2, "the k=4 joint yields two synthetic pair records");
        assert_eq!(plan.break_quads.len(), 3, "the top pass cuts the three under passes");
        assert_eq!(plan.break_patch.len(), 1, "one unified top patch");
        assert_eq!(plan.over_lines.len(), 1, "one set of top over lines");
        assert_eq!(plan.bands_fallback, 0, "each component is a single edge: consistent");
        let cen = |q: &Vec<Vec2>| q.iter().fold(Vec2::ZERO, |acc, p| acc + *p) * 0.25;
        for q in &plan.break_quads {
            assert!(cen(q).length() < 1e-9, "vertex-centred erase quad: {:?}", cen(q));
        }
        // The unified patch's long axis is the top over axis (135° line), its
        // class is the top strand's arm (0 ochre), and no displaced patch
        // floats off the over band.
        let patch = &plan.break_patch[0];
        let e = patch[1] - patch[0];
        let la = {
            let a = fa(e.y, e.x);
            if a >= std::f64::consts::PI { a - std::f64::consts::PI } else { a }
        };
        assert!(
            (la - 3.0 * std::f64::consts::FRAC_PI_4).abs() < 0.01,
            "patch long axis is the top 135° line (got {:.3} rad)",
            la
        );
        assert_eq!(plan.patch_classes, vec![0], "patch continues the top strand's class");
        let note = bands_annotation(&plan).expect("the interlace verdict");
        assert!(
            note.contains("4 strands · 3 woven crossings"),
            "verdict reflects the unified top-over-all breaks: {note:?}"
        );
        let again = plan_decoration_bands(&ws, 2.0 * d, &region).expect("determinism");
        assert_eq!(plan, again, "the bands plan is deterministic");
    }

    /// The k=3 joint (unified top-over-all weave): the synthetic census
    /// still records ONE unordered pair (⌊3/2⌋ = 1 crossing), but the joint
    /// is rendered as ONE top-over-all weave including the unpaired visit —
    /// the deterministic TOP pass (greatest line angle mod pi: the 120°
    /// arm) cuts BOTH other passes at vertex-centred erase quads, ONE top
    /// patch covers their union at the cover-law length, and ONE set of top
    /// over lines is registered on the top axis.
    #[test]
    fn bands_k3_joint_unified_top_over_all_weave() {
        let h = 2.0 * (3.0f64.sqrt() / 2.0);
        let ws = vec![
            Wall { a: pt(-2.0, 0.0), b: pt(2.0, 0.0) },
            Wall { a: pt(-1.0, -h), b: pt(1.0, h) },
            Wall { a: pt(-1.0, h), b: pt(1.0, -h) },
        ];
        let region = BBox::new(pt(-3.0, -3.0), pt(3.0, 3.0));
        let band_w = 0.12;
        let plan = plan_decoration_bands(&ws, band_w, &region).expect("bands on the k3 cross");
        assert_eq!(plan.bands_crossings, 1, "one synthetic crossing at the k=3 joint");
        assert_eq!(
            plan.break_quads.len(),
            2,
            "the top pass cuts BOTH under passes (the unpaired visit is treated)"
        );
        assert_eq!(plan.break_patch.len(), 1, "one unified top patch");
        assert_eq!(plan.over_lines.len(), 1, "one set of top over lines");
        assert_eq!(plan.patch_classes.len(), 1, "one patch class, parallel to patches");
        assert_eq!(plan.bands_fallback, 0);
        // Vertex-centred erase quads (no displacement at a unified joint).
        let cen = |q: &Vec<Vec2>| q.iter().fold(Vec2::ZERO, |acc, p| acc + *p) * 0.25;
        for q in &plan.break_quads {
            assert!(cen(q).length() < 1e-9, "vertex-centred erase quad: {:?}", cen(q));
        }
        let patch = &plan.break_patch[0];
        assert!(cen(patch).length() < 1e-9, "patch centred on the joint vertex");
        // Patch axis = top strand (120° line: dir (0.5, -√3/2)); the two
        // under passes sit at ±60° from it so both carry the same cover
        // obligation t_cover = (hu + d·|cos 60°|)/sin 60°, hu = d + lh.
        let d = band_w / 2.0;
        let lh = LINE_FRAC * band_w / 2.0;
        let hu = d + lh;
        let t_cover = (hu + d * 0.5) / (3.0f64.sqrt() / 2.0);
        let e = patch[1] - patch[0];
        let t_emit = e.length() / 2.0;
        assert!(
            (t_emit - t_cover).abs() < 1e-9,
            "unified patch meets the cover law: t_emit={t_emit:.9} t_cover={t_cover:.9}"
        );
        let t_o = pt(e.x / e.length(), e.y / e.length());
        let e2 = patch[2] - patch[1];
        let n_o = pt(e2.x / e2.length(), e2.y / e2.length());
        assert!(
            (e2.length() / 2.0 - hu).abs() < 1e-9,
            "patch half-width is hu = d + lh (covers the side-line stroke)"
        );
        let la = {
            let a = fa(t_o.y, t_o.x);
            if a >= std::f64::consts::PI { a - std::f64::consts::PI } else { a }
        };
        assert!(
            (la - 2.0 * std::f64::consts::PI / 3.0).abs() < 0.01,
            "patch long axis is the top 120° line (got {la:.3} rad)"
        );
        // Obligation (a): every erase-quad corner lies inside the unified patch.
        for q in &plan.break_quads {
            for c in q {
                assert!(
                    c.dot(n_o).abs() <= hu + 1e-9 && c.dot(t_o).abs() <= t_emit + 1e-9,
                    "erase-quad corner {c:?} escapes the unified patch"
                );
            }
        }
        let note = bands_annotation(&plan).expect("the interlace verdict");
        assert!(
            note.contains("3 strands · 2 woven crossings"),
            "verdict reflects both unified breaks: {note:?}"
        );
        let again = plan_decoration_bands(&ws, band_w, &region).expect("determinism");
        assert_eq!(plan, again, "the bands plan is deterministic");
    }

    /// The unified k≥3 joint's CLAMPED under pass records the continuous
    /// side trim (the M428 §8 gap fix): the J2 exact-pair path records a
    /// [`ContinuousClamp`] for every budget-clamped crossing, but the
    /// unified top-over-all branch used to collapse `BreakOutcome::Clamped`
    /// to "no break" and record NOTHING — the under strand's side ink
    /// crossed the top band's fill uncut. Geometry: three straight strands
    /// through one Joint vertex — A (0°), B (30°), and TOP C (the 120°
    /// line, an OPEN strand whose near foot sits 0.2 from the joint, so
    /// the top visit's clamp cap = 0.2). t_cover(A→C) = (hu + d·cos60°)/
    /// sin60° ≈ 0.1150 > 0.48·0.2 = 0.096 → A CLAMPS (sin 60° ≥ the 0.3
    /// continuous-trim floor; the joint is interior to the trimmed
    /// region); t_cover(B→C) = hu/sin90° = 0.0696 < 0.096 → B WEAVES.
    /// Post-fix A's two side polylines are cut across the top strip (4
    /// side rings instead of 2) and no surviving A-side ink lies strictly
    /// inside C's band fill.
    #[test]
    fn bands_k3_joint_clamped_under_records_continuous_trim() {
        let h = 2.0 * (3.0f64.sqrt() / 2.0); // √3: B's 30° endpoints (±√3, ±1)
        let ws = vec![
            Wall { a: pt(-2.0, 0.0), b: pt(2.0, 0.0) },
            Wall { a: pt(-h, -1.0), b: pt(h, 1.0) },
            // TOP C: the 120° line through the joint, open foot 0.2 away.
            Wall { a: pt(-1.0, h), b: pt(0.1, -0.1 * h) },
        ];
        let region = BBox::new(pt(-3.0, -3.0), pt(3.0, 3.0));
        let band_w = 0.12;
        let plan = plan_decoration_bands(&ws, band_w, &region)
            .expect("bands on the clamped k3 cross");
        assert_eq!(plan.bands_crossings, 1, "one synthetic crossing at the k=3 joint");
        // Only B weaves: A's pass is clamp-skipped (no quad, no patch).
        assert_eq!(plan.break_quads.len(), 1, "only the 30° under pass weaves");
        assert_eq!(plan.break_patch.len(), 1, "one unified top patch (B's cover)");
        assert_eq!(plan.over_lines.len(), 1);
        assert_eq!(plan.bands_fallback, 0);
        let note = bands_annotation(&plan).expect("the interlace verdict");
        assert!(
            note.contains("3 strands · 1 woven crossings · 0 flush joins"),
            "verdict reflects the single woven pass: {note:?}"
        );
        // Strand indices via probe points strictly inside each band away
        // from the joint: A's band at (1, 0.03), B's at (√3/2, 1/2), C's
        // at (−1/2, √3/2) (one unit along C's axis from the joint).
        let find = |p: Vec2| -> usize {
            (0..plan.band_fills.len())
                .find(|&bi| {
                    let (outer, hole) = &plan.band_fills[bi];
                    strictly_inside_fill(p, outer, hole.as_ref())
                })
                .unwrap_or_else(|| panic!("no fill contains {p:?}"))
        };
        let s_a = find(pt(1.0, 0.03));
        let s_b = find(pt(3.0f64.sqrt() / 2.0, 0.5));
        let s_c = find(pt(-0.5, 3.0f64.sqrt() / 2.0));
        assert_ne!(s_a, s_b);
        assert_ne!(s_a, s_c);
        assert_ne!(s_b, s_c);
        // The cut: the clamped under (A) owns 4 side rings (both sides cut
        // into fragments across the top strip); the woven under (B) and
        // the TOP (C) keep their two uncut sides.
        let rings_of = |si: usize| plan.side_owners.iter().filter(|&&o| o == si).count();
        assert_eq!(rings_of(s_a), 4, "the clamped under's sides are cut into fragments");
        assert_eq!(rings_of(s_b), 2, "the woven under is not side-trimmed");
        assert_eq!(rings_of(s_c), 2, "the top is not side-trimmed");
        // The cut is real: no surviving A-side ink lies strictly inside
        // the TOP band's fill (pre-fix the uncut side lines ran straight
        // through it).
        let (top_outer, top_hole) = &plan.band_fills[s_c];
        let top_extra: &[Vec<Vec2>] = plan
            .band_holes
            .get(s_c)
            .map(|h| h.as_slice())
            .unwrap_or(&[]);
        for (ri, (ring, closed)) in plan.side_lines.iter().enumerate() {
            if plan.side_owners.get(ri).copied() != Some(s_a) {
                continue;
            }
            let n = ring.len();
            let segs = if *closed { n } else { n.saturating_sub(1) };
            for k in 0..segs {
                let (a, b) = (ring[k], ring[(k + 1) % n]);
                for i in 0..=16 {
                    let p = a + (b - a) * (i as f64 / 16.0);
                    let mut inside = pip_ring(p, top_outer);
                    if let Some(h) = top_hole {
                        inside ^= pip_ring(p, h);
                    }
                    for h in top_extra {
                        inside ^= pip_ring(p, h);
                    }
                    assert!(
                        !inside,
                        "A-side ink {p:?} lies inside the top band fill — the clamp trim did not cut it"
                    );
                }
            }
        }
        // No orphan tips anywhere (the D1 acceptance metric): every open
        // side-ring endpoint is strictly inside NO foreign fill.
        for (ri, (ring, closed)) in plan.side_lines.iter().enumerate() {
            if *closed || ring.len() < 2 {
                continue;
            }
            let si = plan.side_owners.get(ri).copied().unwrap_or(ri / 2);
            for tip in [ring[0], *ring.last().unwrap()] {
                for (bi, (outer, hole)) in plan.band_fills.iter().enumerate() {
                    if bi == si {
                        continue;
                    }
                    assert!(
                        !strictly_inside_fill(tip, outer, hole.as_ref()),
                        "orphan side tip s{si}@({:.4},{:.4}) strictly inside fill {bi}",
                        tip.x,
                        tip.y
                    );
                }
            }
        }
        let again = plan_decoration_bands(&ws, band_w, &region).expect("determinism");
        assert_eq!(plan, again, "the bands plan is deterministic");
    }

    /// The synthetic crossing SHAPE feeds the parity solver the alternation
    /// law: a strand visiting the joint region twice (the self-contact
    /// shape the surgery pairs around) comes back over at one crossing and
    /// under at the other — the basketweave alternation the k≥3 cards need.
    #[test]
    fn synthetic_shape_feeds_parity_alternation() {
        // The self-contact shape: s0 visits v7 at positions 0 and 1, paired
        // with s1 and s2 (exactly what joint_synthetic_crossings emits for
        // the at0_same joints).
        let crossings = [(7, 0, 0, 1, 0), (7, 0, 1, 2, 0)];
        let (seed, fallback) = solve_component_parity(&crossings, 3);
        assert!(
            !fallback.iter().any(|&f| f),
            "the star is a tree: consistent ({fallback:?})"
        );
        let over_at_p0 = seed[0] ^ ((0usize & 1) == 1);
        let over_at_p1 = seed[0] ^ ((1usize & 1) == 1);
        assert_ne!(
            over_at_p0, over_at_p1,
            "s0 alternates over/under along its own visits"
        );
        // The k=4 joint shape: two crossings over four disjoint strand pairs
        // — two independent single-edge components, both consistent.
        let (seed, fallback) = solve_component_parity(
            &[(3, 0, 0, 1, 0), (3, 2, 0, 3, 0)],
            4,
        );
        assert!(!fallback.iter().any(|&f| f), "no contradiction: {fallback:?}");
        assert_ne!(seed[0], seed[1], "crossing 1 alternates its pair");
        assert_ne!(seed[2], seed[3], "crossing 2 alternates its pair");
    }

    /// The v5 contradiction fallback at PLAN level: three strands in one
    /// crossing COMPONENT whose constraints contradict. The Λ strand A
    /// crosses the straight band B twice (straight THROUGH both — the
    /// bend sits at the apex, a degree-2 corner); the vertical C crosses
    /// B BETWEEN A's two crossings, shifting B's visit ordinals so the
    /// two A–B crossings demand x[A] ≠ x[B] at one and x[A] = x[B] at
    /// the other — an odd cycle of ≠-edges. The whole component {A, B,
    /// C} contradicts, so ALL THREE crossings take the deterministic
    /// polar-angle fallback (the greater polar angle over): the map
    /// still WEAVES (Interlace — breaks generated), the verdict carries
    /// the fallback rider, and the plan is deterministic. (The walls are
    /// pre-split at the crossings — the production wall sources
    /// (`walls()`'s PIC emission, `edge_walls`) cut at interior
    /// crossings before the map ever sees them, and the deg-≥4 pairing
    /// needs every strand to pass STRAIGHT through a crossing vertex —
    /// a bend AT the crossing would make the vertex Bad.)
    #[test]
    fn bands_parity_contradiction_falls_back_to_polar_angles() {
        // B: the straight band along y=0, split at all three crossings:
        // visits (-1,0)=0, (0,0)=1, (1,0)=2.
        // A: the Λ (-2,-1) → (-1,0) → (0,1) → (1,0) → (2,-1): visits
        // (-1,0)=0, (1,0)=1 (the apex (0,1) is a degree-2 corner — no
        // visit; both crossing points are STRAIGHT pass-throughs of A).
        // C: the vertical (0,-1) → (0,0) → (0,0.5): visits (0,0)=0 only;
        // its top end sits ≥ 0.28 clear of A's ribbon (no trim).
        // The constraints: (-1,0): p_A=0, p_B=0 → w=true (A ≠ B);
        // (1,0): p_A=1, p_B=2 → w=false (A = B) — contradictory;
        // (0,0): p_B=1, p_C=0 → w=false (B = C) drags C into the
        // component. Every strand end sits clear of every foreign fill,
        // so all six dangling ends cap and nothing trims.
        let walls = vec![
            // B, split at (-1,0), (0,0), (1,0).
            Wall { a: pt(-5.0, 0.0), b: pt(-1.0, 0.0) },
            Wall { a: pt(-1.0, 0.0), b: pt(0.0, 0.0) },
            Wall { a: pt(0.0, 0.0), b: pt(1.0, 0.0) },
            Wall { a: pt(1.0, 0.0), b: pt(5.0, 0.0) },
            // A, the Λ with its apex at (0,1) — each arm one straight
            // segment, straight through both crossings.
            Wall { a: pt(-2.0, -1.0), b: pt(-1.0, 0.0) },
            Wall { a: pt(-1.0, 0.0), b: pt(0.0, 1.0) },
            Wall { a: pt(0.0, 1.0), b: pt(1.0, 0.0) },
            Wall { a: pt(1.0, 0.0), b: pt(2.0, -1.0) },
            // C, the vertical through B's middle, topping out at 0.5.
            Wall { a: pt(0.0, -1.0), b: pt(0.0, 0.0) },
            Wall { a: pt(0.0, 0.0), b: pt(0.0, 0.5) },
        ];
        let region = BBox::new(pt(-6.0, -2.0), pt(6.0, 2.0));
        let plan = plan_decoration_bands(&walls, 0.1, &region).expect("the zigzag bands");
        assert_eq!(plan.bands, Some(BandsMode::Interlace), "the fallback still weaves");
        assert_eq!(plan.break_quads.len(), 3, "all three crossings carry a break");
        assert_eq!(
            plan.bands_fallback, 3,
            "the contradictory component falls back at all three"
        );
        assert_eq!(plan.bands_caps, 6, "the six dangling ends cap");
        assert_eq!(plan.bands_flush, 0, "no end trims flush (no host covers a foot)");
        assert_eq!(plan.band_fills.len(), 3, "the band, the Λ and the vertical");
        let note = bands_annotation(&plan).expect("the verdict");
        assert!(
            note.contains("· 3 polar-fallback crossings"),
            "the fallback rider names the count: {note:?}"
        );
        // Determinism: the same walls and region reproduce the plan.
        let again = plan_decoration_bands(&walls, 0.1, &region).expect("determinism");
        assert_eq!(plan, again, "the fallback plan is deterministic");
    }

    /// The v5 whole-strand delete: a short stub whose centreline runs
    /// UNDER a host band (parallel, never touching it) — its lower side
    /// has the host as a candidate but never EXITS it (no border
    /// crossing walking inward), so the whole stub deletes; the host is
    /// untouched (both ends still capped). The renderers skip deleted
    /// geometry — no degenerate rings reach them.
    #[test]
    fn bands_deleted_strand_swallowed_whole() {
        // Host along y=0 (band spans y ∈ [-0.05, 0.05] at w=0.1); stub
        // parallel at y=0.02, x ∈ [0,1] — fully inside the host's width.
        let walls = vec![
            Wall { a: pt(-5.0, 0.0), b: pt(5.0, 0.0) },
            Wall { a: pt(0.0, 0.02), b: pt(1.0, 0.02) },
        ];
        let region = BBox::new(pt(-6.0, -1.0), pt(2.0, 1.0));
        let plan = plan_decoration_bands(&walls, 0.1, &region).expect("the swallowed stub");
        assert_eq!(plan.band_fills.len(), 1, "the swallowed stub is deleted");
        assert_eq!(plan.side_lines.len(), 2, "the host keeps its two sides");
        assert_eq!(plan.band_classes.len(), 1, "the class list stays parallel");
        assert_eq!(plan.bands_caps, 2, "the host's two dangling ends cap");
        assert_eq!(plan.bands_flush, 0, "nothing trimmed flush (the stub never touched a border from outside)");
        assert_eq!(plan.bands, Some(BandsMode::Flat), "no crossings: no weave");
        // The survivor is the host: its sides span the full arm length
        // INSIDE the plan region — the round-7 wall clip trims the host
        // at the region edge plus the rim pairing pad (CLIP_PAD = 5e-4,
        // so x = 2.0005; the wall originally ran to 5.0), so the clipped
        // arm tip is the padded region boundary.
        assert!(
            plan.side_lines[0]
                .0
                .iter()
                .any(|p| (p.x - 2.0005).abs() < 1e-9),
            "the host's sides reach the clipped A arm tip (padded region edge)"
        );
    }

    /// Stage 3 — trim-exposure patches (end-to-end): the MUTUAL T
    /// junction — two stubs whose feet are trimmed under EACH OTHER.
    /// Each cut rung is a straight chord, and the rebuilt rings stop at
    /// the chord, so the wedge between the two slanted rungs is covered
    /// by NO surviving fill — genuine exposure (paper inside the ideal
    /// union, the gate's cov FAIL class). Both strands' removed slabs
    /// are exposed and ride as bottom-layer patches.
    #[test]
    fn bands_trim_exposure_mutual_t_junction_patches() {
        // A: (0,0)→(2,0); B: (0.05,-2)→(0.05,0.05) — they CROSS at
        // (0.05,0) (the split makes it a deg-4 X). At w=0.4: A's -y
        // foot (0,-0.2) sits strictly inside B's band (x ∈ [-0.15,
        // 0.25]) and B's +x foot (0.25,0.05) strictly inside A's band —
        // each trims under the other at the union exit (0.25,-0.2);
        // the wedge between the two slanted rungs stays uncovered.
        let walls = vec![
            Wall { a: pt(0.0, 0.0), b: pt(2.0, 0.0) },
            Wall { a: pt(0.05, -2.0), b: pt(0.05, 0.05) },
        ];
        let region = BBox::new(pt(-1.0, -3.0), pt(3.0, 1.0));
        let plan = plan_decoration_bands(&walls, 0.4, &region).expect("mutual T");
        assert_eq!(plan.bands_flush, 2, "both trimmed ends count flush joins");
        assert_eq!(plan.bands_caps, 2, "the two dangling feet keep their caps");
        assert_eq!(
            plan.trim_patches.len(),
            2,
            "each strand's removed slab is exposed and patched"
        );
        for (poly, cls) in &plan.trim_patches {
            assert!(poly.len() >= 3, "the slab polygon is a ring");
            assert!(
                plan.band_classes.contains(cls),
                "the patch carries a real strand class"
            );
        }
    }

    /// Stage 3 — the negative control: a stub trimmed flush under a host
    /// whose fill FULLY covers the removed slab (the common case) adds
    /// no patch — unpatched renders stay byte-identical.
    #[test]
    fn bands_trim_exposure_covered_slab_adds_no_patch() {
        // Host H along y=0 (band y ∈ [-0.2, 0.2]); stub S from (2,0.1)
        // upward — its foot strip y ∈ [0.1, 0.2] sits inside H's band.
        let walls = vec![
            Wall { a: pt(-5.0, 0.0), b: pt(5.0, 0.0) },
            Wall { a: pt(2.0, 0.1), b: pt(2.0, 1.0) },
        ];
        let region = BBox::new(pt(-6.0, -1.0), pt(6.0, 2.0));
        let plan = plan_decoration_bands(&walls, 0.4, &region).expect("covered stub");
        assert_eq!(plan.bands_flush, 1, "the stub's foot trims flush");
        assert!(
            plan.trim_patches.is_empty(),
            "the host's fill covers the whole removed slab: {:?}",
            plan.trim_patches
        );
    }

    /// Stage 3 — slab reconstruction: the start-end slab runs from the
    /// original foot rung to the final cut rung along the ORIGINAL side
    /// polylines (a curved side keeps every intermediate vertex); the
    /// end-end slab mirrors it at the far foot. A butt side (no cut —
    /// the feet are tested independently) contributes its original foot
    /// as the rung corner.
    #[test]
    fn bands_trimmed_slab_geometry() {
        let v = |x: f64, y: f64| Vec2::new(x, y);
        // Curved left side (0,0) → (0.5,0.1) → (1,0); straight right
        // side (0,-0.1) → (1,-0.1).
        let l = vec![v(0.0, 0.0), v(0.5, 0.1), v(1.0, 0.0)];
        let r = vec![v(0.0, -0.1), v(1.0, -0.1)];
        // Start-end cuts at the first segments (exact lerps): cuts is
        // [side][end] — left (start, end), right (start, end).
        let cuts: [[Option<Vec2>; 2]; 2] =
            [[Some(v(0.25, 0.05)), None], [Some(v(0.25, -0.1)), None]];
        let slab = trimmed_slab(&l, &r, &cuts, 0).expect("start slab");
        assert_eq!(
            slab,
            vec![v(0.0, 0.0), v(0.25, 0.05), v(0.25, -0.1), v(0.0, -0.1)],
            "the start slab follows the original polylines to the cuts"
        );
        // End-end cuts at the LAST segments: the slab runs cut → foot.
        let cuts = [[None, Some(v(0.75, 0.05))], [None, Some(v(0.75, -0.1))]];
        let slab = trimmed_slab(&l, &r, &cuts, 1).expect("end slab");
        assert_eq!(
            slab,
            vec![v(0.75, 0.05), v(1.0, 0.0), v(1.0, -0.1), v(0.75, -0.1)],
            "the end slab mirrors the start slab at the far foot"
        );
        // Butt side (no cut — the feet are tested independently): the
        // original foot is the rung corner (the slab keeps the full
        // foot rung).
        let cuts: [[Option<Vec2>; 2]; 2] =
            [[None, None], [Some(v(0.25, -0.1)), None]];
        let slab = trimmed_slab(&l, &r, &cuts, 0).expect("butt slab");
        assert_eq!(
            slab,
            vec![v(0.0, 0.0), v(0.0, 0.0), v(0.25, -0.1), v(0.0, -0.1)],
            "the uncut side contributes its original foot"
        );
    }

    /// Stage 3 — the exposure sampler: a slab whose grid samples land
    /// in NO alive foreign fill is exposed; full coverage is not; a DEAD
    /// host never counts as coverage (the final substrate only).
    #[test]
    fn bands_slab_exposure_sampling() {
        let v = |x: f64, y: f64| Vec2::new(x, y);
        let slab = vec![v(0.0, 0.0), v(1.0, 0.0), v(1.0, 1.0), v(0.0, 1.0)];
        let half = (vec![v(-1.0, -1.0), v(0.5, -1.0), v(0.5, 1.0), v(-1.0, 1.0)], None);
        let whole = (vec![v(-1.0, -1.0), v(2.0, -1.0), v(2.0, 1.0), v(-1.0, 1.0)], None);
        let boxes = |f: &[(Vec<Vec2>, Option<Vec<Vec2>>)]| f.iter().map(fill_bbox).collect::<Vec<_>>();
        let alive = [true];
        // Right half uncovered → exposed.
        assert!(slab_exposed(&slab, 0, &alive, &[half.clone()], &boxes(&[half.clone()]), 0.1));
        // Full coverage → not exposed (si=1: the host is foreign).
        assert!(!slab_exposed(&slab, 1, &alive, &[whole.clone()], &boxes(&[whole.clone()]), 0.1));
        // A DEAD host is not coverage.
        let dead = [false];
        assert!(slab_exposed(&slab, 1, &dead, &[whole.clone()], &boxes(&[whole.clone()]), 0.1));
        // The strand's OWN fill is never coverage (it was trimmed away):
        // si=0 makes the covering host the own fill → nothing left.
        assert!(slab_exposed(&slab, 0, &alive, &[whole.clone()], &boxes(&[whole.clone()]), 0.1));
    }

    /// Stage 3 — the patch driver skips what it must not patch: closed
    /// strands (no feet), untrimmed ends, dead strands.
    #[test]
    fn bands_trim_exposure_skips_untrimmed_closed_dead() {
        let v = |x: f64, y: f64| Vec2::new(x, y);
        let orig_sides = vec![
            (vec![v(0.0, 0.0), v(1.0, 0.0)], false),
            (vec![v(0.0, -0.2), v(1.0, -0.2)], false),
        ];
        let final_cuts: Vec<[[Option<Vec2>; 2]; 2]> =
            vec![[[None, None], [None, None]]; 1];
        let fills = vec![(vec![v(-1.0, -1.0), v(2.0, -1.0), v(2.0, 1.0), v(-1.0, 1.0)], None)];
        let classes = [0u8];
        // Untrimmed end: no slab, no patch.
        let patches = trim_exposure_patches(
            &orig_sides,
            &final_cuts,
            &[[false, false]],
            &[true],
            &fills,
            &classes,
            0.1,
        );
        assert!(patches.is_empty());
        // Trimmed + exposed (the whole strip uncovered) → one patch.
        let patches = trim_exposure_patches(
            &orig_sides,
            &final_cuts,
            &[[true, false]],
            &[true],
            &fills,
            &classes,
            0.1,
        );
        assert!(patches.is_empty(), "no cut points → butt ends, no slabs");
        // Dead strand: skipped even with a trimmed, exposed end.
        let patches = trim_exposure_patches(
            &orig_sides,
            &final_cuts,
            &[[true, false]],
            &[false],
            &fills,
            &classes,
            0.1,
        );
        assert!(patches.is_empty());
    }

    /// A 5-valent odd junction: two pairs + one leftover (the brief's
    /// 5-valent rule). The two exactly-antiparallel pairs form; the
    /// diagonal dart is the leftover even though a 37°-deviation pair
    /// with it exists — the dev-0 pairs are consumed first.
    #[test]
    fn bands_odd_pairing_five_valent_two_pairs_one_cap() {
        let walls = vec![
            Wall { a: pt(1.0, 0.0), b: pt(0.0, 0.0) },   //   0°
            Wall { a: pt(-1.0, 0.0), b: pt(0.0, 0.0) },  // 180°
            Wall { a: pt(0.0, 1.0), b: pt(0.0, 0.0) },   //  90°
            Wall { a: pt(0.0, -1.0), b: pt(0.0, 0.0) },  // 270°
            Wall { a: pt(0.6, 0.8), b: pt(0.0, 0.0) },   //  ~53° leftover
        ];
        let m = build_map_with(&walls, OddMode::Pair);
        let o = (0..m.pts.len())
            .find(|&v| m.deg(v) == 5)
            .expect("the 5-valent junction");
        assert_eq!(m.kind[o], VKind::OddPair);
        let (i0, i180, i90, i270, i53) = (
            arm_slot(&m, o, pt(1.0, 0.0)),
            arm_slot(&m, o, pt(-1.0, 0.0)),
            arm_slot(&m, o, pt(0.0, 1.0)),
            arm_slot(&m, o, pt(0.0, -1.0)),
            arm_slot(&m, o, pt(0.6, 0.8)),
        );
        assert_eq!(m.pairs[o][i0], Some(m.adj[o][i180]), "0° pairs with 180°");
        assert_eq!(m.pairs[o][i180], Some(m.adj[o][i0]));
        assert_eq!(m.pairs[o][i90], Some(m.adj[o][i270]), "90° pairs with 270°");
        assert_eq!(m.pairs[o][i270], Some(m.adj[o][i90]));
        assert_eq!(m.pairs[o][i53], None, "the diagonal dart is the leftover");
        assert!(
            (0..m.deg(o)).filter(|&i| m.pairs[o][i].is_none()).count() == 1,
            "5-valent: exactly one leftover dart"
        );
    }

    /// The documented tie-break: candidate pairs tied on deviation break
    /// to the GREATER polar angle. Arms at 0°, 135°, 225°: dev(0°,135°)
    /// = dev(0°,225°) = 45° (exactly tied — the arms are mirror images
    /// about the 0° axis, so the deviations are bit-identical), while
    /// dev(135°,225°) = 90°. The tie runs to max(φ): the (0°,225°) pair
    /// carries 225° > 135°, so 0° pairs with 225° and 135° is the
    /// leftover. (A smaller-angle-first or slot-order rule would pair
    /// 0° with 135° instead — this test pins the documented order.)
    #[test]
    fn bands_odd_pairing_tie_breaks_to_greater_polar_angle() {
        let d = std::f64::consts::FRAC_1_SQRT_2;
        let walls = vec![
            Wall { a: pt(1.0, 0.0), b: pt(0.0, 0.0) },  //   0°
            Wall { a: pt(-d, d), b: pt(0.0, 0.0) },     // 135°
            Wall { a: pt(-d, -d), b: pt(0.0, 0.0) },    // 225°
        ];
        let m = build_map_with(&walls, OddMode::Pair);
        let o = (0..m.pts.len())
            .find(|&v| m.deg(v) == 3)
            .expect("the 3-valent junction");
        assert_eq!(m.kind[o], VKind::OddPair);
        let (i0, i135, i225) = (
            arm_slot(&m, o, pt(1.0, 0.0)),
            arm_slot(&m, o, pt(-d, d)),
            arm_slot(&m, o, pt(-d, -d)),
        );
        assert_eq!(
            m.pairs[o][i0],
            Some(m.adj[o][i225]),
            "the greater polar angle (225°) wins the deviation tie"
        );
        assert_eq!(m.pairs[o][i225], Some(m.adj[o][i0]));
        assert_eq!(m.pairs[o][i135], None, "135° is the leftover");
    }

    /// The strict-path guard (byte identity at the map level): the
    /// strict treatment never pairs odd darts — every odd-degree vertex
    /// (≥ 3) is [`VKind::Bad`], [`VKind::OddPair`] never occurs, and
    /// [`build_map`] is exactly [`build_map_with`] in Strict mode. The
    /// generic-δ square map (real odd vertices) exercises the guard on
    /// a non-trivial map; the rendered byte-identity evidence is the
    /// 160-cell strict battery (W4).
    #[test]
    fn strict_map_never_pairs_odd_vertices() {
        // A square-grid wall map carries only even joints + degree-1
        // exits at EVERY δ (its intersections are even, its rim is
        // degree-1), so the guard needs explicit odd junctions. Build a
        // representative odd network: a 3-valent T-junction at the
        // origin AND a 5-valent star well clear of it (they never
        // merge — the arms are ≥ 1 apart).
        let d = std::f64::consts::FRAC_1_SQRT_2;
        let mut walls = vec![
            // T-junction at (0,0): arms to (-5,0), (5,0), (0,5).
            Wall { a: pt(-5.0, 0.0), b: pt(0.0, 0.0) },
            Wall { a: pt(5.0, 0.0), b: pt(0.0, 0.0) },
            Wall { a: pt(0.0, 5.0), b: pt(0.0, 0.0) },
        ];
        // 5-valent star at (20,0): five unit arms.
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (d, d)] {
            walls.push(Wall {
                a: pt(20.0 + dx, dy),
                b: pt(20.0, 0.0),
            });
        }
        let strict = build_map(&walls);
        let delegated = build_map_with(&walls, OddMode::Strict);
        assert_eq!(strict.pts, delegated.pts);
        assert_eq!(strict.kind, delegated.kind);
        assert_eq!(strict.pairs, delegated.pairs);
        let odd_count = (0..strict.pts.len())
            .filter(|&v| strict.deg(v) >= 3 && strict.deg(v) % 2 == 1)
            .count();
        assert_eq!(odd_count, 2, "the T-junction (3-valent) and the star (5-valent)");
        for v in 0..strict.pts.len() {
            if strict.deg(v) >= 3 && strict.deg(v) % 2 == 1 {
                assert_eq!(strict.kind[v], VKind::Bad, "odd vertex {v} stays Bad");
                assert!(
                    strict.pairs[v].iter().all(|p| p.is_none()),
                    "odd vertex {v} pairs nothing in the strict map"
                );
            }
            assert_ne!(strict.kind[v], VKind::OddPair, "the strict map never pairs odd darts");
        }
        // And the bands map on the same walls DOES pair them.
        let paired = build_map_with(&walls, OddMode::Pair);
        assert!(
            (0..paired.pts.len()).filter(|&v| paired.kind[v] == VKind::OddPair).count() == 2,
            "the bands map pairs both odd vertices the strict map refuses"
        );
    }

    #[test]
    fn decoration_parse_roundtrip() {
        for s in ["fill", "outline", "interlace", "outline-interlace"] {
            assert_eq!(Decoration::parse(s).unwrap().name(), s);
        }
        assert!(Decoration::parse("weave").is_none());
        // Band width must be a positive finite number.
        let ws = walls(&square_grid(2), 45.0);
        assert!(plan_decoration(&ws, 0.0, Outline, &sq_core4(2)).is_err());
        assert!(plan_decoration(&ws, f64::NAN, Outline, &sq_core4(2)).is_err());
    }
    // ──────────────────────────────────────────────────────────────────
    // Parquet deformation battery (22d) — see .scratch/parquet-deformations/
    // for the Phase-A derivation notes (envelope table, sweep + probe data).
    // ──────────────────────────────────────────────────────────────────

    fn wall_keys(ws: &[Wall]) -> std::collections::BTreeSet<SegKey> {
        ws.iter().map(key).collect()
    }

    /// Byte-identity anchor: a constant-δ profile reproduces `walls()`
    /// exactly (the delegation in `walls()` keeps the pre-deformation
    /// engine byte-identical) across several closed + open angles.
    #[test]
    fn deform_constant_delta_matches_walls_byte_identity() {
        for tiles in [square_grid(3), triangle_grid(2)] {
            for &d in &[15.0f64, 30.0, 45.0, 60.0, 90.0] {
                let plain = walls(&tiles, d);
                let via_f = walls_with_delta(&tiles, |_| d);
                assert_eq!(plain.len(), via_f.len(), "δ={d}: len");
                assert_eq!(wall_keys(&plain), wall_keys(&via_f), "δ={d}: key set");
            }
        }
    }

    /// Shared internal edge midpoints: (i, j, midpoint) for every tile pair
    /// sharing a boundary edge. Dedup by midpoint key.
    fn shared_internal_midpoints(tiles: &[Tile]) -> Vec<(usize, usize, Vec2)> {
        let mut out: Vec<(usize, usize, Vec2)> = Vec::new();
        for i in 0..tiles.len() {
            for j in (i + 1)..tiles.len() {
                let pi = &tiles[i].poly.pts;
                let pj = &tiles[j].poly.pts;
                let mut found = false;
                'edges: for a in 0..pi.len() {
                    let (va, vb) = (pi[a], pi[(a + 1) % pi.len()]);
                    for c in 0..pj.len() {
                        let (vc, vd) = (pj[c], pj[(c + 1) % pj.len()]);
                        let same = (va - vc).length() < 1e-9 && (vb - vd).length() < 1e-9;
                        let reversed = (va - vd).length() < 1e-9 && (vb - vc).length() < 1e-9;
                        if same || reversed {
                            out.push((i, j, (va + vb) * 0.5));
                            found = true;
                            break 'edges;
                        }
                    }
                }
                let _ = found;
            }
        }
        // Dedupe by midpoint key (one midpoint belongs to exactly one pair).
        out.sort_by_key(|t| key_pt(t.2));
        out.dedup_by_key(|t| key_pt(t.2));
        out
    }

    /// Continuity at the shared edge midpoint (diss. §3.4.1): the incident
    /// wall pairs of the two adjacent tiles are point reflections about
    /// the midpoint. Holds exactly on the grid for constant δ (a symmetry
    /// of the whole construction); tolerance-free on the 1e-6 grid.
    #[test]
    fn deform_point_reflection_continuity_at_shared_midpoints() {
        for (tiles, delta, expect_count) in [
            (square_grid(2), 45.0f64, Some(4usize)),
            (square_grid(2), 90.0, Some(4usize)),
            (triangle_grid(2), 60.0, None),
        ] {
            let shared = shared_internal_midpoints(&tiles);
            if let Some(n) = expect_count {
                assert_eq!(shared.len(), n, "internal midpoints");
            }
            assert!(!shared.is_empty(), "shared midpoints");
            for (i, j, m) in &shared {
                let wm = key_pt(*m);
                let reflect = |w: &Wall| {
                    let (o_is_a, o) = if key_pt(w.a) == wm {
                        (true, w.b)
                    } else {
                        (false, w.a)
                    };
                    debug_assert!(key_pt(o) != wm, "wall with coincident endpoints");
                    let _ = o_is_a;
                    key_seg(
                        *m,
                        Vec2::new(2.0 * m.x - o.x, 2.0 * m.y - o.y),
                    )
                };
                let ti: Vec<Tile> = std::slice::from_ref(&tiles[*i]).to_vec();
                let tj: Vec<Tile> = std::slice::from_ref(&tiles[*j]).to_vec();
                let wi = walls_with_delta(&ti, |_| delta);
                let wj = walls_with_delta(&tj, |_| delta);
                let mut reflected: std::collections::BTreeSet<SegKey> = std::collections::BTreeSet::new();
                for w in &wi {
                    if key_pt(w.a) == wm || key_pt(w.b) == wm {
                        reflected.insert(reflect(w));
                    }
                }
                let mut expected: std::collections::BTreeSet<SegKey> = std::collections::BTreeSet::new();
                for w in &wj {
                    if key_pt(w.a) == wm || key_pt(w.b) == wm {
                        expected.insert(key(w));
                    }
                }
                assert!(!reflected.is_empty(), "tile {i} walls at {m:?}");
                assert_eq!(
                    reflected,
                    expected,
                    "reflected walls of tile {i} != tile {j} at {m:?} (δ={delta})"
                );
            }
        }
    }

    /// Replicate the engine's ray construction (walls_with_delta) for one
    /// edge midpoint: returns (direction, exit) per lean ray. Test-only.
    fn rays_at_midpoint(tile: &Tile, m: Vec2, f: &dyn Fn(Vec2) -> f64) -> Vec<(Vec2, f64)> {
        let pts = &tile.poly.pts;
        let n = pts.len();
        let mut a2 = 0.0f64;
        let mut scale = 0.0f64;
        for i in 0..n {
            let (p, q) = (pts[i], pts[(i + 1) % n]);
            a2 += p.cross(q);
            scale = scale.max((q - p).length());
        }
        let sgn = if a2 > 0.0 { 1.0 } else { -1.0 };
        let eps = 1e-9 * scale.max(1.0);
        for i in 0..n {
            let (va, vb) = (pts[i], pts[(i + 1) % n]);
            let e = vb - va;
            let len = e.length();
            if len < EPS_EDGE {
                continue;
            }
            let mid = (va + vb) * 0.5;
            if (mid - m).length() > 1e-9 {
                continue;
            }
            let t = e / len;
            let nin = Vec2::new(-t.y * sgn, t.x * sgn);
            let (sd, cd) = f(m).to_radians().sin_cos();
            let mut rays = Vec::new();
            for lean in [-1.0, 1.0] {
                let d = Vec2::new(lean * cd * t.x + sd * nin.x, lean * cd * t.y + sd * nin.y);
                let mut exit = f64::INFINITY;
                for j in 0..n {
                    let (qa, qb) = (pts[j], pts[(j + 1) % n]);
                    let ee = qb - qa;
                    let den = d.cross(ee);
                    if den.abs() < EPS_PAR * ee.length() {
                        continue;
                    }
                    let q = qa - m;
                    let s = q.cross(ee) / den;
                    let u = q.cross(d) / den;
                    if s > eps && u > -1e-9 && u < 1.0 + 1e-9 && s < exit {
                        exit = s;
                    }
                }
                if exit.is_finite() {
                    rays.push((d, exit));
                }
            }
            return rays;
        }
        Vec::new()
    }

    /// Varying-f continuity at the shared edge midpoint (diss. §3.4.1):
    /// the two incident ray pairs — tile A's
    /// `{±cos f(m)·t + sin f(m)·nin}` and tile B's, point-reflected about
    /// the shared midpoint — are exact point reflections (antipodal
    /// directions, equal exit distances) even when `f` is genuinely
    /// non-constant along the edge. Held at 1e-9 on the current engine.
    /// (The constant-δ continuity test above pins the walls, not the rays.)
    #[test]
    fn deform_varying_f_ray_pair_continuity_at_shared_midpoints() {
        // Non-constant linear ramp across x (width-4 ramp): away from any
        // constant-δ special case.
        let f = |p: Vec2| 45.0 + 45.0 * (p.x + 2.0) / 4.0;
        for tiles in [square_grid(2), triangle_grid(2)] {
            let shared = shared_internal_midpoints(&tiles);
            assert!(!shared.is_empty(), "shared midpoints");
            for (i, j, m) in &shared {
                let ra = rays_at_midpoint(&tiles[*i], *m, &f);
                let rb = rays_at_midpoint(&tiles[*j], *m, &f);
                assert_eq!(ra.len(), 2, "two rays at {m:?}: tile {i}");
                assert_eq!(rb.len(), 2, "two rays at {m:?}: tile {j}");
                for (a, b) in ra.iter().zip(rb.iter()) {
                    assert!(
                        (b.0.x + a.0.x).abs() < 1e-9 && (b.0.y + a.0.y).abs() < 1e-9,
                        "ray directions are antipodal at {m:?}: {:?} vs {:?}",
                        a.0,
                        b.0
                    );
                    assert!(
                        (b.1 - a.1).abs() < 1e-9,
                        "ray exit distances match at {m:?}: {} vs {}",
                        a.1,
                        b.1
                    );
                }
            }
        }
    }

    /// Piecewise-constant equivalence: a per-column constant profile
    /// reproduces, within each column, the constant-δ walls for that
    /// column's δ exactly (the exact bridge between deformed and
    /// classic patterns). The middle column (which straddles the
    /// breakpoint at x = 2.0) is deliberately excluded — its walls
    /// necessarily use the per-midpoint angles, which the continuity
    /// test above verifies structurally at closed angles.
    #[test]
    fn deform_per_column_piecewise_constant_equivalence() {
        let tiles = square_grid(3);
        let f = |m: Vec2| if m.x < 2.0 { 45.0 } else { 90.0 };
        let global = walls_with_delta(&tiles, f);
        for (col, angle) in [(0i64, 45.0f64), (2i64, 90.0f64)] {
            let col_tiles: Vec<Tile> = tiles
                .iter()
                .filter(|t| t.poly.pts[0].x as i64 == col)
                .cloned()
                .collect();
            assert_eq!(col_tiles.len(), 3);
            let expected: std::collections::BTreeSet<SegKey> =
                wall_keys(&walls_with_delta(&col_tiles, |_| angle));
            let mut actual: std::collections::BTreeSet<SegKey> = std::collections::BTreeSet::new();
            for w in &global {
                let lo = w.a.x.min(w.b.x);
                let hi = w.a.x.max(w.b.x);
                if lo >= col as f64 - 1e-9 && hi <= (col + 1) as f64 + 1e-9 {
                    actual.insert(key(w));
                }
            }
            assert_eq!(actual, expected, "column {col}");
        }
    }

    /// Crossing-split census on the piecewise-constant case: at the
    /// closed angles inside the core region there are no degree-1 exits
    /// and no degree-2 end-caps. The six unpaired vertices are all
    /// exactly on the two interior vertical seams (x = 1.0 tiles the 45°
    /// column against the middle column, x = 2.0 is the profile
    /// discontinuity): the 90° medians of the right column cross the
    /// 45° diamond chords of the middle column, so the strand
    /// pairing breaks there — the honest picture of a genuine profile
    /// change, not a bug.
    #[test]
    fn deform_census_closed_piecewise_constant() {
        let tiles = square_grid(3);
        let f = |m: Vec2| if m.x < 2.0 { 45.0 } else { 90.0 };
        let ws = walls_with_delta(&tiles, f);
        let region = BBox::new(Vec2::new(0.01, 0.01), Vec2::new(2.99, 2.99));
        let stats = validity_stats(&ws, &region);
        assert_eq!(stats.exit, 0, "exits: {stats:?}");
        assert_eq!(stats.corner, 0, "corners: {stats:?}");
        assert_eq!(stats.bad, 6, "bad (seam x=2.0 vertices): {stats:?}");
        assert!(stats.straight2 + stats.joint > 0, "non-empty: {stats:?}");
    }

    /// Determinism: two runs over the same input produce identical output.
    #[test]
    fn deform_deterministic_two_runs_identical() {
        let tiles = square_grid(3);
        let f = |m: Vec2| 45.0 + 20.0 * (m.x / 3.0);
        let a = walls_with_delta(&tiles, f);
        let b = walls_with_delta(&tiles, f);
        assert_eq!(a, b);
    }

    /// Built-in profile math: the three analytic profiles.
    #[test]
    fn built_in_profile_math() {
        let lin = BuiltInProfile::Linear { a: 45.0, b: 90.0, x0: 0.0, x1: 2.0 };
        assert_eq!(lin.delta(Vec2::new(0.0, 0.0)), 45.0);
        assert_eq!(lin.delta(Vec2::new(1.0, 0.0)), 67.5);
        assert_eq!(lin.delta(Vec2::new(2.0, 0.0)), 90.0);
        assert_eq!(lin.nominal_range(), (45.0, 90.0));
        // Ramps in the other direction.
        let lin_rev = BuiltInProfile::Linear { a: 90.0, b: 45.0, x0: 0.0, x1: 2.0 };
        assert_eq!(lin_rev.delta(Vec2::new(0.0, 0.0)), 90.0);
        assert_eq!(lin_rev.delta(Vec2::new(2.0, 0.0)), 45.0);
        assert_eq!(lin_rev.nominal_range(), (45.0, 90.0));

        let rad = BuiltInProfile::Radial {
            a: 45.0,
            b: 90.0,
            c: Vec2::new(0.0, 0.0),
            r0: 1.0,
            r1: 3.0,
        };
        assert_eq!(rad.delta(Vec2::new(1.0, 0.0)), 45.0);
        assert_eq!(rad.delta(Vec2::new(2.0, 0.0)), 67.5);
        assert_eq!(rad.delta(Vec2::new(0.0, 3.0)), 90.0);
        assert_eq!(rad.nominal_range(), (45.0, 90.0));

        let sine = BuiltInProfile::Sine { mid: 60.0, amp: 15.0, k: 1.0 };
        assert_eq!(sine.delta(Vec2::new(0.0, 0.0)), 60.0);
        assert!((sine.delta(Vec2::new(std::f64::consts::FRAC_PI_2, 0.0)) - 75.0).abs() < 1e-12);
        assert!((sine.delta(Vec2::new(3.0 * std::f64::consts::FRAC_PI_2, 0.0)) - 45.0).abs() < 1e-12);
        assert_eq!(sine.nominal_range(), (45.0, 75.0));
        // Negative amplitude: honest range is the free interval, sign-independent.
        let sine_neg = BuiltInProfile::Sine { mid: 60.0, amp: -15.0, k: 1.0 };
        assert!((sine_neg.delta(Vec2::new(std::f64::consts::FRAC_PI_2, 0.0)) - 45.0).abs() < 1e-12);
        assert_eq!(sine_neg.nominal_range(), (45.0, 75.0));
    }

    /// Snap policy: nearest closed angle, ties toward the lower, honest
    /// empty/non-finite guards.
    #[test]
    fn snap_to_envelope_picks_nearest_closed_angle() {
        let env = [45.0, 90.0];
        assert_eq!(snap_to_envelope(50.0, &env), Some(45.0));
        assert_eq!(snap_to_envelope(80.0, &env), Some(90.0));
        assert_eq!(snap_to_envelope(70.0, &env), Some(90.0));
        assert_eq!(snap_to_envelope(67.5, &env), Some(45.0)); // tie -> lower
        assert_eq!(snap_to_envelope(45.0, &env), Some(45.0));
        assert_eq!(snap_to_envelope(226.0, &env), Some(90.0));
        assert_eq!(snap_to_envelope(100.0, &[45.0, 60.0]), Some(60.0));
        assert_eq!(snap_to_envelope(60.0, &[60.0]), Some(60.0));
        assert_eq!(snap_to_envelope(80.0, &[90.0, 45.0]), Some(90.0)); // unsorted input
        // Guards.
        assert_eq!(snap_to_envelope(45.0, &[]), None);
        assert_eq!(snap_to_envelope(f64::NAN, &env), None);
        assert_eq!(snap_to_envelope(f64::INFINITY, &env), None);
    }

    /// Round-7 defect 6: an open band fill whose raw `left + rev(right)`
    /// ring self-intersects (mitre spikes colliding at narrow necks) is
    /// regularized to the simple boundary of its even-odd fill region
    /// (parity of the winding — the region SVG already painted), with the
    /// petal interiors and the tiny parity-inverted lens holes becoming
    /// subtractive holes. Fixture: the raw fill 64 ring of the
    /// `hankin-4-8-8-rosette-transform` window centred at (1.5, -0.5) at
    /// zoom 60 (dump `.scratch/round7-block-ds/dumps/block_1p5_-0p5.txt`).
    #[test]
    fn regularize_open_ring_self_crossing_fixture() {
        let raw: Vec<Vec2> = vec![Vec2::new(-6.64797391, -6.67736662), Vec2::new(-7.41080845, -7.44020117), Vec2::new(-7.7815797, -7.44020117), Vec2::new(-7.9583564, -7.26342447), Vec2::new(-8.74992397, -7.26342447), Vec2::new(-8.49122514, -7.00472564), Vec2::new(-8.32516418, -7.1707866), Vec2::new(-8.02914596, -6.45613541), Vec2::new(-7.31449477, -6.1601172), Vec2::new(-7.48055573, -5.99405624), Vec2::new(-7.08664778, -5.60014828), Vec2::new(-7.08664778, -4.05670597), Vec2::new(-7.48055573, -3.66279801), Vec2::new(-7.31449477, -3.49673705), Vec2::new(-8.02914596, -3.20071883), Vec2::new(-8.32516418, -2.48606764), Vec2::new(-8.49122514, -2.65212861), Vec2::new(-8.72914018, -2.41421356), Vec2::new(-8.49122514, -2.17629852), Vec2::new(-8.32516418, -2.34235948), Vec2::new(-8.02914596, -1.62770829), Vec2::new(-7.31449477, -1.33169007), Vec2::new(-7.48055573, -1.16562911), Vec2::new(-7.08664778, -0.771721159), Vec2::new(-7.08664778, 0.771721159), Vec2::new(-7.48055573, 1.16562911), Vec2::new(-7.31449477, 1.33169007), Vec2::new(-8.02914596, 1.62770829), Vec2::new(-8.32516418, 2.34235948), Vec2::new(-8.49122514, 2.17629852), Vec2::new(-8.72914018, 2.41421356), Vec2::new(-8.49122514, 2.65212861), Vec2::new(-8.32516418, 2.48606764), Vec2::new(-8.02914596, 3.20071883), Vec2::new(-7.31449477, 3.49673705), Vec2::new(-7.48055573, 3.66279801), Vec2::new(-7.08664778, 4.05670597), Vec2::new(-7.08664778, 4.63086664), Vec2::new(-7.0450802, 4.60147393), Vec2::new(-7.0450802, 4.03948811), Vec2::new(-7.4217703, 3.66279801), Vec2::new(-7.24111275, 3.48214046), Vec2::new(-7.99733151, 3.16890439), Vec2::new(-8.31056758, 2.41268562), Vec2::new(-8.49122514, 2.59334318), Vec2::new(-8.67035475, 2.41421356), Vec2::new(-8.49122514, 2.23508395), Vec2::new(-8.31056758, 2.4157415), Vec2::new(-7.99733151, 1.65952273), Vec2::new(-7.24111275, 1.34628667), Vec2::new(-7.4217703, 1.16562911), Vec2::new(-7.0450802, 0.788939013), Vec2::new(-7.0450802, -0.788939013), Vec2::new(-7.4217703, -1.16562911), Vec2::new(-7.24111275, -1.34628667), Vec2::new(-7.99733151, -1.65952273), Vec2::new(-8.31056758, -2.4157415), Vec2::new(-8.49122514, -2.23508395), Vec2::new(-8.67035475, -2.41421356), Vec2::new(-8.49122514, -2.59334318), Vec2::new(-8.31056758, -2.41268562), Vec2::new(-7.99733151, -3.16890439), Vec2::new(-7.24111275, -3.48214046), Vec2::new(-7.4217703, -3.66279801), Vec2::new(-7.0450802, -4.03948811), Vec2::new(-7.0450802, -5.61736614), Vec2::new(-7.4217703, -5.99405624), Vec2::new(-7.24111275, -6.17471379), Vec2::new(-7.99733151, -6.48794986), Vec2::new(-8.31056758, -7.24416863), Vec2::new(-8.49122514, -7.06351107), Vec2::new(-8.64957097, -7.2218569), Vec2::new(-7.94113854, -7.2218569), Vec2::new(-7.76436185, -7.39863359), Vec2::new(-7.42802631, -7.39863359), Vec2::new(-6.67736662, -6.64797391)];
        assert!(!ring_is_simple(&raw), "fixture must be a non-simple self-crossing ring");
        let (outer, holes) = regularize_open_ring(&raw)
            .expect("a proper self-crossing open ring must regularize");
        assert!(ring_is_simple(&outer), "regularized outer loop is simple");
        assert_eq!(holes.len(), 6, "three petal holes + three lens holes are subtracted");
        for h in &holes {
            assert!(ring_is_simple(h), "each hole loop is simple");
            assert!(signed_area_ring(h) < 0.0, "holes are CW (negative area)");
        }
        assert!(signed_area_ring(&outer) > 0.0, "outer loop is CCW (positive area)");
        // The slab triangulation (canvas twin of SVG even-odd) covers exactly
        // outer minus holes, with no coverage/area drift.
        let tris = crate::geometry::triangulate_with_holes(&outer, &holes);
        let tri_total: f64 = tris
            .iter()
            .map(|t| (t[1] - t[0]).cross(t[2] - t[0]).abs() * 0.5)
            .sum();
        let want = signed_area_ring(&outer)
            + holes.iter().map(|h| signed_area_ring(h)).sum::<f64>();
        assert!(
            (tri_total - want).abs() < 1e-9,
            "triangulated {tri_total} vs net fill area {want}"
        );
        assert!(
            (want - 0.86073).abs() < 1e-4,
            "net fill area matches the raw even-odd ring: {want}"
        );
        // Deterministic: the same ring regularizes to bit-identical loops.
        let (outer2, holes2) = regularize_open_ring(&raw).unwrap();
        assert_eq!(outer, outer2, "outer loop deterministic");
        assert_eq!(holes, holes2, "holes deterministic");
        // Simple rings are left untouched (identity — unaffected cards stay
        // byte-identical): the regularizer returns None.
        let simple = vec![pt(0.0, 0.0), pt(1.0, 0.0), pt(1.0, 1.0), pt(0.0, 1.0)];
        assert!(regularize_open_ring(&simple).is_none());
    }

    /// Round-9 pic-3-12-12 solid colour fix: the clamp budget is 0.48·cap,
    /// so dense but separable shallow crossings (t_cover/cap ≈ 0.4715)
    /// weave instead of drawing continuous with paint-order colour bleed.
    #[test]
    fn break_at_dense_but_separable_crossing_weaves() {
        let d = 0.5;
        let lh = 0.04;
        let hu = d + lh;
        // 30°: sin = 0.5, cos = 0.866 ⇒ t_cover = (hu + d·cos)/sin.
        let th = 30.0f64.to_radians();
        let t_cover = (hu + d * th.cos().abs()) / th.sin();
        let vu = Visit { vtx: 0, pos: 0, dir: pt(1.0, 0.0), dprev: 1e6, dnext: 1e6 };
        // cap just above the budget (ratio = 0.4715 < 0.48): emits.
        let cap_ok = t_cover / 0.4715;
        let vo_ok = Visit {
            vtx: 1,
            pos: 0,
            dir: pt(th.cos(), th.sin()),
            dprev: cap_ok,
            dnext: cap_ok,
        };
        let (_, patch, _) =
            break_at(Vec2::ZERO, Vec2::ZERO, &vu, &vo_ok, d, lh)
                .expect("dense separable crossing must weave");
        let t_emit = (patch[1] - patch[0]).length() / 2.0;
        assert!(t_emit >= t_cover - 1e-9, "cover law kept at dense crossing");
        // cap just below the budget ratio (> 0.48): skips (continuous).
        let cap_bad = t_cover / 0.50;
        let vo_bad = Visit {
            vtx: 1,
            pos: 0,
            dir: pt(th.cos(), th.sin()),
            dprev: cap_bad,
            dnext: cap_bad,
        };
        assert!(
            break_at(Vec2::ZERO, Vec2::ZERO, &vu, &vo_bad, d, lh).is_none(),
            "cap beyond the budget skips the break"
        );
        // Pin the budget at 0.48 exactly: both conditions share the law.
        let cap_exact = (t_cover + 1e-9) / BREAK_CLAMP_BUDGET;
        let vo_exact = Visit {
            vtx: 1,
            pos: 0,
            dir: pt(th.cos(), th.sin()),
            dprev: cap_exact,
            dnext: cap_exact,
        };
        assert!(
            break_at(Vec2::ZERO, Vec2::ZERO, &vu, &vo_exact, d, lh).is_some(),
            "budget boundary admits the break"
        );
        assert!((BREAK_CLAMP_BUDGET - 0.48).abs() < 1e-12);
    }

    /// Round-9 star-cross stray-stub fix: an over-line segment is clipped to
    /// the over strand's actual side polyline reach through the crossing, so
    /// a corner mitre vertex caps it instead of a butt-capped stub protruding
    /// past the corner into the band/face interior.
    #[test]
    fn clipped_over_line_stops_at_side_polyline_corner() {
        let pc = pt(0.0, 0.0);
        let t_o = pt(1.0, 0.0);
        let n_o = pt(0.0, 1.0);
        let d = 0.3;
        // Side line on +n_o·d through the crossing (t=0), corner at t=0.6
        // on both sides; next segment turns away at angle 90°.
        let side = vec![pt(-2.0, d), pt(0.6, d), pt(0.6, 1.7)];
        let clipped =
            clipped_over_line_to_side(pc, t_o, n_o, &side, d, 1.0, 1.2)
                .expect("collinear side run found");
        // Positive end clips at the corner (0.6, d), not the stub 1.2.
        assert!((clipped.1 - pt(0.6, d)).length() < 1e-12, "positive end at corner");
        // Negative end extends to the side polyline's far vertex (-2.0, d)
        // capped by the requested half length 1.2 (not past -1.2).
        assert!((clipped.0 - pt(-1.2, d)).length() < 1e-12, "negative end capped at half_t");
        // Without a nearby corner the segment keeps its full half-length.
        let straight = vec![pt(-3.0, d), pt(3.0, d)];
        let full = clipped_over_line_to_side(pc, t_o, n_o, &straight, d, 1.0, 1.2)
            .expect("straight side run");
        assert!((full.0 - pt(-1.2, d)).length() < 1e-12);
        assert!((full.1 - pt(1.2, d)).length() < 1e-12);
        // Wrong side (no collinear run) returns None → caller keeps original.
        assert!(clipped_over_line_to_side(pt(0.0, 0.0), t_o, n_o, &side, d, -1.0, 1.2).is_none());
    }

    /// Round-9 khatam-girih / dodecagon junction fix: at a pure Bad 4-wall
    /// junction (no antiparallel pair — e.g. square + rhomb corner rays
    /// 0°/90°/202.5°/247.5°) the four incident band ends are clipped to
    /// angular wedges between neighbouring wall bisectors: every fill tapers
    /// to the common vertex, the side polylines end at the vertex, fills have
    /// no duplicate points, and no mutual trim patches are generated.
    #[test]
    fn bad_junction_wedges_meet_cleanly_without_trim_bleed() {
        let p0 = pt(0.0, 0.0);
        let angles = [0.0f64, 90.0, 202.5, 247.5];
        let walls: Vec<Wall> = angles
            .iter()
            .map(|&a| {
                let r = a.to_radians();
                Wall { a: p0, b: pt(r.cos(), r.sin()) }
            })
            .collect();
        let region = BBox::new(pt(-1.1, -1.1), pt(1.1, 1.1));
        let plan = plan_decoration_bands(&walls, 0.2, &region).expect("4-arm junction bands");
        let d = 0.1;
        let m = build_map_with(&walls, OddMode::Pair);
        let cv = m
            .pts
            .iter()
            .position(|p| (*p - p0).length() < 1e-9)
            .expect("junction vertex");
        assert_eq!(m.kind[cv], VKind::Bad, "non-antiparallel 4-wall vertex stays Bad");
        assert_eq!(m.deg(cv), 4);
        assert!(is_pure_bad_junction(&m, cv));
        // Four open strands (one per arm) with wedge-clipped junction ends.
        assert_eq!(plan.band_fills.len(), 4, "one band per arm");
        assert_eq!(plan.side_lines.len(), 8, "two side polylines per arm");
        assert!(plan.trim_patches.is_empty(), "no trim slabs at the clean junction");
        for chunk in plan.side_lines.chunks(2) {
            // Each bare arm's junction end side endpoint is the shared vertex
            // (the exit end is the far butt foot).
            for (idx, side) in [(0usize, &chunk[0].0), (1, &chunk[1].0)] {
                let at_v: Vec<usize> = side
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| (**p - p0).length() < 1e-9)
                    .map(|(i, _)| i)
                    .collect();
                assert_eq!(at_v.len(), 1, "side {idx} reaches the junction vertex once");
                let vi = at_v[0];
                assert!(
                    vi == 0 || vi == side.len() - 1,
                    "junction vertex is a side endpoint, not an interior point"
                );
                // Adjacent polyline point is the bisector intersection Q;
                // its radial reach from the vertex is d/sin(gap/2) ≥ d.
                let qi = if vi == 0 { 1 } else { side.len() - 2 };
                assert!(
                    side[qi].length() >= d - 1e-9,
                    "bisector foot lies at or beyond the band half-width"
                );
            }
        }
        for (outer, _) in &plan.band_fills {
            assert!(outer.iter().any(|p| (*p - p0).length() < 1e-9), "fill tapers to vertex");
            assert!(
                outer.windows(2).all(|w| (w[0] - w[1]).length() > 1e-12),
                "fill ring has no consecutive duplicate vertices"
            );
        }
        // The wedge parameters for the 0° ray: neighbouring gaps 90° (CCW)
        // and 112.5° (CW) ⇒ t = d·cot(gap/2).
        let own = m.adj[cv].iter().copied().find(|&w| {
            let u = unit(m.pts[w] - m.pts[cv]);
            (u - pt(1.0, 0.0)).length() < 1e-9
        }).expect("0° arm");
        let (t_ccw, t_cw) = junction_wedge_ts(&m, cv, own, d).expect("wedge ts");
        assert!((t_ccw - d / (45.0f64.to_radians()).tan()).abs() < 1e-9);
        assert!((t_cw - d / (56.25f64.to_radians()).tan()).abs() < 1e-9);
    }

    /// The pre-follow-up local `signed_area_ring` body, inlined verbatim
    /// for the bit-identity pin.
    fn legacy_signed_area_ring(ring: &[Vec2]) -> f64 {
        let mut a = 0.0;
        let n = ring.len();
        for i in 0..n {
            let q = ring[i];
            let r = ring[(i + 1) % n];
            a += q.x * r.y - r.x * q.y;
        }
        a * 0.5
    }

    /// `signed_area_ring` delegates to the canonical
    /// `crate::geometry::signed_area` bit-for-bit — including the n<3
    /// short rings, where the old loop body also summed to +0.0 (the
    /// single-vertex cross is zero; a two-vertex ring sums `c + (-c)`),
    /// matching the canonical guard's +0.0.
    #[test]
    fn signed_area_ring_is_the_canonical_signed_area() {
        let rings: Vec<Vec<Vec2>> = vec![
            vec![pt(0.0, 0.0), pt(1.0, 0.0), pt(0.0, 1.0)], // CCW triangle
            vec![pt(0.0, 0.0), pt(0.0, 1.0), pt(1.0, 0.0)], // CW triangle
            vec![
                pt(0.0, 0.0),
                pt(2.0, 0.0),
                pt(2.0, 1.0),
                pt(1.0, 1.0),
                pt(1.0, 2.0),
                pt(0.0, 2.0),
            ], // concave L
            vec![pt(3.0, -4.0), pt(5.5, -4.0), pt(5.5, -2.0), pt(3.0, -1.0)], // translated quad
            vec![pt(0.0, 0.0), pt(1.0, 0.0), pt(2.0, 0.0)],                   // collinear
            vec![],                                                           // empty
            vec![pt(1.0, 2.0)],                                               // one point
            vec![pt(0.0, 0.0), pt(1.0, 1.0)],                                 // two points
        ];
        for ring in rings {
            assert_eq!(
                signed_area_ring(&ring).to_bits(),
                legacy_signed_area_ring(&ring).to_bits(),
                "signed_area_ring != legacy body (len {})",
                ring.len()
            );
            assert_eq!(
                signed_area_ring(&ring).to_bits(),
                crate::geometry::signed_area(&ring).to_bits(),
                "signed_area_ring != canonical (len {})",
                ring.len()
            );
        }
    }
}