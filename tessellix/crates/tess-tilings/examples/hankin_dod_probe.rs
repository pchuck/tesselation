//! Scratch probe (NOT a registered card): spaced regular dodecagon on a
//! triangular lattice, g = 0.6, theta_e = 45 deg, delta = 0, through the
//! shipped public API `hankin::build_cells_ray_lines_interior` with
//! kmax = 4. Spec: `.scratch/hankin-gap-grid/strong-dodec/rust_engine_probe.py`
//! (faithful Python transcription). Prints the emitted cell census,
//! orbit areas, Sigma vs |det| residual, per-tile scaffold report, and a
//! determinism re-run check. No registry / census / docs involvement.

use tess_core::geometry::Vec2;
use tess_tilings::families::islamic::hankin::build_cells_ray_lines_interior;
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
    let (cells, report) = build_cells_ray_lines_interior(&[&TILE_DOD], &[45.0], 0.0, lattice, 4);
    let mut areas: Vec<(usize, f64, u32)> =
        cells.iter().map(|c| (c.poly.len(), c.poly.area(), c.seed)).collect();
    areas.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    let sum: f64 = areas.iter().map(|(_, a, _)| *a).sum();
    println!("n_cells={} report_complete={}", cells.len(), report.complete);
    println!("area_sum={sum:.17e} |det|={:.17e} abs_residual={:.3e} rel_residual={:.3e}",
             det.abs(), (sum - det.abs()).abs(), (sum - det.abs()).abs() / det.abs());
    for (sides, area, seed) in &areas {
        println!("cell sides={sides} area={area:.17e} seed={seed}");
    }
    for (i, t) in report.per_tile.iter().enumerate() {
        println!("per_tile[{i}] rays={} pairs={} complete={} faces={} area_sum={:.17e} tile_area={:.17e} partition_abs_err={:.3e}",
                 t.rays, t.pairs, t.complete, t.faces, t.area_sum, t.tile_area,
                 (t.area_sum - t.tile_area).abs());
    }
    // Determinism: a second identical call must reproduce every vertex bit-for-bit.
    let (cells2, _) = build_cells_ray_lines_interior(&[&TILE_DOD], &[45.0], 0.0, lattice, 4);
    let same = cells.len() == cells2.len()
        && cells.iter().zip(cells2.iter()).all(|(a, b)| a.seed == b.seed && a.poly.pts == b.poly.pts);
    println!("determinism_second_run_identical={same}");
}
