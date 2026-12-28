//! Measurement-only benchmark (NOT a registered card): construction
//! and `generate()` cost of the unregistered gap-grid prototypes vs
//! one registered spaced Hankin card. Debug build; `Instant` timing
//! with warmup + reps, reporting min/median. Run via
//! `scripts/build_slot.sh cargo run -p tess-tilings --example
//! hankin_perf_probe` (or build once and time the binary with
//! `/usr/bin/time -v`); see `PERF-PROTOTYPE.md` in scratch.

use std::time::Instant;

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::ParamSet;
use tess_core::tiling::{Query, Tiling};
use tess_tilings::families::islamic::hankin::build_cells_outward_gap_grid;
use tess_tilings::families::islamic::hankin_gap_grid::{hankin_hex_gap_grid, lattice as hex_lattice};
use tess_tilings::families::islamic::hankin_gap_grid_dodec::{
    hankin_dod_gap_grid, lattice as dod_lattice,
};
use tess_tilings::families::islamic::hankin_hex::TILE_0;
use tess_tilings::families::islamic::hankin_oct_field_sp::ah_oct_sp_cb_50_70;
use tess_tilings::families::islamic::hankin_dod_field::TILE_DOD;

fn v2(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// Time `f` `reps` times after one warmup; return (min, median) in µs.
fn bench<T>(label: &str, reps: usize, mut f: impl FnMut() -> T) -> (f64, f64) {
    let _ = f();
    let mut times: Vec<f64> = Vec::with_capacity(reps);
    for _ in 0..reps {
        let t = Instant::now();
        let _ = f();
        times.push(t.elapsed().as_secs_f64() * 1e6);
    }
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = times[times.len() / 2];
    println!("{label:<52} min {:>10.1} µs  median {:>10.1} µs", times[0], median);
    (times[0], median)
}

fn main() {
    let reps = 7usize;

    // --- raw entry, pinned k=3 (kmax=3) ---
    let (min, med) = bench("entry hex g=1 th45 d0.25 k=3", reps, || {
        build_cells_outward_gap_grid(&[&TILE_0], &[45.0], 0.25, hex_lattice(1.0), 3)
    });
    let (cells, rep) = build_cells_outward_gap_grid(&[&TILE_0], &[45.0], 0.25, hex_lattice(1.0), 3);
    println!(
        "  -> cells={} rays={} pairs={} k={} area_err_rel={:.2e} (min {:.1} µs, median {:.1} µs)",
        cells.len(),
        rep.rays,
        rep.pairs,
        rep.k,
        rep.area_err_rel,
        min,
        med
    );
    let (min, med) = bench("entry dod tri g=0.6 th45 d0 k=3", reps, || {
        build_cells_outward_gap_grid(&[&TILE_DOD], &[45.0], 0.0, dod_lattice(0.6), 3)
    });
    let (cells, rep) = build_cells_outward_gap_grid(&[&TILE_DOD], &[45.0], 0.0, dod_lattice(0.6), 3);
    println!(
        "  -> cells={} rays={} pairs={} k={} area_err_rel={:.2e} (min {:.1} µs, median {:.1} µs)",
        cells.len(),
        rep.rays,
        rep.pairs,
        rep.k,
        rep.area_err_rel,
        min,
        med
    );

    // --- prototype construction (entry + asserts, kmax=4) ---
    bench("ctor hankin_hex_gap_grid", reps, || hankin_hex_gap_grid());
    bench("ctor hankin_dod_gap_grid", reps, || hankin_dod_gap_grid());

    // --- generate: default window and larger export-like view ---
    let hex = hankin_hex_gap_grid();
    let dod = hankin_dod_gap_grid();
    let regions = [
        ("window [-10,10]^2", BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0))),
        ("window [-20,20]^2", BBox::new(v2(-20.0, -20.0), v2(20.0, 20.0))),
        ("window [-40,40]^2", BBox::new(v2(-40.0, -40.0), v2(40.0, 40.0))),
    ];
    for (name, region) in &regions {
        let p = ParamSet::default_for(hex.params());
        let (min, med) = bench(&format!("generate hex {name}"), reps, || {
            hex.generate(&p, &Query { region: *region })
        });
        let r = hex.generate(&p, &Query { region: *region });
        println!("  -> tiles={} (min {:.1} µs, median {:.1} µs)", r.tiles.len(), min, med);
        let (min, med) = bench(&format!("generate dod {name}"), reps, || {
            dod.generate(&p, &Query { region: *region })
        });
        let r = dod.generate(&p, &Query { region: *region });
        println!("  -> tiles={} (min {:.1} µs, median {:.1} µs)", r.tiles.len(), min, med);
    }

    // --- baseline: registered spaced Hankin card ---
    bench("ctor ah-oct-sp-cb-50-70 (registered)", reps, || ah_oct_sp_cb_50_70());
    let base = ah_oct_sp_cb_50_70();
    let p = ParamSet::default_for(base.params());
    for (name, region) in &regions {
        let (min, med) = bench(&format!("generate ah-oct-sp-cb {name}"), reps, || {
            base.generate(&p, &Query { region: *region })
        });
        let r = base.generate(&p, &Query { region: *region });
        println!("  -> tiles={} (min {:.1} µs, median {:.1} µs)", r.tiles.len(), min, med);
    }
    println!("hankin_perf_probe done");
}
