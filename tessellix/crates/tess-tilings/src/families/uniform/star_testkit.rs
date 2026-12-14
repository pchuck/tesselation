//! Shared test machinery for the ten uniform-star cards
//! (`star_dodecagonal`, `star_octagonal`, `hexagram_hexagon_triangle`,
//! `star_square_hexagon`, `tristar_dodecagonal`, `dodecagram_triangle`,
//! `dodecagram_triangle_square_hexagon`, `heavy_star_square_triangle`,
//! `heavy_star_tetrastar_triangle`, `heavy_star_octagon_square_triangle`).
//! TEST-ONLY: the module is `#[cfg(test)]`-gated at its declaration, so
//! it ships in no build.
//!
//! Every routine here is a faithful Rust mirror of the pre-landing
//! Python battery (`.scratch/uniform-stars/verify_stars.py` for waves
//! 1–3; `.scratch/uniform-star-wave4/verify_bce.py` for wave 4 — both
//! green at their spec commits, evidence `battery_output.txt`), so the
//! in-repo tests re-run the exact checks the specs were verified with:
//!
//! - [`vertex_census`]: interior-angle vertex census over a generated
//!   cell window, canonicalised by lattice-orbit (fractional u) key —
//!   the battery's `vertex_census` (rounding order matters: position
//!   rounding at 1e-6 FIRST, then the fractional-u key at 1e-5 with a
//!   1.0→0.0 snap AFTER rounding).
//! - [`orbit_closed`]: rigorous wallpaper-symmetry check — the tile set
//!   is g-invariant mod the lattice iff every transformed seed equals
//!   some seed translated by a lattice vector (greedy point-set
//!   matching, tol 1e-9; lattice window i, j ∈ −3..3).
//! - [`shifted_coverage`]: the battery's `coverage_probe` — the shared
//!   `check_coverage` on several SHIFTED patches (the function's own
//!   note: widen coverage by shifting, not enlarging) plus a per-patch
//!   tile-count floor.

use std::collections::{BTreeMap, BTreeSet};

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::ParamSet;
use tess_core::tiling::{Query, Tiling};

use crate::lattice::LatticeTiling;
use crate::tests::check_coverage;

/// Signed shoelace area (CCW positive).
fn signed_area(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    let n = pts.len();
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        a += p.x * q.y - q.x * p.y;
    }
    a * 0.5
}

/// Per-vertex interior angles of one polygon (degrees), paired with the
/// vertex position. Winding-aware: CCW polygons take `180 − θ`, CW
/// `180 + θ`, where θ is the signed turn angle at the vertex.
/// Mirrors `tile_interior_angles` in the battery.
pub fn interior_angles(poly: &[Vec2]) -> Vec<(Vec2, f64)> {
    let ccw = signed_area(poly) > 0.0;
    let n = poly.len();
    (0..n)
        .map(|k| {
            let prev = poly[(k + n - 1) % n];
            let c = poly[k];
            let nxt = poly[(k + 1) % n];
            let d_in = c - prev;
            let d_out = nxt - c;
            let theta = d_in.cross(d_out).atan2(d_in.dot(d_out)).to_degrees();
            let interior = if ccw { 180.0 - theta } else { 180.0 + theta };
            (c, interior)
        })
        .collect()
}

/// Canonical-key vertex census over the generated cell window
/// `[-r, r]²`: collect interior angles at every vertex position of
/// every translated cell, keep only complete neighborhoods (angle sum
/// 360 ± 1e-6), canonicalise each kept vertex by its lattice-orbit
/// representative (fractional u-coords mod 1, rounded to 1e-5 with a
/// 1.0→0.0 snap AFTER rounding), and tally the distinct orbits per
/// `(degree, sorted-angles-rounded-to-1e-3)` key. Mirrors the battery's
/// `vertex_census` exactly (including its rounding order — snapping
/// before rounding fails: position-rounding noise ~1.4e-7 in u can land
/// just under a 1e-7 snap window and then round up to 1.0).
///
/// Key representation: angles as integer millidegrees, fractional u
/// coordinates as integer 1e-5 units (both exact, Ord + Hash — f64
/// keys are neither), so the census is a deterministic `BTreeMap`.
pub fn vertex_census(t: &LatticeTiling, r: i64) -> BTreeMap<(usize, Vec<i64>), usize> {
    let (a1, a2) = (t.lattice[0], t.lattice[1]);
    let det = a1.cross(a2);
    // angle sums per position key (position rounded to 1e-6 first)
    let mut verts: BTreeMap<(i64, i64), Vec<f64>> = BTreeMap::new();
    for i in -r..=r {
        for j in -r..=r {
            let tr = a1 * i as f64 + a2 * j as f64;
            for cell in &t.cells {
                let moved: Vec<Vec2> = cell.poly.pts.iter().map(|p| *p + tr).collect();
                for (c, ang) in interior_angles(&moved) {
                    let key = ((c.x * 1e6).round() as i64, (c.y * 1e6).round() as i64);
                    verts.entry(key).or_default().push(ang);
                }
            }
        }
    }
    // distinct (degree, sorted-angles, orbit-key) triples
    let frac5 = |v: f64| {
        let f = v - v.floor();
        let r = (f * 1e5).round();
        if r >= 1e5 {
            0
        } else {
            r as i64
        }
    };
    let mut orbits: BTreeSet<(usize, Vec<i64>, (i64, i64))> = BTreeSet::new();
    for (key, angs) in &verts {
        if (angs.iter().sum::<f64>() - 360.0).abs() > 1e-6 {
            continue; // incomplete neighborhood (patch boundary)
        }
        let p = Vec2::new(key.0 as f64 / 1e6, key.1 as f64 / 1e6);
        let u = Vec2::new(
            (a2.y * p.x - a2.x * p.y) / det,
            (-a1.y * p.x + a1.x * p.y) / det,
        );
        let mut sorted: Vec<i64> = angs.iter().map(|a| (a * 1e3).round() as i64).collect();
        sorted.sort_unstable();
        orbits.insert((angs.len(), sorted, (frac5(u.x), frac5(u.y))));
    }
    // each orbit appears once per domain: collapse the orbit key
    let mut census: BTreeMap<(usize, Vec<i64>), usize> = BTreeMap::new();
    for (deg, angs, _) in &orbits {
        *census.entry((deg.clone(), angs.clone())).or_default() += 1;
    }
    census
}

/// Set equality under tolerance by greedy matching (lexicographic sort
/// pairing is unsafe: float-noise coordinates can reorder near-equal
/// points). Mirrors `same_point_set` in the battery.
fn same_point_set(a: &[Vec2], b: &[Vec2], tol: f64) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut used = vec![false; b.len()];
    for p in a {
        let mut found = false;
        for (k, q) in b.iter().enumerate() {
            if !used[k] && (p.x - q.x).abs() < tol && (p.y - q.y).abs() < tol {
                used[k] = true;
                found = true;
                break;
            }
        }
        if !found {
            return false;
        }
    }
    true
}

/// Rigorous lattice-symmetry check: the tile set is `g`-invariant mod
/// the lattice iff every transformed seed polygon equals some seed
/// polygon translated by a lattice vector (g maps the lattice to
/// itself). Mirrors `orbit_closed` in the battery (lattice window
/// i, j ∈ −3..3, greedy point-set matching at tol 1e-9).
pub fn orbit_closed(t: &LatticeTiling, g: impl Fn(Vec2) -> Vec2) -> bool {
    let (a1, a2) = (t.lattice[0], t.lattice[1]);
    let mut lat: Vec<Vec2> = Vec::new();
    for i in -3..=3_i64 {
        for j in -3..=3_i64 {
            lat.push(a1 * i as f64 + a2 * j as f64);
        }
    }
    t.cells.iter().all(|cell| {
        let gp: Vec<Vec2> = cell.poly.pts.iter().map(|p| g(*p)).collect();
        lat.iter().any(|v| {
            t.cells.iter().any(|q| {
                let cand: Vec<Vec2> = q.poly.pts.iter().map(|p| *p + *v).collect();
                same_point_set(&gp, &cand, 1e-9)
            })
        })
    })
}

/// Shifted-patch coverage: the shared `check_coverage` battery on each
/// shifted patch (region shifted by `(dx, dy)`), plus a per-patch
/// tile-count floor. Mirrors `coverage_probe` in the battery.
pub fn shifted_coverage(
    t: &LatticeTiling,
    name: &str,
    region: BBox,
    shifts: &[(f64, f64)],
    min_tiles: usize,
) {
    let p = ParamSet::default_for(t.params());
    for &(dx, dy) in shifts {
        let reg = BBox::new(
            Vec2::new(region.min.x + dx, region.min.y + dy),
            Vec2::new(region.max.x + dx, region.max.y + dy),
        );
        check_coverage(t, name, &p, reg);
        let r = t.generate(&p, &Query { region: reg });
        assert!(
            r.tiles.len() >= min_tiles,
            "{name}: shifted patch ({dx}, {dy}) generated {} tiles, expected >= {min_tiles}",
            r.tiles.len()
        );
    }
}

/// Σ of the cell (seed) polygon areas.
pub fn cell_area_sum(t: &LatticeTiling) -> f64 {
    t.cells.iter().map(|c| c.poly.area()).sum()
}

/// Covolume `|det(lattice)|`.
pub fn covolume(t: &LatticeTiling) -> f64 {
    t.lattice[0].cross(t.lattice[1]).abs()
}