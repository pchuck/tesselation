//! Persist the two UNIFORM-ANGLE theta-field baselines (all classes at
//! 45° and all at 60°) through the SAME field machinery the AH cards
//! use — these are the distinctness denominators of gate 3 of
//! `tests/hankin_hex_field_ah.rs`, deliberately NOT registered cards.
//!
//! Writes `ah-uniform-45.svg` / `ah-uniform-60.svg` into the directory
//! given as the single argument (the AH kit evidence dir). The render is
//! the exact outline-decoration pipeline of the registered cards
//! (`--strapwork 45 --decoration outline`, band 0.1, region
//! (-15,-15)-(15,15), two-tone paint), so the persisted bytes hash
//! identically to the in-test renders (see the SVG_PINS there).
// T-9: the islamic consumption of this example is gated via
// `required-features` in Cargo.toml (a file-level `#![cfg]` would
// strip `main` and fail E0601 in partial-feature builds).

use tess_core::geometry::{BBox, Vec2};
use tess_core::strapwork::{plan_decoration, walls, Decoration};
use tess_core::svg::{render_svg_decorated, FacePaint};
use tess_core::view::ColorMode;
use tess_core::{ParamSet, Query, Tiling, TilingCategory};
use tess_tilings::families::islamic::hankin::build_cells_theta_field;
use tess_tilings::families::islamic::hankin_hex::TILE_0;
use tess_tilings::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

fn region() -> BBox {
    BBox::new(Vec2::new(-15.0, -15.0), Vec2::new(15.0, 15.0))
}

fn uniform_field(theta_e: f64) -> LatticeTiling {
    let (cells, _) = build_cells_theta_field(&[&TILE_0[..]], &[theta_e], 0.0);
    LatticeTiling {
        id: "uniform-baseline",
        name: "uniform theta-field baseline",
        description: "uniform-angle theta-field baseline (not registered)",
        lattice: [Vec2::new(1.5, 0.8660254037844386), Vec2::new(0.0, 1.7320508075688772)],
        cells: cells.iter().map(|c| Cell { seed: 0, poly: c.poly.clone() }).collect(),
        offset: Vec2::ZERO,
        group: tess_core::symmetry::WallpaperGroup::P6m,
        lattice_kind: tess_core::symmetry::LatticeKind::Hexagonal,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

fn outline_svg(theta_e: f64) -> String {
    let t = uniform_field(theta_e);
    let params = ParamSet::default_for(t.params());
    let r = region();
    let res = t.generate(&params, &Query { region: r });
    assert!(res.message.is_none(), "baseline refused: {:?}", res.message);
    let plan = plan_decoration(
        &walls(&res.tiles, 45.0),
        0.1,
        Decoration::Outline,
        &r.padding(-1e-9),
    )
    .expect("uniform outline plans");
    render_svg_decorated(&r, &plan, FacePaint::TwoTone)
}

/// CLI-mirrored FLAG-FREE render: the exact entry the `export` command
/// reaches with no `--strapwork`/`--decoration` (`main.rs` walls arm is
/// `Vec::new()`, plain `render_svg_with_walls_orbits_aperiodic_marks_
/// insets`), on the CLI's world-20 square window for 480×480.
fn plain_svg(theta_e: f64) -> String {
    use tess_core::svg::{render_svg_with_walls_orbits_aperiodic_marks_insets, AperiodicToggles};
    let t = uniform_field(theta_e);
    let params = ParamSet::default_for(t.params());
    let r = BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0));
    let res = t.generate(&params, &Query { region: r });
    assert!(res.message.is_none(), "baseline refused: {:?}", res.message);
    render_svg_with_walls_orbits_aperiodic_marks_insets(
        &res.tiles,
        &r,
        ColorMode::Pattern,
        &[],
        false,
        false,
        None,
        None,
        AperiodicToggles::default(),
        None,
        None,
    )
}

fn main() {
    let dir = std::env::args().nth(1).expect("usage: ah_field_uniform_baseline <out-dir>");
    for (deg, name) in [(45.0, "ah-uniform-45.svg"), (60.0, "ah-uniform-60.svg")] {
        let svg = outline_svg(deg);
        let path = std::path::Path::new(&dir).join(name);
        std::fs::write(&path, svg).expect("write baseline svg");
        println!("wrote {}", path.display());
    }
    for (deg, name) in [
        (45.0, "ah-uniform-45-plain.svg"),
        (60.0, "ah-uniform-60-plain.svg"),
    ] {
        let svg = plain_svg(deg);
        let path = std::path::Path::new(&dir).join(name);
        std::fs::write(&path, svg).expect("write baseline plain svg");
        println!("wrote {}", path.display());
    }
}
