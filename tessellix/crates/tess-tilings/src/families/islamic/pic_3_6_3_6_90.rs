//! Hankin PIC δ = 90° spoke partition on the trihexagonal (3.6.3.6)
//! substrate — the M170 leaderboard's trihexagonal δ = 90° row, exact-pinned
//! under the Kaplan cluster reading.
//!
//! ## Construction (the δ = 90° wall map)
//!
//! Roger Hankin's polygons-in-contact (PIC) construction launches two wall
//! rays from every substrate edge midpoint at the contact angle δ to the
//! edge, symmetric about the inward normal. At δ = 90° the pair degenerates
//! onto the normal itself: each ray departs an edge midpoint along the
//! **inward perpendicular**. For a regular polygon the inward normal at an
//! edge midpoint is the radius through the centre, so all rays of a tile
//! concur at its centre — one cluster per tile (the Kaplan cluster
//! heuristic). The wall map of each substrate tile is therefore its spokes
//! `C → M_k` (centre to every edge midpoint), and the partition faces are
//! the **vertex quads** between adjacent spokes:
//!
//! `face_k = [C, M_{k-1}, V_k, M_k]`, `M_j` the midpoint of edge `V_j V_{j+1}`.
//!
//! One lattice cell holds 12 faces in two seed classes:
//!
//! | seed | piece                                   | n  | area       |
//! |------|-----------------------------------------|----|------------|
//! | 0    | hexagon vertex quad (kite 60-90-90-120) | 6  | `√3/4`     |
//! | 1    | triangle vertex quad (similar kite)     | 6  | `√3/12`    |
//!
//! `Σ = 6(√3/4) + 6(√3/12) = 3√3/2 + √3/2 = 2√3 = |det|` exactly over
//! Q(√3). Corner census exactly {60°, 90°, 120°}: the substrate hexagon's
//! interior angle 120° and the triangle's 60° at the substrate vertices,
//! the central angles 60° (hexagon) / 120° (triangle) at the centres, and
//! the spoke ⊥ edge right angle at both midpoints. The twelve quads are
//! mutually similar kites (side ratio √3 : 1, angle multiset
//! {60°, 90°, 90°, 120°} — the hexagon quads at scale 1, the triangle
//! quads at scale 1/√3), so the partition is monochromatic in shape with
//! two seed classes (substrate primary/secondary).
//!
//! Every vertex coordinate is a `(p+q√3)/12` surd with integer p, q (the
//! table stores numerator quadruples `[p, q, r, s]`, vertex =
//! `((p+q√3)/12, (r+s√3)/12)`). **Honest deviation:** the brief's /4 grid
//! is impossible for this card — the triangle centroids (1, √3/3) and
//! (0, 2√3/3) need denominator 3 and the hexagon edge midpoints (3/4, √3/4)
//! need denominator 4; the least common grid is /12, and the numerators
//! stay integers there. Derived from the registered `trihexagonal()`
//! substrate by exact Q(√3) arithmetic and re-verified there (coverage
//! exactly 1× on two ≥40×40 grids, every interior wall edge in exactly 2
//! faces, Σdeg = 2E, 0 T-junctions, full angle census, all symmetry
//! probes; `.scratch/pic-sweep/`).
//!
//! ## Provenance — distinct from the full-chord δ = 90° resolution
//!
//! The M170 PIC-explorer leaderboard put trihexagonal δ = 90° at the top
//! of the grid. M175's exact-pin follow-up showed that under `sweep.rs`'s
//! full-chord semantics (rays continue until they meet another substrate
//! edge) δ = 90° resolves onto already-registered tilings — trihexagonal
//! → rhombille — so that reading owed no new entry. This card pins the
//! **other** δ = 90° reading: rays that concur at the tile centre (the
//! Kaplan cluster reading above), whose vertex-quad partition is a distinct
//! exact tiling — 12 similar kites per cell, not the rhombi of the
//! rhombille. Exploration proposes, exactness disposes; the quads
//! partition exactly and conformally, so it lands.
//!
//! ## Symmetry — verified exactly p6m
//!
//! Positive probes (each mapping every orbit face onto an orbit face plus
//! an exact lattice translation): rot60 about the hexagon centre O, rot120
//! about both triangle centroids, rot180 about the hexagon vertices
//! (1, 0) and (1/2, √3/2) — the vertex-type 2-fold centres, NOT the edge
//! midpoints (a midpoint 2-fold would need the partition to be invariant
//! under a half-turn that swaps the two adjacent kites' spoke geometry,
//! which it is not), mirrors y = 0, x = 0, y = √3, x = 2 and the 60° line
//! through O. Negative probes (must fail, pinning the group to *exactly*
//! p6m): rot90 about O, rot60 about the 2-fold site (1, 0), rot60 about
//! the 3-fold site (1, √3/3), rot180 about (3/8, √3/8), and the mirror
//! y = √3/4.
//!
//! ## Determinism bank
//!
//! Two CLI exports of the default view are byte-identical: 393,199 B,
//! FNV-1a-64 `0x79242c28627261e6`, md5
//! `c14f095ee94f24df18933ff59e2b0b9b` (2276 tiles); in-process render
//! determinism is pinned tile-for-tile by the standard trio's
//! `check_det`. Evidence: `.scratch/pic-sweep/determinism_bank.txt`.
//!
//! No image, PDF or other visual material is ingested; the construction is
//! derived from published mathematics (Hankin's PIC rays; Kaplan's
//! contact-angle clusters) with prose fair-use reference only.
use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// √3 — `2·(√3/2)`, the substrate's apothem constant doubled (exact in
/// f64); `consts::SQRT_3` is unstable at this crate's MSRV.
const H: f64 = 0.866_025_403_784_438_6;
const RT3: f64 = 2.0 * H;

/// Cell constructor: each vertex is `(p + q√3)/12` (integer numerators,
/// verified exact for the whole cell by the Q(√3) spike; the /12 grid is
/// the least common denominator of the triangle centroids' /3 and the edge
/// midpoints' /4 — see the module header).
fn cell(seed: u32, g: &[[f64; 4]]) -> Cell {
    Cell {
        seed,
        poly: Polygon::from_slice(
            &g.iter()
                .map(|q| Vec2::new((q[0] + q[1] * RT3) / 12.0, (q[2] + q[3] * RT3) / 12.0))
                .collect::<Vec<_>>(),
        ),
    }
}

/// Hankin PIC δ = 90° spoke partition (3.6.3.6 substrate).
pub fn pic_3_6_3_6_90() -> LatticeTiling {
    let cells = vec![
        // seed 0 — hexagon vertex quad [O, M5, V0, M0], area √3/4
        cell(0, &[
            [0.0,0.0,0.0,0.0],
            [9.0,0.0,0.0,-3.0],
            [12.0,0.0,0.0,0.0],
            [9.0,0.0,0.0,3.0],
        ]),
        // seed 0 — hexagon vertex quad, area √3/4 (2)
        cell(0, &[
            [0.0,0.0,0.0,0.0],
            [9.0,0.0,0.0,3.0],
            [6.0,0.0,0.0,6.0],
            [0.0,0.0,0.0,6.0],
        ]),
        // seed 0 — hexagon vertex quad, area √3/4 (3)
        cell(0, &[
            [0.0,0.0,0.0,0.0],
            [0.0,0.0,0.0,6.0],
            [-6.0,0.0,0.0,6.0],
            [-9.0,0.0,0.0,3.0],
        ]),
        // seed 0 — hexagon vertex quad, area √3/4 (4)
        cell(0, &[
            [0.0,0.0,0.0,0.0],
            [-9.0,0.0,0.0,3.0],
            [-12.0,0.0,0.0,0.0],
            [-9.0,0.0,0.0,-3.0],
        ]),
        // seed 0 — hexagon vertex quad, area √3/4 (5)
        cell(0, &[
            [0.0,0.0,0.0,0.0],
            [-9.0,0.0,0.0,-3.0],
            [-6.0,0.0,0.0,-6.0],
            [0.0,0.0,0.0,-6.0],
        ]),
        // seed 0 — hexagon vertex quad, area √3/4 (6)
        cell(0, &[
            [0.0,0.0,0.0,0.0],
            [0.0,0.0,0.0,-6.0],
            [6.0,0.0,0.0,-6.0],
            [9.0,0.0,0.0,-3.0],
        ]),
        // seed 1 — triangle t0 vertex quad [C_t0, M2, V0, M0], area √3/12
        cell(1, &[
            [12.0,0.0,0.0,4.0],
            [15.0,0.0,0.0,3.0],
            [18.0,0.0,0.0,6.0],
            [12.0,0.0,0.0,6.0],
        ]),
        // seed 1 — t0 vertex quad, area √3/12 (2)
        cell(1, &[
            [12.0,0.0,0.0,4.0],
            [12.0,0.0,0.0,6.0],
            [6.0,0.0,0.0,6.0],
            [9.0,0.0,0.0,3.0],
        ]),
        // seed 1 — t0 vertex quad, area √3/12 (3)
        cell(1, &[
            [12.0,0.0,0.0,4.0],
            [9.0,0.0,0.0,3.0],
            [12.0,0.0,0.0,0.0],
            [15.0,0.0,0.0,3.0],
        ]),
        // seed 1 — triangle t1 vertex quad [C_t1, M2, V0, M1], area √3/12
        cell(1, &[
            [0.0,0.0,0.0,8.0],
            [3.0,0.0,0.0,9.0],
            [0.0,0.0,0.0,12.0],
            [-3.0,0.0,0.0,9.0],
        ]),
        // seed 1 — t1 vertex quad, area √3/12 (5)
        cell(1, &[
            [0.0,0.0,0.0,8.0],
            [-3.0,0.0,0.0,9.0],
            [-6.0,0.0,0.0,6.0],
            [0.0,0.0,0.0,6.0],
        ]),
        // seed 1 — t1 vertex quad, area √3/12 (6)
        cell(1, &[
            [0.0,0.0,0.0,8.0],
            [0.0,0.0,0.0,6.0],
            [6.0,0.0,0.0,6.0],
            [3.0,0.0,0.0,9.0],
        ]),
    ];
    LatticeTiling {
        id: "pic-3-6-3-6-90",
        name: "Hankin PIC δ=90° spoke partition (3.6.3.6)",
        description: "Hankin polygons-in-contact on the trihexagonal (3.6.3.6) substrate at contact angle 90°: rays depart edge midpoints along the inward perpendicular, concurring at each tile centre (Kaplan cluster reading); the wall network is the centre-to-midpoint spokes and the partition faces are the vertex quads between adjacent spokes — 6 hexagon kites + 6 similar triangle kites per lattice cell, exact over Q(√3), wallpaper group p6m. Distinct from the full-chord δ=90° reading, which resolves onto the registered rhombille (M175).",
        lattice: [Vec2::new(2.0, 0.0), Vec2::new(1.0, RT3)],
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}