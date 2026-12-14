//! (1,1,1,2) 3-triangle trapezoid rep-4 reptile — the λ = 2
//! substitution tiling whose unique dissection mixes orientations, so
//! the generated pattern is limit-periodic (the sphinx convention,
//! not the rhombus hexiamond's pure-translation "periodic" override).
//!
//! The prototile is the *3-triangle trapezoid* of the triangular
//! lattice: the isosceles trapezoid with side lengths (1, 1, 1, 2)
//! made of three unit lattice triangles, lattice outline
//! `(0,0),(1,0),(1,1),(0,2)` (world area 3H/2, H = √3/2). It is the
//! classic published rep-tile: rep-n² for every n (Wikipedia's rep-tile
//! article, citing Niţică 2003, "Rep-tiles revisited"); this module
//! pins the rep-4 rule by exhaustive enumeration.
//!
//! **The rule is forced.** An exhaustive enumeration (exact integer
//! arithmetic — the Python batteries in `.scratch/reptile-batch2/`,
//! mirrored by the census test below) of all exact covers of the
//! inflated (2×) parent by four side-1 trapezoi in all 12 lattice
//! orientations and all anchor positions finds 18 distinct placed
//! unit trapezoi inside the parent — each with exactly two
//! realizations, pairing a class `g` with its mirror pair
//! `compose(g, 8)` (the trapezoid is achiral, so mirror placements are
//! the same shape) — and exactly **one** cover: the children at
//! classes {3, 6, 7, 9}, anchors (2,0),(0,4),(0,0),(0,1) at half
//! scale, conjugated by the parent's orientation. The canonical pin
//! takes the largest-class realization of each mirror pair.
//!
//! **Seed block.** Two trapezoids per block, on the block lattice
//! `⟨u·e1, 3u·e2⟩` (u = 2^g): the side-`u` tiles (class 2, anchor
//! `(u, 3u)`) and (class 8, anchor `(0, 2u)`) tile the lattice
//! rectangle `[0,u]×[0,3u]` exactly — a unique 2-tile cover, verified
//! at u ∈ {1,2,4,8}. Per block the census is `2·4^g` tiles; the
//! block's area `3u²H` is conserved at every generation.
//!
//! **Limit-periodic, honestly.** The substitution mixes orientations:
//! the children of a class-`c` parent are `compose(c, {3,6,7,9})`,
//! the orientation set grows (one deflation from the seed reaches 6
//! classes, two reach all 12), and the shape-class (mirror-orbit)
//! substitution matrix is `2·N` with `N` integral and primitive (N²
//! all-positive) and irreducible — emphatically not `4·I` as in the
//! rhombus hexiamond's pure-translation rule. The honest
//! translational classification is therefore **"limit-periodic"**:
//! `rep_tile()`'s default stands, with `periodic: None` and
//! `WallpaperGroup::P1` (the sphinx convention).
//!
//! **T-junction census (measured, not assumed).** The rule dissection
//! itself is edge-to-edge: 0 (edge, foreign corner) incidences for
//! all twelve parent classes at scales 2 and 4, and 0 for a single
//! block at every generation 0–4. Across the block lattice the
//! picture is mixed: the vertical block interfaces (the lines
//! `q = k·u` between horizontally adjacent blocks) carry T-junction
//! incidences — 2·2^g per interface (two-block window, g = 0..2),
//! 12·2^g on a 3×3 window — while the horizontal interfaces
//! (`r = 3k·u`) are edge-to-edge (0). The generated pattern is
//! therefore *not* globally edge-to-edge; the card's symmetry notes
//! say so.
//!
//! **Chirality.** The trapezoid is achiral (isosceles — mirror axis
//! through the parallel-side midpoints). Every placed child cell set
//! has exactly two realizations, a mirror pair; the canonical pin
//! takes the largest-class realization of each pair. `reflected` is
//! always false (an achiral tile has no reflected copies to emit).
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
//! **Emission** follows the repo's finite-depth approximant convention
//! (sphinx.rs / right_isosceles_rep_4.rs / rhombus_hexiamond_rep_4.rs):
//! blocks are anchored through the origin and the seed scale is
//! quantized to powers of 2 measured from the region *extent*, not its
//! position. Unlike the rhombus hexiamond, the emitted set is *not*
//! depth-invariant — the orientation classes grow with depth — so the
//! octave only moves the `level` tag and the refinement granularity
//! (the within-octave patch stability test pins the culling-window
//! behavior).
//!
//! **Coloring.** Monohedral, so `proto` is always 0; `seed` is the
//! orientation class + 1 (1..=12), which makes the growing orientation
//! set visible in "pattern" mode.
//!
//! **Laws asserted on the integer grid** (tests): the symmetry table
//! is the 12-element triangular group with identity at index 9; the
//! canonical cells are three distinct unit triangles and the side-`s`
//! census is exactly 3s²; the exhaustive rep-4 census (18 placed
//! trapezoi, mirror-pair realizations, one unique cover equal to the
//! pinned children); the children rule tiles a parent of every class
//! at scales 2/4/8 exactly (unit-cell census); the seed block tiles
//! `[0,u]×[0,3u]` exactly and follows the growth laws (`2·4^g` per
//! block, conserved area, the same perfect census at every generation,
//! final scale exactly 1); the orientation set grows (6 classes at one
//! deflation, all 12 at two); the shape-class matrix is the measured
//! mixed, irreducible, primitive matrix; the block lattice tiles a
//! plane window exactly once; the T-junction census (0 in the rule
//! dissection and the single-block ladder; 2·2^g per vertical block
//! interface, 0 per horizontal one); bit-exact identity under
//! grow/pan/zoom within an octave; unit-scale emission; determinism;
//! and outline-raster distinctness from all twelve existing reptile
//! cards.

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
/// are the reflections — index 8 is the mirror that pairs each
/// orientation class with its achiral twin). Every entry maps the six
/// unit edge directions to themselves. (Same table as `sphinx.rs`.)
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

/// The canonical trapezoid outline (orientation class 9 = identity),
/// CCW in world orientation, four corners: the lattice trapezoid
/// `(0,0),(1,0),(1,1),(0,2)` — sides (1, 1, 1, 2), 2× shoelace area
/// 3 (lattice), world area 3H/2. Every orientation class is emitted as
/// the image of this outline under its lattice symmetry — reversed
/// when that symmetry mirrors, so the emitted polygon is always CCW —
/// see `Trap::corners`. Vertex 0 is the lattice anchor for the
/// non-mirrored classes (mirrored classes reverse the outline, moving
/// the anchor to index 3 — the inset code recovers it there).
const CANONICAL_OUTLINE: [[i64; 2]; 4] = [[0, 0], [1, 0], [1, 1], [0, 2]];

/// The forced dissection: the four children of the inflated (2×)
/// parent as (orientation class, anchor q, anchor r) at scale 1 —
/// derived by exhaustive enumeration and unique (see module docs and
/// the census test). Children of a class-`c` parent: class
/// `compose(c, k)`, anchor `parent_pos + (s/2)·c_sym(anchor)` — the
/// canonical dissection, conjugated by the parent's orientation. The
/// pinned classes {3, 6, 7, 9} are the largest-class realization of
/// each of the four mirror pairs the census found ({2,3}, {0,6},
/// {1,7}, {8,9}).
const CHILDREN: [(u8, i64, i64); 4] = [(3, 2, 0), (6, 0, 4), (7, 0, 0), (9, 0, 1)];

/// View extent (world units) at which the seed octave increments. The
/// repo's standard ±8×±6 view has extent exactly 20 → depth 2, the
/// right-isosceles presentation convention.
const EXTENT_UNIT: f64 = 6.0;

/// A (1,1,1,2) trapezoid on the triangular lattice: orientation class
/// `cls` (one of the 12 lattice symmetries applied to the canonical
/// shape), lattice anchor `(q, r)`, side scale `s` (a power of two ≥
/// 1). Every coordinate in the construction is an integer, so
/// refinement and culling are exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Trap {
    cls: u8,
    q: i64,
    r: i64,
    s: i64,
}

impl Trap {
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
    /// Rule: conjugate the canonical dissection by the parent's
    /// symmetry — child class = compose(parent, k), child anchor =
    /// parent anchor + (s/2)·parent-symmetry(canonical anchor). They
    /// tile the parent exactly (verified by an exact unit-cell census
    /// in the tests, for all twelve classes at scales 2/4/8).
    fn children(&self) -> [Trap; 4] {
        let s = self.s;
        debug_assert!(s % 2 == 0, "children need an even side scale");
        let h = SYMS[self.cls as usize];
        let half = s / 2;
        CHILDREN.map(|(k, aq, ar)| {
            let (tq, tr) = mat_vec(h, (aq * half, ar * half));
            Trap {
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

    /// The tile's unit cells (test helper): each of the three unit
    /// triangles of the side-1 trapezoid, subdivided into its `3s²`
    /// unit triangles. A unit cell is keyed by its sorted vertex
    /// triple. The count is exactly 3s².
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

/// The three unit cells of the side-1 trapezoid (sorted vertex
/// triples): the lower triangle `(0,0)(1,0)(0,1)`, the upper triangle
/// `(0,1)(0,2)(1,1)`, and the middle triangle `(1,0)(1,1)(0,1)`.
/// 2× world area 3·H/2, i.e. area 3√3/4 = 3H/2.
#[cfg(test)]
const CANONICAL_CELLS: [[[i64; 2]; 3]; 3] = [
    [[0, 0], [1, 0], [0, 1]],
    [[0, 1], [0, 2], [1, 1]],
    [[1, 0], [1, 1], [0, 1]],
];

/// The seed trapezoids: the prototile-as-block lattice — two
/// side-`2^g` trapezoi per block, on the block lattice
/// `⟨u·e1, 3u·e2⟩` anchored through the origin, covering `region`.
/// Block indices are found by projecting the region corners onto the
/// block-lattice basis (with a one-block margin), which is sound: a
/// point in block `(i, j)` has basis coordinates `i + α, j + β` with
/// `α, β ∈ [0, 1]`, so the containing block's indices lie within ±1 of
/// any corner's projection.
fn seed_traps(region: &BBox, g: u32) -> Vec<Trap> {
    let u = 1i64 << g;
    // Block lattice vectors in world coordinates: U = u·e1 = (u, 0),
    // V = 3u·e2 = (1.5u, 3u·H).
    let (ux, uy) = (u as f64, 0.0);
    let (vx, vy) = (1.5 * u as f64, 3.0 * H * u as f64);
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
            for (cls, aq, ar) in SEED_UNITS {
                v.push(Trap {
                    cls,
                    q: i * u + aq * u,
                    r: j * 3 * u + ar * u,
                    s: u,
                });
            }
        }
    }
    v
}

/// Seed units: the unique 2-tile cover of the lattice rectangle
/// `[0,u]×[0,3u]` — (class 2, anchor `(u, 3u)`) and (class 8, anchor
/// `(0, 2u)`), both at side scale `u`. Verified exact at
/// u ∈ {1,2,4,8} (unit-cell census in the tests).
const SEED_UNITS: [(u8, i64, i64); 2] = [(2, 1, 3), (8, 0, 2)];

/// One deflation step: replace every trapezoid by its four children
/// (scale 1/2), keeping only those whose bounding box intersects
/// `region`. Sound: children never leave their parent, so a final tile
/// intersecting the region has its full ancestor chain present —
/// nothing needed is ever dropped.
fn deflate_step(traps: &[Trap], region: &BBox) -> Vec<Trap> {
    let mut out = Vec::with_capacity(traps.len() * 4);
    for t in traps {
        for kid in t.children() {
            if kid.aabb().intersects(*region) {
                out.push(kid);
            }
        }
    }
    out
}

/// (1,1,1,2) 3-triangle trapezoid rep-4 reptile (unique mixed-orientation
/// dissection, λ = 2, limit-periodic).
pub struct Rep4TrapezoidTiling;

impl Tiling for Rep4TrapezoidTiling {
    fn id(&self) -> &'static str {
        "rep-4-trapezoid"
    }

    fn name(&self) -> &'static str {
        "Trapezoid (rep-4, 3-triangle)"
    }

    fn description(&self) -> &'static str {
        "Limit-periodic substitution tiling from the unique rep-4 (λ = 2) dissection of the (1,1,1,2) 3-triangle trapezoid — mixed orientations; tiles in up to 12 orientations."
    }

    fn category(&self) -> TilingCategory {
        TilingCategory::Nonperiodic
    }

    fn params(&self) -> &'static [ParamSpec] {
        &SIMILARITY_PARAMS
    }

    fn generate(&self, params: &ParamSet, query: &Query) -> TilingResult {
        // Limit-periodic: the substitution mixes orientations (the
        // shape-class matrix is mixed and primitive, not 4·I), so no
        // period lattice is declared — the sphinx convention.
        let meta = SymmetryMeta::new(WallpaperGroup::P1, LatticeKind::None)
            .with_notes("limit-periodic; rep-4 substitution, unique cover; rule dissection edge-to-edge; block interfaces non-edge-to-edge; tiles in up to 12 orientations");
        let fail = |message: &'static str| TilingResult {
            tiles: Vec::new(),
            symmetry: meta,
            periodic: None,
            message: Some(message),
        };

        // Region in the tiling's own (unit-scale world) coordinates: the
        // axis-aligned box around the inverse image of the four world
        // corners.
        let map = similarity_map(params);
        let inv = map.inverse();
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
        // Final trapezoids have area exactly 3H/2 ≈ 1.299 in tiling
        // space (three unit triangles; the octave-anchored deflation
        // always lands on unit scale), and the cell-space AABB of a
        // rotated world box is at most ~2× the world area, so this
        // bounds the tile count before any refinement work.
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
        // the final trapezoids on unit scale. (Unlike the rhombus
        // hexiamond, the emitted set is NOT depth-invariant — the
        // orientation classes grow with depth.)
        let extent = (rmax - rmin).length();
        if !extent.is_finite() || extent <= 1e-9 {
            return fail("empty view");
        }
        let depth = ((extent / EXTENT_UNIT).log2().ceil().max(0.0) as u32).min(40);

        let mut traps = seed_traps(&region, depth);
        for _ in 0..depth {
            traps = deflate_step(&traps, &region);
        }
        if traps.is_empty() {
            return fail("empty view");
        }

        // Emit the trapezoids as tiles. Monohedral, so `proto` is
        // always 0; `seed` is the orientation class + 1 (1..=12) — see
        // the module docs — which makes the growing orientation set
        // visible in "pattern" mode. `reflected` is always false: the
        // trapezoid is achiral, so there are no reflected copies.
        let mut tiles = Vec::with_capacity(traps.len());
        for t in &traps {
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
            periodic: None,
            message: None,
        }
    }

    /// D4 `--prototile-insets`: for each emitted trapezoid, draw its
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
            let parent = Trap { cls, q: 0, r: 0, s: 2 };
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
    fn census(traps: &[Trap]) -> BTreeMap<UnitCell, u32> {
        let mut m = BTreeMap::new();
        for t in traps {
            let cells = t.cells();
            assert_eq!(
                cells.len() as i64,
                3 * t.s * t.s,
                "class {} anchor ({},{}) s {}: cells {} != 3s²",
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

    /// Sorted-vertex-triple key.
    fn key(t: [[i64; 2]; 3]) -> UnitCell {
        let mut v = t;
        v.sort();
        v
    }

    /// The expected unit-cell census of the lattice rectangle
    /// `[q0, q0+w) × [r0, r0+h)`: each unit square split by its
    /// anti-diagonal. Derived independently of `cells()`.
    fn block_cells(q0: i64, r0: i64, w: i64, h: i64) -> BTreeSet<UnitCell> {
        let mut out = BTreeSet::new();
        for q in q0..q0 + w {
            for r in r0..r0 + h {
                out.insert(key([[q, r], [q + 1, r], [q, r + 1]]));
                out.insert(key([[q + 1, r], [q, r + 1], [q + 1, r + 1]]));
            }
        }
        out
    }

    /// The expected unit-cell census of the side-`s` canonical
    /// trapezoid at anchor (0,0): the lattice region
    /// `{q ≥ 0, r ≥ 0, q ≤ s, q + r ≤ 2s}` decomposed into unit
    /// triangles (full unit squares contribute both halves; boundary
    /// squares cut by the diagonal `q + r = 2s` contribute their one
    /// surviving triangle). Derived independently of `cells()`.
    fn trapezoid_region_cells(s: i64) -> BTreeSet<UnitCell> {
        let inside = |q: i64, r: i64| q >= 0 && r >= 0 && q <= s && q + r <= 2 * s;
        let mut out = BTreeSet::new();
        for q in 0..s {
            for r in 0..(2 * s) {
                let corners = [[q, r], [q + 1, r], [q, r + 1], [q + 1, r + 1]];
                let inn: Vec<[i64; 2]> = corners
                    .iter()
                    .copied()
                    .filter(|&[x, y]| inside(x, y))
                    .collect();
                match inn.len() {
                    4 => {
                        out.insert(key([inn[0], inn[1], inn[2]]));
                        out.insert(key([inn[1], inn[3], inn[2]]));
                    }
                    3 => {
                        out.insert(key([inn[0], inn[1], inn[2]]));
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// The tabulated symmetries are exactly the 12-element triangular
    /// lattice group: distinct entries, identity at index 9, each of
    /// determinant ±1, each mapping the six unit edge directions to
    /// themselves, closed under `compose`, and the identity fixes
    /// every class (`compose(c, 9) = c`).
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

    /// The canonical cells are three distinct unit triangles tiling the
    /// side-1 trapezoid, and the side-`s` cell census is exactly 3s²
    /// (the census helper's own contract, checked against the canonical
    /// set at s = 1).
    #[test]
    fn canonical_cells_are_three_unit_triangles() {
        let canon: BTreeSet<UnitCell> = CANONICAL_CELLS
            .iter()
            .map(|c| key(*c))
            .collect();
        assert_eq!(canon.len(), 3, "canonical cell count");
        for cell in &canon {
            // Every canonical cell is a unit triangle: its three edges
            // are unit lattice directions.
            for i in 0..3 {
                let a = cell[i];
                let b = cell[(i + 1) % 3];
                assert_eq!(smul_sq((b[0] - a[0], b[1] - a[1])), 1, "unit edge {cell:?}");
            }
        }
        let unit = Trap { cls: 9, q: 0, r: 0, s: 1 };
        assert_eq!(unit.cells(), canon, "side-1 census == canonical set");
        // The side-2 census agrees with the independent region
        // decomposition (the same helper the census test uses).
        let p2 = Trap { cls: 9, q: 0, r: 0, s: 2 };
        assert_eq!(p2.cells(), trapezoid_region_cells(2), "side-2 census == region decomposition");
    }

    /// The exhaustive rep-4 census (port of the exact-integer Python
    /// enumeration): every placed side-1 trapezoid inside the inflated
    /// (2×) parent across all 12 classes and anchors, and every exact
    /// 4-tile cover. MEASURED: 18 distinct placed trapezoi — each with
    /// exactly two realizations, a mirror pair {g, compose(g, 8)} (the
    /// tile is achiral); exactly ONE cover — the pinned children at
    /// classes {3, 6, 7, 9}, anchors (2,0),(0,4),(0,0),(0,1), each
    /// child's realization pair being {2,3}, {0,6}, {1,7}, {8,9} with
    /// the largest class pinned.
    #[test]
    fn rep4_census_is_unique_cover() {
        // The inflated parent: class 9 at anchor (0,0), scale 2 —
        // 12 unit cells (three unit triangles × 4).
        let parent = Trap { cls: 9, q: 0, r: 0, s: 2 };
        let pcells = parent.cells();
        assert_eq!(pcells.len(), 12, "parent cell count");
        assert_eq!(pcells, trapezoid_region_cells(2), "parent cells == region decomposition");

        // Candidates: every placed trapezoid (cell set) inside the
        // parent, for every class and every anchor; record the
        // (class, anchor) realizations producing each placed shape.
        let canon: [[[i64; 2]; 3]; 3] = CANONICAL_CELLS;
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
            for aq in -2..=4i64 {
                for ar in -2..=4i64 {
                    let mut cells: Vec<UnitCell> = base
                        .iter()
                        .map(|t| key([
                            [t[0][0] + aq, t[0][1] + ar],
                            [t[1][0] + aq, t[1][1] + ar],
                            [t[2][0] + aq, t[2][1] + ar],
                        ]))
                        .collect();
                    // Canonical form: the placed trapezoid is a cell
                    // SET, independent of the enumeration order of the
                    // realizing class's canonical triangles.
                    cells.sort();
                    if cells.iter().all(|c| pcells.contains(c)) {
                        placed.insert(cells.clone());
                        realizations.entry(cells).or_default().push((cls, aq, ar));
                    }
                }
            }
        }
        assert_eq!(placed.len(), 18, "distinct placed trapezoi inside the parent");

        // Realization structure: every placed trapezoid has exactly
        // two realizations, and the class pair is a mirror pair
        // {g, compose(g, 8)} (achiral tile).
        for (_cells, rs) in &realizations {
            assert_eq!(rs.len(), 2, "every placed trapezoid has 2 realizations");
            let mut classes: Vec<u8> = rs.iter().map(|&(c, _, _)| c).collect();
            classes.sort();
            assert_eq!(compose(classes[0], 8), classes[1], "mirror-pair realizations {classes:?}");
        }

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
                        if union == pcells {
                            covers.push([cands[i], cands[j], cands[k], cands[l]]);
                        }
                    }
                }
            }
        }
        assert_eq!(covers.len(), 1, "exactly one exact cover");

        // The unique cover IS the pinned children rule: the four
        // children of the canonical parent have exactly the cover's
        // cell sets, at classes {3, 6, 7, 9} and anchors
        // (2,0),(0,4),(0,0),(0,1); each child's realization pair is
        // {2,3}, {0,6}, {1,7}, {8,9} with the largest class pinned.
        let kids = parent.children();
        let mut kid_sets: BTreeSet<Vec<UnitCell>> = BTreeSet::new();
        for k in &kids {
            let mut v: Vec<UnitCell> = k.cells().into_iter().collect();
            v.sort();
            kid_sets.insert(v);
        }
        assert_eq!(kid_sets.len(), 4, "children are four distinct cell sets");
        let cover_set: BTreeSet<Vec<UnitCell>> = covers[0].iter().map(|&c| c.clone()).collect();
        assert_eq!(kid_sets, cover_set, "children == the unique cover");

        let mut classes: Vec<u8> = kids.iter().map(|k| k.cls).collect();
        classes.sort();
        assert_eq!(classes, vec![3, 6, 7, 9], "cover child classes (largest of each mirror pair)");
        let mut anchors: Vec<(i64, i64)> = kids.iter().map(|k| (k.q, k.r)).collect();
        anchors.sort();
        assert_eq!(anchors, vec![(0, 0), (0, 1), (0, 4), (2, 0)], "cover child anchors");
        assert!(kids.iter().all(|k| k.s == 1), "children at unit scale");
    }

    /// The pinned children rule tiles the inflated parent of every
    /// class exactly: for all 12 classes at scales 2/4/8, the
    /// children's unit-cell census equals the parent's, each cell
    /// exactly once.
    #[test]
    fn substitution_is_exact_for_every_class() {
        for cls in 0..12u8 {
            for s in [2i64, 4, 8] {
                let parent = Trap { cls, q: 3, r: -2, s };
                let want = parent.cells();
                let kids = parent.children();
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

    /// The seed block: the two SEED_UNITS tile the lattice rectangle
    /// `[0,u]×[0,3u]` exactly, for u ∈ {1,2,4,8} — compared to the
    /// independently derived square×anti-diagonal census.
    #[test]
    fn seed_block_tiles_rectangle() {
        for u in [1i64, 2, 4, 8] {
            let seed: Vec<Trap> = SEED_UNITS
                .iter()
                .map(|&(cls, aq, ar)| Trap { cls, q: aq * u, r: ar * u, s: u })
                .collect();
            let cov = census(&seed);
            let want = block_cells(0, 0, u, 3 * u);
            assert_eq!(cov.len(), want.len(), "u={u}: covered cell count");
            assert!(cov.values().all(|&n| n == 1), "u={u}: overlap/gap");
            assert_eq!(
                cov.keys().copied().collect::<BTreeSet<_>>(),
                want,
                "u={u}: census set"
            );
        }
    }

    /// The growth battery: one seed block (the two side-`2^g`
    /// trapezoids) deflated `g` times follows `2·4^gen` tiles per
    /// generation, conserved total area (Σ s² = 2u²), and the *same*
    /// perfect unit-cell census at every generation (the block's own
    /// rectangle cells, independently derived), landing at unit scale.
    #[test]
    fn seed_block_growth_laws() {
        for g in 0..=4u32 {
            let u = 1i64 << g;
            let mut traps: Vec<Trap> = SEED_UNITS
                .iter()
                .map(|&(cls, aq, ar)| Trap { cls, q: aq * u, r: ar * u, s: u })
                .collect();
            let area2: i64 = 2 * u * u; // Σ s² at generation 0 (× 3H/2 world area per unit s²)
            let want = block_cells(0, 0, u, 3 * u);
            for gen in 0..=g {
                if gen > 0 {
                    let mut next = Vec::with_capacity(traps.len() * 4);
                    for t in &traps {
                        next.extend(t.children());
                    }
                    traps = next;
                }
                assert_eq!(traps.len(), 2 * 4usize.pow(gen), "gen {g}/{gen}: count law 2·4^gen");
                let a2: i64 = traps.iter().map(|t| t.s * t.s).sum();
                assert_eq!(a2, area2, "gen {g}/{gen}: total s² changed");
                let cov = census(&traps);
                assert_eq!(cov.len(), want.len(), "gen {g}/{gen}: census size");
                assert!(cov.values().all(|&n| n == 1), "gen {g}/{gen}: overlap/gap");
                assert_eq!(
                    cov.keys().copied().collect::<BTreeSet<_>>(),
                    want,
                    "gen {g}/{gen}: census set"
                );
            }
            assert!(traps.iter().all(|t| t.s == 1), "final scale must be 1");
        }
    }

    /// Orientation growth — the limit-periodic evidence: the seed
    /// block's first deflation reaches 6 orientation classes
    /// {2,4,5,6,7,8}, the second reaches all 12. (A pure-translation
    /// rule, like the rhombus hexiamond's, would hold one class.)
    #[test]
    fn orientation_growth_is_mixed() {
        // u = 4, not 2: both deflations call `children()`, which needs
        // an even side scale — gen 1 lands at s = 2 (even), gen 2 at
        // s = 1. The class sets are scale-independent (compose only).
        let u = 4i64;
        let seed: Vec<Trap> = SEED_UNITS
            .iter()
            .map(|&(cls, aq, ar)| Trap { cls, q: aq * u, r: ar * u, s: u })
            .collect();
        let gen1: BTreeSet<u8> = seed
            .iter()
            .flat_map(|t| t.children())
            .map(|t| t.cls)
            .collect();
        assert_eq!(gen1.len(), 6, "gen 1: six classes");
        assert_eq!(
            gen1.into_iter().collect::<Vec<_>>(),
            vec![2, 4, 5, 6, 7, 8],
            "gen 1 class set"
        );
        let mut gen1v: Vec<Trap> = seed.iter().flat_map(|t| t.children()).collect();
        let gen2: BTreeSet<u8> = {
            let mut next = Vec::new();
            for t in &gen1v {
                next.extend(t.children());
            }
            gen1v = next;
            gen1v.iter().map(|t| t.cls).collect()
        };
        assert_eq!(gen2.len(), 12, "gen 2: all twelve classes");
        for c in 0..12u8 {
            assert!(gen2.contains(&c), "gen 2 missing class {c}");
        }
    }

    /// The shape-class substitution matrix (mirror-orbit classes
    /// {c, compose(c,8)}) — the algebraic limit-periodic evidence:
    /// MEASURED (Python battery) matrix below; it is mixed (not a
    /// scalar identity — a class-0 parent feeds class 4, not only
    /// itself), irreducible (every shape class reachable from class 0),
    /// and `M = 2·N` with `N` integral and primitive (N² all-positive).
    #[test]
    fn shape_class_matrix_is_mixed_and_primitive() {
        // Shape class of an orientation class: the mirror-orbit rep.
        let shape_rep = |c: u8| c.min(compose(c, 8));
        let reps = [0u8, 1, 2, 4, 5, 8];
        let rep_of = |c: u8| reps.iter().position(|&r| r == shape_rep(c)).expect("orbit rep");

        // The matrix, derived from the rule: for every orientation
        // class c and every child k of CHILDREN, M[shape(c)][shape(c∘k)]
        // += 1. (Each mirror orbit contributes two parent classes ×
        // four children, so row sums are 8.)
        let mut m = [[0i64; 6]; 6];
        for c in 0..12u8 {
            for (k, _, _) in CHILDREN {
                m[rep_of(c) as usize][rep_of(compose(c, k)) as usize] += 1;
            }
        }
        let want = [
            [2, 2, 0, 0, 2, 2],
            [2, 2, 0, 2, 0, 2],
            [0, 0, 2, 2, 2, 2],
            [0, 2, 2, 2, 2, 0],
            [2, 0, 2, 2, 2, 0],
            [2, 2, 2, 0, 0, 2],
        ];
        assert_eq!(m, want, "shape-class substitution matrix");

        // Mixed, not a scalar identity: the class-0 parent feeds
        // classes 0, 1 and 4 (never only itself).
        assert_eq!(m[0][0], 2);
        assert_eq!(m[0][1], 2);
        assert_eq!(m[0][4], 2);
        assert_eq!(m[0][2], 0);

        // Irreducible: every shape class reachable from class 0 via
        // positive entries.
        let mut seen = [false; 6];
        seen[0] = true;
        let mut changed = true;
        while changed {
            changed = false;
            for i in 0..6 {
                if seen[i] {
                    for j in 0..6 {
                        if m[i][j] > 0 && !seen[j] {
                            seen[j] = true;
                            changed = true;
                        }
                    }
                }
            }
        }
        assert!(seen.iter().all(|&s| s), "matrix reducible: some class unreachable");

        // Primitive: M = 2·N with N integral, and N² all-positive
        // (MEASURED — N² is the first all-positive power).
        let mut n = [[0i64; 6]; 6];
        for i in 0..6 {
            for j in 0..6 {
                assert_eq!(m[i][j] % 2, 0, "M entry not even: ({i},{j})");
                n[i][j] = m[i][j] / 2;
            }
        }
        let mut n2 = [[0i64; 6]; 6];
        for i in 0..6 {
            for j in 0..6 {
                for k in 0..6 {
                    n2[i][j] += n[i][k] * n[k][j];
                }
            }
        }
        for i in 0..6 {
            for j in 0..6 {
                assert!(n2[i][j] > 0, "N² not all-positive at ({i},{j}) — N not primitive");
            }
        }
    }

    /// The block lattice tiles the plane exactly once: a 3×3 window of
    /// side-2 blocks (depth 1, eight unit trapezoids per block) —
    /// every unit cell of `[0,6]×[0,18]` covered exactly once, compared
    /// to the independently derived rectangle census.
    #[test]
    fn block_lattice_tiles_plane() {
        let g = 1u32;
        let u = 1i64 << g;
        let mut traps = Vec::new();
        for bj in 0..3i64 {
            for bi in 0..3i64 {
                let mut block: Vec<Trap> = SEED_UNITS
                    .iter()
                    .map(|&(cls, aq, ar)| Trap {
                        cls,
                        q: bi * u + aq * u,
                        r: bj * 3 * u + ar * u,
                        s: u,
                    })
                    .collect();
                for _ in 0..g {
                    let mut next = Vec::new();
                    for t in &block {
                        next.extend(t.children());
                    }
                    block = next;
                }
                traps.extend(block);
            }
        }
        let cov = census(&traps);
        let want = block_cells(0, 0, 3 * u, 9 * u);
        assert_eq!(cov.len(), want.len(), "plane window census size");
        assert!(cov.values().all(|&n| n == 1), "plane lattice: a cell is covered twice");
        assert_eq!(
            cov.keys().copied().collect::<BTreeSet<_>>(),
            want,
            "plane window census set"
        );
        assert_eq!(
            traps.len(),
            9 * 2 * 4usize.pow(g),
            "plane window tile count (9 blocks × 2 × 4^g)"
        );
    }

    /// T-junction census: (edge, foreign corner) incidences — interior
    /// lattice points of a tile's outline edges that are corners of
    /// some other tile. MEASURED: the rule dissection is edge-to-edge
    /// (0 for all twelve parent classes at scales 2/4) and so is a
    /// single block at every generation 0–4. Across the block lattice
    /// the picture is mixed: the vertical block interfaces (lines
    /// `q = k·u` between horizontally adjacent blocks) carry
    /// incidences — 2·2^g per interface (two-block window, g = 0..2),
    /// 12·2^g on a 3×3 window — while the horizontal interfaces
    /// (`r = 3k·u`) are edge-to-edge (0).
    #[test]
    fn t_junctions_census() {
        fn tjunc_count(traps: &[Trap]) -> usize {
            let all: BTreeSet<(i64, i64)> = traps
                .iter()
                .flat_map(|t| t.lattice_corners().into_iter())
                .collect();
            let mut n = 0usize;
            for t in traps {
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
        // A window of bi_n × bj_n blocks at generation g: seed scale
        // 2^g, deflated exactly g times (final scale 1) — the emission
        // model's own scaling.
        fn window(bi_n: i64, bj_n: i64, g: u32) -> Vec<Trap> {
            let u = 1i64 << g;
            let mut v = Vec::new();
            for bj in 0..bj_n {
                for bi in 0..bi_n {
                    let mut block: Vec<Trap> = SEED_UNITS
                        .iter()
                        .map(|&(cls, aq, ar)| Trap {
                            cls,
                            q: bi * u + aq * u,
                            r: bj * 3 * u + ar * u,
                            s: u,
                        })
                        .collect();
                    for _ in 0..g {
                        let mut next = Vec::with_capacity(block.len() * 4);
                        for t in &block {
                            next.extend(t.children());
                        }
                        block = next;
                    }
                    v.extend(block);
                }
            }
            v
        }

        // the rule's own dissection, all twelve parent classes, scales 2/4
        for cls in 0..12u8 {
            for s in [2i64, 4] {
                let parent = Trap { cls, q: 3, r: -2, s };
                assert_eq!(tjunc_count(&parent.children()), 0, "cls {cls} s{s}: rule dissection");
            }
        }

        // the seed-block ladder, generations 0–4 (seed at scale 2^4)
        let u = 1i64 << 4;
        let mut traps: Vec<Trap> = SEED_UNITS
            .iter()
            .map(|&(cls, aq, ar)| Trap { cls, q: aq * u, r: ar * u, s: u })
            .collect();
        for gen in 0..=4 {
            assert_eq!(tjunc_count(&traps), 0, "gen {gen}: single-block T-junction census");
            if gen < 4 {
                let mut next = Vec::with_capacity(traps.len() * 4);
                for t in &traps {
                    next.extend(t.children());
                }
                traps = next;
            }
        }

        // the block lattice: one vertical interface (2×1 window) carries
        // 2·2^g incidences; one horizontal interface (1×2 window)
        // carries none; a 3×3 window (two vertical interfaces, three
        // block rows each way) carries 12·2^g.
        for g in 0..=2u32 {
            assert_eq!(
                tjunc_count(&window(2, 1, g)),
                2 * (1usize << g),
                "g={g}: 2×1 window (one vertical interface)"
            );
            assert_eq!(tjunc_count(&window(1, 2, g)), 0, "g={g}: 1×2 window (one horizontal interface)");
            assert_eq!(
                tjunc_count(&window(3, 3, g)),
                12 * (1usize << g),
                "g={g}: 3×3 window"
            );
        }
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

    /// The patch is view-independent within an octave: growing, panning
    /// or zooming the view only moves the culling window over one fixed
    /// global tiling. (Unlike the rhombus hexiamond, this tiling is
    /// NOT depth-invariant — the orientation classes grow with depth —
    /// so no cross-octave identity is claimed; the base/grown/zoomed/
    /// panned extents all sit in the octave (12, 24].)
    #[test]
    fn patch_is_stable_under_view_changes() {
        let t = Rep4TrapezoidTiling;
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
    }

    /// The octave-anchored deflation always lands exactly on unit
    /// scale: every emitted trapezoid has area 3H/2 at default params,
    /// `proto` is 0 and `reflected` is false everywhere, and the seeds
    /// stay inside the twelve orientation classes.
    #[test]
    fn emitted_tiles_are_unit_scale() {
        let t = Rep4TrapezoidTiling;
        let p = ParamSet::default_for(t.params());
        let r = t.generate(&p, &Query { region: BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)) });
        assert!(r.message.is_none(), "{:?}", r.message);
        assert!(!r.tiles.is_empty());
        let mut seeds = BTreeSet::new();
        for tile in &r.tiles {
            let a = tile.poly.area();
            assert!(
                (a - 1.5 * H).abs() < 1e-9,
                "tile area {a} != 3H/2 (unit 3-triangle trapezoid at default params)"
            );
            assert_eq!(tile.proto, 0, "monohedral: proto must be 0");
            assert!(!tile.reflected, "achiral tile: reflected must be false");
            seeds.insert(tile.seed);
        }
        for s in &seeds {
            assert!((1..=12).contains(s), "seed {s} outside the orientation classes");
        }
    }

    /// Determinism pins: two independent generations at the default view
    /// are bit-identical; the FNV-1a signature of the emitted tile
    /// serialization is stable (measured value pinned below).
    #[test]
    fn determinism_pins() {
        let t = Rep4TrapezoidTiling;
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
        println!("default-view tile-serialization FNV: {fnv_a:016x}");
        assert_eq!(
            fnv_a, 0x6155575407637f05, // 7013608013112246021 (measured)
            "default-view tile-serialization FNV pin"
        );
    }

    /// Distinctness: rasterized outline ink of this card differs from
    /// every one of the twelve existing reptile cards at the same view.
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
            "rhombus-hexiamond-rep-4",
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
        let new_t = reg.get("rep-4-trapezoid").expect("registered");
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
            "rep-4-trapezoid is not distinct enough from an existing reptile card \
             (minimum outline raster difference {min_frac:.4} <= floor 0.04)"
        );
    }
}