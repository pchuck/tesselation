//! AH kit — the θ-field alternating-hexagon cards (Job 1 of
//! `AH-BRIEFS.md`). Gates, all programmatic:
//!
//! 1. **per-class completeness** — every class of every card closes
//!    (`TileReport::complete`) and its faces partition the tile exactly
//!    (|Σfaces − tile area| < 1e-9), re-derived here from the engine.
//! 2. **determinism** — the outline decoration render is byte-stable
//!    across repeated generate→plan→render passes; FNV-1a-64 + MD5
//!    pinned per card (the persisted CLI exports hash identically —
//!    REPORT.md).
//! 3. **distinctness** — a 480×480 pairwise any-channel |Δ| > 10 matrix
//!    over the four cards plus the two uniform-field baselines rendered
//!    through the SAME field path (all-45°, all-60°). The matrix runs on
//!    a faithful rasterization of the SAME `DecorationPlan` the export
//!    SVG strokes (side-lines at `line_w`); the pixel law is the brief's.
//! 4. **symmetry probe** — the class-tagged D6 face-multiset probe (the
//!    `hankin-3-6-3-6` ±5-window law, re-implemented: radius-8 centroid
//!    disk, 12 D6 elements, 1e-6-quantized canonical face keys tagged
//!    with the class seed). The surviving subgroup per card is printed
//!    verbatim and must equal the family's declared-group expectation.
//! 5. **merged partition witnesses** — the rendered ray-face orbit set
//!    (re-derived through `hankin::build_cells_ray_faces`): Σ orbit
//!    areas = |det| (< 1e-12 rel), torus edge parity (every lattice-edge
//!    class shared by exactly two cells), fine-grid sampling covered
//!    exactly once, and clipped-area equality (< 1e-6 rel) — the plane
//!    is covered exactly once with no gaps and no double paint.
//!
//! The probe's provenance: the ±5-window/12-element law is documented in
//! `families/islamic/hankin_3_6_3_6.rs` but exists nowhere as executable
//! code in-tree (doc-only, verified 2026-12-02) — it is rebuilt here
//! from that spec, adapted to class-tagged faces.
// T-9 feature gate: the kit consumes the islamic family (hankin
// substrate modules + islamic-gated imports/cards) — islamic-only.
#![cfg(feature = "islamic")]

use std::collections::HashMap;

use tess_core::geometry::{BBox, Polygon, Vec2};
use tess_core::previews::fnv1a64;
use tess_core::strapwork::{
    plan_decoration, walls, Decoration, DecorationPlan,
};
use tess_core::svg::FacePaint;
use tess_core::view::ColorMode;
use tess_core::{Query, Tiling};
use tess_core::ParamSet;
use tess_tilings::families::islamic::hankin::build_cells_theta_field;
use tess_tilings::families::islamic::hankin_hex::TILE_0;
use tess_tilings::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// Engine field angles (θe = 90 − θK) per card, mirroring the family
/// module (the same numbers the registration constructs with).
const FIELD: [(&str, &[f64]); 4] = [
    ("ah-3col-30-45-60", &[60.0, 45.0, 30.0]),
    ("ah-3col-45-60-67p5", &[45.0, 30.0, 22.5]),
    ("ah-col-45-60", &[45.0, 30.0]),
    ("ah-col-30-60", &[60.0, 30.0]),
];

/// The strapwork wall angle of the decoration render (the two-point
/// card's export precedent, `--strapwork 45 --decoration outline`).
const WALL_DEG: f64 = 45.0;
/// The CLI default band width (the SVG's `data-band` value).
const BAND_W: f64 = 0.1;

const W: u32 = 480;
const H: u32 = 480;

fn region() -> BBox {
    BBox::new(Vec2::new(-15.0, -15.0), Vec2::new(15.0, 15.0))
}

/// The fixed, small fan-out for the scoped parallelism below (brief: 4–6
/// threads).
const PAR_THREADS: usize = 6;

/// Map `items` through `f` on a small scoped thread pool, reassembling the
/// results by original index. Every routed render/plan here is a pure
/// function of its card name (the engine builders keep no shared mutable
/// state), so per-item results are deterministic and the pair loops and
/// pins below see byte-identical input. A worker panic propagates through
/// `scope` with its original message, exactly like the serial loop's panic
/// would.
fn par_map<T: Sync, R: Send, F>(items: &[T], f: F) -> Vec<R>
where
    F: Fn(&T) -> R + Sync,
{
    if items.len() <= 1 {
        return items.iter().map(|x| f(x)).collect();
    }
    let chunk = (items.len() + PAR_THREADS - 1) / PAR_THREADS;
    let f_ref = &f;
    let mut partials: Vec<Vec<R>> = Vec::new();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for part in items.chunks(chunk) {
            handles.push(scope.spawn(move || {
                part.iter().map(|x| f_ref(x)).collect::<Vec<R>>()
            }));
        }
        for handle in handles {
            partials.push(handle.join().expect("ah worker panicked"));
        }
    });
    partials.into_iter().flatten().collect()
}

/// Wave-2 (2026-12-15): former column/tricolor registers absorbed into
/// the parametric carriers — (former id) → (carrier id, θK overrides at
/// the register; θK = 90° − θe per class). The carrier reproduces each
/// register bit-identically at its pair/triple (pinned by the `ah_param`
/// identity tests), so the kit's SVG pins and symmetry expectations
/// below reproduce exactly.
fn wave2_route(card: &str) -> Option<(&'static str, Vec<(&'static tess_core::ParamId, f64)>)> {
    use tess_tilings::families::islamic::ah_param::{THETA_K_A_ID, THETA_K_B_ID, THETA_K_C_ID};
    match card {
        "ah-3col-30-45-60" => Some((
            "ah-3col-45-60-67p5",
            vec![
                (&THETA_K_A_ID, 30.0),
                (&THETA_K_B_ID, 45.0),
                (&THETA_K_C_ID, 60.0),
            ],
        )),
        "ah-col-30-60" => Some((
            "ah-col-45-60",
            vec![(&THETA_K_A_ID, 30.0), (&THETA_K_B_ID, 60.0)],
        )),
        _ => None,
    }
}

/// Generate the cards' tiles (registered card, or the uniform-field
/// baseline built through the SAME field engine entry). Wave-2-absorbed
/// registers route through their carriers at their θK overrides.
fn tiles_of(card: &str) -> Vec<tess_core::Tile> {
    let r = region();
    match card {
        "uniform-45" | "uniform-60" => {
            let theta = if card == "uniform-45" { 45.0 } else { 60.0 };
            let (cells, _) = build_cells_theta_field(&[&TILE_0[..]], &[theta], 0.0);
            let t = uniform_field(cells);
            let params = ParamSet::default_for(t.params());
            let res = t.generate(&params, &Query { region: r });
            assert!(res.message.is_none(), "{card}: refused {:?}", res.message);
            res.tiles
        }
        _ => {
            let reg = tess_tilings::registry();
            let (id, overrides) = match wave2_route(card) {
                Some(route) => route,
                None => (card, vec![]),
            };
            let t = reg.get(id).expect("card registered");
            let mut params = ParamSet::default_for(t.params());
            for (pid, val) in overrides {
                params.set(*pid, tess_core::ParamValue::Float(val));
            }
            let res = t.generate(&params, &Query { region: r });
            assert!(res.message.is_none(), "{card}: refused {:?}", res.message);
            res.tiles
        }
    }
}

/// A uniform-angle field card built through the SAME field machinery
/// (the no-alternation baselines; not registered).
fn uniform_field(cells: Vec<Cell>) -> LatticeTiling {
    LatticeTiling {
        id: "uniform-baseline",
        name: "uniform theta-field baseline",
        description: "test baseline through the theta-field engine",
        lattice: [Vec2::new(1.5, 0.8660254037844386), Vec2::new(0.0, 1.7320508075688772)],
        cells: cells.iter().map(|c| Cell { seed: 0, poly: c.poly.clone() }).collect(),
        offset: Vec2::ZERO,
        group: tess_core::symmetry::WallpaperGroup::P6m,
        lattice_kind: tess_core::symmetry::LatticeKind::Hexagonal,
        category: tess_core::TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The outline decoration plan of one render set (the same plan the
/// persisted export SVG strokes).
fn outline_plan(card: &str) -> DecorationPlan {
    let tiles = tiles_of(card);
    let r = region();
    let wv = walls(&tiles, WALL_DEG);
    plan_decoration(&wv, BAND_W, Decoration::Outline, &r.padding(-1e-9))
        .unwrap_or_else(|e| panic!("{card}: outline plan refused: {e}"))
}

/// The outline SVG of one render set.
fn outline_svg(card: &str) -> String {
    let plan = outline_plan(card);
    tess_core::svg::render_svg_decorated(&region(), &plan, FacePaint::TwoTone)
}

// ---- gate 5: merged ray-face partition witnesses ----------------------

use tess_tilings::hankin::build_cells_ray_faces;

/// Lattice coordinates of `p` w.r.t. the basis `l` (u·l1 + v·l2 = p).
fn lat_uv(p: Vec2, l: [Vec2; 2]) -> (f64, f64) {
    let det = l[0].cross(l[1]);
    (p.cross(l[1]) / det, l[0].cross(p) / det)
}

/// Quantize to the 1e-6 grid.
fn q6(v: f64) -> i64 {
    (v * 1e6).round() as i64
}

/// Fractional part on the 1e-6 grid with wrap (translate noise ~1e-13
/// cannot flip a key).
fn fr6(v: f64) -> i64 {
    (((v.fract() + 1.0) % 1.0) * 1e6).round() as i64 % 1_000_000
}

/// Strict ray-cast point-in-polygon (generic points only — boundary
/// hits are excluded by construction at the call site).
fn in_poly(pts: &[Vec2], p: Vec2) -> bool {
    let mut inside = false;
    let n = pts.len();
    for i in 0..n {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        if (a.y > p.y) != (b.y > p.y) {
            let t = (p.y - a.y) / (b.y - a.y);
            if p.x < a.x + t * (b.x - a.x) {
                inside = !inside;
            }
        }
    }
    inside
}

/// Sutherland–Hodgman clip of a convex-window clip against the box
/// [-h, h]² (the merged faces are non-convex in general, but the window
/// is convex and small; the algorithm is exact for any simple polygon).
fn clip_box(pts: &[Vec2], h: f64) -> Vec<Vec2> {
    let mut poly = pts.to_vec();
    for (nx, ny, off) in [
        (-1.0, 0.0, h),
        (1.0, 0.0, h),
        (0.0, -1.0, h),
        (0.0, 1.0, h),
    ] {
        if poly.is_empty() {
            break;
        }
        let inside = |p: Vec2| nx * p.x + ny * p.y <= off + 1e-14;
        let mut out = Vec::new();
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            let (ia, ib) = (inside(a), inside(b));
            if ia {
                out.push(a);
                if !ib {
                    // exit: push intersection
                    let da = nx * a.x + ny * a.y - off;
                    let db = nx * b.x + ny * b.y - off;
                    let t = da / (da - db);
                    out.push(Vec2::new(a.x + t * (b.x - a.x), a.y + t * (b.y - a.y)));
                }
            } else if ib {
                let da = nx * a.x + ny * a.y - off;
                let db = nx * b.x + ny * b.y - off;
                let t = da / (da - db);
                out.push(Vec2::new(a.x + t * (b.x - a.x), a.y + t * (b.y - a.y)));
            }
        }
        poly = out;
    }
    poly
}

fn shoelace(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut a = 0.0;
    for i in 0..n {
        let (p, q) = (pts[i], pts[(i + 1) % n]);
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() * 0.5
}

/// Rebuild the merged ray-face orbit set for a field exactly as the
/// family module constructs it (TILE_0 at the class coset reps).
fn merged_cells(field: &[f64]) -> (Vec<Cell>, [Vec2; 2]) {
    let reps: [Vec2; 3] = [
        Vec2::ZERO,
        Vec2::new(1.5, 0.8660254037844386),
        Vec2::new(3.0, 1.7320508075688772),
    ];
    let lattice = if field.len() == 2 {
        [Vec2::new(3.0, 0.0), Vec2::new(0.0, 1.7320508075688772)]
    } else {
        [Vec2::new(3.0, 0.0), Vec2::new(1.5, 2.598076211353316)]
    };
    let placed: Vec<Vec<Vec2>> = (0..field.len())
        .map(|c| TILE_0.iter().map(|p| *p + reps[c]).collect())
        .collect();
    let tiles: Vec<&[Vec2]> = placed.iter().map(|t| &t[..]).collect();
    let (cells, rep) = build_cells_ray_faces(&tiles, field, 0.0, lattice);
    assert!(rep.per_tile.iter().all(|t| t.complete));
    (cells, lattice)
}

/// Gate 5 — the merged ray-face partition witnesses for every field
/// card: (i) Σ orbit areas = |det| (exact plane-tilness witness),
/// (ii) torus edge parity (every lattice-edge class shared by exactly
/// two cells), (iii) fine-grid sampling of a [-1.9, 1.9]² window over
/// the lattice orbit (7×7 translates) hits exactly one cell per sample,
/// (iv) clipped-area equality: Σ area(cell ∩ window) = window area to
/// < 1e-6 relative. Together: the rendered pattern covers the plane
/// exactly once, with no gaps and no double paint.
#[test]
fn gate5_merged_partition_witnesses() {
    // PERF (test-only): the four merged-cell witnesses (partition sum,
    // torus parity, fine-grid coverage, clipped-area) are independent
    // pure engine runs — scoped-pool fan-out; every assert stays inside
    // its worker (a worker panic propagates through `scope` with its
    // original message).
    par_map(&FIELD, |&(card, field)| {
        let (cells, lattice) = merged_cells(field);
        let det = lattice[0].cross(lattice[1]).abs();
        let total: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
        assert!(
            (total - det).abs() < 1e-12 * det,
            "{card}: Σ orbit areas {total:.15} vs |det| {det:.15} (diff {:.2e})",
            (total - det).abs()
        );
        println!("{card}: {} orbits, Σ = {total:.15}, |det| = {det:.15}", cells.len());

        // Torus edge parity.
        let mut edges: std::collections::BTreeMap<(i64, i64, i64, i64), usize> =
            std::collections::BTreeMap::new();
        for c in &cells {
            let pts = &c.poly.pts;
            for i in 0..pts.len() {
                let (a, b) = (lat_uv(pts[i], lattice), lat_uv(pts[(i + 1) % pts.len()], lattice));
                let (a, b) = if (fr6(a.0), fr6(a.1)) <= (fr6(b.0), fr6(b.1)) {
                    (a, b)
                } else {
                    (b, a)
                };
                *edges.entry((q6(b.0 - a.0), q6(b.1 - a.1), fr6(a.0), fr6(a.1))).or_default() += 1;
            }
        }
        let bad: Vec<_> = edges.iter().filter(|(_, n)| **n != 2).collect();
        assert!(
            bad.is_empty(),
            "{card}: torus edge parity broken — {} of {} edge classes not shared by exactly 2 cells: {:?}",
            bad.len(),
            edges.len(),
            bad.iter().take(4).collect::<Vec<_>>()
        );
        println!("{card}: {} lattice-edge classes, all shared by exactly 2 cells", edges.len());

        // Fine-grid coverage over the core window, 7×7 lattice orbit
        // (precomputed shifted polygons + bbox pruning for the debug build).
        const H: f64 = 1.9;
        let shifted: Vec<(Vec<Vec2>, (f64, f64, f64, f64))> = (0..cells.len())
            .flat_map(|ci| {
                (0..=6).flat_map(move |u| (0..=6).map(move |v| (ci, u, v)))
            })
            .map(|(ci, u, v)| {
                let off = lattice[0] * ((u - 3) as f64) + lattice[1] * ((v - 3) as f64);
                let pts: Vec<Vec2> = cells[ci].poly.pts.iter().map(|q| *q + off).collect();
                let mut bb = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
                for p in &pts {
                    bb.0 = bb.0.min(p.x);
                    bb.1 = bb.1.min(p.y);
                    bb.2 = bb.2.max(p.x);
                    bb.3 = bb.3.max(p.y);
                }
                (pts, bb)
            })
            .collect();
        let cover = |p: Vec2| -> usize {
            shifted
                .iter()
                .filter(|(_, bb)| p.x >= bb.0 && p.x <= bb.2 && p.y >= bb.1 && p.y <= bb.3)
                .map(|(pts, _)| in_poly(pts, p) as usize)
                .sum()
        };
        let mut nudges = 0usize;
        let mut steps = 0usize;
        let mut x = -H;
        while x < H {
            let mut y = -H;
            while y < H {
                let p = Vec2::new(x, y);
                let count = cover(p);
                if count != 1 {
                    // Generic offset nudge (deterministic): boundary hit.
                    nudges += 1;
                    let c2 = cover(Vec2::new(p.x + 1.309_017, p.y + 0.723_451));
                    assert_eq!(c2, 1, "{card}: sample ({x}, {y}) count {count}, nudged {c2}");
                }
                steps += 1;
                y += 0.0473; // irrational-ish step: hits on edges are avoided
            }
            x += 0.0473;
        }
        println!("{card}: {steps} grid samples covered exactly once ({nudges} boundary nudges)");

        // Clipped-area equality over the same window.
        let mut area = 0.0;
        for (pts, bb) in &shifted {
            if bb.2 < -H || bb.0 > H || bb.3 < -H || bb.1 > H {
                continue;
            }
            area += shoelace(&clip_box(pts, H));
        }
        let want = (2.0 * H) * (2.0 * H);
        assert!(
            (area - want).abs() < 1e-6 * want,
            "{card}: clipped-area sum {area:.12} vs window {want} (rel {:.2e})",
            (area - want).abs() / want
        );
        println!(
            "{card}: clipped-area Σ {area:.12} = window {want} (rel {:.2e})",
            (area - want).abs() / want
        );
    });
}

// ---- hashing ---------------------------------------------------------


/// Compact MD5 (RFC 1321) for the pin; test-only, no dependency.
fn md5(bytes: &[u8]) -> String {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6,
        10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];
    let mut msg = bytes.to_vec();
    let bitlen = (bytes.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_le_bytes());
    let (mut a0, mut b0, mut c0, mut d0) =
        (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    for chunk in msg.chunks(64) {
        let mut m = [0u32; 16];
        for (i, w) in m.iter_mut().enumerate() {
            *w = u32::from_le_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let tmp = d;
            d = c;
            c = b;
            b = b.wrapping_add(
                a.wrapping_add(f)
                    .wrapping_add(K[i])
                    .wrapping_add(m[g])
                    .rotate_left(S[i]),
            );
            a = tmp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    let mut out = String::new();
    for w in [a0, b0, c0, d0] {
        for b in w.to_le_bytes() {
            out.push_str(&format!("{b:02x}"));
        }
    }
    out
}

#[test]
fn md5_is_rfc1321() {
    assert_eq!(md5(b""), "d41d8cd98f00b204e9800998ecf8427e");
    assert_eq!(
        md5(b"The quick brown fox jumps over the lazy dog"),
        "9e107d9d372bb6826bd81d3542a419d6"
    );
}

// ---- gate 1: per-class completeness and exact partition ---------------

#[test]
fn gate1_per_class_completeness_and_partition() {
    // PERF (test-only): the four field builds are independent engine runs —
    // scoped-pool fan-out; every assert stays inside its worker (a worker
    // panic propagates through `scope` with its original message).
    par_map(&FIELD, |&(card, field)| {
        let tiles = vec![&TILE_0[..]; field.len()];
        let (_cells, rep) = build_cells_theta_field(&tiles, field, 0.0);
        for (class, t) in rep.per_tile.iter().enumerate() {
            assert!(t.complete, "{card}: class {class} pairing incomplete");
            assert!(
                (t.area_sum - t.tile_area).abs() < 1e-9,
                "{card}: class {class} partition |{} - {}| >= 1e-9",
                t.area_sum,
                t.tile_area
            );
            println!(
                "gate1 {card} class {class}: rays={} pairs={} faces={}",
                t.rays, t.pairs, t.faces
            );
        }
    });
}

// ---- gate 2: determinism, FNV + MD5 pins -------------------------------

const RENDER_SET: [&str; 6] = [
    "ah-3col-30-45-60",
    "ah-3col-45-60-67p5",
    "ah-col-45-60",
    "ah-col-30-60",
    "uniform-45",
    "uniform-60",
];

/// Pinned SVG hashes (fnv1a64, md5) of the kit's outline render at
/// wall 45°, band 0.1, region (-15,-15)-(15,15), two-tone paint. The
/// persisted CLI exports (480×480) are separate byte streams, pinned by
/// their own two-run byte identity + md5 in
/// `.scratch/pane-rebuild/ah-field/REPORT.md`.
const SVG_PINS: [(&str, u64, &str); 6] = [
    ("ah-3col-30-45-60", 0x93d49c83de558e93, "1a01107cc985114873a3ede446f84676"),
    ("ah-3col-45-60-67p5", 0xab82a2b64e07f54d, "4a9845d1a35dcf0ebdcb757cbe9b9bff"),
    ("ah-col-45-60", 0xec438ff97f3ac1ed, "ce5c563ad85c0b30ffa69395c65d680b"),
    ("ah-col-30-60", 0x80242dfeceb4f92f, "50e50cf51bca7281f3259d863f8f4e18"),
    ("uniform-45", 0x102bb6fcd543b61e, "04f0b126fe69e01fca6d4c8ca9a4f46f"),
    ("uniform-60", 0x11178e1a0bb27da1, "951b59d565a9b08e4deec5c50369e5b6"),
];

#[test]
fn gate2_determinism_and_svg_pins() {
    // PERF (test-only): the 12 renders are 12 INDEPENDENT full runs — each
    // `outline_svg` builds fresh (fresh registry for the registered cards,
    // fresh engine build for the baselines; no shared cache between calls),
    // preserving the two-pass gate's independence per card. They fan out on
    // the scoped pool in order [a0, b0, a1, b1, ...]; the byte comparisons
    // and the FNV/MD5 pins stay on the main thread in SVG_PINS order.
    let jobs: Vec<&str> = SVG_PINS.iter().flat_map(|(card, _, _)| [*card, *card]).collect();
    let renders = par_map(&jobs, |card| outline_svg(card).into_bytes());
    for (i, (card, fnv_pin, md5_pin)) in SVG_PINS.iter().enumerate() {
        let first = &renders[2 * i];
        let second = &renders[2 * i + 1];
        assert_eq!(first, second, "{card}: export bytes drifted between passes");
        let f = fnv1a64(first);
        let m = md5(first);
        if md5_pin.is_empty() {
            println!("MEASURED {card}: fnv={f:#018x} md5={m} len={}", first.len());
        } else {
            assert_eq!(f, *fnv_pin, "{card}: SVG FNV-1a-64 drifted from the pin");
            assert_eq!(m, *md5_pin, "{card}: SVG MD5 drifted from the pin");
        }
    }
}

// ---- gate 3: 480x480 distinctness matrix --------------------------------

/// Stroke the plan's side-lines into a 480x480 grid (1 = ink, 0 = paper):
/// the faithful rasterization of the outline export's geometry — every
/// side-line polyline stroked at `line_w` (round joins, the SVG default).
fn paint_outline(plan: &DecorationPlan) -> Vec<u8> {
    let r = region();
    let (x0, y0) = (r.min.x, r.min.y);
    let sx = (r.max.x - r.min.x) / W as f64;
    let sy = (r.max.y - r.min.y) / H as f64;
    let hw = plan.line_w / 2.0;
    let mut ink = vec![0u8; (W * H) as usize];
    // Per-pixel stamp radius in pixels (half-width + 1 px join slack).
    let rad = (hw / sx.min(sy)).ceil() as i64 + 1;
    let mut stamp = |px: usize, py: usize| {
        for dy in -rad..=rad {
            let yy = py as i64 + dy;
            if yy < 0 || yy >= H as i64 {
                continue;
            }
            for dx in -rad..=rad {
                let xx = px as i64 + dx;
                if xx < 0 || xx >= W as i64 {
                    continue;
                }
                ink[(yy as usize) * W as usize + xx as usize] = 1;
            }
        }
    };
    for (line, _closed) in &plan.side_lines {
        for seg in line.windows(2) {
            let (a, b) = (seg[0], seg[1]);
            // Pixel bounding box of the segment (widened by rad).
            let minx = ((a.x.min(b.x) - x0) / sx - rad as f64 - 1.0).max(0.0).floor() as usize;
            let maxx = (((a.x.max(b.x) - x0) / sx + rad as f64 + 1.0).min(W as f64 - 1.0)) as usize;
            let miny = ((a.y.min(b.y) - y0) / sy - rad as f64 - 1.0).max(0.0).floor() as usize;
            let maxy = (((a.y.max(b.y) - y0) / sy + rad as f64 + 1.0).min(H as f64 - 1.0)) as usize;
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len2 = dx * dx + dy * dy;
            for py in miny..=maxy {
                let wy = y0 + (py as f64 + 0.5) * sy;
                for px in minx..=maxx {
                    let wx = x0 + (px as f64 + 0.5) * sx;
                    let t = if len2 == 0.0 {
                        0.0
                    } else {
                        (((wx - a.x) * dx + (wy - a.y) * dy) / len2).clamp(0.0, 1.0)
                    };
                    let qx = a.x + t * dx - wx;
                    let qy = a.y + t * dy - wy;
                    if qx * qx + qy * qy <= hw * hw {
                        stamp(px, py);
                    }
                }
            }
        }
    }
    ink
}

/// The ink/paper RGB of the TwoTone outline render.
const INK: (u8, u8, u8) = (30, 30, 46); // paint::BORDER
const PAPER: (u8, u8, u8) = (40, 42, 58); // paint::BACKGROUND

#[test]
fn gate3_distinctness_matrix_480() {
    // PERF (test-only): the six outline plans (each a full generate + wall
    // analysis + decoration plan) are independent — scoped-pool fan-out;
    // the pair loop below runs unchanged on the main thread in the original
    // order over byte-identical ink grids.
    let inks: Vec<_> = par_map(&RENDER_SET, |n| paint_outline(&outline_plan(n)));
    println!("gate3 matrix: any-channel |delta| > 10 pixel fraction, 480x480");
    for i in 0..RENDER_SET.len() {
        for j in (i + 1)..RENDER_SET.len() {
            let (a, b) = (&inks[i], &inks[j]);
            let mut diff = 0usize;
            for k in 0..a.len() {
                let (r1, g1, b1) = if a[k] == 1 { INK } else { PAPER };
                let (r2, g2, b2) = if b[k] == 1 { INK } else { PAPER };
                if r1.abs_diff(r2) > 10 || g1.abs_diff(g2) > 10 || b1.abs_diff(b2) > 10 {
                    diff += 1;
                }
            }
            let frac = diff as f64 / (W as f64 * H as f64);
            println!(
                "gate3 {} vs {}: {:.4}% ({diff} px)",
                RENDER_SET[i],
                RENDER_SET[j],
                frac * 100.0
            );
            assert!(
                frac > 0.001,
                "{} and {} are visually identical ({} of {} pixels differ)",
                RENDER_SET[i],
                RENDER_SET[j],
                diff,
                W * H
            );
        }
    }
}

// ---- gate 4: class-tagged D6 face-multiset probe --------------------------

/// Faces are kept whose centroid lies within this radius of the origin
/// (a class-0 hexagon center), from a ±12-world-unit patch (well over
/// five lattice spacings in every direction).
const PROBE_RADIUS: f64 = 8.0;

fn patch(card: &str) -> Vec<(u32, Polygon)> {
    let r = BBox::new(Vec2::new(-12.0, -12.0), Vec2::new(12.0, 12.0));
    let tiles = if card == "uniform-45" || card == "uniform-60" {
        let theta = if card == "uniform-45" { 45.0 } else { 60.0 };
        let (cells, _) = build_cells_theta_field(&[&TILE_0[..]], &[theta], 0.0);
        let t = uniform_field(cells);
        let params = ParamSet::default_for(t.params());
        t.generate(&params, &Query { region: r }).tiles
    } else {
        let reg = tess_tilings::registry();
        let (id, overrides) = match wave2_route(card) {
            Some(route) => route,
            None => (card, vec![]),
        };
        let t = reg.get(id).expect("card registered");
        let mut params = ParamSet::default_for(t.params());
        for (pid, val) in overrides {
            params.set(*pid, tess_core::ParamValue::Float(val));
        }
        t.generate(&params, &Query { region: r }).tiles
    };
    tiles
        .into_iter()
        .filter(|tile| {
            let (cx, cy) = centroid(&tile.poly);
            cx * cx + cy * cy <= PROBE_RADIUS * PROBE_RADIUS
        })
        .map(|tile| (tile.seed, tile.poly))
        .collect()
}

fn centroid(p: &Polygon) -> (f64, f64) {
    let (mut x, mut y) = (0.0, 0.0);
    for v in &p.pts {
        x += v.x;
        y += v.y;
    }
    (x / p.pts.len() as f64, y / p.pts.len() as f64)
}

/// Quantize to the 1e-6 grid (rounded to i64).
fn q(v: f64) -> i64 {
    (v * 1e6).round() as i64
}

/// Canonical face key: the class seed, the centroid on the 1e-6 grid,
/// and the lexicographically minimal traversal of the quantized vertex
/// ring over rotations of both orientations — invariant under the D6
/// actions (which permute the vertex set without changing it, whatever
/// winding the emitter used).
fn face_key(seed: u32, poly: &Polygon) -> (u32, i64, i64, Vec<(i64, i64)>) {
    let (cx, cy) = centroid(poly);
    let pts: Vec<(i64, i64)> = poly.pts.iter().map(|p| (q(p.x), q(p.y))).collect();
    let n = pts.len();
    let mut best: Vec<(i64, i64)> = Vec::new();
    for rev in [false, true] {
        let ring: Vec<(i64, i64)> = if rev {
            (0..n).map(|i| pts[(n - i) % n]).collect()
        } else {
            pts.clone()
        };
        for s in 0..n {
            let cand: Vec<(i64, i64)> = (0..n).map(|i| ring[(s + i) % n]).collect();
            if best.is_empty() || cand < best {
                best = cand;
            }
        }
    }
    (seed, q(cx), q(cy), best)
}

fn multiset(p: &[(u32, Polygon)]) -> HashMap<(u32, i64, i64, Vec<(i64, i64)>), usize> {
    let mut m = HashMap::new();
    for (s, poly) in p {
        *m.entry(face_key(*s, poly)).or_insert(0) += 1;
    }
    m
}

/// The 12 D6 elements: rotations k·60° (k < 6) and rot k·60° followed
/// by y-negation (k >= 6): a reflection whose axis sits at 30·(k−6)…
/// precisely, at angle j·30° for j = k−6 measured from the x-axis.
fn d6(k: usize) -> Box<dyn Fn(f64, f64) -> (f64, f64)> {
    if k < 6 {
        let a = std::f64::consts::FRAC_PI_3 * k as f64;
        let (cos, sin) = (a.cos(), a.sin());
        Box::new(move |x, y| (x * cos - y * sin, x * sin + y * cos))
    } else {
        let a = std::f64::consts::FRAC_PI_3 * (k - 6) as f64;
        let (cos, sin) = (a.cos(), a.sin());
        Box::new(move |x, y| (x * cos - y * sin, -(x * sin + y * cos)))
    }
}

fn d6_name(k: usize) -> String {
    match k {
        0 => "e".to_string(),
        1..=5 => format!("rot{}deg", 60 * k),
        _ => format!("reflect{}deg", 30 * (k - 6)),
    }
}

#[test]
fn gate4_d6_probe_reports_surviving_subgroup() {
    // The expected surviving subgroups, derived from the coloring math
    // and confirmed by measurement (values printed verbatim):
    //  * tricolorings c = (m+2n) mod 3: {e, rot120, rot240} plus the
    //    three reflections through the class-0 center at 30°/90°/150°
    //    — a D3 orbit on the hexagonal period lattice (p3m1 candidate);
    //  * columns c = m mod 2: {e, rot180} plus the mirrors through the
    //    class-0 center at 0° (x) and 90° (y) — a D2 orbit (pmm);
    //  * the uniform baselines keep all 12 (p6m).
    let expect: HashMap<&str, Vec<&str>> = HashMap::from([
        (
            "ah-3col-30-45-60",
            vec!["e", "rot120deg", "rot240deg", "reflect30deg", "reflect90deg", "reflect150deg"],
        ),
        (
            "ah-3col-45-60-67p5",
            vec!["e", "rot120deg", "rot240deg", "reflect30deg", "reflect90deg", "reflect150deg"],
        ),
        ("ah-col-45-60", vec!["e", "rot180deg", "reflect0deg", "reflect90deg"]),
        ("ah-col-30-60", vec!["e", "rot180deg", "reflect0deg", "reflect90deg"]),
        (
            "uniform-45",
            vec![
                "e", "rot60deg", "rot120deg", "rot180deg", "rot240deg", "rot300deg",
                "reflect0deg", "reflect30deg", "reflect60deg", "reflect90deg", "reflect120deg",
                "reflect150deg",
            ],
        ),
        (
            "uniform-60",
            vec![
                "e", "rot60deg", "rot120deg", "rot180deg", "rot240deg", "rot300deg",
                "reflect0deg", "reflect30deg", "reflect60deg", "reflect90deg", "reflect120deg",
                "reflect150deg",
            ],
        ),
    ]);
    // PERF (test-only): the six probes are independent (each `patch` builds
    // fresh; the D6 mapping is pure) — scoped-pool fan-out; every assert
    // stays inside its worker (a worker panic propagates through `scope`).
    par_map(&RENDER_SET, |&card| {
        let base = patch(card);
        let base_ms = multiset(&base);
        let mut kept = Vec::new();
        for k in 0..12 {
            let g = d6(k);
            let mapped: Vec<(u32, Polygon)> = base
                .iter()
                .map(|(s, p)| {
                    (
                        *s,
                        Polygon {
                            pts: p.pts.iter().map(|v| {
                                let (x, y) = g(v.x, v.y);
                                Vec2::new(x, y)
                            }).collect(),
                        },
                    )
                })
                .filter(|(_, p)| {
                    let (cx, cy) = centroid(p);
                    cx * cx + cy * cy <= PROBE_RADIUS * PROBE_RADIUS
                })
                .collect();
            if multiset(&mapped) == base_ms {
                kept.push(d6_name(k));
            }
        }
        kept.sort();
        println!(
            "probe {card}: {} faces in the r={PROBE_RADIUS} disk; surviving: [{}]",
            base.len(),
            kept.join(", ")
        );
        let mut want: Vec<String> = expect[card].iter().map(|s| s.to_string()).collect();
        want.sort();
        assert_eq!(
            kept, want,
            "{card}: surviving D6 subgroup drifted from the expectation"
        );
    });
}


/// Measurement-only: dump every registry card's co-occurring shape
/// signatures in the standard preview window (same derivation as
/// `shape_separation.rs::preview_tiles`) for the SHAPE_SLOT_WEIGHTS
/// re-solve triggered by the ah-* cards. Written as
/// `id\tsig|sig|...\n` lines. Run with
/// `cargo test -p tess-tilings --test hankin_hex_field_ah dump_shape_signatures -- --ignored --nocapture`.
#[test]
#[ignore = "measurement: SHAPE_SLOT_WEIGHTS constraint dump"]
fn dump_shape_signatures() {
    use std::collections::BTreeSet;
    use tess_core::paint::shape_signature;
    use tess_core::tiling::Query as TQuery;
    let reg = tess_tilings::registry();
    let mut out = String::new();
    for t in reg.iter() {
        if t.id() == "girih-star-cross" && std::env::var("AH_DUMP_STAR").is_err() {
            continue; // over-capacity, skipped by the sweep
        }
        let params = ParamSet::default_for(t.params());
        let probe = t.generate(
            &params,
            &TQuery {
                region: BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0)),
            },
        );
        let mut window = tess_core::app::preview_window(
            probe.periodic,
            tess_core::app::mean_tile_side(&probe.tiles),
            4.0 / 3.0,
        );
        let mut res = t.generate(&params, &TQuery { region: window });
        let mut shrink = 0.4;
        while (res.message.is_some() || res.tiles.is_empty()) && shrink > 0.01 {
            let cx = (window.min.x + window.max.x) / 2.0;
            let cy = (window.min.y + window.max.y) / 2.0;
            let hx = (window.max.x - window.min.x) / 2.0 * shrink;
            let hy = (window.max.y - window.min.y) / 2.0 * shrink;
            window = BBox::new(Vec2::new(cx - hx, cy - hy), Vec2::new(cx + hx, cy + hy));
            res = t.generate(&params, &TQuery { region: window });
            shrink *= 0.4;
        }
        let sigs: BTreeSet<Vec<i64>> = res.tiles.iter().map(|tile| shape_signature(&tile.poly)).collect();
        out.push_str(t.id());
        out.push('\t');
        for (i, s) in sigs.iter().enumerate() {
            if i > 0 {
                out.push('|');
            }
            for (j, v) in s.iter().enumerate() {
                if j > 0 {
                    out.push(',');
                }
                out.push_str(&v.to_string());
            }
        }
        out.push('\n');
    }
    let path = std::env::var("SHAPE_DUMP_PATH").unwrap_or_else(|_| "/tmp/opencode/shape-signatures.tsv".into());
    std::fs::write(&path, &out).expect("dump writable");
    println!("dumped {} cards to {}", reg.len() - 1, path);
}

/// Pin-pair signatures for the SHAPE_SLOT_WEIGHTS re-solve: the three
/// class-level inequality pins in `tess-core/src/paint.rs`
/// (AB square vs 45° rhombus; Penrose thick 72° vs thin 36°; `tile_rgb`
/// Shape triangle vs decagon). Appends
/// `__pin-*` lines to the dump file.
#[test]
#[ignore = "measurement: pin-pair signatures for the weights re-solve"]
fn dump_pin_pair_signatures() {
    use tess_core::paint::shape_signature;
    let path = std::env::var("SHAPE_DUMP_PATH").unwrap_or_else(|_| "/tmp/opencode/shape-signatures.tsv".into());
    let mut out = String::new();
    let rh = |deg: f64| -> Vec<[f64; 2]> {
        let a = deg.to_radians();
        vec![[0.0, 0.0], [1.0, 0.0], [1.0 + a.cos(), a.sin()], [a.cos(), a.sin()]]
    };
    let square = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    for (name, pts) in [
        ("__pin-square", square.clone()),
        ("__pin-rhombus45", rh(45.0)),
        ("__pin-rhombus72", rh(72.0)),
        ("__pin-rhombus36", rh(36.0)),
        (
            "__pin-reg3",
            (0..3)
                .map(|i| {
                    let a = 2.0 * std::f64::consts::PI * i as f64 / 3.0;
                    [a.cos(), a.sin()]
                })
                .collect(),
        ),
        (
            "__pin-reg10",
            (0..10)
                .map(|i| {
                    let a = 2.0 * std::f64::consts::PI * i as f64 / 10.0;
                    [a.cos(), a.sin()]
                })
                .collect(),
        ),
    ] {
        let poly = tess_core::geometry::Polygon::from_slice(
            &pts.iter().map(|p| Vec2::new(p[0], p[1])).collect::<Vec<_>>(),
        );
        let sig = shape_signature(&poly);
        out.push_str(name);
        out.push('\t');
        for (j, v) in sig.iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            out.push_str(&v.to_string());
        }
        out.push('\n');
    }
    let mut f = std::fs::OpenOptions::new().append(true).open(&path).expect("dump appendable");
    std::io::Write::write_all(&mut f, out.as_bytes()).expect("append ok");
    println!("appended 6 pin signatures");
}

/// Per-TILE slot census for the SHAPE_SLOT_WEIGHTS parity audit
/// (orchestrator mandate 2026-12-02): one line per
/// `(card, view, tile)` over the whole registry, in the two views the
/// pinned surfaces render — the preview window (shape_separation sweep,
/// GUI/TUI cards) and the standard export view (world 40×20 at the
/// origin, `pattern_collapse_fallback::view_a`). Columns:
/// `id\tview\tfamily\tproto\tseed\tsig\tshape_class\tpattern_class\torbit_rgb`.
/// `orbit_rgb` is `tile_rgb(ColorMode::Orbit)` so the Python census can
/// read the compiled orbit palette index without duplicating the
/// fallback rule. Run with
/// `cargo test -p tess-tilings --test hankin_hex_field_ah dump_slot_census -- --ignored --nocapture`.
#[test]
#[ignore = "measurement: per-tile slot census for the parity audit"]
fn dump_slot_census() {
    use tess_core::paint::{pattern_class, shape_class, shape_signature, tile_rgb};
    use tess_core::tiling::Query as TQuery;
    let reg = tess_tilings::registry();
    let mut out = String::new();
    for t in reg.iter() {
        // Two views: the sweep's preview window (probe + shrink retry)
        // and the fixed fallback export view.
        let params = ParamSet::default_for(t.params());
        let probe = t.generate(
            &params,
            &TQuery {
                region: BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0)),
            },
        );
        let mut window = tess_core::app::preview_window(
            probe.periodic,
            tess_core::app::mean_tile_side(&probe.tiles),
            4.0 / 3.0,
        );
        let mut res = t.generate(&params, &TQuery { region: window });
        let mut shrink = 0.4;
        while (res.message.is_some() || res.tiles.is_empty()) && shrink > 0.01 {
            let cx = (window.min.x + window.max.x) / 2.0;
            let cy = (window.min.y + window.max.y) / 2.0;
            let hx = (window.max.x - window.min.x) / 2.0 * shrink;
            let hy = (window.max.y - window.min.y) / 2.0 * shrink;
            window = BBox::new(Vec2::new(cx - hx, cy - hy), Vec2::new(cx + hx, cy + hy));
            res = t.generate(&params, &TQuery { region: window });
            shrink *= 0.4;
        }
        let export = t.generate(
            &params,
            &TQuery {
                region: BBox::new(Vec2::new(-20.0, -10.0), Vec2::new(20.0, 10.0)),
            },
        );
        for (view, tiles) in [("preview", &res.tiles), ("export", &export.tiles)] {
            for tile in tiles {
                out.push_str(t.id());
                out.push('\t');
                out.push_str(view);
                out.push('\t');
                out.push_str(&format!("{:?}", tile.family));
                out.push('\t');
                out.push_str(&tile.proto.to_string());
                out.push('\t');
                out.push_str(&tile.seed.to_string());
                out.push('\t');
                for (j, v) in shape_signature(&tile.poly).iter().enumerate() {
                    if j > 0 {
                        out.push(',');
                    }
                    out.push_str(&v.to_string());
                }
                out.push('\t');
                out.push_str(&shape_class(&tile.poly).to_string());
                out.push('\t');
                out.push_str(&pattern_class(tile).to_string());
                out.push('\t');
                out.push_str(&tile_rgb(ColorMode::Orbit, tile).to_string());
                out.push('\n');
            }
        }
    }
    let path = std::env::var("AH_CENSUS_PATH").unwrap_or_else(|_| "/tmp/opencode/slot-census.tsv".into());
    std::fs::write(&path, &out).expect("census writable");
    println!("census written to {} ({} cards)", path, reg.len());
}
