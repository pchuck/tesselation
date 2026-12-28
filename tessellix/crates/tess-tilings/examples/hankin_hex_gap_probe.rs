//! Scratch probe (NOT a registered card): spaced regular hexagon on the
//! triangular centre lattice, g = 1.0, theta_e = 45 deg from the outward
//! normal, delta = 0.25, two-point "cross" mode (the certified
//! strong-hex configuration: `.scratch/hankin-gap-grid/strong-hex/`).
//!
//! Calls the additive `hankin::build_cells_outward_gap_grid` with
//! `hankin_hex::TILE_0` and the lattice
//! a1 = s*(3/2, sqrt3/2), a2 = s*(0, sqrt3), s = 1 + g/sqrt3, and checks
//! the emitted census against strong-hex's certification
//! (1x 18-gon hex 3sqrt3/2, 2x 18-gon 1.464262701892, 3x quad 0.28125,
//! 6x triangle 0.015625; Sigma = |det| = 6.4641016151377535), the area
//! witness, interior completeness, determinism, and (on a +/-2
//! translated instance window) point-sampling coverage and interior
//! edge parity. No registry / census / docs involvement.

use tess_core::geometry::Vec2;
use tess_tilings::families::islamic::hankin::build_cells_outward_gap_grid;
use tess_tilings::families::islamic::hankin_hex::TILE_0;

fn main() {
    let gap = 1.0;
    let s = 1.0 + gap / 3f64.sqrt();
    let lattice = [
        Vec2::new(1.5 * s, 3f64.sqrt() / 2.0 * s),
        Vec2::new(0.0, 3f64.sqrt() * s),
    ];
    let det = lattice[0].cross(lattice[1]);
    println!("hankin_hex_gap_probe: spaced hexagon, g={gap}, theta_e=45, delta=0.25 (cross), kmax=4");
    println!("s={s:.17e} a1=({:.17e}, {:.17e}) a2=({:.17e}, {:.17e}) det={det:.17e}",
             lattice[0].x, lattice[0].y, lattice[1].x, lattice[1].y);
    let (cells, report) = build_cells_outward_gap_grid(&[&TILE_0], &[45.0], 0.25, lattice, 4);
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
    // Census vs strong-hex certification (sorted by area descending).
    let expected: [(usize, f64); 12] = [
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
    ];
    assert_eq!(census.len(), 12, "hex census: expected 12 orbits");
    for (got, want) in census.iter().zip(expected.iter()) {
        assert_eq!(got.0, want.0, "hex census sides: {got:?} vs {want:?}");
        assert!((got.1 - want.1).abs() < 1e-9, "hex census area: {got:?} vs {want:?}");
    }
    println!("outward: census_matches_strong_hex=true");
    let (again, _) = build_cells_outward_gap_grid(&[&TILE_0], &[45.0], 0.25, lattice, 4);
    let det_ok = again.len() == cells.len()
        && again.iter().zip(cells.iter()).all(|(a, b)| a.seed == b.seed && a.poly.pts == b.poly.pts);
    println!("outward: determinism_second_run_identical={det_ok}");
    assert!(det_ok, "outward entry is not deterministic");
    let (exactly_one, zero, multi, skipped) = sample_coverage(&cells, &lattice);
    println!("outward: sampling grid=961 exactly_one={exactly_one} zero={zero} multi={multi} boundary_skipped={skipped}");
    assert!(zero == 0 && multi == 0, "outward sampling failed");
    let (checked, violations) = edge_parity(&cells, &lattice);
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
