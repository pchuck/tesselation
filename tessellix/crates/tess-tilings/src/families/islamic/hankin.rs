//! Hankin's method inference engine — Kaplan dissertation §3.4, f64 port.
//!
//! Kaplan's restatement of Hankin's construction for star patterns:
//! from every substrate-edge midpoint ("contact") two rays depart into
//! the tile, symmetric about the inward normal, each making the contact
//! angle θK with the edge line. Every ray is grown until it meets
//! another ray; pairs are chosen greedily in order of total induced
//! segment length (|a−q| + |b−q|); same-contact rays never pair (their
//! crossing is shared); colinear head-on rays join into one straight
//! segment of cost |a−b|. The paired segments, arranged against the tile
//! boundary, partition the tile into the motif faces.
//!
//! The TWO-POINT variant (§3.4, Figure 3.5) splits each contact position
//! along the edge by ±δ/2, with the rays leaving the split points so
//! that same-contact rays cross (the "lean backward" rule: the ray from
//! p+(δ/2)t heads toward −t). Neighbour tiles compute the same split
//! points on the shared edge, so motifs line up for any global δ.
//!
//! ## Faithfulness of the f64 port
//!
//! Every configuration shipped through this engine was validated in a
//! 40-dps mpmath prototype (thresholds 1e-25) that also measured the
//! margins which make a 1e-9-tolerance f64 port exact-to-1e-12:
//!
//! * minimum accepted-candidate ray parameter 3.5e-2, minimum
//!   arrangement piece length 2.5e-1, minimum half-edge angular gap
//!   7.9e-1, minimum face area 6.3e-2, minimum canonical sort-key gap
//!   1.8e-1 — each ≥ 7 orders of magnitude above [`TOL`];
//! * the greedy outcome is *order-invariant*: the mpmath candidate tie
//!   groups (exact equal costs — the constructions are highly symmetric)
//!   may be permuted arbitrarily (reversed, 8 seeded random
//!   permutations) without changing the paired segment set, and distinct
//!   cost classes are separated by ≥ 1.3e-1 ≫ f64 rounding noise. So a
//!   deterministic f64 greedy (costs quantized to 1e-9 buckets, then
//!   candidate indices) provably reproduces the validated pairing.
//!
//! Ray starts, meeting points and split points are snapped (|v| < 1e-12
//! → 0) before canonicalization, identically to the prototype's
//! transcription step, so canonical face keys agree bit-for-bit modulo
//! ~1e-15 arithmetic noise.

use tess_core::geometry::{Polygon, Vec2};

use crate::lattice::Cell;

/// Geometric tolerance (see the module doc: validated margins ≥ 3.5e-2).
const TOL: f64 = 1e-9;

/// Cost-quantum for greedy ordering: mathematically equal costs (exact
/// ties in the mpmath prototype) fall into one bucket; distinct cost
/// classes are ≥ 1.3e-1 apart, so bucket boundaries never split them.
const COST_QUANTUM: f64 = 1e-9;

#[derive(Clone, Copy)]
struct Ray {
    /// Edge index; two rays of one contact never pair.
    contact: usize,
    start: Vec2,
    dir: Vec2,
}

/// Per-tile engine report (used by tests to pin engine invariants).
#[derive(Clone, Copy)]
pub struct TileReport {
    pub rays: usize,
    pub pairs: usize,
    pub complete: bool,
    pub faces: usize,
    pub area_sum: f64,
    pub tile_area: f64,
}

/// Whole-cell engine report.
pub struct HankinReport {
    pub complete: bool,
    pub per_tile: Vec<TileReport>,
}

fn unit(v: Vec2) -> Vec2 {
    let l = v.length();
    debug_assert!(l > TOL, "degenerate direction");
    v / l
}

fn shoelace(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut a = 0.0;
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        a += p.x * q.y - q.x * p.y;
    }
    a * 0.5
}

/// Snap arithmetic dust (|v| < 1e-12 → 0), same rule as the prototype's
/// transcription step.
fn snap(v: Vec2) -> Vec2 {
    Vec2::new(
        if v.x.abs() < 1e-12 { 0.0 } else { v.x },
        if v.y.abs() < 1e-12 { 0.0 } else { v.y },
    )
}

/// Canonical face: snapped, CCW, rotated to the lexicographically
/// smallest vertex first. Identical to the prototype's canonicalization;
/// the min-vertex selection uses a 1e-12 comparison tolerance so that
/// mirror-symmetric coordinates that differ only by float rounding
/// (≤ a few ulp between the mpmath and f64 engines) resolve to the same
/// rotation on both sides — distinct vertices are ≥ 1e-9 apart by the
/// arrangement merge, so the tolerance never merges real candidates.
fn canon_face(mut pts: Vec<Vec2>) -> Vec<Vec2> {
    for p in pts.iter_mut() {
        *p = snap(*p);
    }
    if shoelace(&pts) < 0.0 {
        pts.reverse();
    }
    let mut k = 0;
    for i in 1..pts.len() {
        let dx = pts[i].x - pts[k].x;
        let dy = pts[i].y - pts[k].y;
        if dx < -1e-12 || (dx.abs() <= 1e-12 && dy < -1e-12) {
            k = i;
        }
    }
    pts.rotate_left(k);
    pts
}

/// Tolerant scalar comparison: |a − b| ≤ 1e-12 counts as equal. Mirror
/// ties in the canonical keys therefore resolve identically in the
/// engine and in the emit pipeline (which uses the same rule), while
/// genuinely distinct coordinates are ≥ 1e-9 apart.
fn cmp_tol(a: f64, b: f64) -> std::cmp::Ordering {
    let d = a - b;
    if d.abs() <= 1e-12 {
        std::cmp::Ordering::Equal
    } else if d < 0.0 {
        std::cmp::Ordering::Less
    } else {
        std::cmp::Ordering::Greater
    }
}

fn face_cmp(a: &[Vec2], b: &[Vec2]) -> std::cmp::Ordering {
    a.len().cmp(&b.len()).then_with(|| {
        for (p, q) in a.iter().zip(b.iter()) {
            match cmp_tol(p.x, q.x) {
                std::cmp::Ordering::Equal => {}
                other => return other,
            }
            match cmp_tol(p.y, q.y) {
                std::cmp::Ordering::Equal => {}
                other => return other,
            }
        }
        std::cmp::Ordering::Equal
    })
}

/// 2n rays for an n-gon: per CCW edge, contact = midpoint, t = unit edge
/// direction, n = inward normal (left of t). Split points p ∓ (δ/2)t;
/// the ray from p−(δ/2)t leans toward +t, the ray from p+(δ/2)t toward
/// −t, so same-contact rays cross (dissertation Figure 3.5).
fn rays_for_tile(tile: &[Vec2], theta_e_deg: f64, delta: f64) -> Vec<Ray> {
    let rad = theta_e_deg.to_radians();
    let (st, ct) = rad.sin_cos();
    let mut out = Vec::with_capacity(2 * tile.len());
    for i in 0..tile.len() {
        let a = tile[i];
        let b = tile[(i + 1) % tile.len()];
        let t = unit(b - a);
        let n = Vec2::new(-t.y, t.x);
        let p = (a + b) / 2.0;
        let off = t * (delta / 2.0);
        out.push(Ray {
            contact: i,
            start: p - off,
            dir: Vec2::new(st * t.x + ct * n.x, st * t.y + ct * n.y),
        });
        out.push(Ray {
            contact: i,
            start: p + off,
            dir: Vec2::new(-st * t.x + ct * n.x, -st * t.y + ct * n.y),
        });
    }
    out
}

/// Forward intersection of two rays, q inside-or-on the tile.
fn ray_pair_intersection(r1: &Ray, r2: &Ray, tile: &[Vec2]) -> Option<(Vec2, f64, f64)> {
    let (a, d1) = (r1.start, r1.dir);
    let (b, d2) = (r2.start, r2.dir);
    let det = d1.cross(d2);
    if det.abs() < TOL {
        return None; // parallel: no single meeting point
    }
    let ab = b - a;
    let t1 = ab.cross(d2) / det;
    let t2 = ab.cross(d1) / det;
    if t1 < -TOL || t2 < -TOL {
        return None;
    }
    let q = a + d1 * t1;
    for i in 0..tile.len() {
        let pa = tile[i];
        let pb = tile[(i + 1) % tile.len()];
        if (pb - pa).cross(q - pa) < -TOL {
            return None; // outside the tile
        }
    }
    Some((q, t1, t2))
}

/// Greedy min-cost pairing (Kaplan §3.4). Returns the paired motif
/// segments, the pair count, and whether every ray was used.
fn infer_segments(
    tile: &[Vec2],
    theta_e_deg: f64,
    delta: f64,
) -> (Vec<(Vec2, Vec2)>, usize, bool) {
    let rays = rays_for_tile(tile, theta_e_deg, delta);
    let n = rays.len();

    struct Cand {
        cost: f64,
        i: usize,
        j: usize,
        q: Option<Vec2>,
    }
    let mut cands: Vec<Cand> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            if rays[i].contact == rays[j].contact {
                continue; // same contact: never paired (shared crossing)
            }
            let (a, d1) = (rays[i].start, rays[i].dir);
            let (b, d2) = (rays[j].start, rays[j].dir);
            // colinear head-on: one straight segment a->b, cost |a-b|
            if d1.cross(d2).abs() < TOL && d1.cross(b - a).abs() < TOL {
                if d1.dot(b - a) > TOL && d2.dot(a - b) > TOL {
                    cands.push(Cand { cost: (b - a).length(), i, j, q: None });
                }
                continue;
            }
            let Some((q, t1, t2)) = ray_pair_intersection(&rays[i], &rays[j], tile) else {
                continue;
            };
            if t1 < TOL || t2 < TOL {
                continue; // crossing at a ray start: zero-length edge
            }
            let cost = (q - a).length() + (q - b).length();
            cands.push(Cand { cost, i, j, q: Some(q) });
        }
    }
    // Deterministic greedy order: cost bucket (mathematical ties share a
    // bucket — order-invariance of the tie groups is proven in the
    // prototype), then candidate indices.
    cands.sort_by_key(|c| {
        (
            (c.cost / COST_QUANTUM).round() as i64,
            c.i,
            c.j,
        )
    });
    let mut used = vec![false; n];
    let mut pairs: Vec<(usize, usize, Option<Vec2>)> = Vec::new();
    for c in &cands {
        if used[c.i] || used[c.j] {
            continue;
        }
        used[c.i] = true;
        used[c.j] = true;
        pairs.push((c.i, c.j, c.q));
    }
    let mut segs = Vec::new();
    for (i, j, q) in &pairs {
        match q {
            None => segs.push((rays[*i].start, rays[*j].start)),
            Some(q) => {
                for r in [&rays[*i], &rays[*j]] {
                    if (*q - r.start).length() > TOL {
                        segs.push((r.start, *q));
                    }
                }
            }
        }
    }
    let complete = used.iter().all(|u| *u);
    (segs, pairs.len(), complete)
}

/// Intersection parameters (t on c1, u on c2) of two segments, including
/// endpoint touches; collinear overlaps give the overlap endpoints.
fn seg_params(c1: &(Vec2, Vec2), c2: &(Vec2, Vec2)) -> Vec<(f64, f64)> {
    let (a, b) = *c1;
    let (c, d) = *c2;
    let ab = b - a;
    let cd = d - c;
    let denom = ab.cross(cd);
    let ac = c - a;
    if denom.abs() < TOL {
        if ab.cross(ac).abs() > TOL {
            return Vec::new(); // parallel, not collinear
        }
        let l2 = ab.dot(ab);
        if l2 < TOL * TOL {
            return Vec::new();
        }
        let t1 = ac.dot(ab) / l2;
        let t2 = (d - a).dot(ab) / l2;
        let (lo, hi) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
        let lo = lo.max(0.0);
        let hi = hi.min(1.0);
        if lo > hi + TOL {
            return Vec::new();
        }
        let mut out = Vec::new();
        for t in [lo, hi] {
            if (-TOL..=1.0 + TOL).contains(&t) {
                let p = a + ab * t;
                let u = if cd.dot(cd) > TOL * TOL {
                    (p - c).dot(cd) / cd.dot(cd)
                } else {
                    0.0
                };
                out.push((t.clamp(0.0, 1.0), u.clamp(0.0, 1.0)));
            }
        }
        return out;
    }
    let t = ac.cross(cd) / denom;
    let u = ac.cross(ab) / denom;
    if (-TOL..=1.0 + TOL).contains(&t) && (-TOL..=1.0 + TOL).contains(&u) {
        vec![(t.clamp(0.0, 1.0), u.clamp(0.0, 1.0))]
    } else {
        Vec::new()
    }
}

/// Planar arrangement of the paired motif segments against the tile
/// boundary: curves are split at every crossing (two-point motifs
/// interlace and cross inside the tile), then the bounded faces are
/// walked from the half-edge structure.
fn arrangement_faces(tile: &[Vec2], segs: &[(Vec2, Vec2)]) -> Vec<Vec<Vec2>> {
    let mut curves: Vec<(Vec2, Vec2)> = Vec::with_capacity(segs.len() + tile.len());
    curves.extend(segs.iter().copied());
    for i in 0..tile.len() {
        curves.push((tile[i], tile[(i + 1) % tile.len()]));
    }
    let n = curves.len();
    let mut params: Vec<Vec<f64>> = vec![Vec::new(); n];
    for i in 0..n {
        for j in (i + 1)..n {
            for (t, u) in seg_params(&curves[i], &curves[j]) {
                params[i].push(t);
                params[j].push(u);
            }
        }
    }

    let mut pts_all: Vec<Vec2> = Vec::new();
    let mut pieces: Vec<(usize, usize)> = Vec::new();
    for (i, &(a, b)) in curves.iter().enumerate() {
        let mut ts: Vec<f64> = params[i]
            .iter()
            .copied()
            .filter(|t| *t > TOL && *t < 1.0 - TOL)
            .collect();
        ts.sort_by(f64::total_cmp);
        ts.dedup_by(|x, y| (*x - *y).abs() < TOL);
        let mut chain = vec![a];
        for t in &ts {
            chain.push(a + (b - a) * *t);
        }
        chain.push(b);
        for w in chain.windows(2) {
            let (p, q) = (w[0], w[1]);
            if (q - p).length() < TOL {
                continue;
            }
            let ai = add_pt(p, &mut pts_all);
            let bi = add_pt(q, &mut pts_all);
            pieces.push((ai, bi));
        }
    }
    let mut seen = std::collections::HashSet::new();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for (ai, bi) in pieces {
        if ai == bi {
            continue;
        }
        let key = (ai.min(bi), ai.max(bi));
        if seen.insert(key) {
            edges.push(key);
        }
    }
    // half-edge structure
    let mut hedges: Vec<(usize, usize)> = Vec::with_capacity(2 * edges.len());
    let mut out_h: Vec<Vec<(f64, usize)>> = vec![Vec::new(); pts_all.len()];
    for &(ai, bi) in &edges {
        let hid = hedges.len();
        hedges.push((ai, bi));
        hedges.push((bi, ai));
        let a = pts_all[ai];
        let b = pts_all[bi];
        out_h[ai].push((f64::atan2(b.y - a.y, b.x - a.x), hid));
        out_h[bi].push((f64::atan2(a.y - b.y, a.x - b.x), hid + 1));
    }
    for (v, lst) in out_h.iter_mut().enumerate() {
        lst.sort_by(|x, y| x.0.total_cmp(&y.0));
        for w in lst.windows(2) {
            if w[1].0 - w[0].0 < TOL {
                panic!("hankin: overlapping half-edges at {:?}", pts_all[v]);
            }
        }
    }
    // next half-edge: clockwise-most from the reverse direction (bounds
    // the faces to the left of their half-edges)
    let mut nxt = vec![0usize; hedges.len()];
    for (hid, &(from, to)) in hedges.iter().enumerate() {
        let rev_dir = f64::atan2(
            pts_all[from].y - pts_all[to].y,
            pts_all[from].x - pts_all[to].x,
        );
        let mut best: Option<(f64, usize)> = None;
        for &(ang, oid) in &out_h[to] {
            let mut d = rev_dir - ang;
            if d <= TOL {
                d += 2.0 * std::f64::consts::PI;
            }
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, oid));
            }
        }
        nxt[hid] = best.expect("vertex with no outgoing half-edge").1;
    }
    let mut vis = vec![false; hedges.len()];
    let mut faces = Vec::new();
    for h0 in 0..hedges.len() {
        if vis[h0] {
            continue;
        }
        let mut cycle = Vec::new();
        let mut h = h0;
        while !vis[h] {
            vis[h] = true;
            cycle.push(h);
            h = nxt[h];
        }
        let pts_f: Vec<Vec2> = cycle.iter().map(|&hh| pts_all[hedges[hh].0]).collect();
        if shoelace(&pts_f) > TOL {
            faces.push(pts_f);
        }
    }
    faces
}

fn add_pt(p: Vec2, pts_all: &mut Vec<Vec2>) -> usize {
    for (k, q) in pts_all.iter().enumerate() {
        if (q.x - p.x).abs() < TOL && (q.y - p.y).abs() < TOL {
            return k;
        }
    }
    pts_all.push(p);
    pts_all.len() - 1
}

/// Motif inference + arrangement for one substrate tile: canonical faces
/// (snapped, CCW, min-vertex first, sorted) plus the engine report.
fn tile_faces(tile: &[Vec2], theta_e_deg: f64, delta: f64) -> (Vec<Vec<Vec2>>, TileReport) {
    let (segs, pairs, complete) = infer_segments(tile, theta_e_deg, delta);
    let faces_raw = arrangement_faces(tile, &segs);
    let mut faces: Vec<Vec<Vec2>> = faces_raw
        .into_iter()
        .map(canon_face)
        .collect();
    faces.sort_by(|a, b| face_cmp(a, b));
    let area_sum: f64 = faces.iter().map(|f| shoelace(f).abs()).sum();
    let n_faces = faces.len();
    (
        faces,
        TileReport {
            rays: 2 * tile.len(),
            pairs,
            complete,
            faces: n_faces,
            area_sum,
            tile_area: shoelace(tile).abs(),
        },
    )
}

/// Shared tail of [`build_cells`] and [`build_cells_with_segments`]:
/// assign pattern seeds by congruence clustering (vertex count + area
/// within 1e-9, first-appearance order) and assert the exact partition
/// of every tile by its faces.
fn assemble_cells(
    all_faces: Vec<Vec<Vec<Vec2>>>,
    per_tile: Vec<TileReport>,
) -> (Vec<Cell>, HankinReport) {
    let mut seen: Vec<(usize, f64)> = Vec::new();
    let mut cells = Vec::new();
    for faces in &all_faces {
        for f in faces {
            let area = shoelace(f).abs();
            let seed = seen
                .iter()
                .position(|(l, ar)| *l == f.len() && (ar - area).abs() < 1e-9)
                .unwrap_or_else(|| {
                    seen.push((f.len(), area));
                    seen.len() - 1
                });
            cells.push(Cell {
                seed: seed as u32,
                poly: Polygon::from_slice(f),
            });
        }
    }
    let complete = per_tile.iter().all(|r| r.complete);
    for r in &per_tile {
        assert!(
            (r.area_sum - r.tile_area).abs() < 1e-9,
            "hankin: face partition inexact (Σ {} vs tile {})",
            r.area_sum,
            r.tile_area
        );
    }
    (
        cells,
        HankinReport {
            complete,
            per_tile,
        },
    )
}

/// Build the lattice cells of one fundamental domain: run the engine on
/// every substrate tile (in-cell positions), canonicalize and sort the
/// faces, and assign pattern seeds by congruence clustering (vertex
/// count + area within 1e-9, first-appearance order).
pub fn build_cells(
    tiles: &[&[Vec2]],
    theta_e_deg: f64,
    delta: f64,
) -> (Vec<Cell>, HankinReport) {
    // Delegation to the per-class field entry with one uniform angle:
    // `tile_faces` receives exactly the same scalar it always did (no
    // arithmetic reassociation), so every registered card's cells, seeds
    // and report bytes are unchanged (the suite-wide registry pins are
    // the drift proof).
    let field = vec![theta_e_deg; tiles.len()];
    build_cells_theta_field(tiles, &field, delta)
}

/// [`build_cells`] with a per-class engine contact angle — θ as a FIELD
/// (avenue B, alternating-hexagon experiments): tile class `c` runs
/// `tile_faces(tile, theta_e[c], delta)`. Pairing is per-tile, so mixed
/// angles need no pairing change; the arrangement, canonicalization,
/// congruence clustering and the exact-partition assertion are the same
/// shared pipeline. `theta_e.len()` must equal `tiles.len()`. With an
/// all-equal slice the output is byte-identical to [`build_cells`].
pub fn build_cells_theta_field(
    tiles: &[&[Vec2]],
    theta_e: &[f64],
    delta: f64,
) -> (Vec<Cell>, HankinReport) {
    assert_eq!(
        tiles.len(),
        theta_e.len(),
        "hankin: one field angle per substrate tile class"
    );
    let mut all_faces: Vec<Vec<Vec<Vec2>>> = Vec::with_capacity(tiles.len());
    let mut per_tile = Vec::with_capacity(tiles.len());
    for (tile, &t) in tiles.iter().zip(theta_e) {
        let (faces, rep) = tile_faces(tile, t, delta);
        all_faces.push(faces);
        per_tile.push(rep);
    }
    assemble_cells(all_faces, per_tile)
}

/// Ray-only presentation emission (SUBSTRATE-SUPPRESSION, user directive
/// 2026-12-02): the renderable cells are the faces of the **global motif
/// arrangement** — the paired ray segments of every lattice instance laid
/// over a supercell patch and arranged jointly, with the substrate tile
/// boundary curves dropped. Where two per-tile faces share a substrate
/// boundary piece they merge into the one polygon the rays bound: the
/// classic Hankin presentation, in which the ray-bounded regions ARE the
/// tile set (the khatam/weave precedent). The per-tile partition stays
/// the construction scaffold: the per-class greedy pairing and the
/// per-class face partition are computed and reported here exactly as in
/// [`build_cells_theta_field`]; only the emitted cell list differs.
///
/// Completeness is arithmetic, not visual: one representative face is
/// kept per lattice orbit (translated to the cell by the 1e-6-quantized
/// floor of the lattice-coordinate centroid, so translation noise between
/// orbit instances cannot flip the key), and the representatives' areas
/// must sum to |det lattice| to 1e-12 relative — a face that extends past
/// the patch core shrinks the sum, so the patch grows (k = 3..=6) until
/// the identity closes. Spurious cycles at the truncated patch rim sit
/// outside the core (all representative vertices must lie within ±(k−1)
/// lattice units), and an orbit present twice would push the sum above
/// |det| just as loudly. Every emitted face is a complete global face:
/// its vertices sit one full margin inside the patch, so every incident
/// segment is present in the arrangement.
///
/// `tiles` are the per-class template tiles at their in-cell positions
/// (per-class in-cell offsets baked in, as every hankin card does);
/// `theta_e` is the per-class field angle; `lattice` is the supercell
/// basis in cell space (cell space is world space at scale 1). Determinism:
/// pure function of the inputs over sorted structures and the shared,
/// order-stable engine pipeline.
pub fn build_cells_ray_faces(
    tiles: &[&[Vec2]],
    theta_e: &[f64],
    delta: f64,
    lattice: [Vec2; 2],
) -> (Vec<Cell>, HankinReport) {
    assert_eq!(
        tiles.len(),
        theta_e.len(),
        "hankin: one field angle per substrate tile class"
    );
    let [l1, l2] = lattice;
    let det = l1.cross(l2);
    assert!(det.abs() > 1e-12, "hankin: degenerate lattice basis");
    // Lattice coordinates: p = u.x·l1 + u.y·l2.
    let uof = |p: Vec2| Vec2::new(p.cross(l2) / det, l1.cross(p) / det);
    let invu = |u: Vec2| l1 * u.x + l2 * u.y;

    // The per-class engine reports are the unchanged per-tile pairing:
    // completeness and the per-class exact partition mean the same here
    // as in [`build_cells_theta_field`] (the scaffold is unchanged).
    let mut per_tile = Vec::with_capacity(tiles.len());
    for (tile, &t) in tiles.iter().zip(theta_e) {
        let (_faces, rep) = tile_faces(tile, t, delta);
        per_tile.push(rep);
    }

    // Patch radius k: the core window (all representative vertices in
    // lattice coords [-(k−1), k−1)²) sits one full margin inside the
    // ±k instance box, so every emitted face sees every incident segment.
    // Each face orbit has instances at every integer translate, so every
    // orbit contributes a representative once the face span (≪ 1 lattice
    // cell for these motifs) fits the margin; the area identity is the
    // witness and k grows 3..=6 only if a face ever spans more.
    for k in 3i64..=6 {
        // Patch segments: every class tile at every lattice translate in
        // the ±k supercell box, each run through the unchanged pairing.
        let mut segs: Vec<(Vec2, Vec2)> = Vec::new();
        for i in -k..=k {
            for j in -k..=k {
                let tr = invu(Vec2::new(i as f64, j as f64));
                for (tile, &t) in tiles.iter().zip(theta_e) {
                    let placed: Vec<Vec2> = tile.iter().map(|p| *p + tr).collect();
                    segs.extend(infer_segments(&placed, t, delta).0);
                }
            }
        }
        // Global arrangement of the motif segments alone — an empty tile
        // contributes no boundary curves, so the bounded faces are exactly
        // the polygons the rays produce (substrate pieces merged away).
        let faces = arrangement_faces(&[], &segs);
        // One representative per lattice orbit, keyed by the quantized
        // cell-translated vertex ring under the minimal cyclic rotation
        // (arrangement walks may start the same face at any vertex).
        let mut reps: std::collections::BTreeMap<(usize, Vec<(i64, i64)>), (Vec<Vec2>, f64)> =
            std::collections::BTreeMap::new();
        for f in faces {
            let lo = -(k - 1) as f64;
            if !f.iter().all(|p| {
                let u = uof(*p);
                u.x >= lo && u.x < -lo && u.y >= lo && u.y < -lo
            }) {
                continue;
            }
            let n = f.len() as f64;
            let cen = f.iter().fold(Vec2::ZERO, |s, p| s + *p) / n;
            let cu = uof(cen);
            // Quantized floor: rounding to a 1e-6 grid before the floor
            // absorbs ~1e-13 inter-instance translation noise, so every
            // orbit instance lands on the key of its centroid-floor
            // translate and duplicates collapse exactly.
            let i0 = ((cu.x * 1e6).round() as f64 / 1e6).floor();
            let j0 = ((cu.y * 1e6).round() as f64 / 1e6).floor();
            let shift = invu(Vec2::new(i0, j0));
            let mut q: Vec<(i64, i64)> = f
                .iter()
                .map(|p| {
                    let m = *p - shift;
                    ((m.x * 1e6).round() as i64, (m.y * 1e6).round() as i64)
                })
                .collect();
            let mut best = q.clone();
            for _ in 1..q.len() {
                q.rotate_left(1);
                if q < best {
                    best = q.clone();
                }
            }
            reps.entry((f.len(), best))
                .or_insert((f.clone(), shoelace(&f).abs()));
        }
        // Exact plane-tilness witness: every orbit contributes exactly one
        // face per fundamental domain, so the representative areas must sum
        // to |det lattice| (a missing rim orbit shrinks the sum, a doubled
        // orbit inflates it — both fail loudly here).
        let total: f64 = reps.values().map(|(_, a)| a).sum();
        if (total - det.abs()).abs() <= 1e-12 * det.abs() {
            let mut out: Vec<Vec<Vec2>> = reps.values().map(|(f, _)| f.clone()).collect();
            out.sort_by(|a, b| face_cmp(a, b));
            return assemble_cells(vec![out], per_tile);
        }
    }
    panic!("hankin: ray-face orbits never closed to |det| within k = 6");
}

/// Greedy pairing over a global ray list with NO tile-boundary filter:
/// candidate meetings are plain forward ray-ray intersections (plus the
/// colinear head-on branch), a ray pairs once, cost-quantized greedy
/// order exactly as [`infer_segments`]. Returns the paired segments, the
/// pair count and the per-ray used flags (global completeness is
/// `used.iter().all(|u| *u)`; callers that need it derive it here).
/// Private helper of [`build_cells_ray_lines`]; the registered per-tile
/// path ([`infer_segments`]) is untouched.
///
/// MEASURED boundary of the colinear head-on branch (octagon-grid probe,
/// M295+ job): the branch requires `d1·(b−a) > TOL` and `d2·(a−b) > TOL`,
/// so a colinear pair whose starts COINCIDE — two opposite rays of
/// distance 0 at a shared midpoint — is NOT a candidate, although a
/// facing colinear pair at distance ε > TOL is. Where such pairs are a
/// ray's only possible partner the ray strands and `complete` is false;
/// the eligibility table on [`build_cells_ray_lines`] records what that
/// costs per field angle. The behavior is the M295 entry's own — left
/// as-is, documented here.
fn greedy_pair_lines(rays: &[Ray]) -> (Vec<(Vec2, Vec2)>, usize, Vec<bool>) {
    let n = rays.len();
    struct Cand {
        cost: f64,
        i: usize,
        j: usize,
        q: Option<Vec2>,
    }
    let mut cands: Vec<Cand> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            if rays[i].contact == rays[j].contact {
                continue; // same midpoint: never paired (shared crossing)
            }
            let (a, d1) = (rays[i].start, rays[i].dir);
            let (b, d2) = (rays[j].start, rays[j].dir);
            // colinear head-on: one straight segment a->b, cost |a-b|
            if d1.cross(d2).abs() < TOL && d1.cross(b - a).abs() < TOL {
                if d1.dot(b - a) > TOL && d2.dot(a - b) > TOL {
                    cands.push(Cand {
                        cost: (b - a).length(),
                        i,
                        j,
                        q: None,
                    });
                }
                continue;
            }
            let det = d1.cross(d2);
            if det.abs() < TOL {
                continue; // parallel: no meeting
            }
            let ab = b - a;
            let t1 = ab.cross(d2) / det;
            let t2 = ab.cross(d1) / det;
            if t1 < -TOL || t2 < -TOL {
                continue;
            }
            if t1 < TOL || t2 < TOL {
                continue; // crossing at a ray start: zero-length edge
            }
            let q = a + d1 * t1;
            let cost = (q - a).length() + (q - b).length();
            cands.push(Cand {
                cost,
                i,
                j,
                q: Some(q),
            });
        }
    }
    // Deterministic greedy order: cost bucket, then candidate indices
    // (the same rule as `infer_segments`; measured cost classes at the
    // registered angles are separated far beyond the quantum, and the
    // exact tie groups permute invarantly — kit gate).
    cands.sort_by_key(|c| ((c.cost / COST_QUANTUM).round() as i64, c.i, c.j));
    let mut used = vec![false; n];
    let mut pairs: Vec<(usize, usize, Option<Vec2>)> = Vec::new();
    for c in &cands {
        if used[c.i] || used[c.j] {
            continue;
        }
        used[c.i] = true;
        used[c.j] = true;
        pairs.push((c.i, c.j, c.q));
    }
    let npairs = pairs.len();
    let mut segs = Vec::with_capacity(2 * pairs.len());
    for (i, j, q) in pairs {
        let a = rays[i].start;
        let b = rays[j].start;
        match q {
            None => segs.push((a, b)),
            Some(q) => {
                for p in [a, b] {
                    if (q - p).length() > TOL {
                        segs.push((p, q));
                    }
                }
            }
        }
    }
    (segs, npairs, used)
}

/// Extended-ray (cross-boundary) presentation entry: rays are fired from
/// every edge midpoint of every lattice instance as **complete straight
/// lines** — each midpoint carries the two classic Hankin inward rays
/// (per [`rays_for_tile`], with the same `delta` offset) plus their
/// colinear OUTWARD continuations (same start, negated direction) — and
/// a ray runs until it meets another ray, anywhere on the plane, under
/// the same greedy min-cost pairing as [`infer_segments`] but with no
/// tile-boundary filter. The renderable cells are the faces of the
/// global segment arrangement over an empty tile (substrate boundaries
/// dropped), merged to one representative per lattice orbit.
///
/// This realizes the user's rule ("extend the rays inside the octagon
/// until they meet other rays, and outside the octagon until it meets a
/// ray from an adjacent octagon") with NO edge-class special-casing:
/// * A shared axis-parallel edge's midpoint belongs to two instances.
///   Because the neighbor's CCW traversal reverses the edge direction
///   (t' = −t exactly, sign-flipped f64 products) the neighbor's inward
///   ray is the colinear negation of our outward continuation,
///   bit-identical up to the ~1e-16 midpoint noise: the two rays merge
///   into ONE slot ray (start within TOL, direction within TOL), so the
///   strap is continuous with no kink and no special case.
/// * A diagonal edge faces a gap cell that fires no rays; the outward
///   continuation crosses the gap and stops at its first meeting with
///   another instance's continuation (measured: X-crossings inside the
///   gap squares; at θ = 45° the continuations inscribe an axis-aligned
///   square of side 1/√2 in each gap square).
/// Rays at the same midpoint never pair with each other (contact id is
/// the merged midpoint slot, shared by both owners of a shared edge —
/// the full-line coincidence above). MEASURED follow-up (the
/// octagon-checkerboard job): that coincidence is only present when the
/// two owners fire the SAME field angle. At a midpoint shared by tiles of
/// DIFFERENT classes (θa ≠ θb) the two inward rays are not colinear —
/// eight directed arms through one point, no continuous strap; the face
/// corners at the point pair up across it (the two colinear arms of each
/// owner's line). Because the merge emits one canonical representative
/// per orbit, the fundamental midpoint is NOT a vertex of any EMITTED
/// face; the arm structure is pinned in the `hankin_oct_field_cb` kit by
/// the analytic eight-arm gap multiset and by the emitted faces'
/// interior-angle census (θb − θa, 2·θa and 180° − 2·θb all occur).
///
/// MEASURED eligibility of uniform field angles on the octagon grid (the
/// checkerboard job's probes; θe = ray angle from the edge, δ = 0):
///
/// | θe              | outcome |
/// |-----------------|---------|
/// | 30, 45, 50, 60, 70, 80 | closes with a COMPLETE pairing (six orbit faces per cell) |
/// | 10, 20          | the global pairing NEVER reaches completeness; 16 rays strand in the k = 3 patch (14 at k = 4..6) and the closing witness PANICS — reported, never bypassed |
///
/// Checkerboard (two-class) angle pairs on the parity cell `⟨(2L,0),(L,
/// L)⟩` (measured on this entry, δ = 0): the requested `(50, 70)` closes
/// with a complete pairing (28 orbit faces, Σ = |det of the parity cell|
/// = 2·|det of the octagon grid|); `(70, 80)` and `(30, 70)` do NOT close
/// (the pairing is incomplete at every closing patch, `assert!` refuses).
/// A SAME-angle pair such as `(50, 50)` — geometrically a doubled copy of
/// a closing uniform tiling — ALSO refuses here: with both classes at one
/// angle the shared-midpoint firings are the exact-parallel distance-0
/// colinear configuration, whose unique pairing is never a candidate, so
/// rays strand through k = 6 exactly as at the shallow uniform angles
/// (measured; growing the patch does not rescue it). This degeneracy is
/// why the checkerboard needs DISTINCT class angles to close. The entry
/// is left exactly as landed at M295; every refusal is documented, never
/// bypassed.
///
/// Completeness is arithmetic, not visual, exactly as in
/// [`build_cells_ray_faces`]: one representative face per lattice orbit
/// keyed by the minimal cyclic anchor of the face's vertex ring in
/// 1e-6-quantized lattice coordinates (anchored on each vertex in turn,
/// so translation noise between orbit instances cannot flip the key —
/// the centroid would sit exactly on a lattice line for the centered
/// orbits here), representatives' areas summing to |det lattice| to
/// 1e-12 relative; the patch grows k = 3..=6 until the identity closes,
/// and an angle whose orbits never close PANICS loudly (reported, never
/// bypassed). Global pairing must also be complete at the closing k.
///
/// `tiles` are the per-class template tiles at their in-cell positions;
/// `theta_e` the per-class field angle; `lattice` the supercell basis in
/// cell space. Determinism: pure function of the inputs over sorted
/// structures and the shared, order-stable engine pipeline.
pub fn build_cells_ray_lines(
    tiles: &[&[Vec2]],
    theta_e: &[f64],
    delta: f64,
    lattice: [Vec2; 2],
) -> (Vec<Cell>, HankinReport) {
    build_cells_ray_lines_with_budget(tiles, theta_e, delta, lattice, 6)
}

/// [`build_cells_ray_lines`] with the closing-patch budget exposed: the
/// k-scan runs `3..=kmax` instead of the default `3..=6`. Added by the
/// engine-rescue job (2026-12-04) so shallow-ray fields — whose first
/// meetings stretch over larger patches — can be probed and closed
/// beyond the default budget WITHOUT touching the default path: the
/// registered entries call [`build_cells_ray_lines`] and keep the exact
/// `3..=6` behavior (same closes, same refusal panic wording). Only the
/// final refusal message interpolates `kmax`. Determinism is unchanged:
/// the pipeline is the same loop, and a field that closes inside the
/// default budget closes identically under either entry.
pub fn build_cells_ray_lines_with_budget(
    tiles: &[&[Vec2]],
    theta_e: &[f64],
    delta: f64,
    lattice: [Vec2; 2],
    kmax: i64,
) -> (Vec<Cell>, HankinReport) {
    build_cells_ray_lines_impl(tiles, theta_e, delta, lattice, kmax, false)
}

/// [`build_cells_ray_lines_with_budget`] with the closing gate measured
/// on the **interior** of the closing patch instead of the whole finite
/// box (engine-rescue job, 2026-12-04). Measured behavior on the
/// uniform octagon-grid θ-field (this job's k-scan, k = 3..=8): the
/// orbit census closes EXACTLY (Σ = |det| to ~1e-14 absolute, same six
/// orbit faces at every patch) at shallow angles θe = 10/20/22.5, and
/// the pairing's max used meeting cost is patch-independent — the
/// interior pairing IS the periodic infinite construction. What never
/// reaches global completeness there is a CONSTANT rim layer of 16 rays
/// on the box boundary (measured ring = outermost two layers for every
/// k, every one of them holding ~1000 in-box candidates — victims of
/// greedy steal-chains at the sampling boundary, not of geometry: the
/// infinite construction pairs every ray). Under the default gate those
/// fields refuse although their censuses close.
///
/// The gate here is: at a patch whose orbit census passes the exact
/// Σ = |det| witness, EVERY ray whose midpoint slot starts strictly
/// inside the inner ±(k−1) box — the box the emitted face
/// representatives live in — must be paired. Rim-layer rays (outside
/// it) may strand: their meetings sample beyond the fired box, and by
/// the witness identity no emitted face depends on them. If an INNER
/// ray strands the refusal still panics loudly ("interior pairing
/// incomplete"), never bypassed. For fields whose interior pairing is
/// complete this gate is implied by global completeness, so every input
/// that closes under the default entry closes identically here (same
/// first k, same segments, same cells) — verified on all landed cards
/// at the fingerprint level.
pub fn build_cells_ray_lines_interior(
    tiles: &[&[Vec2]],
    theta_e: &[f64],
    delta: f64,
    lattice: [Vec2; 2],
    kmax: i64,
) -> (Vec<Cell>, HankinReport) {
    build_cells_ray_lines_impl(tiles, theta_e, delta, lattice, kmax, true)
}

fn build_cells_ray_lines_impl(
    tiles: &[&[Vec2]],
    theta_e: &[f64],
    delta: f64,
    lattice: [Vec2; 2],
    kmax: i64,
    rim_tolerant: bool,
) -> (Vec<Cell>, HankinReport) {
    assert!(kmax >= 3, "hankin: closing patch must start at k = 3");
    assert_eq!(
        tiles.len(),
        theta_e.len(),
        "hankin: one field angle per substrate tile class"
    );
    let [l1, l2] = lattice;
    let det = l1.cross(l2);
    assert!(det.abs() > 1e-12, "hankin: degenerate lattice basis");
    let uof = |p: Vec2| Vec2::new(p.cross(l2) / det, l1.cross(p) / det);
    let invu = |u: Vec2| l1 * u.x + l2 * u.y;

    // The per-class engine reports are the unchanged per-tile pairing
    // (the construction scaffold, exactly as in build_cells_ray_faces).
    let mut per_tile = Vec::with_capacity(tiles.len());
    for (tile, &t) in tiles.iter().zip(theta_e) {
        let (_faces, rep) = tile_faces(tile, t, delta);
        per_tile.push(rep);
    }

    for k in 3i64..=kmax {
        // 1. Fire the rays: for every class tile at every lattice
        //    translate in the ±k box, the 2·n inward rays of
        //    `rays_for_tile` plus each one's outward continuation.
        //    Midpoint slots merge starts within TOL (both owners of a
        //    shared edge agree on the slot), and rays repeat no more
        //    than once per (slot, direction).
        let mut slots: Vec<Vec2> = Vec::new();
        let mut rays: Vec<Ray> = Vec::new();
        for i in -k..=k {
            for j in -k..=k {
                let tr = invu(Vec2::new(i as f64, j as f64));
                for (tile, &t) in tiles.iter().zip(theta_e) {
                    let placed: Vec<Vec2> = tile.iter().map(|p| *p + tr).collect();
                    for r in rays_for_tile(&placed, t, delta) {
                        for dir in [r.dir, -r.dir] {
                            let mut slot = None;
                            for (si, s) in slots.iter().enumerate() {
                                if (s.x - r.start.x).abs() < TOL
                                    && (s.y - r.start.y).abs() < TOL
                                {
                                    slot = Some(si);
                                    break;
                                }
                            }
                            let slot = match slot {
                                Some(s) => s,
                                None => {
                                    slots.push(r.start);
                                    slots.len() - 1
                                }
                            };
                            let dup = rays.iter().any(|q| {
                                q.contact == slot
                                    && (q.dir.x - dir.x).abs() < TOL
                                    && (q.dir.y - dir.y).abs() < TOL
                            });
                            if !dup {
                                rays.push(Ray {
                                    contact: slot,
                                    start: r.start,
                                    dir,
                                });
                            }
                        }
                    }
                }
            }
        }
        // 2. Global greedy pairing (no tile clipping): every ray runs
        //    until it meets a ray — inside its own tile, across a shared
        //    edge, or inside a gap cell.
        let (segs, _pairs, used) = greedy_pair_lines(&rays);
        let complete = used.iter().all(|u| *u);
        // 3. Global arrangement of the segments alone (empty tile: no
        //    boundary curves), then one representative per lattice orbit.
        let faces = arrangement_faces(&[], &segs);
        let mut reps: std::collections::BTreeMap<(usize, Vec<(i64, i64)>), (Vec<Vec2>, f64)> =
            std::collections::BTreeMap::new();
        for f in faces {
            let lo = -(k - 1) as f64;
            if !f.iter().all(|p| {
                let u = uof(*p);
                u.x >= lo && u.x < -lo && u.y >= lo && u.y < -lo
            }) {
                continue;
            }
            // Intrinsic anchor key: the minimal ring of 1e-6-quantized
            // lattice coordinates taken relative to each vertex in turn.
            // Anchoring on a vertex (not the centroid) keeps the key
            // noise-stable for orbits whose centroid sits exactly on a
            // lattice line (the centered rosette faces here).
            let n = f.len();
            let mut best: Option<Vec<(i64, i64)>> = None;
            for a in 0..n {
                let pa = uof(f[a]);
                let seq: Vec<(i64, i64)> = (0..n)
                    .map(|j| {
                        let q = uof(f[(a + j) % n]) - pa;
                        ((q.x * 1e6).round() as i64, (q.y * 1e6).round() as i64)
                    })
                    .collect();
                if best.as_ref().is_none_or(|b| seq < *b) {
                    best = Some(seq);
                }
            }
            reps.entry((n, best.unwrap()))
                .or_insert((f.clone(), shoelace(&f).abs()));
        }
        // 4. Exact plane-tilness witness + pairing completeness (global
        //    under the default gate; inner-box under `rim_tolerant`, see
        //    [`build_cells_ray_lines_interior`] for the measured rim
        //    anatomy that motivates it).
        let total: f64 = reps.values().map(|(_, a)| a).sum();
        if (total - det.abs()).abs() <= 1e-12 * det.abs() {
            if rim_tolerant {
                let lim = (k - 1) as f64;
                let inner_stranded = rays
                    .iter()
                    .enumerate()
                    .filter(|(ri, r)| {
                        !used[*ri] && {
                            let u = uof(slots[r.contact]);
                            u.x.abs() < lim && u.y.abs() < lim
                        }
                    })
                    .count();
                assert!(
                    inner_stranded == 0,
                    "hankin: extended-ray interior pairing incomplete at closing \
                     patch k = {k} ({inner_stranded} inner rays stranded)"
                );
            } else {
                assert!(
                    complete,
                    "hankin: extended-ray pairing incomplete at closing patch k = {k}"
                );
            }
            let mut out: Vec<Vec<Vec2>> = reps.values().map(|(f, _)| f.clone()).collect();
            out.sort_by(|a, b| face_cmp(a, b));
            return assemble_cells(vec![out], per_tile);
        }
    }
    panic!("hankin: ray-line orbits never closed to |det| within k = {kmax}");
}

/// Faces of one tile under designer-supplied motif segments: the same
/// arrangement, snapping and canonicalization as [`tile_faces`], minus
/// the ray inference.
fn tile_faces_with_segments(
    tile: &[Vec2],
    segs: &[(Vec2, Vec2)],
) -> (Vec<Vec<Vec2>>, TileReport) {
    let faces_raw = arrangement_faces(tile, segs);
    let mut faces: Vec<Vec<Vec2>> = faces_raw
        .into_iter()
        .map(canon_face)
        .collect();
    faces.sort_by(|a, b| face_cmp(a, b));
    let area_sum: f64 = faces.iter().map(|f| shoelace(f).abs()).sum();
    let n_faces = faces.len();
    (
        faces,
        TileReport {
            rays: segs.len(),
            pairs: 0,
            complete: true,
            faces: n_faces,
            area_sum,
            tile_area: shoelace(tile).abs(),
        },
    )
}

/// [`build_cells`] with the motif segments supplied per tile instead of
/// inferred from `(theta_e_deg, delta)` — the entry point for the design
/// elements of [`super::hankin_motifs`] (Kaplan diss. §3.5). Arrangement,
/// canonicalization, clustering and the exact-partition assertion are the
/// shared, unchanged engine pipeline. In the report `rays` counts the
/// supplied segments, `pairs` is 0 and `complete` is trivially true.
///
/// A tile with an empty segment list contributes one face: the tile
/// itself (substrate tiles carrying no motif).
pub fn build_cells_with_segments(
    tiles: &[&[Vec2]],
    segs_per_tile: &[Vec<(Vec2, Vec2)>],
) -> (Vec<Cell>, HankinReport) {
    assert_eq!(
        tiles.len(),
        segs_per_tile.len(),
        "hankin: one segment list per substrate tile"
    );
    let mut all_faces: Vec<Vec<Vec<Vec2>>> = Vec::with_capacity(tiles.len());
    let mut per_tile = Vec::with_capacity(tiles.len());
    for (tile, segs) in tiles.iter().zip(segs_per_tile) {
        let (faces, rep) = tile_faces_with_segments(tile, segs);
        all_faces.push(faces);
        per_tile.push(rep);
    }
    assemble_cells(all_faces, per_tile)
}

/// Two rays per CCW edge, fired along the **outward** normal (the
/// negation of [`rays_for_tile`]'s inward normal), with the same
/// two-point split and lean-backward rule: the ray from `p − (δ/2)t`
/// heads toward `+t`, the ray from `p + (δ/2)t` toward `−t`, each making
/// angle `theta_e_deg` with the outward normal. At `δ = 0` both rays
/// share the edge midpoint and diverge; at `δ > 0` they cross in the
/// gap (the two-point "cross" mode). `contact` is the local edge index;
/// callers remap it to a per-instance unique id before pairing.
fn rays_for_tile_outward(tile: &[Vec2], theta_e_deg: f64, delta: f64) -> Vec<Ray> {
    let rad = theta_e_deg.to_radians();
    let (st, ct) = rad.sin_cos();
    let mut out = Vec::with_capacity(2 * tile.len());
    for i in 0..tile.len() {
        let a = tile[i];
        let b = tile[(i + 1) % tile.len()];
        let t = unit(b - a);
        let n_out = Vec2::new(t.y, -t.x); // right of CCW edge = outward
        let p = (a + b) / 2.0;
        let off = t * (delta / 2.0);
        out.push(Ray {
            contact: i,
            start: p - off,
            dir: Vec2::new(st * t.x + ct * n_out.x, st * t.y + ct * n_out.y),
        });
        out.push(Ray {
            contact: i,
            start: p + off,
            dir: Vec2::new(-st * t.x + ct * n_out.x, -st * t.y + ct * n_out.y),
        });
    }
    out
}

/// Strict interior test for a **convex** CCW polygon (all edge crosses
/// `> 1e-9`), as in the Python prototype's re-entry filter.
fn point_strictly_inside_convex(q: Vec2, poly: &[Vec2]) -> bool {
    (0..poly.len()).all(|i| {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        (b - a).cross(q - a) > 1e-9
    })
}

/// Whether `q` lies on any polygon edge (within 1e-9·|edge| + 1e-12,
/// parameter in `[−1e-9, 1 + 1e-9]`), as in the prototype.
fn point_on_boundary(q: Vec2, poly: &[Vec2]) -> bool {
    (0..poly.len()).any(|i| {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let ab = b - a;
        (ab.cross(q - a).abs() <= 1e-9 * ab.length() + 1e-12)
            && {
                let t = (q - a).dot(ab) / ab.dot(ab);
                (-1e-9..=1.0 + 1e-9).contains(&t)
            }
    })
}

/// Gap-grid re-entry filter: segment `a → q` (start `a` itself excluded)
/// must not enter the interior of any base tile, nor end on any tile
/// boundary. Crossing a tile edge at parameter `t ∈ (1e-7, 1 − 1e-7)`
/// — including through a vertex — counts as entry. Tiles are
/// `(polygon, (min_x, min_y, max_x, max_y))` pairs; the AABB prefilter
/// is exact (1e-9 padding). Port of `hankin_gap.segment_enters_tile`,
/// with one correction: when `q_is_ray_start` (colinear head-on pairs,
/// whose meeting point is the other ray's start), the endpoint
/// boundary test is skipped — a ray start lies on its own tile's
/// boundary by construction, so testing it would reject every
/// head-on pair (the octagon θe = 45° case, where axis-parallel
/// head-on pairs are the cheapest candidates). The strict-interior
/// test is kept in both cases.
fn segment_enters_tile(
    a: Vec2,
    q: Vec2,
    tiles_with_bbox: &[(Vec<Vec2>, (f64, f64, f64, f64))],
    q_is_ray_start: bool,
) -> bool {
    const EPS: f64 = 1e-7;
    let lo_x = a.x.min(q.x) - 1e-9;
    let lo_y = a.y.min(q.y) - 1e-9;
    let hi_x = a.x.max(q.x) + 1e-9;
    let hi_y = a.y.max(q.y) + 1e-9;
    for (poly, bb) in tiles_with_bbox {
        if bb.2 < lo_x || bb.0 > hi_x || bb.3 < lo_y || bb.1 > hi_y {
            continue;
        }
        if point_strictly_inside_convex(q, poly)
            || (!q_is_ray_start && point_on_boundary(q, poly))
        {
            return true;
        }
        for i in 0..poly.len() {
            let edge = (poly[i], poly[(i + 1) % poly.len()]);
            for (t, _u) in seg_params(&(a, q), &edge) {
                if EPS < t && t < 1.0 - EPS {
                    return true;
                }
            }
        }
    }
    false
}

/// Global greedy pairing of outward rays under the Kaplan cost law
/// (`|a−q| + |b−q|`, colinear head-on cost `|a−b|`, same-contact never
/// pairs, cost-quantized order), **plus** the gap-specific re-entry
/// filter: a candidate is accepted only if neither leg enters a base
/// tile (see [`segment_enters_tile`]); rejected candidates leave both
/// rays available for later candidates. Returns the paired segments,
/// the accepted pair count, the re-entry rejection count, and the
/// per-ray used flags. Port of `hankin_gap.greedy_pair_outward` (the
/// non-colinear cost is `t1 + t2` — directions are unit, so it equals
/// `|a−q| + |b−q|`; the acceptance test rejects `t ≤ TOL`, as in the
/// prototype).
fn greedy_pair_outward(
    rays: &[Ray],
    tiles_with_bbox: &[(Vec<Vec2>, (f64, f64, f64, f64))],
) -> (Vec<(Vec2, Vec2)>, usize, usize, Vec<bool>) {
    let n = rays.len();
    struct Cand {
        cost: f64,
        i: usize,
        j: usize,
        q: Option<Vec2>,
    }
    let mut cands: Vec<Cand> = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            if rays[i].contact == rays[j].contact {
                continue; // same edge of the same instance
            }
            let (a, d1) = (rays[i].start, rays[i].dir);
            let (b, d2) = (rays[j].start, rays[j].dir);
            if d1.cross(d2).abs() < TOL {
                // colinear head-on only
                if d1.cross(b - a).abs() < TOL && d1.dot(b - a) > TOL && d2.dot(a - b) > TOL {
                    cands.push(Cand {
                        cost: (b - a).length(),
                        i,
                        j,
                        q: None,
                    });
                }
                continue;
            }
            let det = d1.cross(d2);
            if det.abs() < TOL {
                continue; // parallel: no meeting
            }
            let ab = b - a;
            let t1 = ab.cross(d2) / det;
            let t2 = ab.cross(d1) / det;
            if t1 <= TOL || t2 <= TOL {
                continue; // crossing at (or before) a ray start
            }
            cands.push(Cand {
                cost: t1 + t2,
                i,
                j,
                q: Some(a + d1 * t1),
            });
        }
    }
    cands.sort_by_key(|c| ((c.cost / COST_QUANTUM).round() as i64, c.i, c.j));
    let mut used = vec![false; n];
    let mut segs = Vec::new();
    let mut pairs = 0usize;
    let mut rejected_reentry = 0usize;
    for c in &cands {
        if used[c.i] || used[c.j] {
            continue;
        }
        match c.q {
            None => {
                // Colinear head-on: the endpoint is the other ray's
                // start (on its tile boundary by construction) — the
                // filter tests only open-segment entry.
                if segment_enters_tile(rays[c.i].start, rays[c.j].start, tiles_with_bbox, true)
                    || segment_enters_tile(rays[c.j].start, rays[c.i].start, tiles_with_bbox, true)
                {
                    rejected_reentry += 1;
                    continue;
                }
                segs.push((rays[c.i].start, rays[c.j].start));
            }
            Some(q) => {
                if segment_enters_tile(rays[c.i].start, q, tiles_with_bbox, false)
                    || segment_enters_tile(rays[c.j].start, q, tiles_with_bbox, false)
                {
                    rejected_reentry += 1;
                    continue;
                }
                for r in [&rays[c.i], &rays[c.j]] {
                    if (q - r.start).length() > TOL {
                        segs.push((r.start, q));
                    }
                }
            }
        }
        used[c.i] = true;
        used[c.j] = true;
        pairs += 1;
    }
    (segs, pairs, rejected_reentry, used)
}

/// Planar arrangement of an explicit curve list (paired segments **plus**
/// every base-tile boundary edge), bounded CCW faces only. The
/// half-edge walk, splitting, duplicate-direction panic and `TOL`
/// discipline are identical to [`arrangement_faces`] — the body is
/// duplicated rather than refactored so the shipped single-tile
/// arrangement stays byte-for-byte untouched.
fn arrangement_faces_curves(curves_in: &[(Vec2, Vec2)]) -> Vec<Vec<Vec2>> {
    let curves: Vec<(Vec2, Vec2)> = curves_in.to_vec();
    let n = curves.len();
    let mut params: Vec<Vec<f64>> = vec![Vec::new(); n];
    for i in 0..n {
        for j in (i + 1)..n {
            for (t, u) in seg_params(&curves[i], &curves[j]) {
                params[i].push(t);
                params[j].push(u);
            }
        }
    }

    let mut pts_all: Vec<Vec2> = Vec::new();
    let mut pieces: Vec<(usize, usize)> = Vec::new();
    for (i, &(a, b)) in curves.iter().enumerate() {
        let mut ts: Vec<f64> = params[i]
            .iter()
            .copied()
            .filter(|t| *t > TOL && *t < 1.0 - TOL)
            .collect();
        ts.sort_by(f64::total_cmp);
        ts.dedup_by(|x, y| (*x - *y).abs() < TOL);
        let mut chain = vec![a];
        for t in &ts {
            chain.push(a + (b - a) * *t);
        }
        chain.push(b);
        for w in chain.windows(2) {
            let (p, q) = (w[0], w[1]);
            if (q - p).length() < TOL {
                continue;
            }
            let ai = add_pt(p, &mut pts_all);
            let bi = add_pt(q, &mut pts_all);
            pieces.push((ai, bi));
        }
    }
    let mut seen = std::collections::HashSet::new();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for (ai, bi) in pieces {
        if ai == bi {
            continue;
        }
        let key = (ai.min(bi), ai.max(bi));
        if seen.insert(key) {
            edges.push(key);
        }
    }
    // half-edge structure
    let mut hedges: Vec<(usize, usize)> = Vec::with_capacity(2 * edges.len());
    let mut out_h: Vec<Vec<(f64, usize)>> = vec![Vec::new(); pts_all.len()];
    for &(ai, bi) in &edges {
        let hid = hedges.len();
        hedges.push((ai, bi));
        hedges.push((bi, ai));
        let a = pts_all[ai];
        let b = pts_all[bi];
        out_h[ai].push((f64::atan2(b.y - a.y, b.x - a.x), hid));
        out_h[bi].push((f64::atan2(a.y - b.y, a.x - b.x), hid + 1));
    }
    for (v, lst) in out_h.iter_mut().enumerate() {
        lst.sort_by(|x, y| x.0.total_cmp(&y.0));
        for w in lst.windows(2) {
            if w[1].0 - w[0].0 < TOL {
                panic!("hankin: overlapping half-edges at {:?}", pts_all[v]);
            }
        }
    }
    // next half-edge: clockwise-most from the reverse direction (bounds
    // the faces to the left of their half-edges)
    let mut nxt = vec![0usize; hedges.len()];
    for (hid, &(from, to)) in hedges.iter().enumerate() {
        let rev_dir = f64::atan2(
            pts_all[from].y - pts_all[to].y,
            pts_all[from].x - pts_all[to].x,
        );
        let mut best: Option<(f64, usize)> = None;
        for &(ang, oid) in &out_h[to] {
            let mut d = rev_dir - ang;
            if d <= TOL {
                d += 2.0 * std::f64::consts::PI;
            }
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, oid));
            }
        }
        nxt[hid] = best.expect("vertex with no outgoing half-edge").1;
    }
    let mut vis = vec![false; hedges.len()];
    let mut faces = Vec::new();
    for h0 in 0..hedges.len() {
        if vis[h0] {
            continue;
        }
        let mut cycle = Vec::new();
        let mut h = h0;
        while !vis[h] {
            vis[h] = true;
            cycle.push(h);
            h = nxt[h];
        }
        let pts_f: Vec<Vec2> = cycle.iter().map(|&hh| pts_all[hedges[hh].0]).collect();
        if shoelace(&pts_f) > TOL {
            faces.push(pts_f);
        }
    }
    faces
}

/// Report for [`build_cells_outward_gap_grid`]. Unlike [`HankinReport`]
/// (whose `per_tile` is the per-tile inward scaffold), this reports the
/// global outward construction directly: the area witness
/// (`area_sum` of the orbit representatives vs `|det lattice|`) and the
/// interior-completeness gate are the certification surface.
#[derive(Clone, Copy, Debug)]
pub struct OutwardGapReport {
    /// Whether every ray of every instance with `|i|, |j| <= k - 2`
    /// (in the closing patch) was paired.
    pub complete_interior: bool,
    /// Number of interior rays examined at the closing patch.
    pub interior_rays: usize,
    /// Interior rays left unpaired at the closing patch (0 on return).
    pub interior_stranded: usize,
    /// Total outward rays fired in the closing patch.
    pub rays: usize,
    /// Accepted greedy pairs in the closing patch.
    pub pairs: usize,
    /// Candidates rejected by the re-entry filter in the closing patch.
    pub rejected_reentry: usize,
    /// Bounded faces found in the closing-patch arrangement.
    pub faces_patch: usize,
    /// Closing patch radius `k`.
    pub k: i64,
    /// Sum of the orbit-representative areas (the area witness).
    pub area_sum: f64,
    /// `|det lattice|` — the fundamental-domain area the sum must hit.
    pub det: f64,
    /// `|area_sum - det| / det`.
    pub area_err_rel: f64,
}

/// Outward-only gap-grid entry (additive; no existing entry is touched).
///
/// Spaced substrate: `tiles` are template polygons at arbitrary in-cell
/// positions, replicated on `lattice` with a gap between instances, so
/// every edge faces interstitial space. From every edge midpoint two
/// rays are fired **outward only** (see [`rays_for_tile_outward`]) and
/// paired globally under the Kaplan cost law with the no-re-entry
/// filter of [`greedy_pair_outward`]. The multi-boundary arrangement
/// keeps every base-tile boundary edge alongside the paired segments,
/// so a base tile stays a single cell (with its sides split at the ray
/// starts) and the paired rays bound the interstitial gap faces —
/// the outward-only semantics of the Python prototype `hankin_gap.py`
/// and of `CELLS.md` / `generate_patch.py`, as opposed to the
/// extended-ray semantics of [`build_cells_ray_lines`], which fires
/// both directions and drops tile boundaries.
///
/// ## Public contract
///
/// * **Angle convention.** `theta_e[c]` is the angle of class `c`'s
///   rays from the **outward** edge normal: `theta_e = 0` shoots
///   straight out along the normal, `theta_e -> 90 deg` grazes along
///   the edge (Kaplan's angle to the edge line is `90 - theta_e`).
///   The outward normal is the right-hand normal of the CCW edge
///   direction.
/// * **Outward-only rule.** Only the two outward continuations of each
///   edge are fired; no inward ray is ever generated. The
///   no-re-entry filter additionally forbids any paired leg from
///   entering a base tile's interior or ending on a tile boundary, so
///   every paired segment lies in the interstitial gap.
/// * **Delta (two-point split).** `delta` is an absolute length along
///   each edge, with `0 <= delta < side` expected. A negative `delta`
///   swaps the two starts' tangential lean (the mirror construction),
///   so it is NOT the same ray set as `|delta|` — on substrates with
///   mirror symmetry the census is congruent, not bit-identical. The two starts are
///   `p - (delta/2) t` and `p + (delta/2) t` (midpoint `p`, unit edge
///   direction `t`); the lean-backward rule fires the start at
///   `p - (delta/2) t` toward `+t` and the start at `p + (delta/2) t`
///   toward `-t` (both with `+cos(theta_e)` along the outward normal),
///   so at `delta > 0` the two same-edge rays cross in the gap
///   ("cross" mode), and at `delta = 0` both start at the midpoint
///   and diverge.
/// * **Lattice semantics.** A cell-space point `p` is addressed by
///   fractional coordinates `u` with `p = u.x * a1 + u.y * a2`. Each
///   template is replicated at every integer translate
///   `m * a1 + n * a2` for `(m, n)` in the patch box; the gap enters
///   only through the basis choice (e.g. pitch `2a + g` for a
///   dodecagon of apothem `a`). Templates need not sit at the origin
///   and several templates may share one primitive cell; same-contact
///   (same instance, same edge) rays never pair.
/// * **`kmax` and closing scan.** The patch radius scans
///   `k = 3..=kmax` and the entry returns at the **first** `k` whose
///   orbit census satisfies both gates below. `kmax < 3` panics.
///   `report.k` records the closing radius; a configuration that
///   closes at `k = 3` returns identically for every larger `kmax`.
/// * **Panic vs report.** This entry has no error channel: bad inputs
///   (mismatched field length, degenerate basis, `kmax < 3`,
///   non-CCW or non-convex template — see Preconditions) and
///   non-closure panic with messages prefixed `hankin:`, consistent
///   with the sibling entries. On return, `report.complete_interior`
///   is always `true`, `report.interior_stranded == 0`, and
///   `report.area_err_rel <= 1e-12`; `report.rejected_reentry`
///   reports how many otherwise-selected candidates the re-entry
///   filter excluded (their rays stayed available for later
///   candidates).
/// * **Orbit representatives and anchors.** One representative per
///   lattice orbit is emitted: faces whose vertices all lie in
///   `[-(k-1), k-1)^2` in lattice coordinates, deduplicated by the
///   minimal cyclic ring of 1e-6-quantized lattice coordinates
///   **relative to an anchor vertex, plus the anchor's fractional
///   part modulo 1**. The anchor component is essential when several
///   templates share a primitive cell: two congruent faces at
///   different sub-cell positions have the same relative ring but
///   different anchors and are distinct lattice orbits.
/// * **Preconditions.** Every template must be CCW and strictly
///   convex (all successive edge turns `> TOL`) — asserted up front.
///   The re-entry filter's interior test is the convex half-plane
///   test, so non-convex templates are unsupported (asserted, not
///   silently mis-handled). Gaps between instances are the caller's
///   responsibility: templates that overlap or touch are not
///   rejected, but the construction's meaning (every edge facing
///   interstitial space) is void.
/// * **Seeds.** Congruence clustering (vertex count + area within
///   1e-9) in `face_cmp` first-appearance order over the sorted
///   representatives — the engine convention; it need not match the
///   area-descending seeds of the Python `CELLS.md` tables.
/// * **Determinism.** Pure function of the inputs over sorted
///   structures; repeated calls are bit-identical (seed and vertex
///   bytes).
pub fn build_cells_outward_gap_grid(
    tiles: &[&[Vec2]],
    theta_e: &[f64],
    delta: f64,
    lattice: [Vec2; 2],
    kmax: i64,
) -> (Vec<Cell>, OutwardGapReport) {
    assert!(kmax >= 3, "hankin: closing patch must start at k = 3");
    assert_eq!(
        tiles.len(),
        theta_e.len(),
        "hankin: one field angle per substrate tile class"
    );
    let [l1, l2] = lattice;
    let det = l1.cross(l2);
    assert!(det.abs() > 1e-12, "hankin: degenerate lattice basis");
    // Template preconditions (see the contract above): CCW and
    // strictly convex, so the outward normal and the convex interior
    // test used by the re-entry filter are well-defined.
    for tile in tiles {
        assert!(
            tile.len() >= 3,
            "hankin: outward gap-grid template needs at least 3 vertices"
        );
        assert!(
            shoelace(tile) > TOL,
            "hankin: outward gap-grid templates must be CCW"
        );
        for i in 0..tile.len() {
            let a = tile[i];
            let b = tile[(i + 1) % tile.len()];
            let c = tile[(i + 2) % tile.len()];
            assert!(
                (b - a).cross(c - b) > TOL,
                "hankin: outward gap-grid templates must be strictly convex"
            );
        }
    }
    let uof = |p: Vec2| Vec2::new(p.cross(l2) / det, l1.cross(p) / det);
    let invu = |u: Vec2| l1 * u.x + l2 * u.y;

    for k in 3i64..=kmax {
        // 1. Place the patch: every template at every lattice translate
        //    in the ±k box. Collect tiles (for the arrangement and the
        //    re-entry filter) and their outward rays (contact remapped
        //    to a per-instance unique id).
        let mut placed: Vec<Vec<Vec2>> = Vec::new();
        let mut tiles_with_bbox: Vec<(Vec<Vec2>, (f64, f64, f64, f64))> = Vec::new();
        let mut rays: Vec<Ray> = Vec::new();
        let mut ray_instance: Vec<(i64, i64)> = Vec::new();
        for i in -k..=k {
            for j in -k..=k {
                let tr = invu(Vec2::new(i as f64, j as f64));
                for (tile, &t) in tiles.iter().zip(theta_e) {
                    let poly: Vec<Vec2> = tile.iter().map(|p| *p + tr).collect();
                    let bbox = (
                        poly.iter().map(|p| p.x).fold(f64::INFINITY, f64::min),
                        poly.iter().map(|p| p.y).fold(f64::INFINITY, f64::min),
                        poly.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max),
                        poly.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max),
                    );
                    tiles_with_bbox.push((poly.clone(), bbox));
                    let base = (placed.len() + 1) * 4096; // per-instance contact space
                    for mut r in rays_for_tile_outward(&poly, t, delta) {
                        r.contact += base;
                        rays.push(r);
                        ray_instance.push((i, j));
                    }
                    placed.push(poly);
                }
            }
        }
        // 2. Global greedy pairing with the re-entry filter.
        let (segs, pairs, rejected_reentry, used) =
            greedy_pair_outward(&rays, &tiles_with_bbox);
        // 3. Multi-boundary arrangement: paired segments plus every
        //    base-tile boundary edge.
        let mut curves: Vec<(Vec2, Vec2)> = segs;
        for poly in &placed {
            for e in 0..poly.len() {
                curves.push((poly[e], poly[(e + 1) % poly.len()]));
            }
        }
        let faces = arrangement_faces_curves(&curves);
        // 4. One representative per lattice orbit (window + anchor key,
        //    as in the prototype's `build_config`).
        let mut reps: std::collections::BTreeMap<
            (usize, (Vec<(i64, i64)>, (i64, i64))),
            Vec<Vec2>,
        > = std::collections::BTreeMap::new();
        let lo = -(k - 1) as f64;
        for f in &faces {
            let us: Vec<Vec2> = f.iter().map(|p| uof(*p)).collect();
            if !us.iter().all(|u| u.x >= lo && u.x < -lo && u.y >= lo && u.y < -lo) {
                continue;
            }
            let n = f.len();
            let mut best: Option<(Vec<(i64, i64)>, (i64, i64))> = None;
            for a in 0..n {
                let seq: Vec<(i64, i64)> = (0..n)
                    .map(|jj| {
                        let q = us[(a + jj) % n] - us[a];
                        (
                            (q.x * 1e6).round() as i64,
                            (q.y * 1e6).round() as i64,
                        )
                    })
                    .collect();
                let anchor = (
                    (us[a].x.rem_euclid(1.0) * 1e6).round() as i64 % 1_000_000,
                    (us[a].y.rem_euclid(1.0) * 1e6).round() as i64 % 1_000_000,
                );
                let cand = (seq, anchor);
                if best.as_ref().is_none_or(|b| cand < *b) {
                    best = Some(cand);
                }
            }
            reps.entry((n, best.unwrap())).or_insert_with(|| f.clone());
        }
        let area_sum: f64 = reps.values().map(|f| shoelace(f).abs()).sum();
        if (area_sum - det.abs()).abs() <= 1e-12 * det.abs() {
            let inner_lim = k - 2;
            let interior_stranded = rays
                .iter()
                .zip(&used)
                .zip(&ray_instance)
                .filter(|((_, u), ij)| {
                    !*u && ij.0.abs() <= inner_lim && ij.1.abs() <= inner_lim
                })
                .count();
            assert!(
                interior_stranded == 0,
                "hankin: outward gap-grid interior pairing incomplete at closing \
                 patch k = {k} ({interior_stranded} interior rays stranded)"
            );
            let interior_rays = ray_instance
                .iter()
                .filter(|ij| ij.0.abs() <= inner_lim && ij.1.abs() <= inner_lim)
                .count();
            let mut out: Vec<Vec<Vec2>> = reps.into_values().collect();
            out.sort_by(|a, b| face_cmp(a, b));
            // Seed assignment: congruence clustering, first-appearance
            // order over the sorted representatives (engine convention).
            let mut seen: Vec<(usize, f64)> = Vec::new();
            let mut cells = Vec::new();
            for f in &out {
                let area = shoelace(f).abs();
                let seed = seen
                    .iter()
                    .position(|(l, ar)| *l == f.len() && (ar - area).abs() < 1e-9)
                    .unwrap_or_else(|| {
                        seen.push((f.len(), area));
                        seen.len() - 1
                    });
                cells.push(Cell {
                    seed: seed as u32,
                    poly: Polygon::from_slice(f),
                });
            }
            return (
                cells,
                OutwardGapReport {
                    complete_interior: true,
                    interior_rays,
                    interior_stranded,
                    rays: rays.len(),
                    pairs,
                    rejected_reentry,
                    faces_patch: faces.len(),
                    k,
                    area_sum,
                    det: det.abs(),
                    area_err_rel: (area_sum - det.abs()).abs() / det.abs(),
                },
            );
        }
    }
    panic!("hankin: outward gap-grid orbits never closed to |det| within k = {kmax}")
}

#[cfg(test)]
mod outward_gap_grid_tests {
    //! Outward-only gap-grid gate: the two Python-certified dodecagon
    //! configurations (`hankin_gap.py`, K = 3) through the Rust entry —
    //! θe = 45°, δ = 0 (the `CELLS.md` census) and the two-point cross
    //! mode θe = 20°, δ = 0.6 (12 orbits, area witness only).

    use super::*;
    use crate::families::islamic::hankin_dod_field::TILE_DOD;

    fn dod_lattice() -> [Vec2; 2] {
        let apothem = 1.0 / (2.0 * (15f64.to_radians()).tan());
        let pitch = 2.0 * apothem + 0.6;
        [
            Vec2::new(pitch, 0.0),
            Vec2::new(pitch / 2.0, pitch * 3f64.sqrt() / 2.0),
        ]
    }

    fn census(cells: &[Cell]) -> Vec<(usize, f64)> {
        let mut v: Vec<(usize, f64)> =
            cells.iter().map(|c| (c.poly.len(), c.poly.area().abs())).collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        v
    }

    #[test]
    fn outward_dod_th45_delta0_matches_cells_census() {
        let (cells, report) = build_cells_outward_gap_grid(
            &[&TILE_DOD],
            &[45.0],
            0.0,
            dod_lattice(),
            4,
        );
        assert_eq!(cells.len(), 12, "CELLS.md orbit count");
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!(report.area_err_rel <= 1e-12, "area witness: {report:?}");
        let c = census(&cells);
        let expected: [(usize, f64); 12] = [
            (24, 11.1961524227066),
            (6, 0.767109261421),
            (6, 0.767109261421),
            (8, 0.497006165898),
            (8, 0.497006165898),
            (8, 0.497006165898),
            (8, 0.497006165898),
            (8, 0.497006165898),
            (8, 0.497006165898),
            (4, 0.18),
            (4, 0.18),
            (4, 0.18),
        ];
        for (got, want) in c.iter().zip(expected.iter()) {
            assert_eq!(got.0, want.0, "sides mismatch: {got:?} vs {want:?}");
            assert!((got.1 - want.1).abs() < 1e-9, "area mismatch: {got:?} vs {want:?}");
        }
    }

    #[test]
    fn outward_dod_th20_delta0p6_cross_mode_closes() {
        let (cells, report) = build_cells_outward_gap_grid(
            &[&TILE_DOD],
            &[20.0],
            0.6,
            dod_lattice(),
            4,
        );
        assert_eq!(cells.len(), 12, "Python-certified two-point orbit count");
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!(report.area_err_rel <= 1e-12, "area witness: {report:?}");
    }

    // ---- Hardening gate (OUTWARD-HARDENING.md) ----

    use crate::families::islamic::hankin_hex::TILE_0;

    fn hex_lattice() -> [Vec2; 2] {
        let s = 1.0 + 1.0 / 3f64.sqrt();
        [
            Vec2::new(1.5 * s, 3f64.sqrt() / 2.0 * s),
            Vec2::new(0.0, 3f64.sqrt() * s),
        ]
    }

    fn dod_square_lattice() -> [Vec2; 2] {
        let apothem = 1.0 / (2.0 * (15f64.to_radians()).tan());
        let pitch = 2.0 * apothem + 0.6;
        [Vec2::new(pitch, 0.0), Vec2::new(0.0, pitch)]
    }

    fn fp(cells: &[Cell]) -> Vec<(u32, Vec<(i64, i64)>)> {
        let mut v: Vec<(u32, Vec<(i64, i64)>)> = cells
            .iter()
            .map(|c| {
                (
                    c.seed,
                    c.poly
                        .pts
                        .iter()
                        .map(|p| ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64))
                        .collect(),
                )
            })
            .collect();
        v.sort();
        v
    }

    fn rotated(p: Vec2, deg: f64) -> Vec2 {
        let (s, c) = deg.to_radians().sin_cos();
        Vec2::new(c * p.x - s * p.y, s * p.x + c * p.y)
    }

    fn census_same_upto(cells: &[Cell], expected: &[(usize, f64)], tol: f64) {
        let c = census(cells);
        assert_eq!(c.len(), expected.len(), "census length: {c:?} vs {expected:?}");
        for (got, want) in c.iter().zip(expected.iter()) {
            assert_eq!(got.0, want.0, "sides: {got:?} vs {want:?}");
            assert!((got.1 - want.1).abs() < tol, "area: {got:?} vs {want:?}");
        }
    }

    fn run_silenced<R>(f: impl FnOnce() -> R) -> Result<R, Box<dyn std::any::Any + Send>> {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
        std::panic::set_hook(prev);
        res
    }

    /// Panic payload as text (literal-only `panic!`/`assert!` give
    /// `&str`; formatted ones give `String`).
    fn panic_text(payload: &Box<dyn std::any::Any + Send>) -> String {
        if let Some(s) = payload.downcast_ref::<&str>() {
            return (*s).to_string();
        }
        if let Some(s) = payload.downcast_ref::<String>() {
            return s.clone();
        }
        String::new()
    }

    #[test]
    fn outward_determinism_both_certified_configs() {
        for (tiles, ang, delta, lat) in [
            (&[&TILE_0[..]][..], &[45.0][..], 0.25, hex_lattice()),
            (&[&TILE_DOD[..]][..], &[45.0][..], 0.0, dod_lattice()),
        ] {
            let (a, ra) = build_cells_outward_gap_grid(tiles, ang, delta, lat, 4);
            let (b, rb) = build_cells_outward_gap_grid(tiles, ang, delta, lat, 4);
            assert_eq!(fp(&a), fp(&b), "cell bytes drifted at delta={delta}");
            assert_eq!(
                (ra.k, ra.rays, ra.pairs, ra.rejected_reentry, ra.interior_rays),
                (rb.k, rb.rays, rb.pairs, rb.rejected_reentry, rb.interior_rays),
                "report drifted at delta={delta}"
            );
        }
    }

    #[test]
    fn outward_k_convergence_hex_and_dod() {
        // Hex: k=2 must refuse (the closing scan starts at 3); k>=3 all
        // identical and identical to the Python certification.
        let err = run_silenced(|| build_cells_outward_gap_grid(&[&TILE_0], &[45.0], 0.25, hex_lattice(), 2));
        assert!(err.is_err(), "kmax=2 must panic (closing scan starts at k=3)");
        let mut prev: Option<Vec<(usize, f64)>> = None;
        for kmax in [3, 4, 5] {
            let (cells, report) = build_cells_outward_gap_grid(&[&TILE_0], &[45.0], 0.25, hex_lattice(), kmax);
            assert_eq!(report.k, 3, "hex must close at k=3 for kmax={kmax}");
            assert!(report.complete_interior && report.interior_stranded == 0);
            assert!(report.area_err_rel <= 1e-12, "kmax={kmax}: {report:?}");
            let c = census(&cells);
            assert_eq!(c.len(), 12);
            if let Some(p) = &prev {
                for (got, want) in c.iter().zip(p.iter()) {
                    assert_eq!(got.0, want.0);
                    assert!((got.1 - want.1).abs() < 1e-12, "kmax={kmax} census digits changed");
                }
            }
            prev = Some(c);
        }
        // Dodec: closes at k=3 for every kmax in 3..=5, census stable.
        prev = None;
        for kmax in [3, 4, 5] {
            let (cells, report) = build_cells_outward_gap_grid(&[&TILE_DOD], &[45.0], 0.0, dod_lattice(), kmax);
            assert_eq!(report.k, 3, "dod must close at k=3 for kmax={kmax}");
            assert!(report.complete_interior && report.interior_stranded == 0);
            assert!(report.area_err_rel <= 1e-12, "kmax={kmax}: {report:?}");
            let c = census(&cells);
            assert_eq!(c.len(), 12);
            if let Some(p) = &prev {
                for (got, want) in c.iter().zip(p.iter()) {
                    assert_eq!(got.0, want.0);
                    assert!((got.1 - want.1).abs() < 1e-12, "kmax={kmax} census digits changed");
                }
            }
            prev = Some(c);
        }
    }

    #[test]
    fn outward_delta_modes_hex_and_dod() {
        // Hex cross mode (delta=0.25): full census.
        let (cells, report) = build_cells_outward_gap_grid(&[&TILE_0], &[45.0], 0.25, hex_lattice(), 4);
        assert_eq!(cells.len(), 12);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!(report.area_err_rel <= 1e-12);
        census_same_upto(
            &cells,
            &[
                (18, 2.598076211353316),
                (18, 1.464262701892),
                (18, 1.464262701892),
                (4, 0.28125),
                (4, 0.28125),
                (4, 0.28125),
                (3, 0.015625),
                (3, 0.015625),
                (3, 0.015625),
                (3, 0.015625),
                (3, 0.015625),
                (3, 0.015625),
            ],
            1e-9,
        );
        // Hex delta=0 (midpoint-diverge, no split): Python closes with
        // 6 orbits (hex + 2 pockets + 3 quads, all rays paired).
        let (cells0, report0) = build_cells_outward_gap_grid(&[&TILE_0], &[45.0], 0.0, hex_lattice(), 4);
        assert_eq!(report0.k, 3);
        assert!(report0.complete_interior && report0.interior_stranded == 0);
        assert!(report0.area_err_rel <= 1e-12, "hex delta=0: {report0:?}");
        census_same_upto(
            &cells0,
            &[
                (12, 2.598076211353316),
                (12, 1.183012701892),
                (12, 1.183012701892),
                (4, 0.5),
                (4, 0.5),
                (4, 0.5),
            ],
            1e-9,
        );
        // Dodec delta=0.6 at theta=45: NOT a certified config — Python
        // (K=3) strands 36 interior rays (516 pairs, 15 orbits, area
        // witness passes but interior completeness fails), so the
        // Rust gate must refuse it at kmax=3 rather than return a
        // truncated census. (The certified two-point case is
        // theta=20, delta=0.6 — covered above and by the existing test.)
        let err = run_silenced(|| {
            build_cells_outward_gap_grid(&[&TILE_DOD], &[45.0], 0.6, dod_lattice(), 3)
        });
        assert!(err.is_err(), "dodec theta=45 delta=0.6 must refuse (interior stranded)");
        assert!(
            panic_text(&err.unwrap_err()).contains("interior pairing incomplete"),
            "expected the interior-incompleteness panic"
        );
    }

    #[test]
    fn outward_square_dod_th45_delta06_closes_with_headon_pairs() {
        // With the colinear-endpoint correction (segment_enters_tile
        // skips the boundary test when the endpoint is a ray start),
        // head-on pairs are accepted and the square-lattice dodec
        // theta_e=45, delta=0.6 closes cleanly at k=3 (the Python
        // prototype, which applied the boundary test to head-on
        // endpoints too, rejected 84 of them and still closed with a
        // different pairing — both are valid tilings; the Rust
        // pairing law is the corrected one).
        let (cells, report) = build_cells_outward_gap_grid(
            &[&TILE_DOD],
            &[45.0],
            0.6,
            dod_square_lattice(),
            4,
        );
        assert_eq!(report.k, 3, "square dodec must close at k=3");
        assert_eq!(report.rays, 1176);
        assert_eq!(report.pairs, 588);
        assert_eq!(report.rejected_reentry, 0);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!(report.area_err_rel <= 1e-12, "area witness: {report:?}");
        assert!(!cells.is_empty());
        assert_eq!(2 * report.pairs, report.rays, "every ray paired exactly once");
    }

    #[test]
    fn outward_reentry_filter_fires_at_pairing_level() {
        // Positive exercise of the no-re-entry filter (pairing level):
        // triangular dodec, theta_e=30, delta=0.6, k=3 patch. The
        // resonant angle sends cheapest candidates through neighbour
        // tiles; the filter rejects 1998 of them (Python-pinned count)
        // and the rays stay available for later candidates. The entry
        // itself refuses this config (interior rays strand), so the
        // filter's effect is pinned here, at the pairing function.
        let lat = dod_lattice();
        let k = 3i64;
        let invu = |u: Vec2| lat[0] * u.x + lat[1] * u.y;
        let mut tiles_with_bbox: Vec<(Vec<Vec2>, (f64, f64, f64, f64))> = Vec::new();
        let mut rays: Vec<Ray> = Vec::new();
        let mut n_inst = 0usize;
        for i in -k..=k {
            for j in -k..=k {
                let poly: Vec<Vec2> =
                    TILE_DOD.iter().map(|p| *p + invu(Vec2::new(i as f64, j as f64))).collect();
                let bbox = (
                    poly.iter().map(|p| p.x).fold(f64::INFINITY, f64::min),
                    poly.iter().map(|p| p.y).fold(f64::INFINITY, f64::min),
                    poly.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max),
                    poly.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max),
                );
                tiles_with_bbox.push((poly.clone(), bbox));
                let base = (n_inst + 1) * 4096;
                n_inst += 1;
                for mut r in rays_for_tile_outward(&poly, 30.0, 0.6) {
                    r.contact += base;
                    rays.push(r);
                }
            }
        }
        let (_segs, pairs, rejected, used) = greedy_pair_outward(&rays, &tiles_with_bbox);
        assert_eq!(rays.len(), 1176);
        assert_eq!(pairs, 516, "Python-pinned pair count");
        assert_eq!(rejected, 1998, "Python-pinned rejection count");
        let stranded = used.iter().filter(|u| !**u).count();
        assert_eq!(stranded, 144);
        assert_eq!(2 * pairs + stranded, rays.len(), "used-flag accounting");
    }

    #[test]
    fn outward_nonclosing_configuration_panics_loudly() {
        // Triangular dodec, theta_e=65, delta=0: the theta>=65 holed-face
        // regime — Python reports closed=False at every K tried, so the
        // Rust entry must panic (not return a truncated census).
        let lat = dod_lattice();
        let err = run_silenced(|| build_cells_outward_gap_grid(&[&TILE_DOD], &[65.0], 0.0, lat, 4));
        let payload = err.expect_err("theta=65 must not close within kmax=4");
        let msg = panic_text(&payload);
        assert!(
            msg.starts_with("hankin:") && msg.contains("never closed"),
            "panic message must be the documented non-closure one, got: {msg:?}"
        );
    }

    #[test]
    fn outward_template_validation_rejects_cw_and_concave() {
        let lat = dod_lattice();
        // Clockwise dodecagon (reversed vertex order).
        let cw: Vec<Vec2> = TILE_DOD.iter().rev().copied().collect();
        let err = run_silenced(|| build_cells_outward_gap_grid(&[&cw], &[45.0], 0.0, lat, 3));
        assert!(err.is_err(), "CW template must panic");
        let msg = panic_text(&err.unwrap_err());
        assert!(msg.contains("must be CCW"), "got: {msg:?}");
        // Concave CCW polygon (square with one vertex dented inward).
        let concave: Vec<Vec2> = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(2.0, 0.0),
            Vec2::new(1.0, 0.5),
            Vec2::new(2.0, 2.0),
            Vec2::new(0.0, 2.0),
        ];
        let err = run_silenced(|| build_cells_outward_gap_grid(&[&concave], &[45.0], 0.0, lat, 3));
        assert!(err.is_err(), "concave template must panic");
        let msg = panic_text(&err.unwrap_err());
        assert!(msg.contains("strictly convex"), "got: {msg:?}");
    }

    #[test]
    fn outward_isometry_hex_rot17_and_translated() {
        let lat = hex_lattice();
        let base = build_cells_outward_gap_grid(&[&TILE_0], &[45.0], 0.25, lat, 4);
        let t_lat: [Vec2; 2] = [rotated(lat[0], 17.0), rotated(lat[1], 17.0)];
        let t_hex: Vec<Vec2> = TILE_0.iter().map(|p| rotated(*p, 17.0)).collect();
        let rot = build_cells_outward_gap_grid(&[&t_hex], &[45.0], 0.25, t_lat, 4);
        assert_eq!(rot.1.k, base.1.k);
        assert!(rot.1.complete_interior && rot.1.interior_stranded == 0);
        assert!(rot.1.area_err_rel <= 1e-12, "rotated: {rot:?}");
        assert_eq!(rot.0.len(), base.0.len());
        let bc = census(&base.0);
        let rc = census(&rot.0);
        for (got, want) in rc.iter().zip(bc.iter()) {
            assert_eq!(got.0, want.0);
            assert!((got.1 - want.1).abs() < 1e-9, "rotated census drift: {got:?} vs {want:?}");
        }
        // Pure translation of the template (off-origin in-cell position).
        let tr = Vec2::new(0.31, -0.17);
        let shifted: Vec<Vec2> = TILE_0.iter().map(|p| *p + tr).collect();
        let moved = build_cells_outward_gap_grid(&[&shifted], &[45.0], 0.25, lat, 4);
        assert_eq!(moved.0.len(), base.0.len());
        assert!(moved.1.complete_interior && moved.1.interior_stranded == 0);
        assert!(moved.1.area_err_rel <= 1e-12, "translated: {moved:?}");
        let mc = census(&moved.0);
        for (got, want) in mc.iter().zip(bc.iter()) {
            assert_eq!(got.0, want.0);
            assert!((got.1 - want.1).abs() < 1e-9, "translated census drift: {got:?} vs {want:?}");
        }
    }

    #[test]
    fn outward_isometry_dod_rot30() {
        let lat = dod_lattice();
        let base = build_cells_outward_gap_grid(&[&TILE_DOD], &[45.0], 0.0, lat, 4);
        let t_lat: [Vec2; 2] = [rotated(lat[0], 30.0), rotated(lat[1], 30.0)];
        let t_dod: Vec<Vec2> = TILE_DOD.iter().map(|p| rotated(*p, 30.0)).collect();
        let rot = build_cells_outward_gap_grid(&[&t_dod], &[45.0], 0.0, t_lat, 4);
        assert_eq!(rot.1.k, base.1.k);
        assert!(rot.1.complete_interior && rot.1.interior_stranded == 0);
        assert!(rot.1.area_err_rel <= 1e-12, "rotated: {rot:?}");
        assert_eq!(rot.0.len(), base.0.len());
        let bc = census(&base.0);
        let rc = census(&rot.0);
        for (got, want) in rc.iter().zip(bc.iter()) {
            assert_eq!(got.0, want.0);
            assert!((got.1 - want.1).abs() < 1e-9, "rotated census drift: {got:?} vs {want:?}");
        }
    }

    // ---- ENTRY-GAPS gate (Task 2) ----

    use crate::families::islamic::hankin_4_8_8::TILE_0 as TILE_OCT;

    fn oct_lattice(g: f64) -> [Vec2; 2] {
        let pitch = 1.0 + 2f64.sqrt() + g;
        [Vec2::new(pitch, 0.0), Vec2::new(0.0, pitch)]
    }

    #[test]
    fn outward_oct_th45_g025_matches_alt_oct() {
        // alt-oct cand-out-greedy-th45-d0-g0.25: 8 orbits (see
        // OCT-PROBE.md — the alt-oct motif inventory undercounts the
        // small square by one orbit; the patch arrangement holds two
        // distinct square orbits, classes (1/2,0) and (0,1/2)).
        let (cells, report) = build_cells_outward_gap_grid(&[&TILE_OCT], &[45.0], 0.0, oct_lattice(0.25), 4);
        assert_eq!(report.k, 3);
        assert_eq!(report.rays, 784);
        assert_eq!(report.pairs, 392);
        assert_eq!(report.rejected_reentry, 0);
        assert_eq!(report.faces_patch, 393);
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!(report.area_err_rel <= 1e-12, "area witness: {report:?}");
        census_same_upto(
            &cells,
            &[
                (16, 4.82842712474619),
                (4, 0.9160533905932704),
                (7, 0.32276334764831915),
                (7, 0.32276334764831915),
                (7, 0.32276334764831915),
                (7, 0.32276334764831915),
                (4, 0.03125),
                (4, 0.03125),
            ],
            1e-9,
        );
    }

    #[test]
    fn outward_multi_template_two_octagons_anchor_distinct() {
        // Two templates in one primitive cell: octagons at (0,0) and
        // (p,0) on the doubled lattice (2p, 0), (0, p), p = 1+sqrt2
        // + 0.25. The translates cover every (p,0)-lattice position,
        // so geometrically this is the single-octagon lattice — the
        // census must be the single-template census DOUBLED (each
        // face occurs once near each octagon of the cell) and the
        // area witness must hit 2p^2. That only works if the orbit
        // key's anchor-mod-1 component keeps the two sub-lattice
        // copies distinct (an anchorless key would collapse to 8
        // reps summing to p^2 and panic on the witness).
        let p = 1.0 + 2f64.sqrt() + 0.25;
        let lat2: [Vec2; 2] = [Vec2::new(2.0 * p, 0.0), Vec2::new(0.0, p)];
        let shifted: Vec<Vec2> = TILE_OCT.iter().map(|v| *v + Vec2::new(p, 0.0)).collect();
        let (cells, report) = build_cells_outward_gap_grid(
            &[&TILE_OCT, &shifted],
            &[45.0, 45.0],
            0.0,
            lat2,
            4,
        );
        assert!(report.complete_interior && report.interior_stranded == 0);
        assert!(report.area_err_rel <= 1e-12, "area witness: {report:?}");
        assert!((report.det - 2.0 * p * p).abs() < 1e-12, "det: {report:?}");
        assert_eq!(cells.len(), 16, "two-template census must double the 8 single-template orbits");
        let mut expected: Vec<(usize, f64)> = [
            (16, 4.82842712474619),
            (4, 0.9160533905932704),
            (7, 0.32276334764831915),
            (7, 0.32276334764831915),
            (7, 0.32276334764831915),
            (7, 0.32276334764831915),
            (4, 0.03125),
            (4, 0.03125),
        ]
        .into_iter()
        .collect();
        expected = expected.iter().cloned().flat_map(|e| [e, e]).collect();
        expected.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        census_same_upto(&cells, &expected, 1e-9);
    }

    #[test]
    fn outward_kmax_beyond_close_returns_identical_result() {
        // The scan returns at the FIRST closing k, so any kmax >= the
        // closing k must return byte-identical cells and an identical
        // report (not merely a stable census). Pins this contract for
        // both certified single-template configs (both close at k=3).
        for (tiles, ang, delta, lat) in [
            (&[&TILE_0[..]][..], &[45.0][..], 0.25, hex_lattice()),
            (&[&TILE_DOD[..]][..], &[45.0][..], 0.0, dod_lattice()),
        ] {
            let (base_cells, base_rep) =
                build_cells_outward_gap_grid(tiles, ang, delta, lat, 3);
            assert_eq!(base_rep.k, 3);
            for kmax in [4, 5, 6] {
                let (cells, report) = build_cells_outward_gap_grid(tiles, ang, delta, lat, kmax);
                assert_eq!(fp(&cells), fp(&base_cells), "kmax={kmax} cells drifted");
                assert_eq!(
                    (
                        report.k,
                        report.rays,
                        report.pairs,
                        report.rejected_reentry,
                        report.faces_patch,
                        report.interior_rays,
                        report.interior_stranded,
                        report.complete_interior
                    ),
                    (
                        base_rep.k,
                        base_rep.rays,
                        base_rep.pairs,
                        base_rep.rejected_reentry,
                        base_rep.faces_patch,
                        base_rep.interior_rays,
                        base_rep.interior_stranded,
                        base_rep.complete_interior
                    ),
                    "kmax={kmax} report drifted"
                );
                assert_eq!(report.area_sum.to_bits(), base_rep.area_sum.to_bits());
                assert_eq!(report.det.to_bits(), base_rep.det.to_bits());
                assert_eq!(report.area_err_rel.to_bits(), base_rep.area_err_rel.to_bits());
            }
        }
    }

    #[test]
    fn outward_negative_delta_is_negate_mode_hex() {
        // Negative delta swaps the two starts' tangential lean, which
        // is the strong-hex Python "negate" mode — a distinct
        // construction from the certified "cross" mode (delta=+0.25),
        // not a mirror of it. Python certifies negate at k=3 with 6
        // orbits: 3x hexagon 0.75, 2x 12-gon 0.808012702, 1x 18-gon
        // (the hex) 2.598076211. The Rust entry must reproduce that
        // census exactly.
        let (neg, rn) = build_cells_outward_gap_grid(&[&TILE_0], &[45.0], -0.25, hex_lattice(), 4);
        assert!(rn.complete_interior && rn.interior_stranded == 0);
        assert!(rn.area_err_rel <= 1e-12, "neg: {rn:?}");
        census_same_upto(
            &neg,
            &[
                (18, 2.598076211353316),
                (12, 0.808012701892),
                (12, 0.808012701892),
                (6, 0.75),
                (6, 0.75),
                (6, 0.75),
            ],
            1e-9,
        );
    }
}

#[cfg(test)]
mod abs_oracle {
    //! D9 ORACLE gate (absolute-geometry L1): the `Euclid` implementation
    //! of tess-core's `AbsGeom::ray_meet` must be the engine's own
    //! straight-line arithmetic — asserted bit-for-bit against this
    //! module's private `ray_pair_intersection` (same `det` guard, same
    //! `t1`/`t2` derivations, same `TOL`). Engine output equals the Euclid
    //! output filtered through the tile half-plane test, the engine's one
    //! extra step. This lives here because `ray_pair_intersection` is
    //! private; the gate touches no production line.

    use super::*;
    use tess_core::abs::{AbsGeom, Euclid, GeoRay};

    const BIG: f64 = 1e18;

    fn square(half: f64) -> Vec<Vec2> {
        vec![
            Vec2::new(-half, -half),
            Vec2::new(half, -half),
            Vec2::new(half, half),
            Vec2::new(-half, half),
        ]
    }

    fn ngon(n: usize, radius: f64, phase: f64) -> Vec<Vec2> {
        (0..n)
            .map(|i| {
                let a = phase + std::f64::consts::TAU * i as f64 / n as f64;
                Vec2::new(radius * a.cos(), radius * a.sin())
            })
            .collect()
    }

    /// The engine tile test, verbatim — expresses the clip semantics the
    /// oracle is compared against (engine = ray_meet ∧ inside).
    fn inside_tile(tile: &[Vec2], q: Vec2) -> bool {
        (0..tile.len()).all(|i| {
            let pa = tile[i];
            let pb = tile[(i + 1) % tile.len()];
            (pb - pa).cross(q - pa) >= -TOL
        })
    }

    #[derive(Debug, Default)]
    struct Counts {
        hits: usize,
        misses: usize,
        clipped: usize,
        divergences: usize,
    }

    fn oracle_sweep(tile: &[Vec2], rays: &[(Vec2, Vec2)], counts: &mut Counts) {
        let geom = Euclid::new();
        for i in 0..rays.len() {
            for j in (i + 1)..rays.len() {
                let r1 = Ray {
                    contact: i,
                    start: rays[i].0,
                    dir: rays[i].1,
                };
                let r2 = Ray {
                    contact: j,
                    start: rays[j].0,
                    dir: rays[j].1,
                };
                let g1 = GeoRay {
                    origin: rays[i].0,
                    dir: rays[i].1,
                };
                let g2 = GeoRay {
                    origin: rays[j].0,
                    dir: rays[j].1,
                };
                let engine = ray_pair_intersection(&r1, &r2, tile);
                let euclid = geom.ray_meet(&g1, &g2);
                let oracle = euclid.filter(|(q, _, _)| inside_tile(tile, *q));
                let agree = match (engine, oracle) {
                    (None, None) => true,
                    (Some(a), Some(b)) => {
                        a.0.x.to_bits() == b.0.x.to_bits()
                            && a.0.y.to_bits() == b.0.y.to_bits()
                            && a.1.to_bits() == b.1.to_bits()
                            && a.2.to_bits() == b.2.to_bits()
                    }
                    _ => false,
                };
                assert!(
                    agree,
                    "oracle divergence (i {i}, j {j}): engine {engine:?} vs Euclid {euclid:?}"
                );
                match (euclid.is_some(), engine.is_some()) {
                    (true, true) => counts.hits += 1,
                    (false, false) => counts.misses += 1,
                    (true, false) => counts.clipped += 1,
                    (false, true) => counts.divergences += 1,
                }
            }
        }
    }

    /// Deterministic ray grid: origins in [-1e3, 1e3]^2, unit directions
    /// at LCG-swept angles (LCG: Knuth MMIX).
    fn lcg_rays(seed: u64, n: usize) -> Vec<(Vec2, Vec2)> {
        let mut s = seed;
        let mut out = Vec::with_capacity(n);
        let f = |k: u64| k as f64 / ((1u64 << 53) as f64);
        for _ in 0..n {
            let mut u = [0u64; 3];
            for x in u.iter_mut() {
                s = s
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                *x = s >> 11;
            }
            let a = std::f64::consts::TAU * f(u[0]);
            out.push((
                Vec2::new((f(u[1]) - 0.5) * 2e3, (f(u[2]) - 0.5) * 2e3),
                Vec2::new(a.cos(), a.sin()),
            ));
        }
        out
    }

    #[test]
    fn euclid_ray_meet_is_the_engine_arithmetic() {
        let tile = square(BIG);
        let mut rays = lcg_rays(0x5EED_1AFE_55, 64);
        // Explicit adversarial states: exact parallel, sub-guard near
        // parallel (both refuse), above-guard near parallel (both meet,
        // far), and a det-exactly-TOL pair (the guard is `<`, so both
        // proceed to a 1e10-unit meet).
        let p0 = Vec2::new(3.0, -7.5);
        rays.push((p0, Vec2::new(1.0, 0.0)));
        rays.push((Vec2::new(-21.25, 4.0), Vec2::new(1.0, 0.0)));
        rays.push((p0, Vec2::new(1.0, 5e-10)));
        rays.push((p0, Vec2::new(1.0, 2e-9)));
        rays.push((Vec2::new(11.0, -17.5), Vec2::new(1.0, 1e-9)));
        let mut c = Counts::default();
        oracle_sweep(&tile, &rays, &mut c);
        assert_eq!(c.divergences, 0, "{c:?}");
        assert!(c.hits > 0 && c.misses > 0, "{c:?}");
        // Origins sit in [-1e3, 1e3]^2 and the det guard caps |t| near
        // 1e12: every Euclid meet is inside the BIG clip, so the tile
        // filter is provably inert here.
        assert_eq!(c.clipped, 0, "{c:?}");
    }

    #[test]
    fn euclid_ray_meet_matches_engine_on_engine_rays() {
        let tiles = [
            square(7.0),
            ngon(5, 3.0, 0.4),
            ngon(6, 2.5, 1.1),
            ngon(8, 4.0, 0.25),
        ];
        let big = square(1e3);
        let mut inside_big = Counts::default();
        let mut on_own = Counts::default();
        for tile in &tiles {
            for (theta, delta) in [(72.0, 0.07), (36.0, 0.62), (100.0, 0.3)] {
                let rays: Vec<(Vec2, Vec2)> = rays_for_tile(tile, theta, delta)
                    .into_iter()
                    .map(|r| (r.start, r.dir))
                    .collect();
                oracle_sweep(&big, &rays, &mut inside_big);
                oracle_sweep(tile, &rays, &mut on_own);
            }
        }
        assert_eq!(inside_big.divergences, 0, "{inside_big:?}");
        assert_eq!(on_own.divergences, 0, "{on_own:?}");
        assert!(inside_big.hits > 0 && inside_big.misses > 0, "{inside_big:?}");
        assert_eq!(inside_big.clipped, 0, "{inside_big:?}");
        // Clipping is exercised: engine rays meet outside their own tile.
        assert!(on_own.clipped > 0, "{on_own:?}");
    }
}

#[cfg(test)]
mod ray_lines {
    //! The extended-ray entry ([`build_cells_ray_lines`]) on the
    //! registered 4.8.8 substrate: orbits close at k = 3 with complete
    //! pairing on all three card angles, the orbit count is the six
    //! closed forms (centered rosette 16-gon, four axis-midpoint
    //! pentagons/hexagons, gap-cell face), the Σ witness holds, and the
    //! emission is deterministic. The card kit
    //! (`tests/hankin_oct_field.rs`) carries the full gate battery.

    use super::*;
    use crate::families::islamic::hankin_4_8_8::TILE_0;

    const LATTICE: [Vec2; 2] = [
        Vec2::new(2.414213562373095, 0.0),
        Vec2::new(0.0, 2.414213562373095),
    ];

    fn fingerprint(cells: &[Cell]) -> Vec<u64> {
        let mut out = Vec::new();
        for c in cells {
            out.push(c.seed as u64);
            out.push(c.poly.pts.len() as u64);
            for p in &c.poly.pts {
                out.push(p.x.to_bits());
                out.push(p.y.to_bits());
            }
        }
        out
    }

    #[test]
    fn extended_rays_close_on_all_three_card_angles() {
        for &theta in &[45.0f64, 60.0, 30.0] {
            let (cells, rep) = build_cells_ray_lines(&[&TILE_0[..]], &[theta], 0.0, LATTICE);
            assert!(rep.complete, "theta {theta}: scaffold pairing incomplete");
            assert_eq!(cells.len(), 6, "theta {theta}: orbit count");
            let total: f64 = cells.iter().map(|c| c.poly.area()).sum();
            let det = 2.414213562373095f64 * 2.414213562373095;
            assert!(
                (total - det).abs() <= 1e-12 * det,
                "theta {theta}: Σ orbit areas {total} vs |det| {det}"
            );
            // Determinism: the same call twice is bit-identical.
            let (again, _) = build_cells_ray_lines(&[&TILE_0[..]], &[theta], 0.0, LATTICE);
            assert_eq!(
                fingerprint(&cells),
                fingerprint(&again),
                "theta {theta}: emission drifted on re-run"
            );
        }
    }
}

#[cfg(test)]
mod theta_field {
    //! The per-class θ-field entry ([`build_cells_theta_field`]):
    //!
    //! * **backward-compat byte stability** — `build_cells` and
    //!   `build_cells_theta_field` with an all-equal angle slice must
    //!   produce byte-identical cells (seeds, vertex count and every
    //!   vertex bit) and byte-identical reports; the registered cards'
    //!   renders ride this equality (zero drift tolerated).
    //! * **per-class law** — mixing angles reproduces, per class, the
    //!   rays/pairs/complete/face counts of the scalar path run with
    //!   that class's angle alone, and the assembled cell list stays
    //!   class-contiguous.

    use super::*;
    use crate::families::islamic::hankin_hex::TILE_0;

    /// Full content fingerprint of a cell list: seed + vertex count +
    /// every coordinate bit.
    fn fingerprint(cells: &[Cell]) -> Vec<u64> {
        let mut out = Vec::new();
        for c in cells {
            out.push(c.seed as u64);
            out.push(c.poly.pts.len() as u64);
            for p in &c.poly.pts {
                out.push(p.x.to_bits());
                out.push(p.y.to_bits());
            }
        }
        out
    }

    fn report_bits(r: &HankinReport) -> Vec<u64> {
        let mut out = vec![r.complete as u64];
        for t in &r.per_tile {
            out.extend_from_slice(&[
                t.rays as u64,
                t.pairs as u64,
                t.complete as u64,
                t.faces as u64,
            ]);
            out.push(t.area_sum.to_bits());
            out.push(t.tile_area.to_bits());
        }
        out
    }

    #[test]
    fn uniform_field_is_byte_identical_to_scalar_build() {
        for &(theta, delta) in &[
            (45.0, 0.5), // the hankin-hex two-point law
            (30.0, 0.0),
            (45.0, 0.0), // the 3_6_3_6-style single-point law
            (60.0, 0.0),
            (22.5, 0.0),
            (67.5, 0.0),
        ] {
            for k in 1..=3 {
                let tiles = vec![&TILE_0[..]; k];
                let (a, ra) = build_cells(&tiles, theta, delta);
                let (b, rb) = build_cells_theta_field(&tiles, &vec![theta; k], delta);
                assert_eq!(fingerprint(&a), fingerprint(&b), "cells drifted at θe={theta} δ={delta} k={k}");
                assert_eq!(report_bits(&ra), report_bits(&rb), "report drifted at θe={theta} δ={delta} k={k}");
            }
        }
    }

    #[test]
    fn mixed_field_reproduces_scalar_reports_per_class() {
        let tiles = vec![&TILE_0[..]; 3];
        let field = [60.0, 45.0, 30.0];
        let (cells, rep) = build_cells_theta_field(&tiles, &field, 0.0);
        let mut off = 0;
        for (class, &t) in field.iter().enumerate() {
            let (solo_cells, solo) = build_cells(&[&TILE_0[..]], t, 0.0);
            let r = &rep.per_tile[class];
            assert_eq!(r.rays, solo.per_tile[0].rays, "class {class} rays");
            assert_eq!(r.pairs, solo.per_tile[0].pairs, "class {class} pairs");
            assert_eq!(r.complete, solo.per_tile[0].complete, "class {class} complete");
            assert_eq!(r.faces, solo.per_tile[0].faces, "class {class} faces");
            // The class's slice of the assembled list is exactly the
            // solo run: same count, same geometry bits (the congruence
            // seed may differ across a mixed assembly — the seeds are
            // cluster ids over the WHOLE list — geometry may not).
            let slice = &cells[off..off + r.faces];
            assert_eq!(slice.len(), solo_cells.len(), "class {class} contiguity");
            for (i, (s, o)) in slice.iter().zip(&solo_cells).enumerate() {
                assert_eq!(s.poly.pts.len(), o.poly.pts.len(), "class {class} face {i} verts");
                for (sp, op) in s.poly.pts.iter().zip(&o.poly.pts) {
                    assert_eq!(sp.x.to_bits(), op.x.to_bits(), "class {class} face {i} x");
                    assert_eq!(sp.y.to_bits(), op.y.to_bits(), "class {class} face {i} y");
                }
            }
            off += r.faces;
        }
        assert_eq!(off, cells.len(), "class-contiguous assembly");
    }
}

#[cfg(test)]
mod interior_gate {
    //! The interior-completeness entry
    //! ([`build_cells_ray_lines_interior`], engine-rescue job
    //! 2026-12-04). Three gates:
    //!
    //! * **zero drift** — on every field that closes under the default
    //!   global gate, the interior entry reproduces the default output
    //!   bit-for-bit (cell fingerprints and report bits) at the same
    //!   first k; the registered cards' renders ride this equality.
    //! * **shallow closure** — the uniform octagon-grid Kaplan registers
    //!   θe = 20/10 close at patch k = 3 (six orbit faces, Σ = |det|
    //!   exact, pinned fingerprints) — the measurement the default gate
    //!   refuses on rim-layer strandings alone.
    //! * **open channels stay refused** — the six refused checkerboard
    //!   fields panic with the loud final budget message under the
    //!   interior entry too: the gate never rescues a census that does
    //!   not close.

    use super::*;
    use crate::families::islamic::hankin_4_8_8::TILE_0;
    use crate::families::islamic::hankin_oct_field_cb::{LATTICE_CB, TILE_B};

    const LF: f64 = 2.414213562373095;
    const LATTICE_U: [Vec2; 2] = [Vec2::new(LF, 0.0), Vec2::new(0.0, LF)];

    /// Quantized content fingerprint (seed + vertex count + 1e-7-quantized
    /// coordinates), FNV-1a-64 reduced mod 2^61−1.
    fn fp(cells: &[Cell]) -> u64 {
        const MOD: u64 = (1 << 61) - 1;
        let mut h: u64 = 0xcbf29ce484222325;
        let mut mix = |v: u64| {
            h ^= v;
            h = h.wrapping_mul(0x100000001b3);
        };
        for c in cells {
            mix(c.seed as u64);
            mix(c.poly.pts.len() as u64);
            for p in &c.poly.pts {
                mix((p.x * 1e7).round() as i64 as u64);
                mix((p.y * 1e7).round() as i64 as u64);
            }
        }
        h & MOD
    }

    fn rep_bits(r: &HankinReport) -> Vec<u64> {
        let mut out = vec![r.complete as u64];
        for t in &r.per_tile {
            out.extend_from_slice(&[
                t.rays as u64,
                t.pairs as u64,
                t.complete as u64,
                t.faces as u64,
                t.area_sum.to_bits(),
                t.tile_area.to_bits(),
            ]);
        }
        out
    }

    #[test]
    fn interior_entry_reproduces_default_closes_bit_for_bit() {
        let t: &[&[Vec2]] = &[&TILE_0[..]];
        for ang in [23.0f64, 30.0, 45.0, 60.0, 70.0, 80.0] {
            let (a, ra) = build_cells_ray_lines(t, &[ang], 0.0, LATTICE_U);
            let (b, rb) = build_cells_ray_lines_interior(t, &[ang], 0.0, LATTICE_U, 6);
            assert_eq!(fp(&a), fp(&b), "uniform {ang}: interior drifted");
            assert_eq!(rep_bits(&ra), rep_bits(&rb), "uniform {ang}: report drift");
        }
        let t2: &[&[Vec2]] = &[&TILE_0[..], &TILE_B[..]];
        let (a, _) = build_cells_ray_lines(t2, &[50.0, 70.0], 0.0, LATTICE_CB);
        let (b, _) = build_cells_ray_lines_interior(t2, &[50.0, 70.0], 0.0, LATTICE_CB, 6);
        assert_eq!(fp(&a), fp(&b), "cb(50,70): interior drifted");
    }

    #[test]
    fn interior_entry_closes_shallow_uniform_registers() {
        let t: &[&[Vec2]] = &[&TILE_0[..]];
        let det = LF * LF;
        for (ang, fp_pin) in [(20.0f64, 830360209349399312u64), (10.0, 1180173396682506840)] {
            let (cells, report) = build_cells_ray_lines_interior(t, &[ang], 0.0, LATTICE_U, 3);
            assert!(report.complete, "thetae {ang}: scaffold pairing incomplete");
            assert_eq!(cells.len(), 6, "thetae {ang}: orbit count");
            let total: f64 = cells.iter().map(|c| c.poly.area()).sum();
            assert!(
                (total - det).abs() <= 1e-12 * det,
                "thetae {ang}: Σ orbit areas {total} vs |det| {det}"
            );
            let again = build_cells_ray_lines_interior(t, &[ang], 0.0, LATTICE_U, 3);
            assert_eq!(fp(&cells), fp(&again.0), "thetae {ang}: emission drifted");
            assert_eq!(fp(&cells), fp_pin, "thetae {ang}: fingerprint pin");
        }
    }

    #[test]
    fn interior_entry_still_refuses_the_open_channels() {
        let t2: &[&[Vec2]] = &[&TILE_0[..], &TILE_B[..]];
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let mut outcomes = Vec::new();
        for (ta, tb) in [
            (40.0, 20.0),
            (20.0, 40.0),
            (60.0, 20.0),
            (20.0, 10.0),
            (45.0, 25.0),
            (25.0, 45.0),
        ] {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                build_cells_ray_lines_interior(t2, &[ta, tb], 0.0, LATTICE_CB, 3)
            }));
            outcomes.push(match r {
                Ok(_) => panic!("cb({ta},{tb}): the interior gate rescued an open channel"),
                Err(e) => e
                    .downcast_ref::<String>()
                    .cloned()
                    .unwrap_or_else(|| "<non-string>".to_string()),
            });
        }
        std::panic::set_hook(prev);
        for msg in outcomes {
            assert!(
                msg == "hankin: ray-line orbits never closed to |det| within k = 3",
                "refusal drifted from the final budget panic: {msg}"
            );
        }
    }
}
