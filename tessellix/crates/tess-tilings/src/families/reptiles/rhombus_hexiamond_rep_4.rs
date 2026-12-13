//! 3×1 rhombus hexiamond rep-4 reptile — the λ = 2 substitution tiling
//! whose unique dissection is pure translation, so the generated
//! pattern is a periodic lattice tiling.
//!
//! The prototile is the *3×1 rhombus hexiamond*: the six-triangle
//! parallelogram of the triangular lattice with lattice corners
//! `(0,0),(3,0),(3,1),(0,1)` (sides 3·e1 and e2, world area 3H =
//! 3√3/2, H = √3/2). It is a rep-4 rep-tile: the 2× parent — the
//! lattice parallelogram `[0,6]×[0,2]`, 24 unit triangles — is
//! dissected into four side-1 rhombi. The rule is **forced**: an
//! exhaustive enumeration (exact integer arithmetic —
//! `.scratch/reptiles-rhombus/rhombus_census.py`, mirrored by the
//! census test below) of all exact covers of the inflated parent by
//! four side-1 rhombi in all 12 lattice orientations and all anchor
//! positions finds 14 distinct placed rhombi — 8 right-shear forms
//! with orientation realizations {2, 9} and 6 mirror-form
//! realizations with {0, 11} — and exactly **one** cover: the
//! trivial 2×2 "brick" — four *translated* copies of the parent's own
//! orientation (class 9) at anchors `(0,0),(3,0),(0,1),(3,1)`. Each
//! brick child has exactly two realizations (identity class 9 and 180°
//! class 2 — the same shape by central symmetry); the mirror-form
//! (class 0/11) rhombi fit inside the parent but never extend to a
//! cover.
//!
//! **Consequence: the substitution is pure translation.** The
//! orientation matrix is `4·I` over the 12 classes (every child of a
//! class-`c` parent is class `c∘9 = c`), and the generated tiling is
//! depth-invariant: at every octave the emitted tiles are exactly the
//! unit rhombi anchored at the lattice points `(3k, l)`, `k,l ∈ Z` —
//! a periodic lattice tiling with period lattice `⟨3e1, e2⟩`,
//! edge-to-edge, 0 T-junctions (measured). The honest translational
//! classification is therefore **"periodic"**, not "limit-periodic";
//! the classification arm overrides `rep_tile()`'s default accordingly
//! (the card stays in the Nonperiodic category per the program
//! mandate, with the periodic fact declared honestly on the card).
//!
//! **Chirality.** The 3×1 rhombus is *chiral*: the right-shear and
//! mirror forms are related only by reflection (the directed
//! edge-angle sequence of the outline is a rotation invariant, and no
//! rotation maps one form to the other). The unique cover uses only
//! the right-shear form, so the tiling is homochiral — no reflected
//! copies are emitted (`reflected` is always false).
//!
//! Geometry is exact on the triangular lattice. A lattice point is a
//! pair `(q, r)`; world position is `q·e1 + r·e2` with `e1 = (1, 0)`,
//! `e2 = (1/2, √3/2)`. The lattice has 12 symmetries (rotations by
//! 60°·k and their reflections), tabulated in [`SYMS`] as integer
//! matrices (identity at index 9, the same table as `sphinx.rs`).
//! Unit cells are the unit lattice squares split by their
//! anti-diagonal `(q+1,r)–(q,r+1)`; a unit cell is keyed by its
//! sorted vertex triple.
//!
//! **Seed block.** The prototile itself is the seed block: one
//! rhombus per block, on the block lattice `⟨3e1, e2⟩·2^g` anchored
//! through the origin; each block is deflated exactly `g` times by the
//! brick rule, so the final tiles land at unit scale (area 3H)
//! regardless of the view. Per block the census is `4^g` tiles; the
//! block's 2× area `3·(2^g)²·H` is conserved at every generation.
//!
//! **Emission** follows the repo's finite-depth approximant convention
//! (sphinx.rs / right_isosceles_rep_4.rs): blocks are anchored through
//! the origin and the seed scale is quantized to powers of 2 measured
//! from the region *extent*, not its position. Because the
//! substitution is translation-only, the emitted tile set is in fact
//! identical at every octave — the octaves differ only in the `level`
//! tag and the seed-block granularity (pinned by the stability test).
//!
//! **Coloring.** Monohedral, so `proto` is always 0; `seed` is the
//! orientation class + 1, and the only class the rule reaches is the
//! identity (class 9 → seed 10).
//!
//! **Laws asserted on the integer grid** (tests): the symmetry table
//! is the 12-element triangular group with identity at index 9 and
//! `compose(c, 9) = c`; the exhaustive census (14 placed rhombi, one
//! unique brick cover, realization multiplicities {2,9} / {0,11});
//! the brick rule tiles a parent of every class at scales 2/4/8
//! exactly (unit-cell census); the growth battery (`4^g` per block,
//! conserved 2× area, the same perfect census at every generation,
//! final scale exactly 1); the block lattice tiles a plane window
//! exactly once; T-junctions are 0 in the rule dissection, the seed
//! ladder and the emitted lattice (edge-to-edge); bit-exact identity
//! under grow/pan/zoom within *and across* octaves (depth invariance);
//! unit-scale emission with seed 10 only; determinism; and
//! outline-raster distinctness from all eleven existing reptile cards.

use tess_core::geometry::{BBox, Polygon, Vec2};
use tess_core::params::{ParamSet, ParamSpec};
use tess_core::symmetry::{LatticeKind, SymmetryMeta, WallpaperGroup};
use tess_core::svg::InsetSpec;
use tess_core::TilingCategory;
use tess_core::tiling::{Query, Tile, Tiling, TilingResult};

use crate::lattice::{similarity_map, MAX_TILES, SIMILARITY_PARAMS};

/// √3/2 — the height of the unit triangle (world y of lattice row 1).
const H: f64 = 0.8660254037844386;

/// The 12 symmetries of the triangular lattice as integer matrices,
/// row-major `[a, b, c, d]` acting on lattice points `(q, r)` as
/// `(a·q + b·r, c·q + d·r)`. Closed under composition (asserted by a
/// test); index 9 is the identity; determinants ±1 (the det −1 entries
/// are the reflections). Every entry maps the six unit edge directions
/// to themselves. (Same table as `sphinx.rs`.)
const SYMS: [[i64; 4]; 12] = [
    [-1, -1, 0, 1],
    [-1, -1, 1, 0],
    [-1, 0, 0, -1],
    [-1, 0, 1, 1],
    [0, -1, -1, 0],
    [0, -1, 1, 1],
    [0, 1, -1, -1],
    [0, 1, 1, 0],
    [1, 0, -1, -1],
    [1, 0, 0, 1],
    [1, 1, -1, 0],
    [1, 1, 0, -1],
];

fn mat_vec(m: [i64; 4], p: (i64, i64)) -> (i64, i64) {
    (m[0] * p.0 + m[1] * p.1, m[2] * p.0 + m[3] * p.1)
}

fn mat_det(m: [i64; 4]) -> i64 {
    m[0] * m[3] - m[1] * m[2]
}

/// Group composition: the class index of `SYMS[h] · SYMS[k]` (apply
/// `k` first, then `h`) — the product of two tabulated symmetries is
/// tabulated (asserted by a test).
fn compose(h: u8, k: u8) -> u8 {
    let a = SYMS[h as usize];
    let b = SYMS[k as usize];
    let m = [
        a[0] * b[0] + a[1] * b[2],
        a[0] * b[1] + a[1] * b[3],
        a[2] * b[0] + a[3] * b[2],
        a[2] * b[1] + a[3] * b[3],
    ];
    SYMS.iter()
        .position(|&x| x == m)
        .expect("triangular-lattice symmetry group is closed") as u8
}

/// Test-helper shape: a unit cell keyed by its sorted vertex triple
/// (each vertex a lattice pair `[q, r]`).
#[cfg(test)]
type UnitCell = [[i64; 2]; 3];

/// The canonical rhombus outline (orientation class 9 = identity),
/// CCW in world orientation, four corners: the lattice parallelogram
/// `[0,3]×[0,1]`. 2× shoelace area 6·H; the boundary sides have
/// lattice lengths 3 and 1. Every orientation class is emitted as the
/// image of this outline under its lattice symmetry — reversed when
/// that symmetry mirrors, so the emitted polygon is always CCW — see
/// `Rhombus::corners`. Vertex 0 is the lattice anchor for the
/// non-mirrored classes (mirrored classes reverse the outline, moving
/// the anchor to index 3 — the inset code recovers it there).
const CANONICAL_OUTLINE: [[i64; 2]; 4] = [[0, 0], [3, 0], [3, 1], [0, 1]];

/// The forced dissection: the four children of the inflated (6×2)
/// parent as (orientation class, anchor q, anchor r) at scale 1 —
/// derived by exhaustive enumeration and unique (see module docs and
/// the census test). Children of a class-`c` parent: class
/// `c∘9 = c`, anchor `parent_pos + (s/2)·c(anchor)` — the 2×2 brick,
/// conjugated by the parent's orientation.
const CHILDREN: [(u8, i64, i64); 4] = [(9, 0, 0), (9, 3, 0), (9, 0, 1), (9, 3, 1)];

/// View extent (world units) at which the seed octave increments. The
/// repo's standard ±8×±6 view has extent exactly 20 → depth 2, the
/// right-isosceles presentation convention. (The emitted tile set is
/// depth-invariant for this tiling — the octave only moves the `level`
/// tag and the seed-block granularity.)
const EXTENT_UNIT: f64 = 6.0;

/// A 3×1 rhombus hexiamond on the triangular lattice: orientation
/// class `cls` (one of the 12 lattice symmetries applied to the
/// canonical shape), lattice anchor `(q, r)`, side scale `s` (a power
/// of two ≥ 1; the rhombus spans `3s` along e1 and `s` along e2).
/// Every coordinate in the construction is an integer, so refinement
/// and culling are exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rhombus {
    cls: u8,
    q: i64,
    r: i64,
    s: i64,
}

impl Rhombus {
    /// The four corners in world coordinates (CCW; mirrored classes
    /// reversed so the emitted polygon is always CCW). Lattice point
    /// `(q, r)` maps to world `(q + r/2, H·r)`.
    fn corners(&self) -> [Vec2; 4] {
        let g = SYMS[self.cls as usize];
        let mut pts = [Vec2::new(0.0, 0.0); 4];
        for (i, p) in CANONICAL_OUTLINE.iter().enumerate() {
            let (lq, lr) = mat_vec(g, (p[0] * self.s, p[1] * self.s));
            let (q, r) = (self.q + lq, self.r + lr);
            pts[i] = Vec2::new(q as f64 + 0.5 * r as f64, H * r as f64);
        }
        if mat_det(g) < 0 {
            pts.reverse();
        }
        pts
    }

    /// Polygon outline (CCW, four corners).
    fn poly(&self) -> Polygon {
        Polygon::from_slice(&self.corners())
    }

    /// The tile's world-space bounding box.
    fn aabb(&self) -> BBox {
        let pts = self.corners();
        let mut min = pts[0];
        let mut max = pts[0];
        for p in &pts[1..] {
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
        }
        BBox::new(min, max)
    }

    /// The four substitution children (scale s/2; requires s even).
    /// Rule: conjugate the canonical brick dissection by the parent's
    /// symmetry — child class = parent∘9 = parent, child anchor =
    /// parent anchor + (s/2)·parent-symmetry(canonical anchor). They
    /// tile the parent exactly (verified by an exact unit-cell census
    /// in the tests, for all twelve classes).
    fn children(&self) -> [Rhombus; 4] {
        let s = self.s;
        debug_assert!(s % 2 == 0, "children need an even side scale");
        let h = SYMS[self.cls as usize];
        let half = s / 2;
        CHILDREN.map(|(k, aq, ar)| {
            let (tq, tr) = mat_vec(h, (aq * half, ar * half));
            Rhombus {
                cls: compose(self.cls, k),
                q: self.q + tq,
                r: self.r + tr,
                s: half,
            }
        })
    }

    /// The tile's lattice corners (test helper): the integer
    /// `(q, r)` corners, in emission order (mirrored classes reversed,
    /// matching `corners`).
    #[cfg(test)]
    fn lattice_corners(&self) -> [(i64, i64); 4] {
        let g = SYMS[self.cls as usize];
        let mut pts = [(0i64, 0i64); 4];
        for (i, p) in CANONICAL_OUTLINE.iter().enumerate() {
            let (lq, lr) = mat_vec(g, (p[0] * self.s, p[1] * self.s));
            pts[i] = (self.q + lq, self.r + lr);
        }
        if mat_det(g) < 0 {
            pts.reverse();
        }
        pts
    }

    /// The tile's unit cells (test helper): each of the six unit
    /// triangles of the side-1 rhombus, subdivided into its `6s²`
    /// unit triangles. A unit cell is keyed by its sorted vertex
    /// triple. The count is exactly 6s².
    #[cfg(test)]
    fn cells(&self) -> std::collections::BTreeSet<UnitCell> {
        let g = SYMS[self.cls as usize];
        let s = self.s;
        let mv = |p: [i64; 2]| -> [i64; 2] {
            let (lq, lr) = mat_vec(g, (p[0] * s, p[1] * s));
            [self.q + lq, self.r + lr]
        };
        let mut out = std::collections::BTreeSet::new();
        for c in CANONICAL_CELLS {
            let (a, b, c2) = (mv(c[0]), mv(c[1]), mv(c[2]));
            let u = [(b[0] - a[0]) / s, (b[1] - a[1]) / s];
            let v = [(c2[0] - a[0]) / s, (c2[1] - a[1]) / s];
            debug_assert_eq!(smul_sq((u[0], u[1])), 1, "edge of the side-s triangle");
            debug_assert_eq!(smul_sq((v[0], v[1])), 1, "edge of the side-s triangle");
            let p = |i: i64, j: i64| [a[0] + i * u[0] + j * v[0], a[1] + i * u[1] + j * v[1]];
            for i in 0..s {
                for j in 0..(s - i) {
                    let mut up = [p(i, j), p(i + 1, j), p(i, j + 1)];
                    up.sort();
                    out.insert(up);
                    if i + j <= s - 2 {
                        let mut dn = [p(i + 1, j), p(i, j + 1), p(i + 1, j + 1)];
                        dn.sort();
                        out.insert(dn);
                    }
                }
            }
        }
        out
    }
}

/// Squared lattice length of `(a, b)`: `a² + ab + b²` (the unit
/// directions are exactly the vectors of squared length 1).
#[cfg(test)]
fn smul_sq(d: (i64, i64)) -> i64 {
    d.0 * d.0 + d.0 * d.1 + d.1 * d.1
}

/// The six unit cells of the side-1 rhombus (sorted vertex triples):
/// the three unit squares `(q,0)`, q ∈ {0,1,2}, each split by its
/// anti-diagonal `(q+1,0)–(q,1)`. 2× world area 6·H, i.e. area
/// 6·√3/4 = 3H.
#[cfg(test)]
const CANONICAL_CELLS: [[[i64; 2]; 3]; 6] = [
    [[0, 0], [1, 0], [0, 1]],
    [[1, 0], [0, 1], [1, 1]],
    [[1, 0], [2, 0], [1, 1]],
    [[2, 0], [1, 1], [2, 1]],
    [[2, 0], [3, 0], [2, 1]],
    [[3, 0], [2, 1], [3, 1]],
];

/// Seed rhombi: the prototile-as-block lattice — one side-`2^g`
/// rhombus per block, on the block lattice `⟨3e1, e2⟩·2^g` anchored
/// through the origin, covering `region`. Block indices are found by
/// projecting the region corners onto the block-lattice basis (with a
/// one-block margin), which is sound: a point in block `(i, j)` has
/// basis coordinates `i + α, j + β` with `α, β ∈ [0, 1]`, so the
/// containing block's indices lie within ±1 of any corner's
/// projection.
fn seed_rhombs(region: &BBox, g: u32) -> Vec<Rhombus> {
    let u = 1i64 << g;
    // Block lattice vectors in world coordinates: U = 3u·e1 = (3u, 0),
    // V = u·e2 = (0.5u, u·H).
    let (ux, uy) = (3.0 * u as f64, 0.0);
    let (vx, vy) = (0.5 * u as f64, H * u as f64);
    let det = ux * vy - uy * vx;
    let mut imin = f64::MAX;
    let mut imax = f64::MIN;
    let mut jmin = f64::MAX;
    let mut jmax = f64::MIN;
    for corner in &region.corners() {
        let i = (corner.x * vy - corner.y * vx) / det;
        let j = (ux * corner.y - uy * corner.x) / det;
        imin = imin.min(i);
        imax = imax.max(i);
        jmin = jmin.min(j);
        jmax = jmax.max(j);
    }
    let mut v = Vec::new();
    for j in (jmin.floor() as i64 - 1)..=(jmax.ceil() as i64 + 1) {
        for i in (imin.floor() as i64 - 1)..=(imax.ceil() as i64 + 1) {
            v.push(Rhombus {
                cls: 9,
                q: i * 3 * u,
                r: j * u,
                s: u,
            });
        }
    }
    v
}

/// One deflation step: replace every rhombus by its four children
/// (scale 1/2), keeping only those whose bounding box intersects
/// `region`. Sound: children never leave their parent, so a final tile
/// intersecting the region has its full ancestor chain present —
/// nothing needed is ever dropped.
fn deflate_step(rhombs: &[Rhombus], region: &BBox) -> Vec<Rhombus> {
    let mut out = Vec::with_capacity(rhombs.len() * 4);
    for t in rhombs {
        for kid in t.children() {
            if kid.aabb().intersects(*region) {
                out.push(kid);
            }
        }
    }
    out
}

/// 3×1 rhombus hexiamond tiling (rep-4 substitution with a unique
/// translation-only cover — the generated pattern is a periodic
/// lattice tiling).
pub struct RhombusHexiamondRep4Tiling;

impl Tiling for RhombusHexiamondRep4Tiling {
    fn id(&self) -> &'static str {
        "rhombus-hexiamond-rep-4"
    }

    fn name(&self) -> &'static str {
        "Rhombus hexiamond (3×1 parallelogram)"
    }

    fn description(&self) -> &'static str {
        "Periodic lattice tiling from the unique rep-4 (λ = 2) dissection of the 3×1 rhombus hexiamond — pure translation, edge-to-edge; tiles in 1 orientation."
    }

    fn category(&self) -> TilingCategory {
        TilingCategory::Nonperiodic
    }

    fn params(&self) -> &'static [ParamSpec] {
        &SIMILARITY_PARAMS
    }

    fn generate(&self, params: &ParamSet, query: &Query) -> TilingResult {
        let map = similarity_map(params);
        let inv = map.inverse();
        // The tiling is genuinely periodic: period lattice ⟨3e1, e2⟩
        // in the tiling's own frame, carried through the similarity.
        let periodic = Some([
            map.transform(Vec2::new(3.0, 0.0)),
            map.transform(Vec2::new(0.5, H)),
        ]);
        let meta = SymmetryMeta::new(WallpaperGroup::P2, LatticeKind::Oblique)
            .with_notes("periodic lattice tiling; rep-4 substitution, unique translation-only cover; edge-to-edge; tiles in 1 orientation");
        let fail = |message: &'static str| TilingResult {
            tiles: Vec::new(),
            symmetry: meta,
            periodic,
            message: Some(message),
        };

        // Region in the tiling's own (unit-scale world) coordinates: the
        // axis-aligned box around the inverse image of the four world
        // corners.
        let mut rmin = Vec2::new(f64::MAX, f64::MAX);
        let mut rmax = Vec2::new(f64::MIN, f64::MIN);
        for &corner in &query.region.corners() {
            let q = inv.transform(corner);
            rmin.x = rmin.x.min(q.x);
            rmin.y = rmin.y.min(q.y);
            rmax.x = rmax.x.max(q.x);
            rmax.y = rmax.y.max(q.y);
        }
        let region = BBox::new(rmin, rmax);
        if region.area() <= 1e-12 {
            return fail("empty view");
        }
        // Final rhombi have area exactly 3H ≈ 2.598 in tiling space
        // (six unit triangles; the octave-anchored deflation always
        // lands on unit scale), and the cell-space AABB of a rotated
        // world box is at most ~2× the world area, so this bounds the
        // tile count before any refinement work.
        if region.area() > MAX_TILES as f64 * 2.0 {
            return fail("too many tiles for this view — zoom in");
        }

        // View-independent patch: quantize the seed scale to powers of
        // 2 (one octave per deflation depth) measured from the region
        // *extent* (not its position — panning must not change the
        // octave), and anchor the block lattice through the origin.
        // The emitted tiles are the restriction of one global refined
        // tiling to the query region: panning and resizing only move
        // the culling window. Deflating exactly `depth` times lands
        // the final rhombi on unit scale. (For this tiling the emitted
        // set is in fact depth-invariant — the substitution is pure
        // translation — so crossing an octave changes only the `level`
        // tag and the seed-block granularity.)
        let extent = (rmax - rmin).length();
        if !extent.is_finite() || extent <= 1e-9 {
            return fail("empty view");
        }
        let depth = ((extent / EXTENT_UNIT).log2().ceil().max(0.0) as u32).min(40);

        let mut rhombs = seed_rhombs(&region, depth);
        for _ in 0..depth {
            rhombs = deflate_step(&rhombs, &region);
        }
        if rhombs.is_empty() {
            return fail("empty view");
        }

        // Emit the rhombi as tiles. Monohedral, so `proto` is always
        // 0; `seed` is the orientation class + 1, and the only class
        // the rule reaches is the identity (class 9 → seed 10) — see
        // the module docs.
        let mut tiles = Vec::with_capacity(rhombs.len());
        for t in &rhombs {
            let poly = t.poly().transform(&map);
            if poly.aabb().intersects(query.region) {
                tiles.push(Tile {
                    family: tess_core::tiling::FamilyTag::None,
                    reflected: false,
                    proto: 0,
                    seed: t.cls as u32 + 1,
                    level: depth as u8,
                    poly,
                });
            }
        }

        if tiles.len() > MAX_TILES {
            return fail("too many tiles for this view — zoom in");
        }

        TilingResult {
            tiles,
            symmetry: meta,
            periodic,
            message: None,
        }
    }

    /// D4 `--prototile-insets`: for each emitted rhombus, draw its
    /// four substitution children inside the parent's own frame. The
    /// emitted tile is reconstructed (orientation class from `seed`,
    /// anchor corner from the cell-frame polygon), and the 2× parent
    /// at the lattice origin (same orientation, anchor (0,0)) has its
    /// children rescaled 1/2 about that anchor — an exact cover of the
    /// emitted parent at child scale (the λ×-up trick: `children()`
    /// requires an even side scale).
    fn prototile_insets(&self, tiles: &[Tile], params: &ParamSet) -> Vec<InsetSpec> {
        let map = similarity_map(params);
        let inv = map.inverse();
        let mut out = Vec::new();
        for (i, t) in tiles.iter().enumerate() {
            let cls = (t.seed - 1) as u8;
            let cell = t.poly.transform(&inv);
            // The anchor is the canonical outline's (0,0) corner
            // (index 0); mirrored classes reverse the outline, moving
            // it to index 3.
            let mirrored = mat_det(SYMS[cls as usize]) < 0;
            let a_idx = if mirrored { 3 } else { 0 };
            let a = cell.pts[a_idx];
            // The 2× parent at the lattice origin: same orientation,
            // anchor (0,0) — its children rescaled 1/2 about (0,0) are
            // the canonical unit dissection, translated to `a`.
            let parent = Rhombus { cls, q: 0, r: 0, s: 2 };
            for ch in parent.children() {
                let pts: Vec<Vec2> = ch
                    .poly()
                    .pts
                    .iter()
                    .map(|&p| Vec2::new(a.x + 0.5 * p.x, a.y + 0.5 * p.y))
                    .collect();
                out.push(InsetSpec {
                    parent: i as u32,
                    proto: 0,
                    poly: Polygon::from_slice(&pts).transform(&map),
                });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// Exact census helper over a tile set: multiset of unit cells.
    fn census(rhombs: &[Rhombus]) -> BTreeMap<UnitCell, u32> {
        let mut m = BTreeMap::new();
        for t in rhombs {
            let cells = t.cells();
            assert_eq!(
                cells.len() as i64,
                6 * t.s * t.s,
                "class {} anchor ({},{}) s {}: cells {} != 6s²",
                t.cls,
                t.q,
                t.r,
                t.s,
                cells.len()
            );
            for cell in cells {
                *m.entry(cell).or_insert(0) += 1;
            }
        }
        m
    }

    /// The tabulated symmetries are exactly the 12-element triangular
    /// lattice group: distinct entries, identity at index 9, each of
    /// determinant ±1, each mapping the six unit edge directions to
    /// themselves, closed under `compose`, and the identity fixes
    /// every class (`compose(c, 9) = c` — the reason the brick rule is
    /// a pure translation).
    #[test]
    fn symmetry_table_is_the_triangular_group() {
        let unit: Vec<(i64, i64)> = vec![(1, 0), (0, 1), (1, -1), (-1, 0), (0, -1), (-1, 1)];
        let unit_set: BTreeSet<(i64, i64)> = unit.iter().copied().collect();
        assert_eq!(SYMS.iter().collect::<BTreeSet<_>>().len(), 12, "distinct");
        assert_eq!(SYMS[9], [1, 0, 0, 1], "identity at index 9");
        for g in SYMS {
            assert_eq!(mat_det(g).abs(), 1, "det {g:?}");
            let imgs: BTreeSet<(i64, i64)> = unit.iter().map(|&p| mat_vec(g, p)).collect();
            assert_eq!(imgs, unit_set, "{g:?} preserves unit directions");
        }
        for h in 0..12u8 {
            for k in 0..12u8 {
                let prod = {
                    let a = SYMS[h as usize];
                    let b = SYMS[k as usize];
                    [
                        a[0] * b[0] + a[1] * b[2],
                        a[0] * b[1] + a[1] * b[3],
                        a[2] * b[0] + a[3] * b[2],
                        a[2] * b[1] + a[3] * b[3],
                    ]
                };
                assert!(
                    SYMS.contains(&prod),
                    "product of {h} and {k} ({prod:?}) not in table"
                );
            }
            assert_eq!(compose(h, 9), h, "identity fixes class {h}");
        }
    }

    /// The canonical cells are six distinct unit triangles tiling the
    /// side-1 rhombus, and the side-`s` cell census is exactly 6s²
    /// (the census helper's own contract, checked against the canonical
    /// set at s = 1 and the brick children at s = 2).
    #[test]
    fn canonical_cells_are_six_unit_triangles() {
        let canon: BTreeSet<UnitCell> = CANONICAL_CELLS
            .iter()
            .map(|c| {
                let mut t = *c;
                t.sort();
                t
            })
            .collect();
        assert_eq!(canon.len(), 6, "canonical cell count");
        for cell in &canon {
            // Every canonical cell is a unit triangle: its three edges
            // are unit lattice directions.
            for i in 0..3 {
                let a = cell[i];
                let b = cell[(i + 1) % 3];
                assert_eq!(smul_sq((b[0] - a[0], b[1] - a[1])), 1, "unit edge {cell:?}");
            }
        }
        let unit = Rhombus { cls: 9, q: 0, r: 0, s: 1 };
        assert_eq!(unit.cells(), canon, "side-1 census == canonical set");
    }

    /// The exhaustive rep-4 census (port of the exact-integer Python
    /// enumeration): every placed side-1 rhombus inside the inflated
    /// (6×2) parent across all 12 classes and anchors, and every exact
    /// 4-tile cover. MEASURED: 14 distinct placed rhombi — the 8
    /// right-shear forms (realizations {2, 9}) and the 6 mirror-form
    /// realizations ({0, 11}); exactly ONE cover — the trivial 2×2
    /// brick, four class-9 (identity) children at anchors
    /// (0,0),(3,0),(0,1),(3,1), each with exactly two realizations
    /// (class 9 identity / class 2 = 180°, the same shape by central
    /// symmetry). The mirror-form rhombi never extend to a cover.
    #[test]
    fn rep4_census_is_unique_brick() {
        let key = |t: [[i64; 2]; 3]| -> UnitCell {
            let mut v = t;
            v.sort();
            v
        };
        // The inflated parent: the lattice parallelogram [0,6]×[0,2],
        // 24 unit cells (six unit squares per row pair, anti-diagonal
        // split).
        let mut parent: BTreeSet<UnitCell> = BTreeSet::new();
        for q in 0..6i64 {
            for r in 0..2i64 {
                parent.insert(key([[q, r], [q + 1, r], [q, r + 1]]));
                parent.insert(key([[q + 1, r], [q, r + 1], [q + 1, r + 1]]));
            }
        }
        assert_eq!(parent.len(), 24, "parent cell count");

        // Candidates: every placed rhombus (cell set) inside the
        // parent, for every class and every anchor; record the
        // (class, anchor) realizations producing each placed shape.
        let canon: [[[i64; 2]; 3]; 6] = CANONICAL_CELLS;
        let mut placed: BTreeSet<Vec<UnitCell>> = BTreeSet::new();
        let mut realizations: BTreeMap<Vec<UnitCell>, Vec<(u8, i64, i64)>> = BTreeMap::new();
        for cls in 0..12u8 {
            let g = SYMS[cls as usize];
            let mv = |p: [i64; 2]| -> [i64; 2] {
                let (q, r) = mat_vec(g, (p[0], p[1]));
                [q, r]
            };
            let base: Vec<UnitCell> = canon
                .iter()
                .map(|t| [mv(t[0]), mv(t[1]), mv(t[2])])
                .collect();
            for aq in -8..=8i64 {
                for ar in -4..=4i64 {
                    let mut cells: Vec<UnitCell> = base
                        .iter()
                        .map(|t| key([
                            [t[0][0] + aq, t[0][1] + ar],
                            [t[1][0] + aq, t[1][1] + ar],
                            [t[2][0] + aq, t[2][1] + ar],
                        ]))
                        .collect();
                    // Canonical form: the placed rhombus is a cell SET,
                    // independent of the enumeration order of the
                    // realizing class's canonical triangles.
                    cells.sort();
                    if cells.iter().all(|c| parent.contains(c)) {
                        placed.insert(cells.clone());
                        realizations.entry(cells).or_default().push((cls, aq, ar));
                    }
                }
            }
        }
        assert_eq!(placed.len(), 14, "distinct placed rhombi inside the parent");

        // Realization structure: every placed rhombus has exactly two
        // realizations, and the class pair is {2, 9} (right-shear
        // form) or {0, 11} (mirror form).
        let mut n_rect = 0usize;
        let mut n_shear = 0usize;
        for (_cells, rs) in &realizations {
            assert_eq!(rs.len(), 2, "every placed rhombus has 2 realizations");
            let mut classes: Vec<u8> = rs.iter().map(|&(c, _, _)| c).collect();
            classes.sort();
            match classes.as_slice() {
                [2, 9] => n_rect += 1,
                [0, 11] => n_shear += 1,
                other => panic!("unexpected realization classes {other:?}"),
            }
        }
        assert_eq!(n_rect, 8, "right-shear forms");
        assert_eq!(n_shear, 6, "mirror forms");

        // Exact covers: 4-subsets of the placed cell sets, pairwise
        // disjoint, union == parent.
        let cands: Vec<&Vec<UnitCell>> = placed.iter().collect();
        let mut covers: Vec<[&Vec<UnitCell>; 4]> = Vec::new();
        for i in 0..cands.len() {
            for j in (i + 1)..cands.len() {
                if cands[i].iter().any(|c| cands[j].contains(c)) {
                    continue;
                }
                for k in (j + 1)..cands.len() {
                    if cands[i].iter().any(|c| cands[k].contains(c))
                        || cands[j].iter().any(|c| cands[k].contains(c))
                    {
                        continue;
                    }
                    for l in (k + 1)..cands.len() {
                        if cands[i].iter().any(|c| cands[l].contains(c))
                            || cands[j].iter().any(|c| cands[l].contains(c))
                            || cands[k].iter().any(|c| cands[l].contains(c))
                        {
                            continue;
                        }
                        let union: BTreeSet<UnitCell> = cands[i]
                            .iter()
                            .chain(cands[j])
                            .chain(cands[k])
                            .chain(cands[l])
                            .copied()
                            .collect();
                        if union == parent {
                            covers.push([cands[i], cands[j], cands[k], cands[l]]);
                        }
                    }
                }
            }
        }
        assert_eq!(covers.len(), 1, "exactly one exact cover (the brick)");

        // The unique cover: four right-shear forms, class-9 anchors
        // the 2×2 brick, class-2 anchors the centrally-symmetric
        // alternative, two realizations per child.
        let cover = covers[0];
        let mut anchors9: Vec<(i64, i64)> = Vec::new();
        let mut anchors2: Vec<(i64, i64)> = Vec::new();
        for cells in cover {
            let rs = &realizations[cells];
            assert_eq!(rs.len(), 2, "cover child realization count");
            for &(cls, aq, ar) in rs {
                match cls {
                    9 => anchors9.push((aq, ar)),
                    2 => anchors2.push((aq, ar)),
                    other => panic!("cover child of class {other}"),
                }
            }
        }
        anchors9.sort();
        anchors2.sort();
        assert_eq!(
            anchors9,
            vec![(0, 0), (0, 1), (3, 0), (3, 1)],
            "brick anchors (class-9 realization)"
        );
        assert_eq!(
            anchors2,
            vec![(3, 1), (3, 2), (6, 1), (6, 2)],
            "brick anchors (class-2 = 180° realization)"
        );
        // No mirror-form rhombus participates in the cover: the cover
        // is homochiral (right-shear only).
        for cells in cover {
            let classes: BTreeSet<u8> = realizations[cells].iter().map(|&(c, _, _)| c).collect();
            assert_eq!(classes, [2u8, 9].into_iter().collect(), "cover child is right-shear");
        }
    }

    /// The pinned brick rule tiles the inflated parent of every class
    /// exactly: for all 12 classes at scales 2/4/8, the children's
    /// unit-cell census equals the parent's, each cell exactly once —
    /// and every child keeps the parent's class (the orientation
    /// matrix is 4·I: pure translation).
    #[test]
    fn substitution_is_exact_for_every_class() {
        for cls in 0..12u8 {
            for s in [2i64, 4, 8] {
                let parent = Rhombus { cls, q: 3, r: -2, s };
                let want = parent.cells();
                let kids = parent.children();
                assert!(
                    kids.iter().all(|k| k.cls == cls),
                    "cls {cls} s{s}: child class drift (orientation matrix must be 4·I)"
                );
                let cov = census(&kids);
                assert_eq!(cov.len(), want.len(), "cls {cls} s{s}: covered cell count");
                assert!(cov.values().all(|&n| n == 1), "cls {cls} s{s}: overlap/gap");
                assert_eq!(
                    cov.keys().copied().collect::<BTreeSet<_>>(),
                    want,
                    "cls {cls} s{s}: census set"
                );
            }
        }
    }

    /// The rule's own dissection of the canonical (class-9) parent is
    /// the measured unique cover: the children's cell sets are exactly
    /// the four brick cells of the census, at anchors
    /// (0,0),(3,0),(0,1),(3,1).
    #[test]
    fn brick_rule_matches_the_census_cover() {
        let parent = Rhombus { cls: 9, q: 0, r: 0, s: 2 };
        let kids = parent.children();
        let mut anchors: Vec<(i64, i64)> = kids.iter().map(|k| (k.q, k.r)).collect();
        anchors.sort();
        assert_eq!(anchors, vec![(0, 0), (0, 1), (3, 0), (3, 1)], "brick anchors");
        assert!(kids.iter().all(|k| k.cls == 9 && k.s == 1), "children class/scale");
        let cov = census(&kids);
        assert_eq!(cov.len(), 24, "parent cell count");
        assert!(cov.values().all(|&n| n == 1), "exact cover");
        // The four children tile [0,6]×[0,2]: the expected census is
        // the independent square×anti-diagonal decomposition.
        let mut want: BTreeSet<UnitCell> = BTreeSet::new();
        for q in 0..6i64 {
            for r in 0..2i64 {
                let mut a = [[q, r], [q + 1, r], [q, r + 1]];
                a.sort();
                want.insert(a);
                let mut b = [[q + 1, r], [q, r + 1], [q + 1, r + 1]];
                b.sort();
                want.insert(b);
            }
        }
        assert_eq!(cov.keys().copied().collect::<BTreeSet<_>>(), want, "census set");
    }

    /// The expected unit-cell census of a class-9 rhombus at anchor
    /// `(q0, r0)` and scale `s`: the lattice parallelogram
    /// `[q0, q0+3s]×[r0, r0+s]` split into unit squares, each by its
    /// anti-diagonal. Derived independently of `cells()`.
    #[cfg(test)]
    fn parallelogram_cells(q0: i64, r0: i64, s: i64) -> BTreeSet<UnitCell> {
        let mut out = BTreeSet::new();
        for q in q0..q0 + 3 * s {
            for r in r0..r0 + s {
                let mut a = [[q, r], [q + 1, r], [q, r + 1]];
                a.sort();
                out.insert(a);
                let mut b = [[q + 1, r], [q, r + 1], [q + 1, r + 1]];
                b.sort();
                out.insert(b);
            }
        }
        out
    }

    /// The growth battery: one seed block (a single side-`2^g`
    /// rhombus) deflated `g` times follows `4^g` tiles per block,
    /// uniform class 9, conserved 2× area, and the *same* perfect
    /// unit-cell census at every generation (the block's own
    /// parallelogram cells, independently derived), landing at unit
    /// scale.
    #[test]
    fn seed_block_growth_laws() {
        for g in 0..=5u32 {
            let u = 1i64 << g;
            let mut rhombs = vec![Rhombus { cls: 9, q: 0, r: 0, s: u }];
            let area2: i64 = u * u; // Σ s² at generation 0 (× 3H world area)
            let want = parallelogram_cells(0, 0, u);
            for gen in 0..=g {
                if gen > 0 {
                    let mut next = Vec::with_capacity(rhombs.len() * 4);
                    for t in &rhombs {
                        next.extend(t.children());
                    }
                    rhombs = next;
                }
                assert_eq!(rhombs.len(), 4usize.pow(gen), "gen {g}/{gen}: count law 4^g");
                assert!(
                    rhombs.iter().all(|t| t.cls == 9),
                    "gen {g}/{gen}: class drift (pure translation)"
                );
                let a2: i64 = rhombs.iter().map(|t| t.s * t.s).sum();
                assert_eq!(a2, area2, "gen {g}/{gen}: total s² changed");
                let cov = census(&rhombs);
                assert_eq!(cov.len(), want.len(), "gen {g}/{gen}: census size");
                assert!(cov.values().all(|&n| n == 1), "gen {g}/{gen}: overlap/gap");
                assert_eq!(
                    cov.keys().copied().collect::<BTreeSet<_>>(),
                    want,
                    "gen {g}/{gen}: census set"
                );
            }
            assert!(rhombs.iter().all(|t| t.s == 1), "final scale must be 1");
        }
    }

    /// The block lattice tiles the plane exactly once: a 3×3 window of
    /// side-2 blocks (depth 1, four unit rhombi per block) — every
    /// unit cell of `[0,18]×[0,6]` covered exactly once, compared to
    /// the independently derived parallelogram census.
    #[test]
    fn block_lattice_tiles_plane() {
        let g = 1u32;
        let u = 1i64 << g;
        let mut rhombs = Vec::new();
        for bj in 0..3i64 {
            for bi in 0..3i64 {
                let mut block = vec![Rhombus {
                    cls: 9,
                    q: bi * 3 * u,
                    r: bj * u,
                    s: u,
                }];
                for _ in 0..g {
                    let mut next = Vec::new();
                    for t in &block {
                        next.extend(t.children());
                    }
                    block = next;
                }
                rhombs.extend(block);
            }
        }
        let cov = census(&rhombs);
        let want = parallelogram_cells(0, 0, 3 * u);
        assert_eq!(cov.len(), want.len(), "plane window census size");
        assert!(cov.values().all(|&n| n == 1), "plane lattice: a cell is covered twice");
        assert_eq!(
            cov.keys().copied().collect::<BTreeSet<_>>(),
            want,
            "plane window census set"
        );
        assert_eq!(
            rhombs.len(),
            9 * 4usize.pow(g),
            "plane window tile count (9 blocks × 4^g)"
        );
    }

    /// T-junction census: (edge, foreign corner) incidences — interior
    /// lattice points of a tile's outline edges that are corners of
    /// some other tile. The brick dissection is edge-to-edge (the
    /// children's long edges are exactly the parent's long-edge
    /// halves; their short edges exactly the parent's short edges),
    /// and the emitted unit lattice is edge-to-edge too (tile corners
    /// all sit at q ≡ 0 mod 3; no other corner lands inside an edge).
    /// MEASURED: 0 everywhere.
    #[test]
    fn t_junctions_census_is_zero() {
        fn tjunc_count(rhombs: &[Rhombus]) -> usize {
            let all: BTreeSet<(i64, i64)> = rhombs
                .iter()
                .flat_map(|t| t.lattice_corners().into_iter())
                .collect();
            let mut n = 0usize;
            for t in rhombs {
                let pts = t.lattice_corners();
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                    let (dq, dr) = (b.0 - a.0, b.1 - a.1);
                    // Interior lattice points of the segment: step by
                    // the primitive direction (gcd-reduced).
                    let gcd = gcd(dq.abs(), dr.abs());
                    let (sq, sr) = (dq / gcd, dr / gcd);
                    for k in 1..gcd {
                        if all.contains(&(a.0 + k * sq, a.1 + k * sr)) {
                            n += 1;
                        }
                    }
                }
            }
            n
        }
        fn gcd(a: i64, b: i64) -> i64 {
            if b == 0 {
                a.max(1)
            } else {
                gcd(b, a % b)
            }
        }

        // the rule's own dissection, all twelve parent classes, scales 2/4
        for cls in 0..12u8 {
            for s in [2i64, 4] {
                let parent = Rhombus { cls, q: 3, r: -2, s };
                assert_eq!(tjunc_count(&parent.children()), 0, "cls {cls} s{s}: rule dissection");
            }
        }

        // the seed-block ladder, generations 0–4 (seed at scale 2^4)
        let u = 1i64 << 4;
        let mut rhombs = vec![Rhombus { cls: 9, q: 0, r: 0, s: u }];
        for gen in 0..=4 {
            assert_eq!(tjunc_count(&rhombs), 0, "gen {gen}: T-junction census");
            if gen < 4 {
                let mut next = Vec::with_capacity(rhombs.len() * 4);
                for t in &rhombs {
                    next.extend(t.children());
                }
                rhombs = next;
            }
        }

        // the emitted unit lattice: rhombi anchored at every (3k, l)
        let mut lattice = Vec::new();
        for l in 0..6i64 {
            for k in 0..6i64 {
                lattice.push(Rhombus { cls: 9, q: 3 * k, r: l, s: 1 });
            }
        }
        assert_eq!(tjunc_count(&lattice), 0, "emitted unit lattice");
    }

    /// Bit-exact tile identity: same seed and identical vertex bits.
    fn tile_key(tile: &Tile) -> (u32, Vec<u64>) {
        let mut bits = Vec::with_capacity(tile.poly.pts.len() * 2);
        for p in &tile.poly.pts {
            bits.push(p.x.to_bits());
            bits.push(p.y.to_bits());
        }
        (tile.seed, bits)
    }

    /// The patch is view-independent: growing, panning or zooming the
    /// view only moves the culling window over one fixed global
    /// tiling. For this tiling the invariance is *across* octaves too
    /// — the substitution is pure translation, so the emitted unit
    /// rhombi are the same at every depth (the extent-dependent octave
    /// only moves the `level` tag and the seed-block granularity). The
    /// base/grown/zoomed/panned extents all sit in the octave
    /// (12, 24]; the cross-octave views (extent 10 → depth 1, extent
    /// 40 → depth 3) must agree on the overlap bit-for-bit.
    #[test]
    fn patch_is_stable_under_view_changes() {
        let t = RhombusHexiamondRep4Tiling;
        let p = ParamSet::default_for(t.params());
        let base = t.generate(&p, &Query { region: BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)) });
        assert!(base.message.is_none(), "{:?}", base.message);
        let grown = t.generate(&p, &Query { region: BBox::new(v2(-8.4, -6.3), v2(8.4, 6.3)) });
        let panned = t.generate(&p, &Query { region: BBox::new(v2(-7.5, -5.5), v2(8.5, 6.5)) });
        let zoomed = t.generate(
            &p,
            &Query { region: BBox::new(v2(-8.0 / 1.3, -6.0 / 1.3), v2(8.0 / 1.3, 6.0 / 1.3)) },
        );

        let base_keys: std::collections::HashSet<(u32, Vec<u64>)> =
            base.tiles.iter().map(tile_key).collect();
        let zoomed_keys: std::collections::HashSet<(u32, Vec<u64>)> =
            zoomed.tiles.iter().map(tile_key).collect();
        let grown_keys: std::collections::HashSet<(u32, Vec<u64>)> =
            grown.tiles.iter().map(tile_key).collect();
        for k in &base_keys {
            assert!(grown_keys.contains(k), "grow: tile changed when the view grew");
        }
        for k in &zoomed_keys {
            assert!(base_keys.contains(k), "zoom: tile changed when the view changed");
        }
        let overlap = t.generate(
            &p,
            &Query { region: BBox::new(v2(-7.45, -5.45), v2(7.95, 5.95)) },
        );
        let panned_keys: std::collections::HashSet<(u32, Vec<u64>)> =
            panned.tiles.iter().map(tile_key).collect();
        for tile in &overlap.tiles {
            let k = tile_key(tile);
            assert!(base_keys.contains(&k), "pan: overlap tile missing/changed in base view");
            assert!(panned_keys.contains(&k), "pan: overlap tile missing/changed in panned view");
        }
        assert!(!overlap.tiles.is_empty(), "pan: overlap view produced no tiles");

        // Cross-octave: depth 1 (extent 10) ⊆ depth 2 (extent 20) ⊆
        // depth 3 (extent 40), bit-for-bit on the shared window.
        let fine = t.generate(&p, &Query { region: BBox::new(v2(-16.0, -12.0), v2(16.0, 12.0)) });
        assert!(fine.message.is_none(), "{:?}", fine.message);
        let coarse = t.generate(&p, &Query { region: BBox::new(v2(-4.0, -3.0), v2(4.0, 3.0)) });
        assert!(coarse.message.is_none(), "{:?}", coarse.message);
        let fine_keys: std::collections::HashSet<(u32, Vec<u64>)> =
            fine.tiles.iter().map(tile_key).collect();
        let coarse_keys: std::collections::HashSet<(u32, Vec<u64>)> =
            coarse.tiles.iter().map(tile_key).collect();
        for k in &base_keys {
            assert!(fine_keys.contains(k), "cross-octave: base tile missing at depth 3");
        }
        for k in &coarse_keys {
            assert!(base_keys.contains(k), "cross-octave: depth-1 tile missing at depth 2");
        }
    }

    /// The octave-anchored deflation always lands exactly on unit
    /// scale: every emitted rhombus has area 3H at default params, and
    /// the only orientation class the rule reaches (identity, class 9
    /// → seed 10) is what "pattern" mode sees.
    #[test]
    fn emitted_tiles_are_unit_scale() {
        let t = RhombusHexiamondRep4Tiling;
        let p = ParamSet::default_for(t.params());
        let r = t.generate(&p, &Query { region: BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)) });
        assert!(r.message.is_none(), "{:?}", r.message);
        assert!(!r.tiles.is_empty());
        let mut seeds = BTreeSet::new();
        for tile in &r.tiles {
            let a = tile.poly.area();
            assert!(
                (a - 3.0 * H).abs() < 1e-9,
                "tile area {a} != 3H (unit 3×1 rhombus at default params)"
            );
            seeds.insert(tile.seed);
        }
        assert_eq!(seeds, [10u32].into_iter().collect(), "want seed 10 only");
    }

    /// Determinism pins: two independent generations at the default view
    /// are bit-identical; the FNV-1a signature of the emitted tile
    /// serialization is stable (measured values pinned in the landing
    /// report).
    #[test]
    fn determinism_pins() {
        let t = RhombusHexiamondRep4Tiling;
        let p = ParamSet::default_for(t.params());
        let q = Query { region: BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)) };
        let a = t.generate(&p, &q);
        let b = t.generate(&p, &q);
        assert_eq!(a.tiles.len(), b.tiles.len(), "tile count differs");
        let mut fnv_a: u64 = 0xcbf29ce484222325;
        let mut fnv_b: u64 = 0xcbf29ce484222325;
        for (ta, tb) in a.tiles.iter().zip(b.tiles.iter()) {
            assert_eq!(ta.poly.pts, tb.poly.pts, "tile geometry differs");
            assert_eq!(ta.seed, tb.seed, "tile seed differs");
            assert_eq!(ta.proto, tb.proto, "tile proto differs");
            for p in &ta.poly.pts {
                for v in [p.x.to_bits(), p.y.to_bits()] {
                    fnv_a ^= v as u64;
                    fnv_a = fnv_a.wrapping_mul(0x100000001b3);
                    fnv_b ^= v as u64;
                    fnv_b = fnv_b.wrapping_mul(0x100000001b3);
                }
            }
        }
        assert_eq!(fnv_a, fnv_b, "re-generation FNV differs");
        assert_eq!(
            fnv_a, 0xc07874bc9a452e85,
            "default-view tile-serialization FNV pin"
        );
        println!("default-view tile-serialization FNV: {fnv_a:016x}");
    }

    /// Distinctness: rasterized outline ink of this card differs from
    /// every one of the eleven existing reptile cards at the same view.
    /// Measured pixel-difference fractions; the floor below is set under
    /// the measured minimum (values recorded in the landing report).
    #[test]
    fn distinctness_vs_existing_reptiles() {
        use crate::tests::test_registry;
        const W: usize = 240;
        const H: usize = 240;
        let region = BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0));
        let ids = [
            "armchair",
            "chair",
            "octiamond-reptile",
            "sphinx",
            "p-pentomino",
            "pregnant-chair",
            "tangram",
            "pentiamond-ac-factor-2",
            "pentiamond-ac-factor-3",
            "pentiamond-ad-factor-2",
            "right-isosceles-rep-4",
        ];
        // stroke polygon edges onto W×H ink mask (1-pixel round stroke)
        fn paint(tiles: &[Tile], region: &BBox) -> Vec<u8> {
            let sx = (region.max.x - region.min.x) / W as f64;
            let sy = (region.max.y - region.min.y) / H as f64;
            let rad = 1.0;
            let mut ink = vec![0u8; W * H];
            for tile in tiles {
                let pts = &tile.poly.pts;
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                    let (dx, dy) = (b.x - a.x, b.y - a.y);
                    let len2 = dx * dx + dy * dy;
                    let xlo = (((a.x.min(b.x) - region.min.x) / sx - rad - 1.0).max(0.0)).floor() as i64;
                    let xhi = (((a.x.max(b.x) - region.min.x) / sx + rad + 1.0).min(W as f64 - 1.0)).floor() as i64;
                    let ylo = (((a.y.min(b.y) - region.min.y) / sy - rad - 1.0).max(0.0)).floor() as i64;
                    let yhi = (((a.y.max(b.y) - region.min.y) / sy + rad + 1.0).min(H as f64 - 1.0)).floor() as i64;
                    for py in ylo..=yhi {
                        for px in xlo..=xhi {
                            if px < 0 || px >= W as i64 || py < 0 || py >= H as i64 {
                                continue;
                            }
                            let wx = region.min.x + (px as f64 + 0.5) * sx;
                            let wy = region.min.y + (py as f64 + 0.5) * sy;
                            let t = if len2 == 0.0 {
                                0.0
                            } else {
                                (((wx - a.x) * dx + (wy - a.y) * dy) / len2).clamp(0.0, 1.0)
                            };
                            let qx = a.x + t * dx - wx;
                            let qy = a.y + t * dy - wy;
                            if qx * qx + qy * qy <= rad * rad {
                                ink[py as usize * W + px as usize] = 1;
                            }
                        }
                    }
                }
            }
            ink
        }

        let reg = test_registry();
        let new_t = reg.get("rhombus-hexiamond-rep-4").expect("registered");
        let params = ParamSet::default_for(new_t.params());
        let new_ink = paint(&new_t.generate(&params, &Query { region }).tiles, &region);
        let mut min_frac = f64::MAX;
        for id in ids {
            let t = reg.get(id).expect("existing reptile card registered");
            let ink = paint(&t.generate(&params, &Query { region }).tiles, &region);
            let diff = new_ink.iter().zip(&ink).filter(|(a, b)| a != b).count();
            let frac = diff as f64 / (W * H) as f64;
            println!("distinctness vs {id}: {frac:.4} ({diff} px)");
            min_frac = min_frac.min(frac);
        }
        println!("measured distinctness floor (minimum fraction): {min_frac:.4}");
        assert!(
            min_frac > 0.04,
            "rhombus-hexiamond-rep-4 is not distinct enough from an existing reptile card \
             (minimum outline raster difference {min_frac:.4} <= floor 0.04)"
        );
    }
}