//! Scratch probe (NOT a registered card): spaced regular dodecagon on a
//! triangular lattice, g = 0.6, theta_e = 45 deg, delta = 0.
//!
//! Section 1 (original): the shipped extended-ray API
//! `hankin::build_cells_ray_lines_interior` with kmax = 4 — spec
//! `.scratch/hankin-gap-grid/strong-dodec/rust_engine_probe.py`.
//!
//! Section 2 (added): the additive outward-only entry
//! `hankin::build_cells_outward_gap_grid` — spec `hankin_gap.py` /
//! `CELLS.md`. Independently checks the emitted census against
//! CELLS.md, the area witness, determinism, and (on a ±2 translated
//! instance window) point-sampling coverage and interior edge parity.
//! No registry / census / docs involvement.

use tess_core::geometry::Vec2;
use tess_tilings::families::islamic::hankin::{
    build_cells_outward_gap_grid, build_cells_ray_lines_interior,
};
use tess_tilings::families::islamic::hankin_dod_field::TILE_DOD;

fn main() {
    let apothem = 1.0 / (2.0 * (15f64.to_radians()).tan()); // (2+sqrt(3))/2
    let gap = 0.6;
    let pitch = 2.0 * apothem + gap;
    let lattice = [
        Vec2::new(pitch, 0.0),
        Vec2::new(pitch / 2.0, pitch * 3f64.sqrt() / 2.0),
    ];
    let det = lattice[0].cross(lattice[1]);
    println!("hankin_dod_probe: spaced dodecagon, g={gap}, theta_e=45, delta=0, kmax=4");
    println!("apothem={apothem:.17e} pitch={pitch:.17e}");
    println!("a1=({:.17e}, {:.17e}) a2=({:.17e}, {:.17e}) det={det:.17e}",
             lattice[0].x, lattice[0].y, lattice[1].x, lattice[1].y);
    // ---- Section 1: extended-ray entry (existing, unchanged) ----
    let (cells, report) = build_cells_ray_lines_interior(&[&TILE_DOD], &[45.0], 0.0, lattice, 4);
    let mut areas: Vec<(usize, f64, u32)> =
        cells.iter().map(|c| (c.poly.len(), c.poly.area(), c.seed)).collect();
    areas.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    let sum: f64 = areas.iter().map(|(_, a, _)| *a).sum();
    println!("ray_lines: n_cells={} report_complete={}", cells.len(), report.complete);
    println!("ray_lines: area_sum={sum:.17e} |det|={:.17e} abs_residual={:.3e} rel_residual={:.3e}",
             det.abs(), (sum - det.abs()).abs(), (sum - det.abs()).abs() / det.abs());
    for (sides, area, seed) in &areas {
        println!("ray_lines: cell sides={sides} area={area:.17e} seed={seed}");
    }
    for (i, t) in report.per_tile.iter().enumerate() {
        println!("ray_lines: per_tile[{i}] rays={} pairs={} complete={} faces={} area_sum={:.17e} tile_area={:.17e} partition_abs_err={:.3e}",
                 t.rays, t.pairs, t.complete, t.faces, t.area_sum, t.tile_area,
                 (t.area_sum - t.tile_area).abs());
    }
    let (cells2, _) = build_cells_ray_lines_interior(&[&TILE_DOD], &[45.0], 0.0, lattice, 4);
    let same = cells.len() == cells2.len()
        && cells.iter().zip(cells2.iter()).all(|(a, b)| a.seed == b.seed && a.poly.pts == b.poly.pts);
    println!("ray_lines: determinism_second_run_identical={same}");
    // ---- Section 2: outward-only gap-grid entry ----
    probe_outward(&lattice);
}

fn probe_outward(lattice: &[Vec2; 2]) {
    println!("outward: build_cells_outward_gap_grid theta_e=45 delta=0 kmax=4");
    let (cells, report) = build_cells_outward_gap_grid(&[&TILE_DOD], &[45.0], 0.0, *lattice, 4);
    println!(
        "outward: n_cells={} k={} rays={} pairs={} rejected_reentry={} faces_patch={} interior_rays={} interior_stranded={} complete_interior={}",
        cells.len(), report.k, report.rays, report.pairs, report.rejected_reentry,
        report.faces_patch, report.interior_rays, report.interior_stranded, report.complete_interior
    );
    println!(
        "outward: area_sum={:.17e} det={:.17e} area_err_rel={:.3e}",
        report.area_sum, report.det, report.area_err_rel
    );
    let mut census: Vec<(usize, f64, u32)> =
        cells.iter().map(|c| (c.poly.len(), c.poly.area().abs(), c.seed)).collect();
    census.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    for (sides, area, seed) in &census {
        println!("outward: cell sides={sides} area={area:.17e} seed={seed}");
    }
    // Census vs CELLS.md: 24-gon 11.196152, 2x hex 0.767109,
    // 6x octagon 0.497006, 3x square 0.18.
    let expected: [(usize, f64); 12] = [
        (24, 11.1961524227066), (6, 0.767109261421), (6, 0.767109261421),
        (8, 0.497006165898), (8, 0.497006165898), (8, 0.497006165898),
        (8, 0.497006165898), (8, 0.497006165898), (8, 0.497006165898),
        (4, 0.18), (4, 0.18), (4, 0.18),
    ];
    assert_eq!(census.len(), 12, "outward census: expected 12 orbits");
    for (got, want) in census.iter().zip(expected.iter()) {
        assert_eq!(got.0, want.0, "outward census sides: {got:?} vs {want:?}");
        assert!((got.1 - want.1).abs() < 1e-9, "outward census area: {got:?} vs {want:?}");
    }
    println!("outward: census_matches_CELLS_md=true");
    // Determinism.
    let (again, _) = build_cells_outward_gap_grid(&[&TILE_DOD], &[45.0], 0.0, *lattice, 4);
    let det_ok = again.len() == cells.len()
        && again.iter().zip(cells.iter()).all(|(a, b)| a.seed == b.seed && a.poly.pts == b.poly.pts);
    println!("outward: determinism_second_run_identical={det_ok}");
    assert!(det_ok, "outward entry is not deterministic");
    // Coverage + edge parity on a +/-2 translated instance window.
    let (exactly_one, zero, multi, skipped) = sample_coverage(&cells, lattice);
    println!("outward: sampling grid=961 exactly_one={exactly_one} zero={zero} multi={multi} boundary_skipped={skipped}");
    assert!(zero == 0 && multi == 0, "outward sampling failed");
    let (checked, violations) = edge_parity(&cells, lattice);
    println!("outward: edge_parity interior_edges_checked={checked} violations={violations}");
    assert_eq!(violations, 0, "outward edge parity failed");
    println!("outward: ALL CHECKS PASS");
}

fn point_in_poly(p: Vec2, poly: &[Vec2]) -> bool {
    let mut inside = false;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        if (a.y > p.y) != (b.y > p.y) {
            let x = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
            if p.x < x {
                inside = !inside;
            }
        }
    }
    inside
}

fn dist_to_seg(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

fn sample_coverage(cells: &[tess_tilings::lattice::Cell], lattice: &[Vec2; 2]) -> (usize, usize, usize, usize) {
    let mut instances: Vec<Vec<Vec2>> = Vec::new();
    for i in -2..=2i64 {
        for j in -2..=2i64 {
            let tr = lattice[0] * i as f64 + lattice[1] * j as f64;
            for c in cells {
                instances.push(c.poly.pts.iter().map(|p| *p + tr).collect());
            }
        }
    }
    let n = 31i64;
    let (mut exactly_one, mut zero, mut multi, mut skipped) = (0usize, 0usize, 0usize, 0usize);
    for a in 0..n {
        for b in 0..n {
            let alpha = (a as f64 + 0.5 + 0.1234) / n as f64;
            let beta = (b as f64 + 0.5 + 0.2718) / n as f64;
            let p = lattice[0] * alpha + lattice[1] * beta;
            let near_boundary = instances.iter().any(|poly| {
                (0..poly.len()).any(|i| {
                    dist_to_seg(p, poly[i], poly[(i + 1) % poly.len()]) < 1e-6
                })
            });
            if near_boundary {
                skipped += 1;
                continue;
            }
            let hits = instances.iter().filter(|poly| point_in_poly(p, poly)).count();
            match hits {
                1 => exactly_one += 1,
                0 => zero += 1,
                _ => multi += 1,
            }
        }
    }
    (exactly_one, zero, multi, skipped)
}

fn edge_parity(cells: &[tess_tilings::lattice::Cell], lattice: &[Vec2; 2]) -> (usize, usize) {
    let det = lattice[0].cross(lattice[1]);
    let uof = |p: Vec2| Vec2::new(p.cross(lattice[1]) / det, lattice[0].cross(p) / det);
    let mut counts: std::collections::HashMap<((i64, i64), (i64, i64)), usize> =
        std::collections::HashMap::new();
    let mut interior: Vec<((i64, i64), (i64, i64))> = Vec::new();
    for i in -2..=2i64 {
        for j in -2..=2i64 {
            let tr = lattice[0] * i as f64 + lattice[1] * j as f64;
            for c in cells {
                let poly: Vec<Vec2> = c.poly.pts.iter().map(|p| *p + tr).collect();
                for e in 0..poly.len() {
                    let (a, b) = (poly[e], poly[(e + 1) % poly.len()]);
                    let key = {
                        let ka = ((a.x * 1e6).round() as i64, (a.y * 1e6).round() as i64);
                        let kb = ((b.x * 1e6).round() as i64, (b.y * 1e6).round() as i64);
                        if ka <= kb { (ka, kb) } else { (kb, ka) }
                    };
                    *counts.entry(key).or_default() += 1;
                    let u = uof((a + b) / 2.0);
                    if u.x.abs() < 1.0 && u.y.abs() < 1.0 {
                        interior.push(key);
                    }
                }
            }
        }
    }
    interior.sort();
    interior.dedup();
    let violations = interior.iter().filter(|k| counts.get(*k) != Some(&2)).count();
    (interior.len(), violations)
}
