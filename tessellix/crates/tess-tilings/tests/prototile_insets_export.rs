//! Focus: the D4 prototile-inset overlay driven end-to-end through the
//! registry in the exact view the CLI export renders by default
//! (1200×800, scale 1, rotation 0 → a 30×20 world region centered at the
//! origin). Pins the three D4 regimes:
//!
//! 1. **Off state** — the deepest render entry with `insets = None` is
//!    byte-identical to the C4 marks entry (no `data-prototile-insets`
//!    group anywhere) for all 21 hook-bearing cards (17 shaped + 4
//!    degenerate).
//! 2. **On state** — the 17 shaped cards emit, per parent tile, its
//!    substitution children (census per card, parsed from the SVG), and
//!    the 4 degenerate cards emit NOTHING.
//! 3. **Geometry** — every emitted child lies inside its parent frame
//!    (containment), the children per parent are distinct, and the
//!    children's areas sum to the parent's area (the dissection tiles the
//!    parent exactly — f64, relative 1e-9).
use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::svg::InsetSpec;
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;

/// The 17 shaped Nonperiodic cards (the ones whose `Tiling` impl
/// overrides `prototile_insets`). The four other Nonperiodic cards
/// (`rep-4-trapezoid`, `girih-isfahan-portal`, `zellij-star8-saft-patch`
/// and `zellij-vcvc-filler-patch`) are outside this surface, so it
/// walks 21 of the tab's 25 Nonperiodic cards.
const SHAPED: &[&str] = &[
    "armchair",
    "chair",
    "sphinx",
    "p-pentomino",
    "pentiamond-ac-factor-2",
    "pentiamond-ac-factor-3",
    "pentiamond-ad-factor-2",
    "pregnant-chair",
    "tangram",
    "octiamond-reptile",
    "half-hex",
    "pinwheel",
    "girih-decagon-patch",
    "hirschhorn",
    "sugimoto-decagonal",
    "right-isosceles-rep-4",
    "rhombus-hexiamond-rep-4",
];

/// The 4 degenerate Nonperiodic cards (default hook — no insets).
const DEGENERATE: &[&str] = &["domino", "period-doubling", "thue-morse", "period-tripling"];

/// The default export view (what `tess-tui export --tiling ID` renders
/// with no `--width`/`--height`/`--scale`/`--rotation`).
fn region() -> BBox {
    BBox::new(Vec2::new(-15.0, -10.0), Vec2::new(15.0, 10.0))
}

/// A box enclosing the whole girih patch (the patch is finite; ±100
/// holds all 611 tiles with room to spare).
fn girih_region() -> BBox {
    BBox::new(Vec2::new(-100.0, -100.0), Vec2::new(100.0, 100.0))
}

/// The tiles + params of one tiling in `region`.
fn view_of_region(id: &str, region: &BBox) -> (Vec<Tile>, ParamSet) {
    let registry = tess_tilings::registry();
    let tiling = registry
        .get(id)
        .unwrap_or_else(|| panic!("{id} registered"));
    let mut params = ParamSet::default_for(tiling.params());
    params.set(tess_tilings::lattice::SCALE_ID, ParamValue::Float(1.0));
    params.set(
        tess_tilings::lattice::ROTATION_ID,
        ParamValue::Angle(0.0),
    );
    let result = tiling.generate(&params, &Query { region: *region });
    assert!(
        result.message.is_none(),
        "{id} refused the view: {:?}",
        result.message
    );
    let tiles = result.tiles;
    assert!(!tiles.is_empty(), "{id} produced tiles");
    (tiles, params)
}

/// The tiles + params of one tiling's default export view.
fn view_of(id: &str) -> (Vec<Tile>, ParamSet) {
    view_of_region(id, &region())
}

/// Inset census the card's own `children()`/child-table encodes: the
/// number of substitution children per parent tile.
fn kids_per_parent(id: &str, tiles: &[Tile]) -> Vec<usize> {
    match id {
        "armchair" | "chair" | "sphinx" | "p-pentomino" | "half-hex"
        | "pentiamond-ac-factor-2" | "pentiamond-ad-factor-2" | "right-isosceles-rep-4"
        | "rhombus-hexiamond-rep-4" => {
            vec![4; tiles.len()]
        }
        "octiamond-reptile" | "pentiamond-ac-factor-3" => vec![9; tiles.len()],
        "pinwheel" => vec![5; tiles.len()],
        // hirschhorn, sugimoto-decagonal: frame-mark — each parent draws
        // its own outline.
        "hirschhorn" | "sugimoto-decagonal" => vec![1; tiles.len()],
        "pregnant-chair" => tiles
            .iter()
            .map(|t| {
                assert!(
                    (t.proto == 0 || t.proto == 1) && (1..=8).contains(&t.seed),
                    "pregnant-chair proto/seed ({}, {})",
                    t.proto,
                    t.seed
                );
                if t.proto == 0 { 7 } else { 1 }
            })
            .collect(),
        "tangram" => tiles
            .iter()
            .map(|t| match t.proto {
                0 | 1 => 1, // S, M
                2 => 5,     // L
                3 | 4 => 3, // Q, P
                other => panic!("tangram proto {other}"),
            })
            .collect(),
        "girih-decagon-patch" => {
            // Finite patch: 11 large tiles = 1 decagon (181 children) +
            // 10 bow-ties (25 each) = 431, cull-dependent; see the
            // census test which pins the total.
            vec![0; tiles.len()]
        }
        other => panic!("census for {other}"),
    }
}

/// The `<path` count inside the `data-prototile-insets` group (0 when
/// the group is absent).
fn inset_path_count(svg: &str) -> usize {
    let Some(start) = svg.find(r#"<g data-prototile-insets="true""#) else {
        return 0;
    };
    let rest = &svg[start..];
    let end = rest.find("</g>").expect("insets group is closed");
    rest[..end].matches("<path ").count()
}

/// Deep-render with the D4 insets (the exact call shape `main.rs` makes
/// when `--prototile-insets` is on).
fn render_with_insets(tiles: &[Tile], insets: Option<&[InsetSpec]>, region: &BBox) -> String {
    tess_core::svg::render_svg_with_options(tiles, region, ColorMode::Pattern, tess_core::svg::RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: tess_core::svg::AperiodicToggles::default(), marks: None, insets: insets, ..Default::default() })
}

/// The C4 marks entry (no insets argument) — the off-state reference.
fn render_marks_only(tiles: &[Tile], region: &BBox) -> String {
    tess_core::svg::render_svg_with_options(tiles, region, ColorMode::Pattern, tess_core::svg::RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: tess_core::svg::AperiodicToggles::default(), marks: None, ..Default::default() })
}

/// 1. Off state: for every one of the 21 hook-bearing cards, the deepest
/// entry with `insets = None` is byte-identical to the C4 marks entry —
/// the flag adds nothing when off.
#[test]
fn off_state_byte_identical_all_cards() {
    for id in SHAPED.iter().chain(DEGENERATE) {
        let (tiles, _params) = view_of(id);
        let on_none = render_with_insets(&tiles, None, &region());
        let off = render_marks_only(&tiles, &region());
        assert_eq!(
            on_none, off,
            "{id}: insets=None must be byte-identical to the C4 entry"
        );
        assert!(
            !on_none.contains("data-prototile-insets"),
            "{id}: no inset group in the off state"
        );
    }
}

/// 2a. On state: the 17 shaped cards' per-card census, parsed from the
/// emitted SVG (`<path` count in the inset group).
#[test]
fn on_state_svg_census_17_shaped() {
    for id in SHAPED {
        // Girih's patch is larger than the default 30×20 view, so use a
        // box that encloses the whole finite patch for its census.
        let reg = if *id == "girih-decagon-patch" { girih_region() } else { region() };
        let (tiles, params) = view_of_region(id, &reg);
        let registry = tess_tilings::registry();
        let tiling = registry.get(id).unwrap();
        let insets = tiling.prototile_insets(&tiles, &params);
        let expect = match *id {
            "girih-decagon-patch" => {
                // The whole 611-tile patch is in view, so all 11 large
                // tiles are in view: 181 + 10·25 = 431.
                assert_eq!(tiles.len(), 611, "{id}: full patch in view");
                431
            }
            other => kids_per_parent(other, &tiles).iter().sum(),
        };
        assert_eq!(
            insets.len(),
            expect,
            "{id}: hook census ({}) vs child-table census ({})",
            insets.len(),
            expect
        );
        let svg = render_with_insets(&tiles, Some(&insets), &region());
        assert_eq!(
            inset_path_count(&svg),
            expect,
            "{id}: SVG inset-path count"
        );
    }
}

/// 2b. On state: the 4 degenerate cards' hook is empty and the SVG
/// carries no inset group at all.
#[test]
fn on_state_degenerate_emit_nothing() {
    for id in DEGENERATE {
        let (tiles, params) = view_of(id);
        let registry = tess_tilings::registry();
        let tiling = registry.get(id).unwrap();
        let insets = tiling.prototile_insets(&tiles, &params);
        assert!(insets.is_empty(), "{id}: degenerate cards emit nothing");
        let svg = render_with_insets(&tiles, Some(&insets), &region());
        assert!(
            !svg.contains("data-prototile-insets"),
            "{id}: no inset group"
        );
        assert_eq!(svg, render_marks_only(&tiles, &region()), "{id}: byte-identical");
    }
}

/// 3a. Geometry: every child vertex lies inside (boundary inclusive)
/// its parent frame. Girih is excluded here — its `parent` id is the
/// LARGE slot (0..=10), not a tile index; the girih family test checks
/// containment against the large-tile outlines.
#[test]
fn child_inside_parent_all_shaped() {
    for id in SHAPED {
        if *id == "girih-decagon-patch" {
            continue;
        }
        let (tiles, params) = view_of(id);
        let registry = tess_tilings::registry();
        let tiling = registry.get(id).unwrap();
        let insets = tiling.prototile_insets(&tiles, &params);
        assert!(!insets.is_empty(), "{id}: shaped cards emit insets");
        for ins in &insets {
            let parent = &tiles[ins.parent as usize].poly;
            for p in &ins.poly.pts {
                assert!(
                    parent.contains(*p),
                    "{id}: inset parent={} proto={} vertex ({:.6},{:.6}) outside the parent frame",
                    ins.parent,
                    ins.proto,
                    p.x,
                    p.y
                );
            }
        }
    }
}

/// 3b. Geometry: the children per parent are pairwise distinct
/// (quantized to 1e-9 — two distinct children that coincide at that
/// scale are an overlap, not a degeneracy).
#[test]
fn children_distinct_per_parent() {
    for id in SHAPED {
        let (tiles, params) = view_of(id);
        let registry = tess_tilings::registry();
        let tiling = registry.get(id).unwrap();
        let insets = tiling.prototile_insets(&tiles, &params);
        let mut by_parent: std::collections::BTreeMap<u32, Vec<String>> =
            std::collections::BTreeMap::new();
        for ins in &insets {
            let key = ins
                .poly
                .pts
                .iter()
                .map(|p| format!("{:.9},{:.9}", p.x, p.y))
                .collect::<Vec<_>>()
                .join(" ");
            by_parent.entry(ins.parent).or_default().push(key);
        }
        for (parent, polys) in &by_parent {
            let mut seen: std::collections::BTreeSet<&String> = std::collections::BTreeSet::new();
            for poly in polys {
                assert!(
                    seen.insert(poly),
                    "{id}: duplicate child in parent {parent}"
                );
            }
        }
    }
}

/// 3c. Geometry: the children exactly tile the parent — the per-parent
/// area sum equals the parent's area (f64, relative 1e-9). For
/// hirschhorn the single frame-mark child is the parent itself, so the
/// sum is exact by construction. Girih is excluded: its `parent` id is
/// the LARGE slot (0..=10), not a tile index; the family test checks
/// the per-large-tile area sum against the exact large-tile area.
#[test]
fn children_area_sums_to_parent() {
    for id in SHAPED {
        if *id == "girih-decagon-patch" {
            continue;
        }
        let (tiles, params) = view_of(id);
        let registry = tess_tilings::registry();
        let tiling = registry.get(id).unwrap();
        let insets = tiling.prototile_insets(&tiles, &params);
        let mut sums: std::collections::BTreeMap<u32, f64> = std::collections::BTreeMap::new();
        for ins in &insets {
            *sums.entry(ins.parent).or_insert(0.0) += ins.poly.area().abs();
        }
        for (&parent, &sum) in &sums {
            let pa = tiles[parent as usize].poly.area().abs();
            assert!(
                (sum - pa).abs() <= 1e-9 * pa.max(1.0),
                "{id}: parent {parent} area {pa:.9} vs child sum {sum:.9}"
            );
        }
    }
}
