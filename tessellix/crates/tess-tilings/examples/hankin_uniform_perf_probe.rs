//! Measurement-only benchmark (NOT a registered card): construction
//! and `generate()` cost of the frontier uniform-member prototype
//! (`hankin_gap_grid_uniform`: hex/oct/dodec-tri/dodec-sq at
//! g=0.5, theta_e=45 deg, delta=0), vs the uncached fresh entry and
//! the hex/dodec defaults. Debug build; `Instant` timing with cold
//! first call + warmup + reps, reporting min/median. Run via
//! `scripts/build_slot.sh cargo run -p tess-tilings --example
//! hankin_uniform_perf_probe` (or build once and time the binary
//! with `/usr/bin/time -v`); see `PERF-UNIFORM.md` in scratch.

use std::time::Instant;

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::ParamSet;
use tess_core::tiling::{Query, Tiling};
use tess_tilings::families::islamic::hankin_gap_grid::hankin_hex_gap_grid;
use tess_tilings::families::islamic::hankin_gap_grid_dodec::hankin_dod_gap_grid;
use tess_tilings::families::islamic::hankin_gap_grid_uniform::{
    cells as uniform_cells, hankin_dodec_sq_uniform_gap_grid,
    hankin_dodec_tri_uniform_gap_grid, hankin_hex_uniform_gap_grid,
    hankin_oct_uniform_gap_grid, UniformTile, DELTA, GAP, THETA_E_DEG,
};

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

    // --- cold first call (pays the one-time entry), then cached steady state ---
    macro_rules! cold_and_cached {
        ($label:expr, $ctor:expr, $tile:expr) => {{
            let t = Instant::now();
            let _ = $ctor();
            println!(
                "{:<52} cold first call {:>10.1} µs",
                $label,
                t.elapsed().as_secs_f64() * 1e6
            );
            let (min, med) = bench($label, reps, || $ctor());
            let (cells, rep) = uniform_cells($tile, GAP, THETA_E_DEG, DELTA);
            println!(
                "  -> fresh entry: cells={} rays={} pairs={} k={} area_err_rel={:.2e} (cached ctor min {:.1} µs, median {:.1} µs)",
                cells.len(),
                rep.rays,
                rep.pairs,
                rep.k,
                rep.area_err_rel,
                min,
                med
            );
            bench(&format!("fresh entry {}", $label), reps, || {
                uniform_cells($tile, GAP, THETA_E_DEG, DELTA)
            });
        }};
    }

    cold_and_cached!(
        "ctor uniform hex (cached)",
        hankin_hex_uniform_gap_grid,
        UniformTile::Hex
    );
    cold_and_cached!(
        "ctor uniform oct (cached)",
        hankin_oct_uniform_gap_grid,
        UniformTile::Oct
    );
    cold_and_cached!(
        "ctor uniform dodec-tri (cached)",
        hankin_dodec_tri_uniform_gap_grid,
        UniformTile::DodecTri
    );
    cold_and_cached!(
        "ctor uniform dodec-sq (cached)",
        hankin_dodec_sq_uniform_gap_grid,
        UniformTile::DodecSq
    );

    // --- comparison: hex / dodec defaults (cached ctors) ---
    let t = Instant::now();
    let _ = hankin_hex_gap_grid();
    println!(
        "{:<52} cold first call {:>10.1} µs",
        "ctor hex default (cached)",
        t.elapsed().as_secs_f64() * 1e6
    );
    bench("ctor hex default (cached)", reps, || hankin_hex_gap_grid());
    let t = Instant::now();
    let _ = hankin_dod_gap_grid();
    println!(
        "{:<52} cold first call {:>10.1} µs",
        "ctor dod tri default (cached)",
        t.elapsed().as_secs_f64() * 1e6
    );
    bench("ctor dod tri default (cached)", reps, || hankin_dod_gap_grid());

    // --- generate: default window and larger export-like views ---
    let cards: Vec<(&str, tess_tilings::lattice::LatticeTiling)> = vec![
        ("uniform hex", hankin_hex_uniform_gap_grid()),
        ("uniform oct", hankin_oct_uniform_gap_grid()),
        ("uniform dodec-tri", hankin_dodec_tri_uniform_gap_grid()),
        ("uniform dodec-sq", hankin_dodec_sq_uniform_gap_grid()),
        ("hex default", hankin_hex_gap_grid()),
        ("dod tri default", hankin_dod_gap_grid()),
    ];
    let regions = [
        ("window [-10,10]^2", BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0))),
        ("window [-20,20]^2", BBox::new(v2(-20.0, -20.0), v2(20.0, 20.0))),
        ("window [-40,40]^2", BBox::new(v2(-40.0, -40.0), v2(40.0, 40.0))),
    ];
    for (name, card) in &cards {
        let p = ParamSet::default_for(card.params());
        for (rname, region) in &regions {
            let (min, med) = bench(&format!("generate {name} {rname}"), reps, || {
                card.generate(&p, &Query { region: *region })
            });
            let r = card.generate(&p, &Query { region: *region });
            println!("  -> tiles={} cells={} (min {:.1} µs, median {:.1} µs)", r.tiles.len(), card.cells.len(), min, med);
        }
    }
    println!("hankin_uniform_perf_probe done");
}
