//! Dunham-style budgeted replication (design D2, hyperbolic branch;
//! DESIGN-ABSOLUTE-GEOMETRY.md §2-S2).
//!
//! Breakage #2 (RESEARCH-22FH §3): the engine replicates by translation
//! lattice only — a hyperbolic {p,q} tiling has NO fundamental domain
//! expressible as a translation lattice, and growth is infinite. The
//! answer is a depth-budgeted BFS: seed tile, then reflect across every
//! edge geodesic, level by level, deduping tiles by rounded-vertex keys
//! (the spike's `vkey`/`tile_key` doctrine). The DEPTH knob is the
//! absolute analog of the engine's `MAX_TILES` budget
//! (lattice.rs:22) — the frontier (1-tile) edges are the honest cut,
//! reported not hidden.
//!
//! Determinism: FIFO frontier, fixed child edge order 0..3, integer
//! rounded keys — a rerun is bit-identical (no hash iteration on the
//! render path, no float ordering). The design's `Replication` seam
//! sketch pairs this variant with `Table` (the spherical motion tables);
//! the table branch landed at L1 inside
//! [`card_sphere33`](super::card_sphere33) as exact-integer data (D2:
//! "the generator algorithm is documentation, the table is the
//! artifact"), so only the `Dunham` branch is a shared operation here.
//! Replication stays OUT of the `AbsGeom` trait (D2); the reflection
//! primitive is the model-inherent [`Hyperbolic::reflect_point`].

use super::geom::{AbsGeom, P};
use super::hyperbolic::Hyperbolic;

/// One replicated tile: frame vertices (fixed cycle order) and the BFS
/// depth at which the tile was FIRST discovered.
#[derive(Clone, Copy, Debug)]
pub struct Tile4 {
    pub verts: [P; 4],
    pub depth: usize,
}

/// The rounded-vertex key of a frame point — 7 decimals, the spike
/// `vkey` rounding. (Rust `round` is half-away-from-zero where Python's
/// `round` is half-to-even; on the irrational BFS coordinates a
/// half-way case is measure-zero, and the 1.06-unit minimum center gap
/// leaves the 7-decimal grid far from any collision.)
pub(crate) fn vkey(p: P) -> (i64, i64) {
    ((p.x * 1e7).round() as i64, (p.y * 1e7).round() as i64)
}

/// The dedupe key of a tile: the sorted multiset of its vertex keys.
pub(crate) fn tile_key(verts: &[P; 4]) -> [(i64, i64); 4] {
    let mut k = [vkey(verts[0]), vkey(verts[1]), vkey(verts[2]), vkey(verts[3])];
    k.sort_unstable();
    k
}

/// The result of a bounded Dunham fill.
#[derive(Clone, Debug)]
pub struct DunhamFill {
    /// Tiles in BFS discovery order (deterministic; the render plan
    /// consumes them in this order).
    pub tiles: Vec<Tile4>,
    /// New tiles per depth level 0..=max_depth (the spike FILL line).
    pub per_depth: Vec<usize>,
}

/// Reflection-group BFS over the Poincaré disk from a square seed.
/// `max_depth` is the growth budget; tiles at `max_depth` are kept
/// (their wire is the honest frontier) but not expanded. The
/// `{4,5}`-at-depth-5 pin (257 tiles, per depth 1/4/12/28/64/148) is
/// gated in [`card_hyp45`](super::card_hyp45).
///
/// Budget guard: the frontier grows ~3^d; depth ≤ 10 is the hard cap
/// (17 713 tiles at 10), the card uses 5.
pub fn dunham_fill(h: &Hyperbolic, seed: &[P; 4], max_depth: usize) -> DunhamFill {
    assert!(max_depth <= 10, "dunham_fill: depth budget {max_depth} > 10");
    let mut tiles: Vec<Tile4> = Vec::new();
    let mut seen: std::collections::HashSet<[(i64, i64); 4]> = std::collections::HashSet::new();
    let mut per_depth = vec![0usize; max_depth + 1];
    let mut frontier: std::collections::VecDeque<Tile4> = std::collections::VecDeque::new();

    // Register the seed.
    let seed_t = Tile4 { verts: *seed, depth: 0 };
    seen.insert(tile_key(&seed_t.verts));
    per_depth[0] += 1;
    tiles.push(seed_t);
    frontier.push_back(seed_t);

    while let Some(t) = frontier.pop_front() {
        if t.depth == max_depth {
            continue;
        }
        for i in 0..4 {
            let geo = h.geodesic(t.verts[i], t.verts[(i + 1) % 4]);
            let mut cv = [P::ZERO; 4];
            for j in 0..4 {
                cv[j] = h.reflect_point(t.verts[j], &geo);
            }
            let child = Tile4 { verts: cv, depth: t.depth + 1 };
            if seen.insert(tile_key(&cv)) {
                per_depth[child.depth] += 1;
                tiles.push(child);
                frontier.push_back(child);
            }
        }
    }
    DunhamFill { tiles, per_depth }
}
