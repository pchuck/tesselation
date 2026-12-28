//! Cross-check probe (NOT a registered card): runs
//! `hankin::build_cells_outward_gap_grid` on a representative sample of
//! Python-certified configurations and compares the emitted orbit
//! census against the Python manifests:
//!
//! * strong-hex `family_manifest.json` — g in {0.25, 0.5, 1.0, 1.5,
//!   2.0} at delta = 0.25 (cross), g in {0.5, 1.0} at delta = 0;
//! * strong-hex `delta_manifest.json` — g = 1.0 delta in
//!   {0.1, 0.2, 0.3, 0.4}, g = 0.5 delta in {0.3, 0.5} (all cross);
//! * strong-dodec `candidates_manifest.json` — triangular g = 0.6
//!   theta_e = 45 delta = 0; triangular theta_e = 20 delta = 0.6;
//!   square theta_e = 45 delta = 0; centred-square theta_e = 40
//!   delta = 0 (two templates, offsets (0,0) and (a/2, a/2)).
//!
//! Hex thetas are the manifests' `chosen_theta` (theta* - 0.1 deg,
//! the last clean scan point). Expected censuses are the manifests'
//! `battery.classes` pred_areas (hex) and the candidate JSONs'
//! `orbit_faces` (dodec), plus the split base-tile face (12-gon at
//! delta = 0, 18-gon for hex delta > 0, 24/36-gon for dodec). Rust
//! delta >= 0 is Python "cross"; at delta = 0 cross and negate are
//! the same ray multiset, so the delta = 0 rows are unambiguous.
//! Tolerances: side counts exact, areas within 1e-9, area witness
//! <= 1e-12, interior gate clean. Non-closing rows are caught
//! (panic) and reported, not forced. Exit code 1 on any mismatch.

use std::panic::{catch_unwind, AssertUnwindSafe};

use tess_core::geometry::Vec2;
use tess_tilings::families::islamic::hankin::build_cells_outward_gap_grid;
use tess_tilings::families::islamic::hankin_dod_field::TILE_DOD;
use tess_tilings::families::islamic::hankin_hex::TILE_0 as TILE_HEX;

const HEX_AREA: f64 = 2.598076211353316;
const DOD_AREA: f64 = 11.196152422706632;

fn sort_census(mut v: Vec<(usize, f64)>) -> Vec<(usize, f64)> {
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
    v
}

fn hex_expected(delta: f64, gap_classes: &[(usize, usize, f64)]) -> Vec<(usize, f64)> {
    let mut v: Vec<(usize, f64)> = gap_classes
        .iter()
        .flat_map(|&(sides, n, area)| std::iter::repeat((sides, area)).take(n))
        .collect();
    // Split base-tile face: 2 ray starts per edge at delta > 0, one
    // coincident start pair at delta = 0 -> 18-gon / 12-gon.
    v.push((if delta == 0.0 { 12 } else { 18 }, HEX_AREA));
    sort_census(v)
}

fn dod_expected(list: &[(usize, usize, f64)]) -> Vec<(usize, f64)> {
    sort_census(
        list.iter()
            .flat_map(|&(sides, n, area)| std::iter::repeat((sides, area)).take(n))
            .collect(),
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Hex,
    DodTri,
    DodSq,
    DodCentred,
}

struct Row {
    id: &'static str,
    kind: Kind,
    theta: f64,
    delta: f64,
    expected: Vec<(usize, f64)>,
}

fn hex_lattice(g: f64) -> [Vec2; 2] {
    let s = 1.0 + g / 3f64.sqrt();
    [
        Vec2::new(1.5 * s, 3f64.sqrt() / 2.0 * s),
        Vec2::new(0.0, 3f64.sqrt() * s),
    ]
}

fn dod_tri_lattice() -> [Vec2; 2] {
    let apothem = 1.0 / (2.0 * (15f64.to_radians()).tan());
    let pitch = 2.0 * apothem + 0.6;
    [
        Vec2::new(pitch, 0.0),
        Vec2::new(pitch / 2.0, pitch * 3f64.sqrt() / 2.0),
    ]
}

fn dod_sq_lattice() -> [Vec2; 2] {
    let apothem = 1.0 / (2.0 * (15f64.to_radians()).tan());
    let pitch = 2.0 * apothem + 0.6;
    [Vec2::new(pitch, 0.0), Vec2::new(0.0, pitch)]
}

fn run_row(row: &Row) -> Result<(Vec<tess_tilings::lattice::Cell>, tess_tilings::families::islamic::hankin::OutwardGapReport), ()> {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let res = catch_unwind(AssertUnwindSafe(|| match row.kind {
        Kind::Hex => build_cells_outward_gap_grid(
            &[&TILE_HEX],
            &[row.theta],
            row.delta,
            hex_lattice(parse_g(row.id)),
            4,
        ),
        Kind::DodTri => build_cells_outward_gap_grid(&[&TILE_DOD], &[row.theta], row.delta, dod_tri_lattice(), 4),
        Kind::DodSq => build_cells_outward_gap_grid(&[&TILE_DOD], &[row.theta], row.delta, dod_sq_lattice(), 4),
        Kind::DodCentred => {
            // a from hankin-gap-dodec-centred-th40-vgap0.6.json
            let a = 6.3126297525616115;
            let shifted: Vec<Vec2> = TILE_DOD.iter().map(|v| *v + Vec2::new(a / 2.0, a / 2.0)).collect();
            build_cells_outward_gap_grid(
                &[&TILE_DOD, &shifted],
                &[row.theta, row.theta],
                row.delta,
                [Vec2::new(a, 0.0), Vec2::new(0.0, a)],
                4,
            )
        }
    }));
    std::panic::set_hook(prev);
    res.map_err(|_| ())
}

fn parse_g(id: &str) -> f64 {
    // ids look like "hex g0.25 d0.25 cross" / "hex g1.0 d0.0 negate"
    let g_part = id.split_whitespace().find(|t| t.starts_with('g')).unwrap();
    g_part[1..].parse().unwrap()
}

fn fingerprint(cells: &[tess_tilings::lattice::Cell]) -> Vec<(u32, Vec<(i64, i64)>)> {
    let mut v: Vec<(u32, Vec<(i64, i64)>)> = cells
        .iter()
        .map(|c| {
            (
                c.seed,
                c.poly
                    .pts
                    .iter()
                    .map(|p| ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64))
                    .collect(),
            )
        })
        .collect();
    v.sort();
    v
}

fn main() {
    let rows: Vec<Row> = vec![
        // ---- strong-hex family, delta = 0.25 cross ----
        Row { id: "hex g0.25 d0.25 cross", kind: Kind::Hex, theta: 79.7350675167, delta: 0.25,
            expected: hex_expected(0.25, &[(3, 6, 0.0028296658323776766), (4, 3, 0.11571725154807709), (18, 2, 0.21999841904901504)]) },
        Row { id: "hex g0.5 d0.25 cross", kind: Kind::Hex, theta: 71.8981764256, delta: 0.25,
            expected: hex_expected(0.25, &[(3, 6, 0.005107587648952643), (4, 3, 0.26761194148957423), (18, 2, 0.4415125002918355)]) },
        Row { id: "hex g1.0 d0.25 cross", kind: Kind::Hex, theta: 60.6086759697, delta: 0.25,
            expected: hex_expected(0.25, &[(3, 6, 0.008801118082079425), (4, 3, 0.6552735441889405), (18, 2, 0.9236990313625701)]) },
        Row { id: "hex g1.5 d0.25 cross", kind: Kind::Hex, theta: 54.5680807095, delta: 0.25,
            expected: hex_expected(0.25, &[(3, 6, 0.01111721555397445), (4, 3, 1.2283969906227503), (18, 2, 1.3483314466614447)]) },
        Row { id: "hex g2.0 d0.25 cross", kind: Kind::Hex, theta: 50.149553905, delta: 0.25,
            expected: hex_expected(0.25, &[(3, 6, 0.01304158308258209), (4, 3, 1.9222646574855298), (18, 2, 1.8095290720928352)]) },
        // ---- strong-hex family, delta = 0 (negate == cross at delta 0) ----
        Row { id: "hex g0.5 d0.0 negate", kind: Kind::Hex, theta: 68.693976887, delta: 0.0,
            expected: hex_expected(0.0, &[(4, 3, 0.32050886283488256), (12, 2, 0.37748988122073096)]) },
        Row { id: "hex g1.0 d0.0 negate", kind: Kind::Hex, theta: 57.526340873, delta: 0.0,
            expected: hex_expected(0.0, &[(4, 3, 0.7856396045403911), (12, 2, 0.7545532950816325)]) },
        // ---- strong-hex delta anatomy, cross ----
        Row { id: "hex g1.0 d0.1 cross", kind: Kind::Hex, theta: 59.0975160819, delta: 0.1,
            expected: hex_expected(0.1, &[(3, 6, 0.0014963663400282161), (4, 3, 0.7383496680521991), (18, 2, 0.820999100793836)]) },
        Row { id: "hex g1.0 d0.2 cross", kind: Kind::Hex, theta: 60.2383136884, delta: 0.2,
            expected: hex_expected(0.2, &[(3, 6, 0.005718177118517363), (4, 3, 0.6858408884737122), (18, 2, 0.8870968378260988)]) },
        Row { id: "hex g1.0 d0.3 cross", kind: Kind::Hex, theta: 60.975720593, delta: 0.3,
            expected: hex_expected(0.3, &[(3, 6, 0.012484420644314594), (4, 3, 0.626091954688629), (18, 2, 0.956421507926332)]) },
        Row { id: "hex g1.0 d0.4 cross", kind: Kind::Hex, theta: 61.6994315431, delta: 0.4,
            expected: hex_expected(0.4, &[(3, 6, 0.021538292857807874), (4, 3, 0.5716552865456483), (18, 2, 1.0109148935003232)]) },
        Row { id: "hex g0.5 d0.3 cross", kind: Kind::Hex, theta: 72.4297694288, delta: 0.3,
            expected: hex_expected(0.3, &[(3, 6, 0.007124555736772552), (4, 3, 0.2590105680347751), (18, 2, 0.4483636562105745)]) },
        Row { id: "hex g0.5 d0.5 cross", kind: Kind::Hex, theta: 69.3759172766, delta: 0.5,
            expected: hex_expected(0.5, &[(3, 6, 0.023522191979419398), (4, 3, 0.12917754598878484), (18, 2, 0.5939202805516193)]) },
        // ---- strong-dodec certified variants ----
        Row { id: "dod tri th45 d0.0", kind: Kind::DodTri, theta: 45.0, delta: 0.0,
            expected: dod_expected(&[(24, 1, DOD_AREA), (6, 2, 0.7671092614208277), (8, 6, 0.49700616589797875), (4, 3, 0.17999999999999972)]) },
        Row { id: "dod tri th20 d0.6", kind: Kind::DodTri, theta: 20.0, delta: 0.6,
            expected: dod_expected(&[(36, 1, DOD_AREA), (9, 2, 0.6923553650800685), (8, 6, 0.46468145242885583), (6, 3, 0.2944853578320874)]) },
        Row { id: "dod sq th45 d0.0", kind: Kind::DodSq, theta: 45.0, delta: 0.0,
            expected: dod_expected(&[(24, 1, DOD_AREA), (16, 1, 3.8564617092751945), (8, 4, 0.49700616589797875), (4, 4, 0.34150635094611204), (4, 2, 0.17999999999999972)]) },
        Row { id: "dod centred th40 d0.0", kind: Kind::DodCentred, theta: 40.0, delta: 0.0,
            expected: dod_expected(&[(24, 2, DOD_AREA), (8, 2, 3.0383833811617507), (8, 8, 0.8069102645767146), (8, 4, 0.5325881905675587), (4, 8, 0.34932348828817084)]) },
    ];

    let mut mismatches = 0usize;
    let mut first_results: Vec<Option<Vec<(u32, Vec<(i64, i64)>)>>> = Vec::new();
    for row in &rows {
        match run_row(row) {
            Err(()) => {
                println!("FAIL  {:24} PANIC (entry refused: no closing k <= 4)", row.id);
                mismatches += 1;
                first_results.push(None);
            }
            Ok((cells, rep)) => {
                let got = sort_census(
                    cells.iter().map(|c| (c.poly.len(), c.poly.area().abs())).collect(),
                );
                let mut max_diff = 0.0f64;
                let mut sides_ok = got.len() == row.expected.len();
                if sides_ok {
                    for (g, e) in got.iter().zip(row.expected.iter()) {
                        if g.0 != e.0 {
                            sides_ok = false;
                        }
                        max_diff = max_diff.max((g.1 - e.1).abs());
                    }
                }
                let census_ok = sides_ok && max_diff < 1e-9;
                let gate_ok =
                    rep.complete_interior && rep.interior_stranded == 0 && rep.area_err_rel <= 1e-12;
                let ok = census_ok && gate_ok;
                if !ok {
                    mismatches += 1;
                }
                println!(
                    "{}  {:24} k={} n_cells={} rays={} pairs={} rejected={} interior_stranded={} complete={} area_err_rel={:.3e} max_area_diff={:.3e} census_ok={} gate_ok={}",
                    if ok { "MATCH" } else { "FAIL " },
                    row.id, rep.k, cells.len(), rep.rays, rep.pairs, rep.rejected_reentry,
                    rep.interior_stranded, rep.complete_interior, rep.area_err_rel, max_diff,
                    census_ok, gate_ok
                );
                if !census_ok {
                    println!("      got:      {got:?}");
                    println!("      expected: {:?}", row.expected);
                }
                first_results.push(Some(fingerprint(&cells)));
            }
        }
    }

    // Determinism: re-run the first hex row and the first dodec row.
    for idx in [0usize, 13usize] {
        let again = run_row(&rows[idx]).map(|(cells, _)| fingerprint(&cells));
        let det_ok = again.ok().as_ref() == first_results[idx].as_ref();
        println!("determinism  {:24} identical={det_ok}", rows[idx].id);
        if !det_ok {
            mismatches += 1;
        }
    }

    println!(
        "hankin_family_probe: {} rows, {} mismatches",
        rows.len(),
        mismatches
    );
    if mismatches > 0 {
        std::process::exit(1);
    }
}
