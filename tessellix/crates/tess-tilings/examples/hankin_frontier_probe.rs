//! Measurement-only probe (NOT a registered card): Rust parity of the
//! frontier-tier uniform candidates through
//! `hankin::build_cells_outward_gap_grid`.
//!
//! Frontier universal member: g = 0.5, theta_e = 45 deg (engine
//! convention), delta = 0, outward-only, global greedy pairing,
//! natural lattices; k = 3 in the Python build. Templates follow
//! `frontier/hg.py::reg_tile`: regular n-gon, side 1, CCW, centred
//! at the origin, vertices at phase + 360k/n (hex 30 deg, oct
//! 22.5 deg, dodec 15 deg), circumradius `1 / (2 sin(pi/n))`.
//! Expected censuses are the *simplified* (collinear vertices
//! removed) orbit tables of `frontier/candidate_summary.json`;
//! the Rust entry returns raw rings, so the probe strips collinear
//! vertices before comparing side counts (areas are unaffected).
//! Run via `scripts/build_slot.sh cargo run -p tess-tilings
//! --example hankin_frontier_probe`. Exits non-zero on any FAIL.

use std::process::exit;

use tess_core::geometry::Vec2;
use tess_tilings::families::islamic::hankin::build_cells_outward_gap_grid;
use tess_tilings::lattice::Cell;

fn v2(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn template(n: usize, phase_deg: f64) -> Vec<Vec2> {
    let r = 1.0 / (2.0 * (std::f64::consts::PI / n as f64).sin());
    (0..n)
        .map(|k| {
            let a = (phase_deg + 360.0 * k as f64 / n as f64).to_radians();
            v2(r * a.cos(), r * a.sin())
        })
        .collect()
}

/// Remove vertices lying exactly on the segment between their
/// neighbours (cross product ~0), iterating to a fixed point.
fn simplified_sides(pts: &[Vec2]) -> usize {
    let mut v: Vec<Vec2> = pts.to_vec();
    loop {
        if v.len() <= 3 {
            return v.len();
        }
        let mut removed = false;
        let mut i = 0;
        while i < v.len() {
            let prev = v[(i + v.len() - 1) % v.len()];
            let next = v[(i + 1) % v.len()];
            let cross = (v[i].x - prev.x) * (next.y - v[i].y) - (v[i].y - prev.y) * (next.x - v[i].x);
            if cross.abs() < 1e-9 {
                v.remove(i);
                removed = true;
            } else {
                i += 1;
            }
        }
        if !removed {
            return v.len();
        }
    }
}

struct Cfg {
    tag: &'static str,
    n: usize,
    phase_deg: f64,
    lattice: [Vec2; 2],
    det: f64,
    /// Simplified (sides, area) orbits, from candidate_summary.json.
    expected: &'static [(usize, f64)],
}

fn run(cfg: &Cfg, kmax: i64) -> (Vec<Cell>, tess_tilings::families::islamic::hankin::OutwardGapReport) {
    let tmpl = template(cfg.n, cfg.phase_deg);
    build_cells_outward_gap_grid(&[tmpl.as_slice()], &[45.0], 0.0, cfg.lattice, kmax)
}

fn census(cells: &[Cell]) -> Vec<(usize, usize, f64)> {
    // (simplified_sides, raw_sides, area), sorted by area desc then sides
    let mut v: Vec<(usize, usize, f64)> = cells
        .iter()
        .map(|c| (simplified_sides(&c.poly.pts), c.poly.len(), c.poly.area().abs()))
        .collect();
    v.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap().then(a.0.cmp(&b.0)));
    v
}

fn main() {
    let p_hex = 3f64.sqrt() + 0.5;
    let p_oct = 1.0 + 2f64.sqrt() + 0.5;
    let p_dod = 2.0 + 3f64.sqrt() + 0.5;
    let cfgs = [
        Cfg {
            tag: "hex",
            n: 6,
            phase_deg: 30.0,
            lattice: [v2(p_hex, 0.0), v2(p_hex / 2.0, p_hex * 3f64.sqrt() / 2.0)],
            det: 4.314582562299425,
            expected: &[
                (6, 2.598076211353),
                (12, 0.670753175473),
                (12, 0.670753175473),
                (4, 0.125),
                (4, 0.125),
                (4, 0.125),
            ],
        },
        Cfg {
            tag: "oct",
            n: 8,
            phase_deg: 22.5,
            lattice: [v2(p_oct, 0.0), v2(0.0, p_oct)],
            det: 8.492640687119284,
            expected: &[
                (8, 4.828427124746),
                (4, 1.457106781187),
                (7, 0.489276695297),
                (7, 0.489276695297),
                (7, 0.489276695297),
                (7, 0.489276695297),
                (4, 0.125),
                (4, 0.125),
            ],
        },
        Cfg {
            tag: "dodec_tri",
            n: 12,
            phase_deg: 15.0,
            lattice: [v2(p_dod, 0.0), v2(p_dod / 2.0, p_dod * 3f64.sqrt() / 2.0)],
            det: 15.510734985006053,
            expected: &[
                (12, 11.196152422707),
                (6, 0.633974596216),
                (6, 0.633974596216),
                (8, 0.445272228311),
                (8, 0.445272228311),
                (8, 0.445272228311),
                (8, 0.445272228311),
                (8, 0.445272228311),
                (8, 0.445272228311),
                (4, 0.125),
                (4, 0.125),
                (4, 0.125),
            ],
        },
        Cfg {
            tag: "dodec_sq",
            n: 12,
            phase_deg: 15.0,
            lattice: [v2(p_dod, 0.0), v2(0.0, p_dod)],
            det: 17.910254037844382,
            expected: &[
                (12, 11.196152422707),
                (16, 3.316987298108),
                (8, 0.445272228311),
                (8, 0.445272228311),
                (8, 0.445272228311),
                (8, 0.445272228311),
                (4, 0.341506350946),
                (4, 0.341506350946),
                (4, 0.341506350946),
                (4, 0.341506350946),
                (4, 0.125),
                (4, 0.125),
            ],
        },
    ];

    let mut all_ok = true;
    for cfg in &cfgs {
        println!("=== {} (n={}, phase={}deg, P={:.12}) ===", cfg.tag, cfg.n, cfg.phase_deg, cfg.lattice[0].x);
        for kmax in [3, 4] {
            let (cells, rep) = run(cfg, kmax);
            let got = census(&cells);
            let mut exp: Vec<(usize, f64)> = cfg.expected.to_vec();
            exp.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
            let census_ok = got.len() == exp.len()
                && got.iter().zip(exp.iter()).all(|((s, _, a), (es, ea))| {
                    *s == *es && (*a - *ea).abs() < 1e-9
                });
            let gates_ok = rep.complete_interior
                && rep.interior_stranded == 0
                && rep.area_err_rel <= 1e-12
                && (rep.det - cfg.det).abs() < 1e-12
                && rep.k == 3;
            let det_ok = rep.k == 3;
            println!(
                "kmax={kmax}: k={} complete={} interior_rays={} stranded={} rays={} pairs={} rejected_reentry={} faces_patch={} det={:.12} area_sum={:.12} area_err_rel={:.2e} cells={} census_simplified={} {}",
                rep.k,
                rep.complete_interior,
                rep.interior_rays,
                rep.interior_stranded,
                rep.rays,
                rep.pairs,
                rep.rejected_reentry,
                rep.faces_patch,
                rep.det,
                rep.area_sum,
                rep.area_err_rel,
                cells.len(),
                census_ok,
                if census_ok && gates_ok { "PASS" } else { "FAIL" }
            );
            if kmax == 3 {
                println!("  raw census (simp_sides, raw_sides, area): {:?}", got);
            }
            if !census_ok {
                println!("  expected (sides, area): {:?}", exp);
            }
            if !gates_ok {
                println!("  gate fail: complete={} stranded={} area_err_rel={:.2e} det_err={:.2e} k={}", rep.complete_interior, rep.interior_stranded, rep.area_err_rel, (rep.det - cfg.det).abs(), rep.k);
            }
            if !det_ok {
                println!("  note: did not close at k=3 (k={})", rep.k);
            }
            all_ok &= census_ok && gates_ok;
        }
        // Determinism: rerun kmax=4, byte-compare cells.
        let (a, _) = run(cfg, 4);
        let (b, _) = run(cfg, 4);
        let deterministic = a.len() == b.len()
            && a.iter().zip(b.iter()).all(|(x, y)| x.poly.pts == y.poly.pts && x.seed == y.seed);
        println!("determinism rerun (kmax=4): {}", if deterministic { "PASS" } else { "FAIL" });
        all_ok &= deterministic;
    }
    println!("{}", if all_ok { "FRONTIER-RUST-PARITY: ALL PASS" } else { "FRONTIER-RUST-PARITY: FAILURES PRESENT" });
    exit(if all_ok { 0 } else { 1 });
}
