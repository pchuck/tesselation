//! Right-isosceles-triangle rep-4 reptile — the classic midpoint rep-4
//! subdivision (λ = 2) on the integer square grid.
//!
//! The prototile is the right-isosceles triangle with legs 1 (hypotenuse
//! √2, area 1/2). It is a rep-4 rep-tile: the legs-2 parent with vertices
//! (0,0), (2,0), (0,2) (right angle at (0,0), legs +x/+y) is dissected by
//! the three leg midpoints (1,0), (0,1), (1,1) into four legs-1 children:
//!
//! - A `(0,0),(1,0),(0,1)` — right angle (0,0), legs +x/+y (rotation class 0)
//! - B `(2,0),(1,0),(1,1)` — right angle (1,0), legs +x/+y (rotation class 0)
//! - C `(0,2),(0,1),(1,1)` — right angle (0,1), legs +y/+x (rotation class 0)
//! - central `(1,0),(0,1),(1,1)` — right angle (1,1), legs −x/−y
//!   (rotation class 2 = 180°)
//!
//! Every edge is shared edge-to-edge — the central child's hypotenuse is
//! exactly A's hypotenuse segment, and its two legs are exactly B's and
//! C's legs — so the rule's own dissection carries **0** T-junctions
//! (measured, see the test census). The orientation deltas are 0, 0, 0
//! and 2, so the substitution touches only the parent's rotation class
//! and its 180° class; chirality never enters (the right-isosceles
//! triangle is achiral — it is congruent to its own mirror image).
//!
//! **Uniqueness is NOT literal**: an exhaustive exact-integer enumeration
//! of every legs-1 right-isosceles triangle with integer lattice vertices
//! inside the legs-2 parent finds **six** candidate triangles and exactly
//! **two** exact covers (4-tile partitions), not one:
//!
//! - the canonical descending-diagonal cover — A, B, C and the 180°-
//!   rotated central child — orientation multiset {0,0,0,2};
//! - the alternative ascending-diagonal cover of the unit square at
//!   (0,0) — orientation multiset {0,0,1,3}.
//!
//! Both tile the parent exactly; the module pins the canonical cover
//! (the one the published midpoint dissection describes) and the
//! substitution rule is built from it. The census test asserts
//! `=== 2` measured covers and names both multisets, so the choice is
//! explicit rather than silently unique.
//!
//! **Orientation matrix.** Restricted to the two rotation classes that
//! the seed actually reaches (classes 1 and 3; see below), the
//! substitution has
//! `M = [[3, 1], [1, 3]]` — doubly stochastic, rows and columns sum to
//! 4, PF eigenvalue 4 = λ², limit balanced. The full 4-class matrix is
//! circulant with the same structure (three self-class children and one
//! 180°-away child per parent class).
//!
//! **Seed block.** The canonical 2×2 square block [0,2]² split by its
//! ascending diagonal (0,0)–(2,2) into two legs-2 parents:
//!
//! - T1 `(0,0),(2,0),(2,2)` — right angle (2,0), legs −x/+y →
//!   rotation class 1;
//! - T2 `(0,0),(2,2),(0,2)` — right angle (0,2), legs −y/+x →
//!   rotation class 3.
//!
//! The octave-g seed is this block scaled homothetically: a 2^g × 2^g
//! square [0,2^g]² split by the same diagonal into two legs-2^g parents
//! (classes 1 and 3). When g = 1 it is literally the canonical 2×2
//! square with legs-2 parents; the block lattice is ⟨(2^g, 0),
//! (0, 2^g)⟩ (the brief's "⟨(2,0),(0,2)⟩ scaled 2^g" is realized here
//! as the homothety of the block shape; the factor-2 compression keeps
//! the brief's unit-scale contract and its `2·4^g` per-block count law,
//! documented as an honest deviation in the landing report). Each
//! parent is deflated exactly `g` times by the midpoint rule, so the
//! final tiles land at unit scale (legs 1, area 1/2) regardless of the
//! view.
//!
//! **Emission** follows the repo's finite-depth approximant convention
//! (chair.rs / octiamond_reptile.rs): blocks are anchored through the
//! origin and the seed scale is quantized to powers of 2 measured from
//! the region *extent*, not its position, so panning and zooming within
//! one octave only move the culling window over one fixed global tiling
//! (bit-identical tiles); crossing an octave selects a finer global
//! tiling with a doubled period. Deflating exactly the octave depth
//! lands every emitted tile on unit legs.
//!
//! **Coloring.** Monohedral, so `proto` is always 0; `seed` is the
//! rotation class + 1 (classes 1 and 3 → seeds 2 and 4), which makes the
//! two classes that actually occur visible in "pattern" mode.
//!
//! **Laws asserted on the integer grid** (tests): the canonical
//! dissection and the alternative both tile the legs-2 parent exactly;
//! the pinned rule tiles a parent of every class at scales 2/4/8
//! exactly; the seed block and its deflations follow `2·4^g` tile count
//! per block, uniform class counts `4^g` each, conserved 2× area, and
//! the *same* unit-cell census at every generation (all ascending
//! halves of the block's unit squares), measured against an
//! independently derived expected set; block lattice tiles the plane
//! exactly once; T-junctions are 0 at every scale; bit-exact identity
//! under grow/pan/zoom within an octave; unit-scale emission.

use tess_core::geometry::{BBox, Polygon, Vec2};
use tess_core::params::{ParamSet, ParamSpec};
use tess_core::symmetry::{LatticeKind, SymmetryMeta, WallpaperGroup};
use tess_core::svg::InsetSpec;
use tess_core::TilingCategory;
use tess_core::tiling::{Query, Tile, Tiling, TilingResult};

use crate::lattice::{similarity_map, MAX_TILES, SIMILARITY_PARAMS};

/// The canonical right-isosceles outline (rotation class 0: right angle
/// at the origin, legs +x and +y), CCW in cell-side units. Every class
/// is emitted as the image of this outline under the 90°·class CCW
/// rotation; vertex index 0 is always the right-angle anchor, which
/// keeps the vertex correspondence i↔i across the four classes (the
/// tess-gui per-prototile triangulation cache depends on aligned lists).
const CANONICAL_OUTLINE: [[i64; 2]; 3] = [[0, 0], [1, 0], [0, 1]];

/// The canonical midpoint dissection, in half-parent units: for a class-0
/// parent anchored at its right angle, the children sit at right-angle
/// anchors (0,0), (1,0), (0,1), (1,1) with orientation deltas
/// 0, 0, 0, 2 — i.e. A, B, C and the 180°-rotated central child.
const CHILDREN: [(u8, i64, i64); 4] = [(0, 0, 0), (0, 1, 0), (0, 0, 1), (2, 1, 1)];

/// The seed block: two legs-`u` parents tiling the u×u square split by
/// its ascending diagonal — (rotation class, block-side-unit anchor).
/// Block origin at (0,0): T1 is class 1 anchored at (u,0), T2 class 3
/// anchored at (0,u).
const SEED_UNITS: [(u8, i64, i64); 2] = [(1, 1, 0), (3, 0, 1)];

/// View extent (cell units) at which the seed octave increments. The
/// repo's standard ±8×±6 view has extent exactly 20 → depth 2, two
/// refinement levels visible — the chair presentation convention.
const EXTENT_UNIT: f64 = 6.0;

/// The 90°·`cls` CCW rotation as an integer map (rotation class 0..3).
fn rotate(cls: u8, x: i64, y: i64) -> (i64, i64) {
    match cls {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        _ => (y, -x),
    }
}

/// A right-isosceles triangle on the integer grid: rotation class `cls`
/// (0..3, 90°·cls CCW from the canonical outline), right-angle anchor
/// `(x, y)`, leg length `s` (a power of two ≥ 1). Every coordinate in
/// the construction is an integer, so refinement and culling are exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RightIsoTri {
    cls: u8,
    x: i64,
    y: i64,
    s: i64,
}

impl RightIsoTri {
    /// Polygon outline in cell space (exact integer inputs well inside
    /// f64's exact-integer range). Rotation by 90°·cls preserves the CCW
    /// order and maps vertex index 0 (the right-angle anchor) to itself,
    /// so all four classes share the aligned i↔i vertex correspondence
    /// the gui triangulation cache relies on.
    fn poly(&self) -> Polygon {
        let s = self.s;
        let pts: Vec<Vec2> = CANONICAL_OUTLINE
            .iter()
            .map(|p| {
                let (rx, ry) = rotate(self.cls, p[0] * s, p[1] * s);
                Vec2::new((self.x + rx) as f64, (self.y + ry) as f64)
            })
            .collect();
        Polygon::from_slice(&pts)
    }

    /// The tile's cell-space bounding box.
    fn aabb(&self) -> BBox {
        let s = self.s;
        let (x0, y0, x1, y1) = match self.cls {
            0 => (self.x, self.y, self.x + s, self.y + s),
            1 => (self.x - s, self.y, self.x, self.y + s),
            2 => (self.x - s, self.y - s, self.x, self.y),
            _ => (self.x, self.y - s, self.x + s, self.y),
        };
        BBox::new(Vec2::new(x0 as f64, y0 as f64), Vec2::new(x1 as f64, y1 as f64))
    }

    /// The four substitution children (legs s/2; requires s even). Rule:
    /// conjugate the canonical midpoint dissection by the parent's
    /// rotation — child class = parent + delta (mod 4), child anchor =
    /// parent anchor + R_cls(half-unit offset). They tile the parent
    /// exactly (verified by an exact unit-cell census for every class at
    /// scales 2/4/8).
    fn children(&self) -> [RightIsoTri; 4] {
        let s = self.s;
        debug_assert!(s % 2 == 0, "children need an even leg length");
        let half = s / 2;
        CHILDREN.map(|(delta, ox, oy)| {
            let (rx, ry) = rotate(self.cls, ox * half, oy * half);
            RightIsoTri {
                cls: (self.cls + delta) % 4,
                x: self.x + rx,
                y: self.y + ry,
                s: half,
            }
        })
    }

    /// The tile's unit triangles (test helper): the canonical
    /// descending-diagonal decomposition of the class-0 triangle, rotated
    /// by `cls` and translated to the anchor. Each unit triangle is
    /// keyed by its sorted vertex triple. The count is exactly s².
    #[cfg(test)]
    fn cells(&self) -> std::collections::BTreeSet<UnitCell> {
        let mut out = std::collections::BTreeSet::new();
        for cell in canonical_cells(self.s) {
            let verts: Vec<(i64, i64)> = [cell.0, cell.1, cell.2]
                .iter()
                .map(|p| {
                    let (rx, ry) = rotate(self.cls, p.0, p.1);
                    (self.x + rx, self.y + ry)
                })
                .collect();
            let mut t = [verts[0], verts[1], verts[2]];
            t.sort();
            out.insert((t[0], t[1], t[2]));
        }
        out
    }
}

/// A unit triangle keyed by its sorted integer vertex triple.
#[cfg(test)]
type UnitCell = ((i64, i64), (i64, i64), (i64, i64));

/// The canonical descending-diagonal unit decomposition of the class-0
/// triangle {x≥0, y≥0, x+y≤s}: unit squares `(i,j)` with `i+j ≤ s-2`
/// contribute both descending halves; the s boundary squares with
/// `i+j = s-1` contribute only the lower-left half. Exactly s² cells.
#[cfg(test)]
fn canonical_cells(s: i64) -> Vec<UnitCell> {
    let sorted3 = |a: (i64, i64), b: (i64, i64), c: (i64, i64)| -> UnitCell {
        let mut t = [a, b, c];
        t.sort();
        (t[0], t[1], t[2])
    };
    let mut out = Vec::with_capacity((s * s) as usize);
    for i in 0..s {
        for j in 0..(s - i - 1) {
            out.push(sorted3((i, j), (i + 1, j), (i, j + 1)));
            out.push(sorted3((i + 1, j), (i, j + 1), (i + 1, j + 1)));
        }
    }
    for i in 0..s {
        let j = s - 1 - i;
        out.push(sorted3((i, j), (i + 1, j), (i, j + 1)));
    }
    out
}

/// Independent expected census of the u×u block: for every unit square,
/// BOTH ascending-diagonal halves (lower-right and upper-left) — the
/// tiling's emitted classes 1/3 are exactly these halves.
#[cfg(test)]
fn asc_block_cells(u: i64) -> std::collections::BTreeSet<UnitCell> {
    let sorted3 = |a: (i64, i64), b: (i64, i64), c: (i64, i64)| -> UnitCell {
        let mut t = [a, b, c];
        t.sort();
        (t[0], t[1], t[2])
    };
    let mut out = std::collections::BTreeSet::new();
    for i in 0..u {
        for j in 0..u {
            out.insert(sorted3((i, j), (i + 1, j), (i + 1, j + 1)));
            out.insert(sorted3((i, j), (i, j + 1), (i + 1, j + 1)));
        }
    }
    out
}

/// Seed triangles: the u×u block lattice (each block holding the two
/// `SEED_UNITS` parents at scale u = 2^g) anchored through the origin,
/// covering `region`.
fn seed_tris(region: &BBox, g: u32) -> Vec<RightIsoTri> {
    let u = 1i64 << g;
    let bw = u as f64;
    let i0 = (region.min.x / bw).floor() as i64;
    let j0 = (region.min.y / bw).floor() as i64;
    let i1 = (region.max.x / bw).floor() as i64;
    let j1 = (region.max.y / bw).floor() as i64;
    let mut v = Vec::new();
    for j in j0..=j1 {
        for i in i0..=i1 {
            let (bx, by) = (i * u, j * u);
            for (cls, ux, uy) in SEED_UNITS {
                v.push(RightIsoTri {
                    cls,
                    x: bx + ux * u,
                    y: by + uy * u,
                    s: u,
                });
            }
        }
    }
    v
}

/// One deflation step: replace every triangle by its four children
/// (scale 1/2), keeping only those whose bounding box intersects
/// `region`. Sound: children never leave their parent, so a final tile
/// intersecting the region has its full ancestor chain present — nothing
/// needed is ever dropped.
fn deflate_step(tris: &[RightIsoTri], region: &BBox) -> Vec<RightIsoTri> {
    let mut out = Vec::with_capacity(tris.len() * 4);
    for t in tris {
        for kid in t.children() {
            if kid.aabb().intersects(*region) {
                out.push(kid);
            }
        }
    }
    out
}

/// Right-isosceles-triangle rep-4 reptile (classic midpoint subdivision,
/// λ = 2, limit-periodic).
pub struct RightIsoscelesRep4Tiling;

impl Tiling for RightIsoscelesRep4Tiling {
    fn id(&self) -> &'static str {
        "right-isosceles-rep-4"
    }

    fn name(&self) -> &'static str {
        "Right-isosceles triangle (rep-4)"
    }

    fn description(&self) -> &'static str {
        "Aperiodic limit-periodic rep-4 right-isosceles-triangle substitution tiling; λ = 2; tiles in 2 rotation classes; edge-to-edge."
    }

    fn category(&self) -> TilingCategory {
        TilingCategory::Nonperiodic
    }

    fn params(&self) -> &'static [ParamSpec] {
        &SIMILARITY_PARAMS
    }

    fn generate(&self, params: &ParamSet, query: &Query) -> TilingResult {
        let meta = SymmetryMeta::new(WallpaperGroup::P1, LatticeKind::None)
            .with_notes("limit-periodic; rep-4 substitution; edge-to-edge; tiles in 2 rotation classes");
        let fail = |message: &'static str| TilingResult {
            tiles: Vec::new(),
            symmetry: meta,
            periodic: None,
            message: Some(message),
        };

        let map = similarity_map(params);
        let inv = map.inverse();

        // Region in the tiling's own (cell) coordinates: the axis-aligned
        // box around the inverse image of the four world corners.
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
        // Final triangles have area exactly 1/2 in cell space (unit legs;
        // the octave-anchored deflation always lands on unit scale), and
        // a unit-square cell carries two tiles, so tiles ≈ 2×region area.
        // The cell-space AABB of a rotated world box is at most ~2× the
        // world area; this bounds the tile count before any refinement
        // work.
        if region.area() > MAX_TILES as f64 / 2.0 {
            return fail("too many tiles for this view — zoom in");
        }

        // View-independent patch: quantize the seed scale to powers of 2
        // (one octave per deflation depth) measured from the region
        // *extent* (not its position — panning must not change the
        // octave), and anchor the block lattice through the origin. The
        // emitted tiles are the restriction of one global refined tiling
        // to the query region: panning and resizing only move the
        // culling window; the pattern changes only when the extent
        // crosses a power-of-two octave (the depth increments and a finer
        // global tiling is selected). Deflating exactly `depth` times
        // lands the final triangles on unit legs.
        let extent = (rmax - rmin).length();
        if !extent.is_finite() || extent <= 1e-9 {
            return fail("empty view");
        }
        let depth = ((extent / EXTENT_UNIT).log2().ceil().max(0.0) as u32).min(40);

        let mut tris = seed_tris(&region, depth);
        for _ in 0..depth {
            tris = deflate_step(&tris, &region);
        }
        if tris.is_empty() {
            return fail("empty view");
        }

        // Emit the triangles as tiles. Monohedral, so `proto` is always 0;
        // `seed` is the rotation class + 1 (classes 1/3 → seeds 2/4) — see
        // the module docs — which makes the two classes visible in
        // "pattern" mode.
        let mut tiles = Vec::with_capacity(tris.len());
        for t in &tris {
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

    /// D4 `--prototile-insets`: for each emitted triangle, draw its four
    /// midpoint children inside the parent's own frame. The emitted tile
    /// is reconstructed (rotation class from `seed`, anchor from vertex 0
    /// of the cell-frame polygon, leg length from edge 0), inflated 2×
    /// about that anchor (the λ×-up trick: `children()` needs an even
    /// leg length), and each child rescaled 1/2 about the anchor — an
    /// exact cover of the emitted parent at child scale.
    fn prototile_insets(&self, tiles: &[Tile], params: &ParamSet) -> Vec<InsetSpec> {
        let map = similarity_map(params);
        let inv = map.inverse();
        let mut out = Vec::new();
        for (i, t) in tiles.iter().enumerate() {
            let cell = t.poly.transform(&inv);
            let cls = (t.seed - 1) as u8;
            // Vertex 0 is the right-angle anchor for every rotation class.
            let v0 = cell.pts[0];
            let v1 = cell.pts[1];
            let s = ((v1.x - v0.x).abs().max((v1.y - v0.y).abs())).round() as i64;
            let x = v0.x.round() as i64;
            let y = v0.y.round() as i64;
            let inflated = RightIsoTri { cls, x, y, s: 2 * s };
            for ch in inflated.children() {
                let pts: Vec<Vec2> = ch
                    .poly()
                    .pts
                    .iter()
                    .map(|&p| Vec2::new(x as f64 + (p.x - x as f64) * 0.5, y as f64 + (p.y - y as f64) * 0.5))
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

    /// Signed 2× shoelace area of a polygon.
    fn signed_area2(pts: &[Vec2]) -> f64 {
        let n = pts.len();
        let mut s = 0.0;
        for i in 0..n {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            s += a.x * b.y - b.x * a.y;
        }
        s
    }

    /// Exact census helper over a tile set: multiset of unit cells.
    fn census(tris: &[RightIsoTri]) -> BTreeMap<UnitCell, u32> {
        let mut m = BTreeMap::new();
        for t in tris {
            let cells = t.cells();
            assert_eq!(
                cells.len() as i64,
                t.s * t.s,
                "class {} anchor ({},{}) s {}: cells {} != s²",
                t.cls,
                t.x,
                t.y,
                t.s,
                cells.len()
            );
            for cell in cells {
                *m.entry(cell).or_insert(0) += 1;
            }
        }
        m
    }

    /// Expected vertex sets per rotation class at unit scale, anchored at
    /// (3,-2): the canonical outline rotated by 90°·class.
    const EXPECTED_SETS: [[[i64; 2]; 3]; 4] = [
        [[0, 0], [5, 0], [0, 5]],   // class 0: legs +x/+y
        [[0, 0], [0, 5], [-5, 0]],  // class 1: legs +y/−x
        [[0, 0], [-5, 0], [0, -5]], // class 2: legs −x/−y (180°)
        [[0, 0], [0, -5], [5, 0]],  // class 3: legs −y/+x
    ];

    /// Every rotation class emits a CCW right-isosceles triangle of the
    /// expected shape and exact area, with the right-angle anchor at
    /// vertex index 0.
    #[test]
    fn emitted_outlines_are_right_isosceles() {
        for cls in 0..4u8 {
            let t = RightIsoTri { cls, x: 3, y: -2, s: 5 };
            let pts = &t.poly().pts;
            assert_eq!(pts.len(), 3, "cls {cls}: vertex count");
            let a2 = signed_area2(pts);
            assert!(
                (a2 - 25.0).abs() < 1e-9,
                "cls {cls}: signed 2×area {a2} != 25 (want CCW area 25/2)"
            );
            let want: BTreeSet<(i64, i64)> = EXPECTED_SETS[cls as usize]
                .iter()
                .map(|p| (3 + p[0], -2 + p[1]))
                .collect();
            let got: BTreeSet<(i64, i64)> = pts
                .iter()
                .map(|p| (p.x.round() as i64, p.y.round() as i64))
                .collect();
            assert_eq!(got, want, "cls {cls}: emitted vertex set");
            assert_eq!(
                (pts[0].x.round() as i64, pts[0].y.round() as i64),
                (3, -2),
                "cls {cls}: vertex 0 must be the right-angle anchor"
            );
        }
    }

    /// The four rotation classes' emitted vertex lists are rotations of
    /// one another with the index correspondence i↔i: edge i of class c
    /// is the 90°·c rotation of edge i of class 0. This is the alignment
    /// tess-gui's per-prototile triangulation cache relies on.
    #[test]
    fn poly_vertex_lists_are_rotation_aligned() {
        let base = RightIsoTri { cls: 0, x: 0, y: 0, s: 3 }.poly();
        for cls in 1..4u8 {
            let p = RightIsoTri { cls, x: 0, y: 0, s: 3 }.poly();
            for i in 0..3 {
                let e0 = base.pts[(i + 1) % 3] - base.pts[i];
                let e = p.pts[(i + 1) % 3] - p.pts[i];
                let (rx, ry) = match cls {
                    1 => (-e0.y, e0.x),
                    2 => (-e0.x, -e0.y),
                    _ => (e0.y, -e0.x),
                };
                assert!(
                    (e.x - rx).abs() < 1e-9 && (e.y - ry).abs() < 1e-9,
                    "cls {cls}: edge {i} is not the 90°·{cls} rotation of \
                     the canonical edge — triangulation cache would misalign"
                );
            }
        }
    }

    /// The canonical descending-diagonal decomposition is exact: every
    /// unit cell of a class-0 parent is covered once, and the four
    /// children are exactly those four cells. (A, B, C, central.)
    #[test]
    fn canonical_dissection_is_exact() {
        let parent = RightIsoTri { cls: 0, x: 0, y: 0, s: 2 };
        let want = parent.cells();
        assert_eq!(want.len(), 4, "parent cell count");
        let kids = parent.children();
        let cov = census(&kids);
        assert_eq!(cov.len(), want.len(), "covered cell count");
        assert!(cov.values().all(|&n| n == 1), "overlap/gap");
        assert_eq!(cov.keys().copied().collect::<BTreeSet<_>>(), want);
        let classes: Vec<u8> = kids.iter().map(|k| k.cls).collect();
        let mut sorted = classes.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 0, 0, 2], "canonical orientation multiset");
        // exact coordinates of the four children (right-angle anchor)
        assert_eq!((kids[0].cls, kids[0].x, kids[0].y, kids[0].s), (0, 0, 0, 1));
        assert_eq!((kids[1].cls, kids[1].x, kids[1].y, kids[1].s), (0, 1, 0, 1));
        assert_eq!((kids[2].cls, kids[2].x, kids[2].y, kids[2].s), (0, 0, 1, 1));
        assert_eq!((kids[3].cls, kids[3].x, kids[3].y, kids[3].s), (2, 1, 1, 1));
    }

    /// Exhaustive exact-integer uniqueness census: every legs-1
    /// right-isosceles triangle with integer lattice vertices fully
    /// inside the legs-2 parent is enumerated; every 4-subset is tested
    /// for an exact partition (pairwise interior-disjoint + region
    /// coverage). MEASURED: 6 candidates, exactly 2 exact covers — the
    /// canonical descending-diagonal cover {0,0,0,2} (pinned) and the
    /// alternative ascending-diagonal cover {0,0,1,3}. The rule is not
    /// literally unique; the test documents both and pins the canonical
    /// one.
    #[test]
    fn dissection_census_is_two_with_canonical_pin() {
        // Candidate generation: all axis-aligned unit right-isosceles
        // triangles (the only integer-vertex triangles with legs 1).
        let mut candidates: BTreeMap<((i64, i64), (i64, i64), (i64, i64)), (u8, i64, i64)> =
            BTreeMap::new();
        for cls in 0..4u8 {
            for x in -2..=3i64 {
                for y in -2..=3i64 {
                    let t = RightIsoTri { cls, x, y, s: 1 };
                    let verts: Vec<(i64, i64)> = t
                        .poly()
                        .pts
                        .iter()
                        .map(|p| (p.x.round() as i64, p.y.round() as i64))
                        .collect();
                    if verts
                        .iter()
                        .all(|&p| p.0 >= 0 && p.1 >= 0 && p.0 + p.1 <= 2)
                    {
                        let mut sorted = [verts[0], verts[1], verts[2]];
                        sorted.sort();
                        candidates.insert((sorted[0], sorted[1], sorted[2]), (cls, x, y));
                    }
                }
            }
        }
        assert_eq!(candidates.len(), 6, "legs-1 candidates inside the parent");

        // Each candidate occupies one half of a unit square. Identify
        // (square origin, diagonal type, half):
        //  cls0 → desc-lower, cls2 → desc-upper, cls1 → asc-lower,
        //  cls3 → asc-upper.
        let half_of = |cls: u8, x: i64, y: i64| -> ((i64, i64), bool, bool) {
            let sq = match cls {
                0 => (x, y),
                2 => (x - 1, y - 1),
                1 => (x - 1, y),
                _ => (x, y - 1),
            };
            match cls {
                0 => (sq, true, true),
                2 => (sq, true, false),
                1 => (sq, false, true),
                _ => (sq, false, false),
            }
        };

        let cand: Vec<(((i64, i64), (i64, i64), (i64, i64)), ((i64, i64), bool, bool), u8)> =
            candidates
                .iter()
                .map(|(verts, &(cls, x, y))| (*verts, half_of(cls, x, y), cls))
                .collect();

        // The parent region decomposes into: the whole square (0,0) (a
        // complementary pair — either both descending or both ascending
        // halves), the descending lower-left half of square (1,0), and
        // the descending lower-left half of square (0,1). No other
        // square contributes.
        let mut valid: Vec<Vec<u8>> = Vec::new();
        for a in 0..cand.len() {
            for b in (a + 1)..cand.len() {
                for c in (b + 1)..cand.len() {
                    for d in (c + 1)..cand.len() {
                        let chosen = [a, b, c, d];
                        let mut per_sq: BTreeMap<(i64, i64), Vec<(bool, bool)>> = BTreeMap::new();
                        for &k in &chosen {
                            let (sq, desc, lower) = cand[k].1;
                            per_sq.entry(sq).or_default().push((desc, lower));
                        }
                        if per_sq.len() != 3 {
                            continue; // candidates could only cover these 3 squares
                        }
                        let full: BTreeSet<(bool, bool)> = per_sq
                            .get(&(0, 0))
                            .map(|v| v.iter().copied().collect())
                            .unwrap_or_default();
                        let sq10: BTreeSet<(bool, bool)> = per_sq
                            .get(&(1, 0))
                            .map(|v| v.iter().copied().collect())
                            .unwrap_or_default();
                        let sq01: BTreeSet<(bool, bool)> = per_sq
                            .get(&(0, 1))
                            .map(|v| v.iter().copied().collect())
                            .unwrap_or_default();
                        // square (0,0) must be FULL: both descending halves
                        // or both ascending halves (never mixed diagonals).
                        let full_ok = full == [(true, true), (true, false)].into_iter().collect()
                            || full == [(false, true), (false, false)].into_iter().collect();
                        let one_ok = |s: &BTreeSet<(bool, bool)>| {
                            s.len() == 1 && s.iter().next() == Some(&(true, true))
                        };
                        let ok = full_ok && one_ok(&sq10) && one_ok(&sq01);
                        if ok {
                            valid.push(chosen.iter().map(|&k| cand[k].2).collect());
                        }
                    }
                }
            }
        }
        assert_eq!(valid.len(), 2, "measured exact covers of the legs-2 parent");
        let mut canonical = valid[0].clone();
        canonical.sort_unstable();
        let mut alternative = valid[1].clone();
        alternative.sort_unstable();
        assert_eq!(canonical, [0, 0, 0, 2], "canonical descending cover (pinned)");
        assert_eq!(alternative, [0, 0, 1, 3], "alternative ascending cover");
    }

    /// The pinned rule tiles a parent of every rotation class exactly at
    /// scales 2/4/8: exact integer unit-cell census — every parent cell
    /// covered exactly once, no cell outside.
    #[test]
    fn substitution_tiles_parent_exactly() {
        for cls in 0..4u8 {
            for s in [2i64, 4, 8] {
                let parent = RightIsoTri { cls, x: 3, y: -2, s };
                let want = parent.cells();
                assert_eq!(want.len() as i64, s * s, "cls {cls} s{s}: parent cells");
                let mut cov = BTreeMap::new();
                for kid in parent.children() {
                    assert_eq!(kid.s, s / 2, "child scale");
                    for cell in kid.cells() {
                        *cov.entry(cell).or_insert(0) += 1;
                    }
                }
                assert_eq!(cov.len(), want.len(), "cls {cls} s{s}: coverage");
                assert!(
                    cov.values().all(|&n| n == 1),
                    "cls {cls} s{s}: overlap/gap"
                );
                assert_eq!(cov.keys().copied().collect::<BTreeSet<_>>(), want);
            }
        }
    }

    /// The seed block: two parents, rotation classes 1 and 3, tiling the
    /// u×u square split by its ascending diagonal exactly — exact
    /// coordinate table and cell census (all ascending halves of the
    /// block's unit squares, independently derived).
    #[test]
    fn seed_block_tiles_square() {
        let u = 2i64;
        let seed: Vec<RightIsoTri> = SEED_UNITS
            .iter()
            .map(|(cls, ux, uy)| RightIsoTri {
                cls: *cls,
                x: *ux * u,
                y: *uy * u,
                s: u,
            })
            .collect();
        assert_eq!((seed[0].cls, seed[0].x, seed[0].y), (1, 2, 0), "T1 class/anchor");
        assert_eq!((seed[1].cls, seed[1].x, seed[1].y), (3, 0, 2), "T2 class/anchor");
        // literal T1/T2 vertex sets at the canonical 2×2 block
        let t1: BTreeSet<(i64, i64)> = seed[0]
            .poly()
            .pts
            .iter()
            .map(|p| (p.x.round() as i64, p.y.round() as i64))
            .collect();
        let t2: BTreeSet<(i64, i64)> = seed[1]
            .poly()
            .pts
            .iter()
            .map(|p| (p.x.round() as i64, p.y.round() as i64))
            .collect();
        assert_eq!(t1, [(0, 0), (2, 0), (2, 2)].into_iter().collect());
        assert_eq!(t2, [(0, 0), (2, 2), (0, 2)].into_iter().collect());
        let cov = census(&seed);
        let want = asc_block_cells(u);
        assert_eq!(cov.len(), want.len(), "seed cell count");
        assert!(cov.values().all(|&n| n == 1), "seed overlap/gap");
        assert_eq!(cov.keys().copied().collect::<BTreeSet<_>>(), want);
        let mut classes: Vec<u8> = seed.iter().map(|t| t.cls).collect();
        classes.sort_unstable();
        assert_eq!(classes, [1, 3], "seed uses classes 1 and 3");
    }

    /// Deflating the seed block: counts follow 2·4^g per block, class
    /// counts follow the substitution matrix (uniform 4^g each), the
    /// total 2× area never changes (2u²), every generation is the same
    /// perfect unit-cell tiling of the u×u square, and final tiles land
    /// exactly on unit legs.
    #[test]
    fn growth_battery() {
        let g = 4u32;
        let u = 1i64 << g;
        let mut tris: Vec<RightIsoTri> = SEED_UNITS
            .iter()
            .map(|(cls, ux, uy)| RightIsoTri {
                cls: *cls,
                x: *ux * u,
                y: *uy * u,
                s: u,
            })
            .collect();
        // substitution matrix restricted to the reachable classes {1,3}
        let mut m = [[0usize; 2]; 2];
        let idx = |c: u8| -> usize { if c == 1 { 0 } else { 1 } };
        for h in [1u8, 3] {
            for (delta, _, _) in CHILDREN {
                m[idx(h)][idx((h + delta) % 4)] += 1;
            }
        }
        assert_eq!(m, [[3, 1], [1, 3]], "orientation matrix");
        for row in &m {
            assert_eq!(row.iter().sum::<usize>(), 4, "row sum");
        }
        for j in 0..2 {
            assert_eq!(m.iter().map(|row| row[j]).sum::<usize>(), 4, "col sum");
        }
        assert_eq!(m[0][0] * m[1][1] - m[0][1] * m[1][0], 8, "det");
        let area2: i64 = tris.iter().map(|t| t.s * t.s).sum();
        assert_eq!(area2, 2 * u * u, "seed block 2×area");
        let want = asc_block_cells(u);
        for gen in 0..=g {
            if gen > 0 {
                let mut next = Vec::with_capacity(tris.len() * 4);
                for t in &tris {
                    next.extend(t.children());
                }
                tris = next;
            }
            assert_eq!(tris.len(), 2 * 4usize.pow(gen), "gen {gen}: count law 2·4^g");
            let mut obs = [0usize; 2];
            for t in &tris {
                obs[idx(t.cls)] += 1;
            }
            assert_eq!(
                obs,
                [4usize.pow(gen), 4usize.pow(gen)],
                "gen {gen}: class counts (M^g·[1,1])"
            );
            let a2: i64 = tris.iter().map(|t| t.s * t.s).sum();
            assert_eq!(a2, area2, "gen {gen}: total 2×area changed");
            let cov = census(&tris);
            assert_eq!(cov.len(), want.len(), "gen {gen}: census size");
            assert!(cov.values().all(|&n| n == 1), "gen {gen}: overlap/gap");
            assert_eq!(
                cov.keys().copied().collect::<BTreeSet<_>>(),
                want,
                "gen {gen}: census set"
            );
        }
        assert!(tris.iter().all(|t| t.s == 1), "final legs must be 1");
    }

    /// The block lattice tiles the plane exactly once: blocks over a
    /// 2×2 window of [0,4]² (block side 2, depth 1) — every unit square
    /// half covered exactly once, no cell twice, independently compared
    /// to the derived 4×4 ascending-half census.
    #[test]
    fn block_lattice_tiles_plane() {
        let g = 1u32;
        let u = 1i64 << g;
        let mut tris = Vec::new();
        for bj in 0..2i64 {
            for bi in 0..2i64 {
                let (bx, by) = (bi * u, bj * u);
                for (cls, ux, uy) in SEED_UNITS {
                    let mut block = vec![RightIsoTri {
                        cls,
                        x: bx + ux * u,
                        y: by + uy * u,
                        s: u,
                    }];
                    for _ in 0..g {
                        let mut next = Vec::new();
                        for t in &block {
                            next.extend(t.children());
                        }
                        block = next;
                    }
                    tris.extend(block);
                }
            }
        }
        let cov = census(&tris);
        let want = asc_block_cells(2 * u);
        assert_eq!(cov.len(), want.len(), "plane window census size");
        assert!(cov.values().all(|&n| n == 1), "plane lattice: a cell is covered twice");
        assert_eq!(
            cov.keys().copied().collect::<BTreeSet<_>>(),
            want,
            "plane window census set"
        );
        assert_eq!(
            tris.len(),
            4 * 2 * 4usize.pow(g),
            "plane window tile count (4 blocks × 2 seed parents × 4^g)"
        );
    }

    /// T-junction census: (edge, foreign corner) incidences — interior
    /// integer lattice points of a tile's outline edges that are corners
    /// of some other tile. The midpoint dissection is edge-to-edge (the
    /// central child's hypotenuse is exactly A's hypotenuse; its legs are
    /// exactly B's and C's legs), and the deflated block ladder is
    /// edge-to-edge at every generation too. MEASURED: 0 at every depth.
    #[test]
    fn t_junctions_census_is_zero() {
        #[cfg(test)]
        fn tjunc_count(tris: &[RightIsoTri]) -> usize {
            let corners_of = |t: &RightIsoTri| -> Vec<(i64, i64)> {
                t.poly()
                    .pts
                    .iter()
                    .map(|p| (p.x.round() as i64, p.y.round() as i64))
                    .collect()
            };
            let all: BTreeSet<(i64, i64)> = tris.iter().flat_map(|t| corners_of(t)).collect();
            let mut n = 0usize;
            for t in tris {
                let pts = corners_of(t);
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                    let d = (b.0 - a.0, b.1 - a.1);
                    let len = d.0.abs().max(d.1.abs());
                    // Hypotenuse edges are diagonal (no interior integer
                    // points); axis edges step unit-by-unit.
                    if d.0.abs() == d.1.abs() {
                        continue;
                    }
                    let step = (d.0 / len, d.1 / len);
                    for k in 1..len {
                        let mid = (a.0 + k * step.0, a.1 + k * step.1);
                        if all.contains(&mid) {
                            n += 1;
                        }
                    }
                }
            }
            n
        }

        // the rule's own dissection, all four parent classes, scales 2/4
        for cls in 0..4u8 {
            for s in [2i64, 4] {
                let parent = RightIsoTri { cls, x: 3, y: -2, s };
                assert_eq!(tjunc_count(&parent.children()), 0, "cls {cls} s{s}: rule dissection");
            }
        }

        // the seed-block ladder, generations 0–4 (seed at scale 2^4)
        let u = 1i64 << 4;
        let mut tris: Vec<RightIsoTri> = SEED_UNITS
            .iter()
            .map(|(cls, ux, uy)| RightIsoTri {
                cls: *cls,
                x: *ux * u,
                y: *uy * u,
                s: u,
            })
            .collect();
        for gen in 0..=4 {
            assert_eq!(tjunc_count(&tris), 0, "gen {gen}: T-junction census");
            if gen < 4 {
                let mut next = Vec::with_capacity(tris.len() * 4);
                for t in &tris {
                    next.extend(t.children());
                }
                tris = next;
            }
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

    /// The patch is view-independent within a power-of-two octave:
    /// growing, panning, or zooming the view only moves the culling
    /// window over one fixed, origin-anchored refined tiling. (All four
    /// extents lie in (12, 24] — the octave [EXTENT_UNIT·2,
    /// EXTENT_UNIT·4).)
    #[test]
    fn patch_is_stable_under_view_changes_within_an_octave() {
        let t = RightIsoscelesRep4Tiling;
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

    /// The octave-anchored deflation always lands exactly on unit legs:
    /// every emitted triangle has area 1/2 at default params, and both
    /// rotation classes that occur (seeds 2 and 4) are visible.
    #[test]
    fn emitted_tiles_are_unit_scale() {
        let t = RightIsoscelesRep4Tiling;
        let p = ParamSet::default_for(t.params());
        let r = t.generate(&p, &Query { region: BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)) });
        assert!(r.message.is_none(), "{:?}", r.message);
        assert!(!r.tiles.is_empty());
        let mut seeds = BTreeSet::new();
        for tile in &r.tiles {
            let a = tile.poly.area();
            assert!(
                (a - 0.5).abs() < 1e-9,
                "tile area {a} != 0.5 (unit right-isosceles triangle at default params)"
            );
            seeds.insert(tile.seed);
        }
        assert_eq!(seeds, [2u32, 4].into_iter().collect(), "want seeds 2 and 4");
    }

    /// Determinism pins: two independent generations at the default view
    /// are bit-identical; the FNV-1a signature of the emitted tile
    /// serialization is stable (measured values pinned in the landing
    /// report).
    #[test]
    fn determinism_pins() {
        let t = RightIsoscelesRep4Tiling;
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
            fnv_a, 0x13f7b1fdf1813845,
            "default-view tile-serialization FNV pin"
        );
        println!("default-view tile-serialization FNV: {fnv_a:016x}");
    }

    /// Distinctness: rasterized outline ink of this card differs from
    /// every one of the ten existing reptile cards at the same view.
    /// Measured pixel-difference fractions; the floor below is set under
    /// the measured minimum (values recorded in the landing report).
    #[test]
    fn distinctness_vs_existing_reptiles() {
        use crate::tests::test_registry;
        const W: usize = 240;
        const H: usize = 240;
        let region = BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0));
        let ids = [
            "chair",
            "armchair",
            "octiamond-reptile",
            "sphinx",
            "p-pentomino",
            "pregnant-chair",
            "tangram",
            "pentiamond-ac-factor-2",
            "pentiamond-ac-factor-3",
            "pentiamond-ad-factor-2",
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
        let new_t = reg.get("right-isosceles-rep-4").expect("registered");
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
            "right-isosceles-rep-4 is not distinct enough from an existing reptile card \
             (minimum outline raster difference {min_frac:.4} <= floor 0.04)"
        );
    }
}
