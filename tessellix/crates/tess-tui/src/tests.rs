use super::parse_export;
use tess_core::previews::fnv1a64;

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn decoration_flags_parse() {
    let a = parse_export(&args(&[
        "--tiling",
        "square",
        "--strapwork",
        "45",
        "--decoration",
        "interlace",
        "--band-w",
        "0.2",
    ]))
    .expect("valid decoration flags");
    assert_eq!(a.decoration, Some(tess_core::strapwork::Decoration::Interlace));
    assert_eq!(a.band_w, 0.2);
    assert_eq!(a.strapwork, Some(45.0));
    // Defaults: no decoration, band 0.1.
    let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
    assert!(d.decoration.is_none());
    assert_eq!(d.band_w, 0.1);
}

#[test]
fn highlight_supertiles_flag_parses_and_excludes_decoration() {
    let a =
        parse_export(&args(&["--tiling", "square", "--highlight-supertiles"])).expect("flag parses");
    assert!(a.highlight_supertiles, "the flag must set the export arg");
    let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
    assert!(!d.highlight_supertiles, "the flag defaults off");
    // Mutually exclusive with --decoration: a named parse error, not a
    // silent no-op.
    let e = parse_export(&args(&[
        "--tiling",
        "square",
        "--strapwork",
        "45",
        "--decoration",
        "fill",
        "--highlight-supertiles",
    ]))
    .unwrap_err();
    assert!(e.contains("--highlight-supertiles"), "{e}");
    assert!(e.contains("--decoration"), "the error must name the collision: {e}");
}

#[test]
fn highlight_supertiles_export_is_noop_on_flat_and_2x_on_supertile() {
    // End-to-end through the export path: on a flat tiling (every
    // tile level 0) the flag is a byte-for-byte no-op; on a
    // uniform-depth supertile view (chair) the entire diff is the
    // outline width doubling.
    let tmp = |tag: &str| {
        std::env::temp_dir().join(format!("tess_tui_hl_{tag}_{}.svg", std::process::id()))
    };

    // Flat: on == off, byte for byte (320×320 → 20×20 world view).
    let base: &[&str] = &["--tiling", "square", "--width", "320", "--height", "320"];
    let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    off.extend(["--out".to_string(), tmp("flat_off").to_string_lossy().to_string()]);
    super::export(&off).expect("flat off export");
    let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    on.extend([
        "--highlight-supertiles".to_string(),
        "--out".to_string(),
        tmp("flat_on").to_string_lossy().to_string(),
    ]);
    super::export(&on).expect("flat on export");
    let flat_off = std::fs::read_to_string(tmp("flat_off")).expect("SVG readable");
    let flat_on = std::fs::read_to_string(tmp("flat_on")).expect("SVG readable");
    assert_eq!(flat_on, flat_off, "flat tiling: the highlight must be a byte-for-byte no-op");

    // Engine-side precondition, pinned for a loud failure: the
    // default chair view (30×20 world region, scale 1 — the export
    // default) is a uniform supertile view, every tile level > 0.
    let registry = crate::export_registry();
    let tiling = registry.get("chair").expect("chair registered");
    let mut params = tess_core::params::ParamSet::default_for(tiling.params());
    params.set(tess_tilings::lattice::SCALE_ID, tess_core::params::ParamValue::Float(1.0));
    params.set(
        tess_tilings::lattice::ROTATION_ID,
        tess_core::params::ParamValue::Angle(0.0),
    );
    let region = tess_core::geometry::BBox::new(
        tess_core::geometry::Vec2::new(-15.0, -10.0),
        tess_core::geometry::Vec2::new(15.0, 10.0),
    );
    let result = tiling.generate(&params, &tess_core::tiling::Query { region });
    assert!(result.message.is_none(), "chair refused: {:?}", result.message);
    let levels: std::collections::BTreeMap<u8, usize> = result
        .tiles
        .iter()
        .fold(std::collections::BTreeMap::new(), |mut m, t| {
            *m.entry(t.level).or_insert(0) += 1;
            m
        });
    assert!(
        result.tiles.iter().all(|t| t.level > 0),
        "chair default view must be a supertile view, got {levels:?}"
    );

    // Supertile: 1200×800 default → base stroke 0.0800, heavy 0.1600.
    // The on-state is the off-state bytes with exactly that width
    // doubled — nothing else moves.
    let chair: &[&str] = &["--tiling", "chair"];
    let mut off_c: Vec<String> = chair.iter().map(|s| s.to_string()).collect();
    off_c.extend(["--out".to_string(), tmp("chair_off").to_string_lossy().to_string()]);
    super::export(&off_c).expect("chair off export");
    let mut on_c: Vec<String> = chair.iter().map(|s| s.to_string()).collect();
    on_c.extend([
        "--highlight-supertiles".to_string(),
        "--out".to_string(),
        tmp("chair_on").to_string_lossy().to_string(),
    ]);
    super::export(&on_c).expect("chair on export");
    let chair_off = std::fs::read_to_string(tmp("chair_off")).expect("SVG readable");
    let chair_on = std::fs::read_to_string(tmp("chair_on")).expect("SVG readable");
    let (base_w, heavy_w) = (r#"stroke-width="0.0800""#, r#"stroke-width="0.1600""#);
    assert_eq!(chair_off.matches(base_w).count(), 1, "one outline group in the off state");
    assert_eq!(
        chair_on,
        chair_off.replace(base_w, heavy_w),
        "the entire diff must be the 2× outline width"
    );
    assert!(!chair_on.contains(base_w), "no base stroke remains: {chair_on}");

    for tag in ["flat_off", "flat_on", "chair_off", "chair_on"] {
        let _ = std::fs::remove_file(tmp(tag));
    }
}

// ---- Landing B: --highlight-reflected / --large-tile-outline --------

#[test]
fn aperiodic_toggle_flags_parse_and_exclude_decoration() {
    for flag in ["--highlight-reflected", "--large-tile-outline"] {
        let set = |a: &super::ExportArgs| match flag {
            "--highlight-reflected" => a.highlight_reflected,
            _ => a.large_tile_outline,
        };
        let a = parse_export(&args(&["--tiling", "hat", flag])).expect("flag parses");
        assert!(set(&a), "{flag} must set the export arg");
        let d = parse_export(&args(&["--tiling", "hat"])).expect("defaults");
        assert!(!set(&d), "{flag} must default off");
        // Mutually exclusive with --decoration: a named parse error.
        let e = parse_export(&args(&[
            "--tiling", "square", "--strapwork", "45", "--decoration", "fill", flag,
        ]))
        .unwrap_err();
        assert!(e.contains(flag), "{e}");
        assert!(e.contains("--decoration"), "the error must name the collision: {e}");
    }
}

/// The `fill="rgb(r,g,b)"` values of an SVG in document order,
/// background rect included (position 0).
fn svg_fills(svg: &str) -> Vec<(u32, u32, u32)> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(i) = rest.find(r#"fill="rgb("#) {
        let r = &rest[i + r#"fill="rgb("#.len()..];
        let end = r.find(')').unwrap();
        let mut it = r[..end].split(',');
        out.push((
            it.next().unwrap().parse().unwrap(),
            it.next().unwrap().parse().unwrap(),
            it.next().unwrap().parse().unwrap(),
        ));
        rest = &r[end + 1..];
    }
    out
}

/// The Landing B accent blend re-derived here from the spec — per
/// channel `c + ((255 − c)·140 + 127) / 255` — deliberately not calling
/// `tess_core::paint::lighten`, so the pin tests the export against the
/// arithmetic rather than against itself.
fn spec_lighten((r, g, b): (u32, u32, u32)) -> (u32, u32, u32) {
    let f = |v: u32| v + ((255 - v) * 140 + 127) / 255;
    (f(r), f(g), f(b))
}

/// Run `tess-tui export` with extra flags into a per-tag temp file and
/// read the SVG back.
fn export_svg(tag: &str, base: &[&str], extra: &[&str]) -> String {
    let path = std::env::temp_dir().join(format!("tess_tui_b_{tag}_{}.svg", std::process::id()));
    let mut argv: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    argv.extend(extra.iter().map(|s| s.to_string()));
    argv.extend(["--out".to_string(), path.to_string_lossy().to_string()]);
    super::export(&argv).unwrap_or_else(|e| panic!("{tag} export failed: {e}"));
    let svg = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{tag}: {e}"));
    let _ = std::fs::remove_file(&path);
    svg
}

/// The `export --abs sphere-33` route gate (BRIEF §5.3 end-to-end):
/// the CLI writes the card render — 24 face paths of true `A` arcs
/// (zero `L`), 36 wire arcs, no join emit — with the viewBox at the
/// card's exact analytic wire bbox; re-rendering is byte-identical
/// (determinism gate 4 through the CLI route); an unknown card id is
/// a named error.
#[test]
fn abs_export_route_renders_the_card() {
    let svg = export_svg("abs_sphere33", &["--abs"], &["sphere-33"]);
    let mut faces = 0;
    let mut face_arcs = 0;
    let mut face_lines = 0;
    let mut wires = 0;
    let mut others = 0;
    for seg in svg.split("<path ") {
        let Some(rest) = seg.strip_prefix("data-abs=\"") else {
            continue;
        };
        let tag = rest.split('"').next().unwrap();
        let d = seg.split("d=\"").nth(1).unwrap().split('"').next().unwrap();
        match tag {
            "face0" | "face1" => {
                faces += 1;
                face_arcs += d.matches('A').count();
                face_lines += d.matches('L').count();
            }
            "wire" => wires += 1,
            _ => others += 1,
        }
    }
    assert_eq!(faces, 24, "24 arc-bounded tiles");
    assert_eq!(face_arcs, 72, "three true arcs per face");
    assert_eq!(face_lines, 0, "polyline tile walls leaked");
    assert_eq!(wires, 36, "true-arc wire layer");
    assert_eq!(others, 0, "decoration render is L4 — no join emit");
    // viewBox = exact analytic wire bbox (BRIEF §3 closed forms).
    let s10 = 10.0f64.sqrt();
    let s5 = 5.0f64.sqrt();
    let w = 5.0 + 2.0 * s10;
    let h = 2.0 * (s5 + s10);
    assert!(
        svg.contains(&format!(r#"viewBox="0 0 {w:.4} {h:.4}""#)),
        "viewBox must be the analytic wire bbox"
    );
    // Determinism: the CLI route re-renders byte-identical.
    let svg2 = export_svg("abs_sphere33_b", &["--abs"], &["sphere-33"]);
    assert_eq!(svg, svg2, "abs export must be deterministic");
    // Unknown card id: named error listing the registry.
    let path = std::env::temp_dir().join(format!("tess_tui_abs_bogus_{}.svg", std::process::id()));
    let err = super::export(&args(&[
        "--abs",
        "bogus",
        "--out",
        &path.to_string_lossy(),
    ]))
    .unwrap_err();
    assert!(err.contains("unknown abs card: bogus"), "{err:?}");
    assert!(err.contains("sphere-33"), "{err:?}");
}

#[test]
fn highlight_reflected_export_lightens_by_the_spec_blend() {
    // Off = byte-identical on every card (no reflected tile: square)
    // and visibly active on the hat card (the H1 cluster hats), with
    // the diff confined to fill values and every changed fill exactly
    // the spec blend of its off-state counterpart.
    let square: &[&str] = &["--tiling", "square", "--width", "320", "--height", "320"];
    assert_eq!(
        export_svg("sq_off", square, &[]),
        export_svg("sq_on", square, &["--highlight-reflected"]),
        "an all-canonical view must be a byte-for-byte no-op"
    );

    let hat: &[&str] = &["--tiling", "hat", "--width", "600", "--height", "600"];
    let off = export_svg("hat_off", hat, &[]);
    let on = export_svg("hat_on", hat, &["--highlight-reflected"]);
    assert_ne!(off, on, "the hat card must show the highlight");
    let (fo, fn_) = (svg_fills(&off), svg_fills(&on));
    assert_eq!(fo.len(), fn_.len(), "only fill VALUES may change");
    // Same geometry and groups: strip every fill value and compare.
    let strip = |s: &str| {
        let mut out = String::new();
        let mut rest = s;
        while let Some(i) = rest.find(r#"fill="rgb("#) {
            let r = &rest[i + r#"fill="rgb("#.len()..];
            out.push_str(&rest[..i]);
            rest = &r[r.find(')').unwrap() + 1..];
        }
        out.push_str(rest);
        out
    };
    assert_eq!(strip(&off), strip(&on), "geometry must not move at all");
    let mut changed = 0;
    for (a, b) in fo.iter().zip(&fn_) {
        if a != b {
            changed += 1;
            assert_eq!(*b, spec_lighten(*a), "changed fill {a:?} → {b:?} is not the blend");
        }
    }
    assert!(changed > 0, "the hat view must contain reflected (H1) hats");
}

#[test]
fn large_tile_outline_export_appends_one_group_for_aperiodic_cards() {
    // Off: byte-identical everywhere. On: a non-aperiodic card is a
    // no-op; hat/spectre outline every tile; the turtle card outlines
    // a strict subset-or-all of the emitted fills (turtle cells only —
    // never more paths than there are tiles), and the group is exactly
    // an insertion: removing it restores the off bytes.
    let open = r#"<g data-large-tile-outline="true""#;
    let strip_group = |s: &str| {
        let Some(i) = s.find(open) else { return s.to_string() };
        let tail = &s[i..];
        let end = tail.find("</g>").unwrap() + 4;
        format!("{}{}", &s[..i], &tail[end..])
    };

    // No family tag: inert even composed with a real --dual-overlay
    // (the dual's own fills/strokes carry no family and no chirality).
    let square: &[&str] = &["--tiling", "square", "--width", "400", "--height", "400"];
    assert_eq!(
        export_svg("sq_dual_off", square, &["--dual-overlay"]),
        export_svg(
            "sq_dual_on",
            square,
            &["--dual-overlay", "--large-tile-outline", "--highlight-reflected"]
        ),
        "untagged, unreflected dual: both flags must be a byte no-op"
    );

    for (id, want_all) in [("hat", true), ("spectre", true), ("turtle", false)] {
        let base = ["--tiling", id, "--width", "600", "--height", "600"];
        let off = export_svg(&format!("{id}_off"), &base, &[]);
        let on = export_svg(&format!("{id}_on"), &base, &["--large-tile-outline"]);
        assert_ne!(off, on, "{id}: the outline must appear");
        assert!(on.contains(open), "{id}: the marked group is missing");
        assert_eq!(strip_group(&on), off, "{id}: only the group may be inserted");
        let group = {
            let i = on.find(open).unwrap();
            let tail = &on[i..];
            tail[..tail.find("</g>").unwrap() + 4].to_string()
        };
        let outlined = group.matches("<path ").count();
        // Pass 1 fills are the only `fill="rgb(` paths (Pass 2/3 paths
        // carry no fill attr); the background rect is the one non-path
        // `fill="rgb(` element.
        let tiles = off.matches(r#"" fill="rgb("#).count() - 1;
        assert!(outlined > 0, "{id}: empty group");
        assert!(outlined <= tiles, "{id}: outlined {outlined} > tiles {tiles}");
        if want_all {
            assert_eq!(outlined, tiles, "{id}: monohedral card must outline every tile");
        }
        assert!(group.contains(r#"stroke="rgb(255,122,26)""#), "{id}: accent color");
    }
}

#[test]
fn tile_marks_export_inserts_one_group_for_isohedral_cards() {
    // Off: byte-identical everywhere. On: an untagged card is a byte
    // no-op (its tiles carry no copy identity); every IH card inserts
    // exactly one `<g data-tile-marks="true">` group — one glyph per
    // emitted tile, nv arrows per tile, every aspect class named and no
    // class outside the record — and stripping the group restores the
    // off bytes exactly.
    let open = r#"<g data-tile-marks="true""#;
    let strip_group = |s: &str| {
        let Some(i) = s.find(open) else { return s.to_string() };
        let tail = &s[i..];
        let end = tail.find("</g>").unwrap() + 4;
        format!("{}{}", &s[..i], &tail[end..])
    };

    // Untagged card: the flag is a byte-for-byte no-op (the hook emits
    // nothing, so even Some(&[]) renders as if absent).
    let square: &[&str] = &["--tiling", "square", "--width", "400", "--height", "400"];
    assert_eq!(
        export_svg("sq_tm_off", square, &[]),
        export_svg("sq_tm_on", square, &["--tile-marks"]),
        "square: no copy-identity model, no marks"
    );
    // Even composed with the full annotation stack it stays inert and
    // byte-identical.
    assert_eq!(
        export_svg("sq_tm_off2", square, &["--strapwork", "45", "--mirror"]),
        export_svg(
            "sq_tm_on2",
            square,
            &["--strapwork", "45", "--mirror", "--tile-marks"]
        ),
        "square: --tile-marks composes as a byte no-op"
    );

    // (card id, nv, na) — all 81 shipped IH records; na pins each
    // record's aspect count (the C4 design named 1/4/3/4/4 for
    // IH1/6/7/27/29; IH10 added the first np=0 record).
    for (id, nv, na) in [
        ("ih1-p1-hexagon", 6usize, 1usize),
        ("ih2-pg-hexagon", 6, 2),
        ("ih3-pg-hexagon", 6, 2),
        ("ih4-p2-hexagon", 6, 2),
        ("ih5-pgg-hexagon", 6, 4),
        ("ih6-pgg-hexagon", 6, 4),
        ("ih7-p3-hexagon", 6, 3),
        ("ih8-p2-hexagon", 6, 1),
        ("ih9-pgg-hexagon", 6, 2),
        ("ih10-p3-hexagon", 6, 1),
        ("ih11-p6-hexagon", 6, 1),
        ("ih12-cm-hexagon", 6, 1),
        ("ih13-pmg-hexagon", 6, 2),
        ("ih14-cm-hexagon", 6, 1),
        ("ih15-pmg-hexagon", 6, 2),
        ("ih16-p31m-hexagon", 6, 3),
        ("ih17-cmm-hexagon", 6, 1),
        ("ih18-p31m-hexagon", 6, 1),
        ("ih20-p6m-hexagon", 6, 1),
        ("ih21-p6-pentagon", 5, 6),
        ("ih22-cm-pentagon", 5, 2),
        ("ih23-p2-pentagon", 5, 2),
        ("ih24-pmg-pentagon", 5, 4),
        ("ih25-pgg-pentagon", 5, 4),
        ("ih26-cmm-pentagon", 5, 2),
        ("ih27-pgg-pentagon", 5, 4),
        ("ih28-p4-pentagon", 5, 4),
        ("ih29-p4g-pentagon", 5, 4),
        ("ih30-p31m-quadrilateral", 4, 6),
        ("ih31-p6-quadrilateral", 4, 6),
        ("ih32-p6m-quadrilateral", 4, 6),
        ("ih33-p3-quadrilateral", 4, 3),
        ("ih34-p6-quadrilateral", 4, 3),
        ("ih36-p31m-quadrilateral", 4, 3),
        ("ih37-p6m-quadrilateral", 4, 3),
        ("ih38-p31m-triangle", 3, 6),
        ("ih39-p6-triangle", 3, 6),
        ("ih40-p6m-triangle", 3, 6),
        ("ih41-p1-quadrilateral", 4, 1),
        ("ih42-pm-quadrilateral", 4, 2),
        ("ih43-pg-quadrilateral", 4, 2),
        ("ih44-pg-quadrilateral", 4, 2),
        ("ih45-cm-quadrilateral", 4, 2),
        ("ih46-p2-quadrilateral", 4, 2),
        ("ih47-p2-quadrilateral", 4, 2),
        ("ih49-pmg-quadrilateral", 4, 4),
        ("ih50-pmg-quadrilateral", 4, 4),
        ("ih51-pgg-quadrilateral", 4, 4),
        ("ih52-pgg-quadrilateral", 4, 4),
        ("ih53-pgg-quadrilateral", 4, 4),
        ("ih54-cmm-quadrilateral", 4, 4),
        ("ih55-p4-quadrilateral", 4, 4),
        ("ih56-p4g-quadrilateral", 4, 8),
        ("ih57-p2-quadrilateral", 4, 1),
        ("ih58-pmg-quadrilateral", 4, 2),
        ("ih59-pgg-quadrilateral", 4, 2),
        ("ih61-p4-quadrilateral", 4, 2),
        ("ih62-p4-quadrilateral", 4, 1),
        ("ih64-pm-quadrilateral", 4, 1),
        ("ih66-pmg-quadrilateral", 4, 2),
        ("ih67-cmm-quadrilateral", 4, 2),
        ("ih68-cm-quadrilateral", 4, 1),
        ("ih69-pmg-quadrilateral", 4, 2),
        ("ih71-p4g-quadrilateral", 4, 4),
        ("ih72-pmm-quadrilateral", 4, 1),
        ("ih73-p4g-quadrilateral", 4, 2),
        ("ih74-cmm-quadrilateral", 4, 1),
        ("ih76-p4m-quadrilateral", 4, 1),
        ("ih77-p6m-triangle", 3, 12),
        ("ih78-cmm-triangle", 3, 4),
        ("ih79-p4-triangle", 3, 4),
        ("ih81-p4g-triangle", 3, 8),
        ("ih82-p4m-triangle", 3, 4),
        ("ih83-cm-triangle", 3, 2),
        ("ih84-p2-triangle", 3, 2),
        ("ih85-pmg-triangle", 3, 4),
        ("ih86-pgg-triangle", 3, 4),
        ("ih88-p6-triangle", 3, 6),
        ("ih90-p6-triangle", 3, 2),
        ("ih91-cmm-triangle", 3, 2),
        ("ih93-p6m-triangle", 3, 2),
    ] {
        let base = ["--tiling", id, "--width", "600", "--height", "600"];
        let off = export_svg(&format!("{id}_tm_off"), &base, &[]);
        let on = export_svg(&format!("{id}_tm_on"), &base, &["--tile-marks"]);
        assert_ne!(off, on, "{id}: the marks must appear");
        assert_eq!(on.matches(open).count(), 1, "{id}: exactly one marks group");
        assert_eq!(strip_group(&on), off, "{id}: only the group may be inserted");
        let group = {
            let i = on.find(open).unwrap();
            let tail = &on[i..];
            tail[..tail.find("</g>").unwrap() + 4].to_string()
        };
        // Pass 1 fills are `" fill="rgb("` paths; the background rect
        // is the one non-path holder (same count law as Landing B).
        let tiles = off.matches(r#"" fill="rgb("#).count() - 1;
        assert!(tiles >= 8, "{id}: tiny export view ({tiles})");
        assert_eq!(
            group.matches(r#"data-mark="glyph""#).count(),
            tiles,
            "{id}: one glyph per emitted tile"
        );
        assert_eq!(
            group.matches(r#"data-mark="pair""#).count(),
            tiles * nv,
            "{id}: {nv} arrows per emitted tile"
        );
        // Aspect classes: every class of the record appears, and no
        // class outside it is ever named.
        for a in 0..na {
            assert!(
                group.contains(&format!(r#"data-aspect="{a}""#)),
                "{id}: aspect class {a} absent from the census"
            );
        }
        assert!(
            !group.contains(&format!(r#"data-aspect="{na}""#)),
            "{id}: aspect class {na} is outside the record"
        );
        // Both reversal classes occur on multi-aspect cards' arrows…
        // (glyph paths never carry the attribute, so only pairs count)
        let _ = group.matches(r#"data-reversed="true""#).count();
    }

    // Composes: with walls, mirror and supertile flags the group is
    // still exactly the insertion over the same composite off-render.
    let base = [
        "--tiling", "ih7-p3-hexagon", "--width", "500", "--height", "500",
        "--strapwork", "45", "--mirror", "--highlight-supertiles",
    ];
    let off = export_svg("ih7_tm_x_off", &base, &[]);
    let on = export_svg("ih7_tm_x_on", &base, &["--tile-marks"]);
    assert_eq!(strip_group(&on), off, "composite: only the group may be inserted");
    // Z-order in the export: the marks group sits after the wall pass
    // (wall stroke 0.012·min(w,h) of the world region — a width no
    // other group uses) and before the document tail.
    let idx = on.find(open).unwrap();
    let walls_idx = on
        .find(r#"stroke-linecap="round">"#)
        .expect("wall group opener");
    assert!(walls_idx < idx, "marks must paint over the walls");
}

#[test]
fn tile_marks_conflicts_are_named_parse_errors() {
    // Documented as mutually exclusive with --decoration and
    // --dual-overlay; both must be named parse errors, never silent.
    let err = parse_export(&args(&[
        "--tiling", "ih1-p1-hexagon", "--dual-overlay", "--tile-marks",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--tile-marks") && err.contains("--dual-overlay"),
        "--tile-marks × --dual-overlay must name both flags, got {err:?}"
    );
    let err = parse_export(&args(&[
        "--tiling", "ih1-p1-hexagon", "--strapwork", "45", "--decoration", "fill",
        "--tile-marks",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--tile-marks") && err.contains("--decoration"),
        "--tile-marks × --decoration must name both flags, got {err:?}"
    );
}

#[test]
fn prototile_insets_flag_parses_and_defaults_off() {
    let a = parse_export(&args(&["--tiling", "hat", "--prototile-insets"]))
        .expect("flag parses");
    assert!(a.prototile_insets, "the flag must set the export arg");
    let d = parse_export(&args(&["--tiling", "hat"])).expect("defaults");
    assert!(!d.prototile_insets, "the flag defaults off");
}

#[test]
fn prototile_insets_conflicts_are_named_parse_errors() {
    // Documented as mutually exclusive with --decoration and
    // --dual-overlay; both must be named parse errors, never silent.
    let err = parse_export(&args(&[
        "--tiling", "hat", "--dual-overlay", "--prototile-insets",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--prototile-insets") && err.contains("--dual-overlay"),
        "--prototile-insets × --dual-overlay must name both flags, got {err:?}"
    );
    let err = parse_export(&args(&[
        "--tiling", "hat", "--strapwork", "45", "--decoration", "fill",
        "--prototile-insets",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--prototile-insets") && err.contains("--decoration"),
        "--prototile-insets × --decoration must name both flags, got {err:?}"
    );
}

// ── --strapwork-bands (M245, islamic-scoped strapwork mode) ──

#[test]
fn strapwork_bands_flag_parses_and_defaults_off() {
    // The carrier is a plain islamic card: the built-in strapwork
    // cards (girih-w85, girih-star-cross) refuse the flag outright
    // (user ruling 2026-12-17), pinned below.
    let a = parse_export(&args(&[
        "--tiling", "hexagram", "--strapwork", "60", "--strapwork-bands",
    ]))
    .expect("flag parses");
    assert!(a.strapwork_bands, "the flag must set the export arg");
    let d = parse_export(&args(&["--tiling", "hexagram"])).expect("defaults");
    assert!(!d.strapwork_bands, "the flag defaults off");
}

#[test]
fn strapwork_bands_conflicts_are_named_parse_errors() {
    // (a) × --decoration: mutually exclusive — both select a decoration
    // render; --strapwork-bands fixes the bands style.
    let err = parse_export(&args(&[
        "--tiling", "hexagram", "--strapwork", "60",
        "--decoration", "fill", "--strapwork-bands",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--strapwork-bands") && err.contains("--decoration"),
        "--strapwork-bands × --decoration must name both flags, got {err:?}"
    );

    // (b) v4: --strapwork DEG is NOT required — the bands ride the base
    // polygon edges (δ-free), so the flag pair parses on its own (the
    // pre-v4 "requires --strapwork DEG" refusal is gone; both-flags
    // input still parses, bands winning on the edge walls).
    let a = parse_export(&args(&[
        "--tiling", "hexagram", "--strapwork-bands",
    ]))
    .expect("v4: bands without --strapwork parses (δ-free edge bands)");
    assert!(a.strapwork_bands && a.strapwork.is_none());
    let a = parse_export(&args(&[
        "--tiling", "hexagram", "--strapwork", "60", "--strapwork-bands",
    ]))
    .expect("v4: bands + --strapwork parses (δ drives only the construction layer)");
    assert!(a.strapwork_bands && a.strapwork == Some(60.0));

    // (c) islamic scope: a non-islamic substrate is a named refusal.
    let err = parse_export(&args(&[
        "--tiling", "square", "--strapwork", "60", "--strapwork-bands",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--strapwork-bands") && err.contains("not an islamic substrate"),
        "a non-islamic substrate must be a named refusal, got {err:?}"
    );

    // (d) composition refusals — the mode replaces the tiling render, so
    // every overlay flag that keys off it is a named refusal (mirroring
    // the --decoration exclusions), never a silent no-op.
    for flag in ["--dual-overlay", "--mirror", "--tile-marks", "--prototile-insets"] {
        let err = parse_export(&args(&[
            "--tiling", "hexagram", "--strapwork", "60",
            "--strapwork-bands", flag,
        ]))
        .unwrap_err();
        assert!(
            err.contains("--strapwork-bands") && err.contains(flag),
            "{flag} × --strapwork-bands must name both flags, got {err:?}"
        );
    }
}

/// The built-in strapwork cards (user ruling 2026-12-17): the CLI
/// refuses `--strapwork-bands` on them with a named error — the card
/// draws its own interlace as emitted ink tiles, so the bands render
/// would only clutter the built-in drawing. A control islamic card
/// (hexagram) still accepts.
#[test]
fn strapwork_bands_is_refused_on_builtin_strapwork_cards() {
    for tiling in ["girih-w85", "girih-star-cross"] {
        // Even with the δ the old carrier test used — the refusal is
        // card-scoped, not flag-combination-scoped.
        let err = parse_export(&args(&[
            "--tiling", tiling, "--strapwork", "60", "--strapwork-bands",
        ]))
        .unwrap_err();
        assert!(
            err.contains("--strapwork-bands is not available on tiling")
                && err.contains(tiling)
                && err.contains("built-in strapwork"),
            "tiling '{tiling}' must refuse --strapwork-bands by name, got {err:?}"
        );
        // The bare flag form refuses identically (no δ needed).
        let err = parse_export(&args(&["--tiling", tiling, "--strapwork-bands"])).unwrap_err();
        assert!(
            err.contains("--strapwork-bands is not available on tiling"),
            "tiling '{tiling}' bare-flag form must refuse, got {err:?}"
        );
    }
    // Control: a plain islamic card still accepts.
    let a = parse_export(&args(&["--tiling", "hexagram", "--strapwork-bands"]))
        .expect("a non-built-in islamic card accepts --strapwork-bands");
    assert!(a.strapwork_bands);
}

// ── θ-freedom export route (--two-point-theta / --two-point-delta /
//    --motif-offset): rendered byte gates. Classic agreement (A1),
//    two-run determinism (A2), the absent-pair defaulting ruling, and
//    the hankin-3-12-12 engine-encoding pin. The wrapper-level
//    cell-equality pins live in tess-tilings' theta_search tests;
//    these pins are the rendered bytes. ──

/// FNV-1a-64 of the `hankin-3-12-12` classic-point export (400×300;
/// the bare registered bake and the rebuilt-at-offset-0 render
/// coincide byte-for-byte — one partition, two engine encodings
/// ≤ 2 ulp apart, measured in the tess-tilings wrapper census).
const T312_CLASSIC_FNV: u64 = 0xce5be4ad0b5052d6; // 208070 B @ 400×300

#[test]
fn theta_freedom_classic_agreement_bytes() {
    // A1 (square arm): the rebuilt-at-classic render (θ_e = 45°,
    // δ = 0.5) is byte-identical to the bare export — the square
    // carrier's class-0 edge is exactly 1.0, so the fraction route
    // reproduces the registration's absolute split bit-for-bit.
    let base: &[&str] = &[
        "--tiling", "hankin-square-two-point", "--width", "400", "--height", "300",
    ];
    assert_eq!(
        export_svg("tp_sq_bare", base, &[]),
        export_svg(
            "tp_sq_classic",
            base,
            &["--two-point-theta", "45", "--two-point-delta", "0.5"]
        ),
        "square two-point: rebuilt-at-classic must equal the bare export byte-for-byte"
    );
    // A1 (4.8.8 motif arm): all-zero offsets are the classic
    // assignment — byte-identical to the bare export.
    let base: &[&str] = &[
        "--tiling", "hankin-4-8-8-motifs", "--width", "400", "--height", "300",
    ];
    assert_eq!(
        export_svg("m488_bare", base, &[]),
        export_svg("m488_zero", base, &["--motif-offset", "0,0"]),
        "4-8-8 motifs: rebuilt-at-classic must equal the bare export byte-for-byte"
    );
    // A1 (hex arm): the rebuilt-at-classic render is byte-identical to
    // the bare export — measured. At the CELL level the hex carrier's
    // class-0 edge is 1.0 only to 1 ulp (0.8660254037844386² ≠ 0.75
    // exactly) while the registration bakes the ABSOLUTE split
    // DELTA = 0.5, so the fraction route (0.5·edge0 — the v2 axis's
    // own delta_frac semantics) rebuilds vertices ≤ 2 ulp off the
    // registered bake (pinned numerically, max |Δ| < 1e-15, in
    // tess-tilings' theta_search wrapper test); at the RENDER level
    // that ≤ 1e-15 delta vanishes under the SVG's 4-decimal
    // coordinate stringification for this view, so the bytes
    // coincide. If this assert ever fires, either the registration's
    // absolute-δ encoding or the renderer's coordinate precision
    // changed — re-pin both arms.
    let base: &[&str] = &[
        "--tiling", "hankin-hex-two-point", "--width", "400", "--height", "300",
    ];
    assert_eq!(
        export_svg("tp_hex_bare", base, &[]),
        export_svg(
            "tp_hex_classic",
            base,
            &["--two-point-theta", "45", "--two-point-delta", "0.5"]
        ),
        "hex two-point: rebuilt-at-classic must equal the bare export byte-for-byte (the ≤ 1-ulp cell delta vanishes at 4-decimal rendering)"
    );
    // A1 (3-12-12 arm): rebuilt-at-offset-0 goes through the MOTIF-path
    // engine while the bare export renders the registered single-point
    // bake. MEASURED (the tess-tilings wrapper census): one partition,
    // two engine encodings ≤ 2 ulp apart (21 = 21 cells, 0 seed diffs,
    // 26 vertex coordinates off by ≤ 4.45e-16) — the rendered bytes
    // coincide at the classic assignment (the ulp delta vanishes at
    // 4-decimal rendering); non-zero offsets are where the route
    // renders partitions the registered bake cannot express. The
    // routing rule stands (the registered bake is never rewritten)
    // and the byte-level pin:
    let base: &[&str] = &[
        "--tiling", "hankin-3-12-12", "--width", "400", "--height", "300",
    ];
    let bare = export_svg("t312_bare", base, &[]);
    let rebuilt = export_svg("t312_zero", base, &["--motif-offset", "0,0,0"]);
    assert_eq!(
        bare, rebuilt,
        "3-12-12: rebuilt-at-classic must equal the bare export byte-for-byte (one partition, two engine encodings ≤ 2 ulp apart)"
    );
    assert_eq!(
        fnv1a64(bare.as_bytes()),
        T312_CLASSIC_FNV,
        "3-12-12 classic-point render (both engine routes coincide)"
    );
}

#[test]
fn theta_freedom_two_run_determinism_bytes() {
    // A2: every freedom flag at ≥ 2 values renders byte-identically
    // across two runs (the house determinism bar, no FNV shortcut —
    // full byte equality).
    let cases: &[(&[&str], &[&str])] = &[
        (
            &["--tiling", "hankin-square-two-point", "--width", "400", "--height", "300"],
            &["--two-point-theta", "30"],
        ),
        (
            &["--tiling", "hankin-square-two-point", "--width", "400", "--height", "300"],
            &["--two-point-theta", "60"],
        ),
        (
            &["--tiling", "hankin-square-two-point", "--width", "400", "--height", "300"],
            &["--two-point-delta", "0.0"],
        ),
        (
            &["--tiling", "hankin-square-two-point", "--width", "400", "--height", "300"],
            &["--two-point-delta", "0.25"],
        ),
        (
            &["--tiling", "hankin-hex-two-point", "--width", "400", "--height", "300"],
            &["--two-point-theta", "35", "--two-point-delta", "0.3"],
        ),
        (
            &["--tiling", "hankin-4-8-8-motifs", "--width", "400", "--height", "300"],
            &["--motif-offset", "5,-5"],
        ),
        (
            &["--tiling", "hankin-4-8-8-motifs", "--width", "400", "--height", "300"],
            &["--motif-offset", "10,-10"],
        ),
        (
            &["--tiling", "hankin-3-12-12", "--width", "400", "--height", "300"],
            &["--motif-offset", "10,-5,0"],
        ),
    ];
    for (i, (base, extra)) in cases.iter().enumerate() {
        let a = export_svg(&format!("tfr_a{i}"), base, extra);
        let b = export_svg(&format!("tfr_b{i}"), base, extra);
        assert_eq!(a, b, "case {i} ({extra:?}): two runs must be byte-identical");
    }
}

#[test]
fn theta_freedom_absent_pair_member_defaults_to_classic() {
    // The defaulting ruling: an absent member of the two-point pair
    // defaults to the registered classic (θ_e = 45°, δ = 0.5 — the
    // hankin square/hex registration constants, the --scale
    // defaulting rule). The defaulting must be byte-invisible:
    // each single-flag render equals the explicit-both render (and
    // on the square carrier the both-at-classic render equals the
    // bare export — pinned in theta_freedom_classic_agreement_bytes).
    let base: &[&str] = &[
        "--tiling", "hankin-square-two-point", "--width", "400", "--height", "300",
    ];
    let both = export_svg(
        "tfd_both",
        base,
        &["--two-point-theta", "45", "--two-point-delta", "0.5"],
    );
    assert_eq!(
        export_svg("tfd_theta_only", base, &["--two-point-theta", "45"]),
        both,
        "--two-point-delta absent must default to δ = 0.5"
    );
    assert_eq!(
        export_svg("tfd_delta_only", base, &["--two-point-delta", "0.5"]),
        both,
        "--two-point-theta absent must default to θ_e = 45°"
    );
    // The same defaulting on the hex carrier. MEASURED: the rebuilt
    // cells differ from the registered bake by ≤ 2 ulp per vertex
    // (the fraction route's 0.5·edge0 vs the baked ABSOLUTE δ = 0.5;
    // edge0 = 1.0 only to 1 ulp) but the renders coincide — so the
    // single-flag, explicit-both, AND bare renders are all
    // byte-identical here (the bare equality is also pinned in
    // theta_freedom_classic_agreement_bytes).
    let base: &[&str] = &[
        "--tiling", "hankin-hex-two-point", "--width", "400", "--height", "300",
    ];
    let both = export_svg(
        "tfdh_both",
        base,
        &["--two-point-theta", "45", "--two-point-delta", "0.5"],
    );
    assert_eq!(
        export_svg("tfdh_bare", base, &[]),
        both,
        "hex: the explicit-both classic render equals the bare export byte-for-byte"
    );
    assert_eq!(
        export_svg("tfdh_theta_only", base, &["--two-point-theta", "45"]),
        both,
        "hex: --two-point-delta absent must default to δ = 0.5"
    );
    assert_eq!(
        export_svg("tfdh_delta_only", base, &["--two-point-delta", "0.5"]),
        both,
        "hex: --two-point-theta absent must default to θ_e = 45°"
    );
}

#[test]
fn strapwork_bands_off_state_is_byte_identical_to_base() {
    // The flag's absence must leave every existing render byte-identical
    // to the pre-B3 base (the M205/M206/M208 off-state contract). Re-run
    // the six-battery exports (flag absent) and pin their FNV-1a 64
    // against the constants captured at base 2a50afe. The square canvas
    // (--width/--height 1200) keeps the world region 1:1 (world_w ==
    // world_h) so the re-render reproduces the pinned bytes.
    let cases: &[(&str, &[&str], u64, usize)] = &[
        (
            "01_square_plain",
            &["--tiling", "square", "--width", "1200", "--height", "1200"],
            7674428364832930590,
            83469,
        ),
        (
            "02_hexagon_walls",
            &[
                "--tiling", "hexagon", "--strapwork", "60",
                "--width", "1200", "--height", "1200",
            ],
            11567791402353055102,
            236765,
        ),
        (
            "sc_fill_2.0",
            &[
                "--tiling", "girih-star-cross", "--scale", "2.0",
                "--strapwork", "60", "--decoration", "fill",
                "--width", "1200", "--height", "1200",
            ],
            4049923777699982871,
            26247,
        ),
        (
            "pic3636_fill_1",
            &[
                "--tiling", "pic-3-6-3-6", "--strapwork", "60",
                "--decoration", "fill", "--width", "1200", "--height", "1200",
            ],
            12496429496090590067,
            607532,
        ),
        (
            "hexagram_fill_1",
            &[
                "--tiling", "hexagram", "--strapwork", "60",
                "--decoration", "fill", "--width", "1200", "--height", "1200",
            ],
            17911483284637531624,
            1845369,
        ),
        (
            // RE-DERIVED at the round-8 cover-fix tip, then AGAIN at the
            // round-9 clamp-budget tip: strict interlace shares break_at;
            // the round-9 budget raise (0.45 -> 0.48·cap) admits dense but
            // separable crossings on this scale-2 star-cross render
            // (1.46MB -> 1.53MB; the 22 interlace-family cells of the
            // 160-cell strict battery stay md5-identical). The five
            // fill/walls cases above remain byte-identical — the off-state
            // contract holds for every structurally invariant style; only
            // the break-carrying interlace case re-bases.
            "sc_interlace_2",
            &[
                "--tiling", "girih-star-cross", "--scale", "2.0",
                "--strapwork", "60", "--decoration", "interlace",
                "--width", "1200", "--height", "1200",
            ],
            16343352867540220392,
            1534736,
        ),
    ];
    for (tag, base, want_hash, want_len) in cases {
        let svg = export_svg(tag, base, &[]);
        assert_eq!(
            svg.len(),
            *want_len,
            "{tag}: off-state byte length {} != pinned {want_len}",
            svg.len()
        );
        let got = fnv1a64(svg.as_bytes());
        assert_eq!(
            got,
            *want_hash,
            "{tag}: off-state FNV-1a 64 {got} != pinned {want_hash} \
             (flag absence must be byte-identical to base)"
        );
    }
}

// ── bands v5 on-state renders (the band pipeline, not the face mosaic) ──

/// Count `data-deco="<tag>"` marker occurrences in an SVG (the
/// cross-renderer count authority: every layer element carries its
/// marker, so the plan's geometry is fully visible in the bytes).
fn deco_count(svg: &str, tag: &str) -> usize {
    svg.matches(&format!(r#"data-deco="{tag}""#)).count()
}

/// The honest verdict comment channel: the SVG export carries the
/// REGIME-ONLY `bands_annotation` — the v5 layering facts ("interlace
/// bands — S strands · W woven crossings · F flush joins · C caps" /
/// "flat bands — …", plus the " · N polar-fallback crossings" rider),
/// or `None` for a strict plan (no verdict rides a strict render).
/// The v4 SOURCE-TAGGED note (`edge_bands_annotation` — "edge bands
/// (base polygon edges) — …") is the stderr/canvas channel; both read
/// the same plan counts.
fn svg_annotation(svg: &str) -> Option<String> {
    let (_, rest) = svg.split_once("<!--")?;
    let (note, _) = rest.split_once("-->")?;
    Some(note.trim().to_string())
}

/// The band/patch fill tones of a decoration render, in path order —
/// the palette-arm census surface (bands v5).
fn fills(svg: &str) -> Vec<String> {
    svg.split("<path ")
        .filter(|c| {
            c.starts_with(r#"data-deco="band"#) || c.starts_with(r#"data-deco="patch"#)
        })
        .map(|chunk| {
            chunk
                .split(r#"fill="rgb("#)
                .nth(1)
                .expect("band/patch path carries a fill")
                .split(')')
                .next()
                .unwrap()
                .to_string()
        })
        .collect()
}

/// The paper-toned break quads of a decoration render — the
/// palette-invariance census surface.
fn paper_breaks(svg: &str) -> usize {
    svg.split("<path ")
        .filter(|c| c.starts_with(r#"data-deco="break"#))
        .filter(|c| c.contains(r#"fill="rgb(40,42,58)""#))
        .count()
}

#[test]
fn strapwork_bands_on_state_band_renders_and_honest_verdicts() {
    // bands v5: the on-state is a BAND render — thick ribbons along
    // the BASE POLYGON EDGES of the displayed tiling (the edge graph,
    // δ-free) — never a face mosaic. In every regime: zero
    // `data-deco="face"` paths (the base tiling stays visible
    // between the bands; the SVG export's paper shows through), and
    // the honest verdict rides as the SVG comment (regime-only
    // channel; the stderr note carries the source-tagged edge string
    // — the same layering facts). The v5 verdict counts the LAYERING
    // FACTS: strands · woven crossings · flush joins · caps.
    //
    // (The former case (1) here banded girih-w85's single-tile edge
    // ring (flat, one closed strand). Since the 2026-12-17 built-in
    // strapwork ruling the CLI refuses --strapwork-bands on w85 (the
    // card draws its own interlace as emitted ink tiles), so the
    // single-tile closed-ring scenario is no longer reachable on the
    // CLI surface; the flat regime stays covered by case (3) below.)

    // (2) zellij-vcvc-filler-patch, default view: the zellige patch
    // card's edge graph carries 16 genuine X pass-throughs over 3
    // strands — the v5 WEAVE CENSUS weaves → INTERLACE (one paper
    // break quad + one over-strand patch + two over-line segments per
    // crossing); the patch card's strands leave no open stub ends to
    // trim or cap (0 flush joins, 0 caps). The band/patch fills carry
    // a NAMED tone (the classic arms — ochre / lapis / bone), never
    // the paper charcoal (the bands law has no paper arm). (The
    // former carrier here was girih-star-cross — a built-in strapwork
    // card since the 2026-12-17 ruling.)
    let svg = export_svg(
        "vcvv_bands_interlace",
        &["--tiling", "zellij-vcvc-filler-patch", "--strapwork-bands"],
        &[],
    );
    assert_eq!(deco_count(&svg, "face"), 0, "bands paint no faces");
    let note = svg_annotation(&svg).expect("the verdict rides as the SVG comment");
    assert_eq!(
        note,
        "interlace bands — 7 strands · 19 woven crossings · 4 flush joins · 0 caps",
        "the patch card's edge graph weaves: {note:?} (bands v7: the \
         vertex-split turns the card's 3 self-contacts into woven \
         crossings — 16 pre-split + 3 synthesized — and 3 strands \
         into 7 sub-strands whose ends trim flush)"
    );
    assert_eq!(deco_count(&svg, "band"), 7, "one band fill per surviving strand");
    assert_eq!(deco_count(&svg, "break"), 19, "one paper break quad per crossing");
    assert_eq!(deco_count(&svg, "patch"), 19, "one over-strand patch per crossing");
    assert_eq!(deco_count(&svg, "over"), 38, "two over-line segments per crossing");
    for chunk in svg
        .split("<path ")
        .filter(|c| c.starts_with(r#"data-deco="band"#) || c.starts_with(r#"data-deco="patch"#))
    {
        let fill = chunk
            .split(r#"fill="rgb("#)
            .nth(1)
            .expect("band/patch path carries a fill")
            .split(')')
            .next()
            .unwrap();
        assert!(
            fill == "198,138,61" || fill == "42,82,132" || fill == "226,213,186",
            "a band/patch fill carries a non-named tone {fill:?}"
        );
    }

    // (3) girih-shesh-band, default view: the band card's tiles meet
    // at points with their edges continuing straight — the edge graph
    // pairs through the contact vertices, but the contacts are
    // TANGENTIAL (no transversal X pass-through): zero woven crossings
    // → FLAT. Round-7 canonical plan: the verdict/counts are the
    // canonical per-cell torus census (1 strand, 0 woven crossings,
    // 2 flush joins, 0 caps), region-invariant; the rendered geometry
    // stays the local clipped plan at the canonical W85 band width
    // anchor (0.525 vs the window-local 0.592, ratio 0.887), whose
    // trim fixpoint leaves 319 surviving band fills / 638 side lines.
    // Exit 0, the honest verdict, never a silent fallback.
    let path = std::env::temp_dir()
        .join(format!("tess_tui_bands_shesh_{}.svg", std::process::id()));
    let mut argv: Vec<String> = [
        "--tiling", "girih-shesh-band", "--strapwork-bands",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    argv.push("--out".to_string());
    argv.push(path.to_string_lossy().to_string());
    let r = super::export(&argv);
    assert!(r.is_ok(), "the bands path renders the band card: {r:?}");
    let svg = std::fs::read_to_string(&path).expect("the bands SVG is written");
    assert_eq!(deco_count(&svg, "face"), 0, "the render paints no faces");
    let note = svg_annotation(&svg).expect("the verdict rides as the SVG comment");
    assert_eq!(
        note,
        "flat bands — 1 strands · 0 woven crossings · 2 flush joins · 0 caps",
        "the band card's canonical per-cell torus census (round-7): \
         1 strand, 2 flush joins, 0 capped: {note:?}"
    );
    assert_eq!(deco_count(&svg, "band"), 319, "one band fill per surviving local clipped strand at the canonical band width");
    assert_eq!(deco_count(&svg, "side"), 638, "the surviving strands' two offset side lines each");
    assert_eq!(deco_count(&svg, "break"), 0, "zero woven crossings");
    let _ = std::fs::remove_file(&path);
    assert!(!path.exists(), "cleanup");

    // (4) δ-INDEPENDENCE (the v4 ruling): the bands ride the base
    // polygon edges, so `--strapwork DEG` cannot change them — the
    // flag alone, δ 60, and δ 45 all produce the IDENTICAL SVG (δ
    // drives only the construction-line layer; on the bands path it
    // is unused geometry). The pre-v4 surface keyed the bands off the
    // δ wall map; this byte-identity pin is the regression test for
    // the decoupling.
    let bare = export_svg(
        "bands_delta_free_a",
        &["--tiling", "zellij-vcvc-filler-patch", "--strapwork-bands"],
        &[],
    );
    let d60 = export_svg(
        "bands_delta_free_b",
        &["--tiling", "zellij-vcvc-filler-patch", "--strapwork", "60", "--strapwork-bands"],
        &[],
    );
    let d45 = export_svg(
        "bands_delta_free_c",
        &["--tiling", "zellij-vcvc-filler-patch", "--strapwork", "45", "--strapwork-bands"],
        &[],
    );
    assert_eq!(bare, d60, "δ 60 must not change the edge bands — one byte");
    assert_eq!(bare, d45, "δ 45 must not change the edge bands — one byte");
}

#[test]
fn strapwork_bands_gray_modes_obey_the_color_selector() {
    // The color-selector bugfix pin on the bands carrier: under
    // `gray`/`pattern-gray` every strap tone obeys the selector — the
    // band / over-patch / trim fills read by their Rec.709 luma (the
    // classic arms' grays: ochre 198,138,61 → 145,145,145; lapis
    // 42,82,132 → 77,77,77; bone 226,213,186 → 214,214,214), neutral
    // on every channel. The fixed render surfaces keep their tones (the
    // paper rect and the break cuts the paper background, the side/over
    // lines the border tone) — the same surfaces the tile grout keeps
    // under gray modes. A non-gray mode keeps the named tones (pinned
    // by the verdict test above) — the neutral entry is byte-identical
    // to the mode entry under it (the delegation contract, pinned in
    // tess-core's svg tests).
    for mode in ["gray", "pattern-gray"] {
        let svg = export_svg(
            &format!("bands_{}", mode.replace('-', "_")),
            &[
                "--tiling", "zellij-vcvc-filler-patch",
                "--strapwork-bands", "--mode", mode,
            ],
            &[],
        );
        let mut n = 0usize;
        for chunk in svg.split("<path ").filter(|c| {
            c.starts_with(r#"data-deco="band"#)
                || c.starts_with(r#"data-deco="patch"#)
                || c.starts_with(r#"data-deco="trimpatch"#)
        }) {
            let fill = chunk
                .split(r#"fill="rgb("#)
                .nth(1)
                .expect("strap path carries a fill")
                .split(')')
                .next()
                .unwrap();
            assert!(
                fill == "145,145,145" || fill == "77,77,77" || fill == "214,214,214",
                "--mode {mode}: strap fill {fill:?} is not a neutral luma tone"
            );
            n += 1;
        }
        assert!(n > 0, "--mode {mode}: the render must carry strap fills");
        // The fixed render surfaces: the 19 break quads stay the paper
        // tone, the paper rect rides.
        assert_eq!(
            paper_breaks(&svg), 19,
            "--mode {mode}: the break quads stay the paper tone"
        );
        assert!(
            svg.contains(r#"fill="rgb(40,42,58)""#),
            "--mode {mode}: the paper rect stays the paper"
        );
    }
}

// ── --palette (role→color taxonomy of the strapwork-bands render) ──

#[test]
fn palette_flag_parses_and_defaults_classic() {
    let a = parse_export(&args(&[
        "--tiling", "hexagram", "--strapwork", "60",
        "--strapwork-bands", "--palette", "invert",
    ]))
    .expect("--palette invert parses on its carrier");
    assert_eq!(a.palette, tess_core::svg::Palette::Invert);
    for mode in tess_core::svg::PALETTE_MODES {
        let a = parse_export(&args(&[
            "--tiling", "hexagram", "--strapwork", "60",
            "--strapwork-bands", "--palette", mode,
        ]))
        .unwrap_or_else(|e| panic!("--palette {mode} must parse on the carrier: {e}"));
        assert_eq!(a.palette.name(), *mode, "the parsed mode round-trips its name");
    }
    let d = parse_export(&args(&["--tiling", "hexagram"])).expect("defaults");
    assert_eq!(d.palette, tess_core::svg::Palette::Classic, "flag absent == classic");
}

#[test]
fn palette_unknown_mode_is_a_named_parse_error() {
    // One refusal text, pinned verbatim (house style: the value is
    // named and the valid set is parenthesized — the M247
    // carrier-refusal pattern).
    let err = parse_export(&args(&[
        "--tiling", "hexagram", "--strapwork", "60",
        "--strapwork-bands", "--palette", "bogus",
    ]))
    .unwrap_err();
    assert_eq!(
        err,
        "bad --palette 'bogus': unknown mode (expected classic | invert | mono-ochre)",
        "unknown --palette modes must refuse with this one text"
    );
    // Banked (night) and rejected (mono-lapis, bone-bg) exp-palette
    // rows stay refused by name — nothing was landed for them. (The
    // carrier is hexagram: the built-in strapwork cards refuse the
    // bands flag outright, user ruling 2026-12-17 — though the bad
    // --palette value fires during the arg scan, before any gate.)
    for banked in ["night", "mono-lapis", "bone-bg"] {
        let err = parse_export(&args(&[
            "--tiling", "hexagram", "--strapwork", "60",
            "--strapwork-bands", "--palette", banked,
        ]))
        .unwrap_err();
        assert!(
            err.starts_with(&format!("bad --palette '{banked}'"))
                && err.ends_with("(expected classic | invert | mono-ochre)"),
            "{banked} must be refused by name, got {err:?}"
        );
    }
    // The refusal is honest: the export fails and no SVG is written.
    let path = std::env::temp_dir()
        .join(format!("tess_tui_palette_refuse_{}.svg", std::process::id()));
    let mut argv: Vec<String> = [
        "--tiling", "hexagram", "--strapwork", "60",
        "--strapwork-bands", "--palette", "bogus",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    argv.push("--out".to_string());
    argv.push(path.to_string_lossy().to_string());
    assert!(super::export(&argv).is_err(), "an unknown mode must fail the export");
    assert!(!path.exists(), "no SVG may be written on the refusal path");
}

#[test]
fn palette_modes_require_the_strapwork_bands_carrier() {
    // A mode without its carrier is a named refusal, never a silent
    // no-op on a two-tone render — the flag cannot reach TwoTone at
    // all (containment by surface, pinned here and at the core level).
    // (The carrier is hexagram: the built-in strapwork cards refuse
    // the bands flag outright, user ruling 2026-12-17.)
    for mode in ["invert", "mono-ochre"] {
        let err = parse_export(&args(&[
            "--tiling", "hexagram", "--strapwork", "60", "--palette", mode,
        ]))
        .unwrap_err();
        assert!(
            err.contains(&format!("--palette {mode}"))
                && err.contains("--strapwork-bands")
                && err.contains("requires"),
            "--palette {mode} without --strapwork-bands must name both flags, got {err:?}"
        );
    }
    // classic is the shipped rule everywhere, so it needs no carrier.
    parse_export(&args(&["--tiling", "square", "--palette", "classic"]))
        .expect("--palette classic parses without the carrier");
}

#[test]
fn palette_mode_pins_and_two_tone_containment() {
    // Mode pins on the zellige VCVC filler patch band capture (bands
    // v5, default view — δ-free: the edge bands are byte-identical
    // with or without --strapwork): the patch card's edge map is ONE
    // crossing component, so every strand ranks class 0 — the uniform
    // ochre reading. classic paints it ochre, mono-ochre collapses
    // to the same ochre (byte-identical on a single-class map, the
    // documented collapse); invert repaints the live arm lapis (the
    // exact arm swap). (The former carrier here was girih-w85 — a
    // built-in strapwork card since the 2026-12-17 ruling, so the
    // CLI refuses the mode on it.)
    let base = ["--tiling", "zellij-vcvc-filler-patch", "--strapwork-bands"];
    let classic = export_svg("palette_bands_absent", &base, &[]);
    // RE-DERIVED at the round-8 cover-fix tip, then AGAIN at the round-9
    // Bad-junction wedge tip: the bands pipeline moved (cover law +
    // displaced re-registration + max-perp pairing + angular wedge joins)
    // — the card's patch/junction geometry changes while the element count
    // and coordinate widths hold (the wedge join drops one duplicate vertex
    // byte: 18232 -> 18231) and only the content hash moves. The shesh-band
    // census below (329 fills, tone split, zero paper breaks) and the
    // strict c1/c5 pins are unchanged.
    assert_eq!(classic.len(), 18231, "classic byte length (the v7 regime comment + layering facts; re-derived at the round-9 junction-wedge tip)");
    assert_eq!(
        fnv1a64(classic.as_bytes()),
        13957041462785766301,
        "classic band-capture pin (bands edge bands, re-derived at the round-9 junction-wedge tip)"
    );
    let classic_x = export_svg("palette_bands_classic", &base, &["--palette", "classic"]);
    assert_eq!(classic_x, classic, "--palette classic == flag absent, byte-for-byte");
    let invert = export_svg("palette_bands_invert", &base, &["--palette", "invert"]);
    assert_ne!(invert, classic, "invert repaints the live arm");
    let mono = export_svg("palette_bands_mono_ochre", &base, &["--palette", "mono-ochre"]);
    assert_eq!(
        mono, classic,
        "mono-ochre == classic on a single-class map (the documented collapse)"
    );

    // The arm census on the shesh band card (round-7 canonical plan):
    // the canonical torus census has ONE strand class (the single
    // per-cell orbit), and every local clipped strand maps to it —
    // classic paints all 319 band fills ochre (class 0); invert swaps
    // that arm EXACTLY PER FILL to lapis; mono-ochre collapses every
    // fill to ochre. No mode invents a tone or paints the paper arm
    // onto a band (the bands law has none), and the break quads stay
    // paper in every mode (zero on this card — the census is tone-exact
    // regardless).
    let sbase = ["--tiling", "girih-shesh-band", "--strapwork-bands"];
    let sc = export_svg("palette_bands_shesh_classic", &sbase, &[]);
    let si = export_svg("palette_bands_shesh_invert", &sbase, &["--palette", "invert"]);
    let sm = export_svg("palette_bands_shesh_mono", &sbase, &["--palette", "mono-ochre"]);
    let (c, i, m) = (fills(&sc), fills(&si), fills(&sm));
    assert_eq!(c.len(), 319, "319 edge-band fills (canonical-plan trimmed local geometry)");
    assert_eq!(i.len(), c.len(), "the swap preserves the fill count");
    assert_eq!(m.len(), c.len());
    let ochre = "198,138,61";
    let lapis = "42,82,132";
    let bone = "226,213,186";
    // The arm-swap law on the three named tones (const patterns keep
    // the output 'static): ochre ↔ lapis, bone fixed.
    let swap = |f: &str| -> &'static str {
        match f {
            "198,138,61" => "42,82,132",
            "42,82,132" => "198,138,61",
            _ => "226,213,186",
        }
    };
    assert_eq!(c.iter().filter(|f| *f == &ochre).count(), 319, "classic arm 0: all fills ochre (one canonical strand class)");
    assert_eq!(c.iter().filter(|f| *f == &lapis).count(), 0, "no lapis fill under classic");
    assert_eq!(c.iter().filter(|f| *f == &bone).count(), 0, "no bone fill under classic");
    for (cf, if_) in c.iter().zip(&i) {
        assert_eq!(if_, swap(cf), "invert swaps the two arms exactly per fill");
    }
    assert!(m.iter().all(|f| f == ochre), "mono-ochre = every fill ochre");
    // The break quads stay the paper tone under every mode (zero here:
    // this card's edge graph counts no crossings).
    assert_eq!(paper_breaks(&sc), 0);
    assert_eq!(paper_breaks(&si), 0, "the break tone is palette-invariant");
    assert_eq!(paper_breaks(&sm), 0);

    // Containment: the two-tone captures never see the taxonomy — the
    // modes are refused without the carrier (pinned above), and the
    // only palette value a TwoTone render accepts, classic, leaves the
    // M247 honeycomb (c1) and the M245 decoration-fill (c5) captures
    // byte-identical to their banked pins.
    let c1 = export_svg(
        "palette_c1_classic",
        &[
            "--tiling", "dodecagon-hexagram-honeycomb", "--medallion-weave",
            "--strapwork", "60", "--decoration", "outline",
        ],
        &["--palette", "classic"],
    );
    assert_eq!(c1.len(), 8002248, "c1 byte length");
    assert_eq!(
        fnv1a64(c1.as_bytes()),
        2331480880661924968,
        "--palette classic leaves the M247 honeycomb capture byte-identical"
    );
    let c5 = export_svg(
        "palette_c5_classic",
        &[
            "--tiling", "girih-star-cross", "--scale", "2.0",
            "--strapwork", "60", "--decoration", "fill",
            "--width", "1200", "--height", "1200",
        ],
        &["--palette", "classic"],
    );
    assert_eq!(c5.len(), 26247, "c5 byte length");
    assert_eq!(
        fnv1a64(c5.as_bytes()),
        4049923777699982871,
        "--palette classic leaves the M245 TwoTone fill capture byte-identical"
    );
}

/// The phase-1 off-state contract: with `--interstitial-weave`
/// ABSENT, the honeycomb card's `--medallion-weave --decoration
/// outline` exports must be byte-identical to the pre-phase-1 base
/// (constants captured with the base binary at 3dcd61d, default
/// 1200×800 canvas). Three δs pin the full wall-map → gate → render
/// path; flag absence must never perturb a byte.
#[test]
fn interstitial_off_state_is_byte_identical_to_base() {
    let cases: &[(&str, &[&str], u64, usize)] = &[
        (
            "hhw_weave_30",
            &[
                "--tiling", "dodecagon-hexagram-honeycomb",
                "--medallion-weave", "--strapwork", "30", "--decoration", "outline",
            ],
            7885631534529243108,
            8138536,
        ),
        (
            "hhw_weave_60",
            &[
                "--tiling", "dodecagon-hexagram-honeycomb",
                "--medallion-weave", "--strapwork", "60", "--decoration", "outline",
            ],
            2331480880661924968,
            8002248,
        ),
        (
            "hhw_weave_90",
            &[
                "--tiling", "dodecagon-hexagram-honeycomb",
                "--medallion-weave", "--strapwork", "90", "--decoration", "outline",
            ],
            15141067477968101874,
            6133388,
        ),
    ];
    for (tag, base, want_hash, want_len) in cases {
        let svg = export_svg(tag, base, &[]);
        assert_eq!(
            svg.len(),
            *want_len,
            "{tag}: off-state byte length {} != pinned {want_len}",
            svg.len()
        );
        let got = fnv1a64(svg.as_bytes());
        assert_eq!(
            got,
            *want_hash,
            "{tag}: off-state FNV-1a 64 {got} != pinned {want_hash} \
             (flag absence must be byte-identical to base)"
        );
    }
}

/// The off-state gate errors are byte-stable too: the two decoration
/// failures the base produces for this card at δ=45 (interlace: open
/// wall ends with the medallion-witness clause; fill: odd-degree
/// vertices) carry verbatim the base-captured messages — flag
/// absence must not perturb a single character of the engine's named
/// errors either. No SVG is written on the failure path.
#[test]
fn interstitial_off_state_error_strings_match_base() {
    let path =
        std::env::temp_dir().join(format!("tess_tui_hhw_offerr_{}.svg", std::process::id()));
    let mk = |style: &str| -> Vec<String> {
        let mut v: Vec<String> = [
            "--tiling", "dodecagon-hexagram-honeycomb", "--medallion-weave",
            "--strapwork", "45", "--decoration", style, "--out",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        v.push(path.to_string_lossy().to_string());
        v
    };
    let interlace_err = super::export(&mk("interlace")).unwrap_err();
    assert_eq!(
        interlace_err,
        "decoration 'interlace' precondition failed: 6690 open wall end(s) inside the \
         view (degree-1 exits or ray end-caps, e.g. at (-14.836, -7.969)) — strands do \
         not close into a weave at this angle; generic contact angles give open strands, \
         a classic angle (e.g. 45° on squares, 60° on hexagonal hosts) is required — the \
         witness lies on the medallion layer 'M172 {12/4} dodecagon ⊕ {6/2} hexagram' \
         (declared absorption LandingIdentity): the weave at this contact angle does not \
         absorb the record (law (L) requires theta_record = delta)"
    );
    assert!(!path.exists(), "no SVG must be written on the interlace failure path");

    let fill_err = super::export(&mk("fill")).unwrap_err();
    assert_eq!(
        fill_err,
        "decoration 'fill' precondition failed: the wall map has 16508 odd-degree \
         vertex/vertices inside the view (e.g. at (-14.895, -9.250)) — fill needs an \
         Eulerian map (2- and 4-valent vertices only, Kaplan §3.7.1); generic contact \
         angles open the strands, try a classic angle"
    );
    assert!(!path.exists(), "no SVG must be written on the fill failure path");
    let _ = std::fs::remove_file(&path);
}

// ---- islamic expansion, phase 2: the C2 construction render ----------

/// The phase-2 golden construction render pin (ASPECT-SCOPED —
/// exp-viewport F1: size-invariance below aspect; pins at other
/// aspects are distinct renders, not equivalents): honeycomb,
/// `--strapwork 60 --construction-lines --decoration outline` at
/// the default 1200×800 (3:2) canvas, default class set {0°,60°,120°}.
/// 29,935 bytes / FNV-1a-64 6414171356983943727 (160 `data-deco="side"`
/// paths = the 80 strands' side rails over the charcoal paper).
///
/// The map is δ-free (the USAGE-documented law): the same render at
/// four other `--strapwork` angles is byte-identical — DEG is the
/// family gate only, never a hidden no-op. And the class set does
/// real work: the explicit default spelling is byte-identical to the
/// implicit one, while two non-default sets produce distinct renders.
#[test]
fn construction_golden_render_pin_and_delta_free_law() {
    let base: &[&str] = &[
        "--tiling", "dodecagon-hexagram-honeycomb",
        "--construction-lines", "--decoration", "outline",
    ];
    let golden = export_svg("constr_golden_60", base, &["--strapwork", "60"]);
    assert_eq!(golden.len(), 29935, "golden construction byte length");
    assert_eq!(
        fnv1a64(golden.as_bytes()),
        6414171356983943727,
        "golden construction FNV-1a 64 @1200x800 (aspect-scoped pin)"
    );
    // δ-free: five contact angles, one render.
    for delta in ["30", "45", "90", "137.5"] {
        let svg = export_svg(
            &format!("constr_golden_{delta}"),
            base,
            &["--strapwork", delta],
        );
        assert_eq!(
            svg, golden,
            "--strapwork {delta} must render the construction map byte-identically (δ-free law)"
        );
    }
    // The class set does real work: explicit default == implicit
    // default; non-default sets differ.
    let explicit = export_svg(
        "constr_golden_explicit",
        base,
        &["--strapwork", "60", "--construction-classes", "0,60,120"],
    );
    assert_eq!(explicit, golden, "explicit default class set == implicit");
    let alt = export_svg(
        "constr_golden_15_105",
        base,
        &["--strapwork", "60", "--construction-classes", "15,105"],
    );
    assert_ne!(alt, golden, "a non-default class set must change the render");
    let seven = export_svg(
        "constr_golden_seven",
        base,
        &["--strapwork", "60", "--construction-classes", "0,15,30,60,75,120,150"],
    );
    assert_ne!(seven, alt, "a second non-default set is its own render");
}

/// The render-time refusal texts are verbatim: a non-carrier card is
/// the exact named refusal (the pinned carrier text from the phase-2
/// brief), and no SVG is written. The parse-side refusals are pinned
/// in `usage_construction_gates_match_doc` and the core unit tests.
#[test]
fn construction_carrier_refusal_is_verbatim() {
    let path =
        std::env::temp_dir().join(format!("tess_tui_constr_ref_{}.svg", std::process::id()));
    let mut argv: Vec<String> = [
        "--tiling", "square", "--strapwork", "60", "--construction-lines",
        "--decoration", "outline", "--out",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    argv.push(path.to_string_lossy().to_string());
    let err = super::export(&argv).unwrap_err();
    assert_eq!(
        err,
        "--construction-lines is not carried by tiling 'square' \
         (carriers: dodecagon-hexagram-honeycomb)",
        "the carrier refusal must be verbatim (brief-pinned text)"
    );
    assert!(!path.exists(), "no SVG on the carrier refusal path");
    let _ = std::fs::remove_file(&path);
}

/// The all-empty class-set refusal is verbatim: a set whose every
/// class is off the carrier's arrangement (classes 2/6/10 — 30°/90°/150°,
/// no canonical line on the honeycomb chord layer) refuses at the
/// render-time gate with the named error — never a blank SVG with
/// exit 0. The mixed set stays byte-identical to the render of the
/// on-arrangement subset (off-arrangement classes are harmless
/// filters, never a refusal).
#[test]
fn construction_all_off_arrangement_set_is_a_named_refusal() {
    let base: &[&str] = &[
        "--tiling", "dodecagon-hexagram-honeycomb",
        "--strapwork", "60", "--construction-lines",
        "--decoration", "outline", "--width", "1200", "--height", "800",
    ];
    // Representative triple: the full off-arrangement set.
    let path =
        std::env::temp_dir().join(format!("tess_tui_constr_empty_{}.svg", std::process::id()));
    let mut argv: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    argv.extend(["--construction-classes".to_string(), "30,90,150".to_string()]);
    argv.push("--out".to_string());
    argv.push(path.to_string_lossy().to_string());
    let err = super::export(&argv).unwrap_err();
    assert_eq!(
        err,
        "--construction-lines resolves to zero canonical lines on tiling 'dodecagon-hexagram-honeycomb': the class set is entirely off the carrier's arrangement (empty classes: 30°, 90° and 150°; the carrier's effective alphabet is 0°, 15°, 45°, 60°, 75°, 105°, 120°, 135° and 165°; add a class the carrier actually draws)",
        "the all-empty refusal must be verbatim"
    );
    assert!(!path.exists(), "no SVG on the all-empty refusal path");
    let _ = std::fs::remove_file(&path);
    // Representative single: one off-arrangement class.
    let path =
        std::env::temp_dir().join(format!("tess_tui_constr_empty_single_{}.svg", std::process::id()));
    let mut argv: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    argv.extend(["--construction-classes".to_string(), "30".to_string()]);
    argv.push("--out".to_string());
    argv.push(path.to_string_lossy().to_string());
    let err = super::export(&argv).unwrap_err();
    assert_eq!(
        err,
        "--construction-lines resolves to zero canonical lines on tiling 'dodecagon-hexagram-honeycomb': the class set is entirely off the carrier's arrangement (empty classes: 30°; the carrier's effective alphabet is 0°, 15°, 45°, 60°, 75°, 105°, 120°, 135° and 165°; add a class the carrier actually draws)",
        "the single-empty refusal must be verbatim"
    );
    assert!(!path.exists(), "no SVG on the single-empty refusal path");
    let _ = std::fs::remove_file(&path);
}

/// A mixed set keeps rendering byte-identically to the render of
/// its on-arrangement subset: {0,30,60,90} (an off-arrangement
/// class 30° mixed with the 0°/60° axis grid) is byte-identical to
/// {0,60} — off-arrangement classes are harmless filters, never a
/// refusal (the census's off-arrangement rows).
#[test]
fn construction_mixed_set_renders_byte_identical_to_on_arrangement_subset() {
    let base: &[&str] = &[
        "--tiling", "dodecagon-hexagram-honeycomb",
        "--strapwork", "60", "--construction-lines",
        "--decoration", "outline", "--width", "1200", "--height", "800",
    ];
    let svg_mixed = export_svg(
        "constr_mixed_set",
        base,
        &["--construction-classes", "0,30,60,90"],
    );
    let svg_subset = export_svg(
        "constr_mixed_subset",
        base,
        &["--construction-classes", "0,60"],
    );
    assert_eq!(
        svg_mixed, svg_subset,
        "a mixed set must render exactly as its on-arrangement subset does"
    );
    assert_eq!(svg_mixed.len(), 37167, "mixed-set pin byte length");
    assert_eq!(
        fnv1a64(svg_mixed.as_bytes()),
        3536220685507067519,
        "mixed-set pin FNV-1a 64"
    );
}

#[test]
fn aperiodic_toggles_compose_with_mirror_and_supertiles() {
    // --large-tile-outline keys on the family tag, so it is a byte
    // no-op even under --mirror on an untagged card, and --highlight-
    // supertiles bytes are untouched by either new pass.
    let chair: &[&str] = &["--tiling", "chair", "--width", "400", "--height", "400"];
    let off = export_svg("ch_off", chair, &["--highlight-supertiles", "--mirror"]);
    let on = export_svg(
        "ch_on",
        chair,
        &["--highlight-supertiles", "--mirror", "--large-tile-outline"],
    );
    assert_eq!(off, on, "untagged chair: the outline flag is a byte no-op even mirrored");

    // Landing A law, pinned through the export: --mirror FLIPS
    // `reflected` on every tile, so the mirrored chair is ALL reflected
    // and --highlight-reflected lightens every tile fill (background
    // rect included in positions but never painted through the ramp, so
    // exactly the tile fills move).
    let cm_off = export_svg("chm_off", chair, &["--mirror"]);
    let cm_on = export_svg("chm_on", chair, &["--mirror", "--highlight-reflected"]);
    let (fo, fn_) = (svg_fills(&cm_off), svg_fills(&cm_on));
    assert_eq!(fo.len(), fn_.len(), "only fill VALUES may change");
    let mut changed = 0;
    for (a, b) in fo.iter().zip(&fn_) {
        if a != b {
            changed += 1;
            assert_eq!(*b, spec_lighten(*a), "changed fill {a:?} → {b:?} is not the blend");
        }
    }
    assert!(changed >= 2, "mirrored chair: every tile is reflected and lightened");

    // Hat + mirror: the plain and mirrored highlighted exports differ
    // (a different set of hats is reflected) while each stays a pure
    // fill-level change of its unhighlighted twin.
    let hat: &[&str] = &["--tiling", "hat", "--width", "500", "--height", "500"];
    let pm = export_svg("hat_mh_off", hat, &["--mirror"]);
    let pm_on = export_svg("hat_mh_on", hat, &["--mirror", "--highlight-reflected"]);
    assert_ne!(pm, pm_on, "the mirrored hat view must highlight the mirrored hats");
}

#[test]
fn symmetry_overlay_flag_parses_and_excludes_decoration() {
    let a =
        parse_export(&args(&["--tiling", "square", "--symmetry-overlay"])).expect("flag parses");
    assert!(a.symmetry_overlay, "the flag must set the export arg");
    let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
    assert!(!d.symmetry_overlay, "the flag defaults off");
    // Mutually exclusive with --decoration: a named parse error, not a
    // silent no-op.
    let e = parse_export(&args(&[
        "--tiling",
        "square",
        "--strapwork",
        "45",
        "--decoration",
        "fill",
        "--symmetry-overlay",
    ]))
    .unwrap_err();
    assert!(e.contains("--symmetry-overlay"), "{e}");
    assert!(e.contains("--decoration"), "the error must name the collision: {e}");
}

#[test]
fn symmetry_overlay_export_noop_and_on() {
    // End-to-end through the export path: the flag is a byte-for-byte
    // no-op on aperiodic tilings (no period lattice → no overlay); on a
    // periodic tiling it appends the overlay group — cell-only for p1,
    // with rotation centers and mirrors for p6m.
    let tmp = |tag: &str| {
        std::env::temp_dir().join(format!("tess_tui_sym_{tag}_{}.svg", std::process::id()))
    };
    let export_to = |base: &[&str], overlay: bool, tag: &str| {
        let mut v: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        if overlay {
            v.push("--symmetry-overlay".to_string());
        }
        v.extend(["--out".to_string(), tmp(tag).to_string_lossy().to_string()]);
        super::export(&v).unwrap();
        std::fs::read_to_string(tmp(tag)).expect("SVG readable")
    };
    let tail = "</g></svg>";

    // p1 (stepped-hexominoes): periodic, but the group carries no
    // rotation/mirror/glide operations → the overlay is the unit cell
    // alone. on == off with the overlay block stripped.
    let p1: &[&str] = &["--tiling", "stepped-hexominoes", "--width", "480", "--height", "480"];
    let off = export_to(p1, false, "p1_off");
    let on = export_to(p1, true, "p1_on");
    assert!(
        on.contains(r#"<g data-symmetry-overlay="true""#),
        "p1 on-state must carry the overlay group: {on}"
    );
    assert_eq!(on.matches(r#"data-sym="cell""#).count(), 1, "p1 overlay is cell-only: {on}");
    for sym in ["rot-2", "rot-3", "rot-4", "rot-6", "mirror", "glide"] {
        assert!(
            !on.contains(&format!(r#"data-sym="{sym}""#)),
            "p1 must have no {sym} sites: {on}"
        );
    }
    let idx = on.find(r#"<g data-symmetry-overlay="true""#).unwrap();
    assert_eq!(&on[..idx], &off[..off.len() - tail.len()], "p1: on minus overlay == off");

    // p6m (hexagon): periodic, carries 6-fold centers and mirror lines.
    let hex: &[&str] = &["--tiling", "hexagon", "--width", "480", "--height", "480"];
    let on_h = export_to(hex, true, "hex_on");
    assert!(on_h.contains(r#"data-sym="cell""#), "hex on-state must carry a cell: {on_h}");
    assert!(
        on_h.matches(r#"data-sym="rot-6""#).count() >= 1,
        "hex on-state must carry 6-fold centers: {on_h}"
    );
    assert!(
        on_h.matches(r#"data-sym="mirror""#).count() >= 1,
        "hex on-state must carry mirror lines: {on_h}"
    );
    assert!(!on_h.contains(r#"data-sym="glide""#), "p6m has no glides: {on_h}");

    // aperiodic (penrose-p1): no period lattice → the flag is a
    // byte-for-byte no-op (no overlay at all).
    let pen: &[&str] = &["--tiling", "penrose-p1", "--width", "480", "--height", "480"];
    let pen_off = export_to(pen, false, "pen_off");
    let pen_on = export_to(pen, true, "pen_on");
    assert_eq!(
        pen_on, pen_off,
        "aperiodic tiling: the overlay flag must be a byte-for-byte no-op"
    );
    assert!(!pen_on.contains("data-symmetry-overlay"), "aperiodic export must carry no overlay group");

    for tag in ["p1_off", "p1_on", "hex_on", "pen_off", "pen_on"] {
        let _ = std::fs::remove_file(tmp(tag));
    }
}

// ──────────────────────────────────────────────────────────────────
// Vertex-figure-class orbit dots (C1): --vertex-orbits parse policy +
// end-to-end evidence on a 2-uniform card.
// ──────────────────────────────────────────────────────────────────

#[test]
fn vertex_orbits_flag_parses_and_excludes_decoration_and_dual() {
    let a =
        parse_export(&args(&["--tiling", "square", "--vertex-orbits"])).expect("flag parses");
    assert!(a.vertex_orbits, "the flag must set the export arg");
    let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
    assert!(!d.vertex_orbits, "the flag defaults off");
    // Mutually exclusive with --decoration: a named parse error, not a
    // silent no-op.
    let e = parse_export(&args(&[
        "--tiling",
        "square",
        "--strapwork",
        "45",
        "--decoration",
        "fill",
        "--vertex-orbits",
    ]))
    .unwrap_err();
    assert!(e.contains("--vertex-orbits"), "{e}");
    assert!(e.contains("--decoration"), "the error must name the collision: {e}");
    // Mutually exclusive with --dual-overlay: the dual frame's vertices
    // are the primal's face centers, so the primal's orbit dots would
    // not track the dual's geometry.
    let e = parse_export(&args(&[
        "--tiling", "kuniform-p6m", "--dual-overlay", "--vertex-orbits",
    ]))
    .unwrap_err();
    assert!(e.contains("--vertex-orbits"), "{e}");
    assert!(e.contains("--dual-overlay"), "the error must name the collision: {e}");
    // It composes with --mirror / --highlight-supertiles / --symmetry-overlay.
    for compose in [
        "--mirror",
        "--highlight-supertiles",
        "--symmetry-overlay",
    ] {
        parse_export(&args(&["--tiling", "kuniform-p6m", compose, "--vertex-orbits"]))
            .unwrap_or_else(|e| panic!("--vertex-orbits must compose with {compose}: {e}"));
    }
}

#[test]
fn vertex_orbits_export_noop_and_on() {
    // End-to-end through the export path: the flag is a byte-for-byte
    // no-op when the complete vertices do not split into a vertex orbit
    // (the square grid's four corners form ONE class 4.4.4.4 — the
    // flag's documented "two classes" claim does not fire, but the
    // flag still emits the dots; the no-op guarantee is the OFF state,
    // which is byte-identical to the plain C5 export — pinned by
    // usage_export_flag_set_matches_code + the tess-core off pin).
    // On a 2-uniform card the on-state appends the orbit group —
    // exactly one, with two inner figure groups carrying two distinct
    // accent fills and a dot per complete vertex.
    let tmp = |tag: &str| {
        std::env::temp_dir().join(format!("tess_tui_vo_{tag}_{}.svg", std::process::id()))
    };
    let export_to = |base: &[&str], orbits: bool, tag: &str| {
        let mut v: Vec<String> = base.iter().map(|s| s.to_string()).collect();
        if orbits {
            v.push("--vertex-orbits".to_string());
        }
        v.extend(["--out".to_string(), tmp(tag).to_string_lossy().to_string()]);
        super::export(&v).unwrap();
        std::fs::read_to_string(tmp(tag)).expect("SVG readable")
    };
    let tail = "</g></svg>";

    // 2-uniform card (kuniform-p6m, vertex_config "(3⁶; 3².6²)"): the
    // on-state must carry exactly one orbit group, with two inner
    // figure groups and a non-empty circle count.
    let card: &[&str] = &["--tiling", "kuniform-p6m", "--width", "480", "--height", "480"];
    let off = export_to(card, false, "p6m_off");
    let on = export_to(card, true, "p6m_on");
    assert!(
        !off.contains(r#"<g data-vertex-orbits="true""#),
        "off-state must carry no orbit group"
    );
    assert!(
        on.contains(r#"<g data-vertex-orbits="true""#),
        "on-state must carry the orbit group: {on}"
    );
    assert_eq!(
        on.matches(r#"<g data-vertex-orbits="true""#).count(), 1,
        "exactly one orbit group: {on}"
    );
    assert_eq!(
        on.matches(r#"<g data-orbit-figure="true""#).count(), 0,
        "figure groups carry the figure, not the marker: {on}"
    );
    let figs = on.matches(r#"<g data-orbit-figure=""#).count();
    assert_eq!(figs, 2, "exactly two inner figure groups: {on}");
    assert!(
        on.matches("<circle ").count() >= 2,
        "two non-empty orbit classes → at least two dots: {on}"
    );
    // The two accent fills appear (one per figure group).
    let (ar, ag, ab) = tess_core::paint::rgb(tess_core::svg::ORBIT_A);
    let (br, bg, bb) = tess_core::paint::rgb(tess_core::svg::ORBIT_B);
    assert!(
        on.contains(&format!("fill=\"rgb({},{},{})\"", ar, ag, ab)),
        "ORBIT_A fill must appear: {on}"
    );
    assert!(
        on.contains(&format!("fill=\"rgb({},{},{})\"", br, bg, bb)),
        "ORBIT_B fill must appear: {on}"
    );
    // on == off with the orbit group stripped (the rest of the document
    // is untouched).
    let idx = on.find(r#"<g data-vertex-orbits="true""#).unwrap();
    assert!(
        on.ends_with(tail),
        "on-state must end with the closing tags: {on}"
    );
    assert_eq!(
        &on[..idx],
        &off[..off.len() - tail.len()],
        "on minus the orbit group == off"
    );

    // Aperiodic (penrose-p1): the flag is a geometry-only operation —
    // it derives the dots purely from the emitted tiles, so the on-state
    // carries the orbit group even without a period lattice (unlike
    // --symmetry-overlay, which is a no-op on aperiodic tilings).
    let pen: &[&str] = &["--tiling", "penrose-p1", "--width", "480", "--height", "480"];
    let pen_off = export_to(pen, false, "pen_off");
    let pen_on = export_to(pen, true, "pen_on");
    assert!(!pen_off.contains(r#"<g data-vertex-orbits="true""#));
    // The flag still works on aperiodic tilings — it is a pure geometry
    // derivation, not a symmetry one. The aperiodic tiling is
    // 1-uniform so the dot count equals the single-class count.
    assert!(
        pen_on.contains(r#"<g data-vertex-orbits="true""#),
        "aperiodic on-state must still carry the orbit group: {pen_on}"
    );

    for tag in ["p6m_off", "p6m_on", "pen_off", "pen_on"] {
        let _ = std::fs::remove_file(tmp(tag));
    }
}

#[test]
fn decoration_errors_are_honest_and_pre_generation() {
    let e = parse_export(&args(&["--tiling", "square", "--decoration", "weave"])).unwrap_err();
    assert!(e.contains("bad --decoration"), "{e}");
    assert!(e.contains("fill | outline | interlace | outline-interlace"), "{e}");
    let e = parse_export(&args(&["--tiling", "square", "--decoration", "fill"])).unwrap_err();
    assert!(e.contains("--decoration requires --strapwork"), "{e}");
    let e = parse_export(&args(&[
        "--tiling",
        "square",
        "--strapwork",
        "45",
        "--decoration",
        "fill",
        "--band-w",
        "0",
    ]))
    .unwrap_err();
    assert!(e.contains("--band-w"), "{e}");
    let e = parse_export(&args(&[
        "--tiling",
        "square",
        "--strapwork",
        "45",
        "--decoration",
        "fill",
        "--band-w",
        "nan",
    ]))
    .unwrap_err();
    assert!(e.contains("--band-w"), "{e}");
    // All of these fire inside parse_export — before any registry or
    // filesystem access (unknown tiling `square` never reached).
}
// ──────────────────────────────────────────────────────────────────
// Mirror (C6): --mirror parse policy + end-to-end reflection evidence.
// ──────────────────────────────────────────────────────────────────

fn mirror_tmp(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("tess_tui_mirror_{tag}_{}.svg", std::process::id()))
}

/// Every `<path .../>` tag: (parsed `d` points, is_filled). A tag is
/// filled iff it carries a `fill="rgb(` attribute; the outline pass's
/// bare `<path d="..."/>` carries none.
fn svg_paths(svg: &str) -> Vec<(Vec<(f64, f64)>, bool)> {
    svg.match_indices("<path ")
        .filter_map(|(i, _)| {
            let rest = &svg[i..];
            let end = rest.find('>')?;
            let tag = &rest[..end];
            let d_start = tag.find("d=\"")? + 3;
            let d_end = tag[d_start..].find('"')?;
            let d = &tag[d_start..d_start + d_end];
            let mut pts = Vec::new();
            for seg in d.split(|c| c == 'M' || c == 'L') {
                let seg = seg.trim();
                if seg.is_empty() {
                    continue;
                }
                let mut toks = seg.split_whitespace();
                let x: f64 = toks.next()?.parse().ok()?;
                let y: f64 = toks.next()?.parse().ok()?;
                pts.push((x, y));
            }
            Some((pts, tag.contains("fill=\"rgb(")))
        })
        .collect()
}

/// Every `<line .../>` tag: (x1, y1, x2, y2).
fn svg_lines(svg: &str) -> Vec<(f64, f64, f64, f64)> {
    svg.match_indices("<line ")
        .filter_map(|(i, _)| {
            let rest = &svg[i..];
            let end = rest.find('>')?;
            let tag = &rest[..end];
            let get = |key: &str| -> Option<f64> {
                let needle = format!("{key}=\"");
                let j = tag.find(&needle)?;
                let after = &tag[j + needle.len()..];
                let e = after.find('"')?;
                after[..e].parse().ok()
            };
            Some((get("x1")?, get("y1")?, get("x2")?, get("y2")?))
        })
        .collect()
}

/// The frame center x of an exported SVG: the preamble `<rect>` carries
/// the world-space region (`x="min.x" y="min.y" width="w" height="h"`).
fn frame_cx(svg: &str) -> f64 {
    let i = svg.find("<rect ").expect("SVG has no <rect>");
    let rest = &svg[i..];
    let end = rest.find("/>").expect("rect not closed");
    let tag = &rest[..end];
    let get = |key: &str| -> f64 {
        let needle = format!("{key}=\"");
        let j = tag.find(&needle).unwrap_or_else(|| panic!("rect missing {key}: {tag}"));
        let after = &tag[j + needle.len()..];
        let e = after.find('"').expect("rect attribute truncated");
        after[..e].parse().unwrap()
    };
    get("x") + get("width") / 2.0
}

/// Assert the on-state is exactly the off-state reflected about the
/// vertical axis through the frame center: identical preamble, identical
/// path/line census and order, every x mirrored (`x → 2·cx − x`), every
/// y unchanged.
fn assert_mirrored(off: &str, on: &str, what: &str) {
    assert_ne!(on, off, "{what}: the mirror must change at least one coordinate");
    let cut = off.find("<path ").expect("no paths");
    assert_eq!(&off[..cut], &on[..cut], "{what}: the preamble must be byte-identical");
    let cx = frame_cx(off);
    let off_paths = svg_paths(off);
    let on_paths = svg_paths(on);
    assert_eq!(on_paths.len(), off_paths.len(), "{what}: path census must match");
    for (i, ((op, of), (np, nf))) in off_paths.iter().zip(on_paths.iter()).enumerate() {
        assert_eq!(of, nf, "{what}: path {i}: filled/outline role must match");
        assert_eq!(op.len(), np.len(), "{what}: path {i}: vertex count must match");
        for ((ox, oy), (nx, ny)) in op.iter().zip(np.iter()) {
            assert!(
                (nx - (2.0 * cx - ox)).abs() < 1e-3,
                "{what}: path {i}: x {ox} mirrored to {nx}, expected {}",
                2.0 * cx - ox
            );
            assert!((ny - oy).abs() < 1e-3, "{what}: path {i}: y must be unchanged ({oy} -> {ny})");
        }
    }
    let off_lines = svg_lines(off);
    let on_lines = svg_lines(on);
    assert_eq!(on_lines.len(), off_lines.len(), "{what}: wall line census must match");
    for ((ax, ay, bx, by), (kx, ky, dx, dy)) in off_lines.iter().zip(on_lines.iter()) {
        assert!((kx - (2.0 * cx - ax)).abs() < 1e-3, "{what}: wall a.x must mirror");
        assert!((ky - ay).abs() < 1e-3, "{what}: wall a.y must be unchanged");
        assert!((dx - (2.0 * cx - bx)).abs() < 1e-3, "{what}: wall b.x must mirror");
        assert!((dy - by).abs() < 1e-3, "{what}: wall b.y must be unchanged");
    }
}

#[test]
fn mirror_flag_parses_and_excludes_decoration() {
    let a = parse_export(&args(&["--tiling", "square", "--mirror"])).expect("flag parses");
    assert!(a.mirror, "the flag must set the export arg");
    let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
    assert!(!d.mirror, "the flag defaults off");
    // Mutually exclusive with --decoration: a named parse error, not a
    // silent no-op.
    let e = parse_export(&args(&[
        "--tiling",
        "square",
        "--strapwork",
        "45",
        "--decoration",
        "fill",
        "--mirror",
    ]))
    .unwrap_err();
    assert!(e.contains("--mirror"), "{e}");
    assert!(e.contains("--decoration"), "the error must name the collision: {e}");
}

#[test]
fn mirror_export_reflects_chiral_tiling_end_to_end() {
    // The chiral archimedean tiling (p6): the flag-on export is the
    // flag-off export reflected about the frame center — the enantiomorph.
    let off_path = mirror_tmp("chiral_off");
    let on_path = mirror_tmp("chiral_on");
    let base = ["--tiling", "snub-trihexagonal"];
    let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    off.extend(["--out".to_string(), off_path.to_string_lossy().to_string()]);
    super::export(&off).expect("off export");
    let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    on.extend(["--mirror".to_string(), "--out".to_string(), on_path.to_string_lossy().to_string()]);
    super::export(&on).expect("on export");
    let off_svg = std::fs::read_to_string(&off_path).expect("SVG readable");
    let on_svg = std::fs::read_to_string(&on_path).expect("SVG readable");
    assert_mirrored(&off_svg, &on_svg, "snub-trihexagonal");
    let _ = std::fs::remove_file(&off_path);
    let _ = std::fs::remove_file(&on_path);
}

#[test]
fn mirror_export_reflects_walls_end_to_end() {
    // Walls ride the same render pass: --strapwork walls must be
    // reflected too (endpoints only, construction untouched).
    let off_path = mirror_tmp("walls_off");
    let on_path = mirror_tmp("walls_on");
    let base = ["--tiling", "square", "--strapwork", "45"];
    let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    off.extend(["--out".to_string(), off_path.to_string_lossy().to_string()]);
    super::export(&off).expect("off export");
    let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    on.extend(["--mirror".to_string(), "--out".to_string(), on_path.to_string_lossy().to_string()]);
    super::export(&on).expect("on export");
    let off_svg = std::fs::read_to_string(&off_path).expect("SVG readable");
    let on_svg = std::fs::read_to_string(&on_path).expect("SVG readable");
    assert!(svg_lines(&off_svg).len() > 0, "strapwork walls must be present");
    assert_mirrored(&off_svg, &on_svg, "square + strapwork 45");
    let _ = std::fs::remove_file(&off_path);
    let _ = std::fs::remove_file(&on_path);
}

#[test]
fn mirror_export_composes_with_highlight_supertiles_end_to_end() {
    // --highlight-supertiles --mirror: both groups reflect, the
    // heavy stroke stays heavy, the preamble is byte-identical.
    let off_path = mirror_tmp("highlight_off");
    let on_path = mirror_tmp("highlight_on");
    let base = ["--tiling", "chair", "--highlight-supertiles"];
    let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    off.extend(["--out".to_string(), off_path.to_string_lossy().to_string()]);
    super::export(&off).expect("off export");
    let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    on.extend(["--mirror".to_string(), "--out".to_string(), on_path.to_string_lossy().to_string()]);
    super::export(&on).expect("on export");
    let off_svg = std::fs::read_to_string(&off_path).expect("SVG readable");
    let on_svg = std::fs::read_to_string(&on_path).expect("SVG readable");
    assert_mirrored(&off_svg, &on_svg, "chair + highlight + mirror");
    // Chair is a uniform supertile view (every tile level > 0): the base
    // group is empty and correctly skipped, leaving exactly one heavy
    // outline group.
    let groups = on_svg.matches("<g fill=\"none\"").count();
    assert_eq!(groups, 1, "one heavy outline group: {on_svg}");
    assert!(on_svg.contains(r#"stroke-width="0.1600""#), "the heavy group must survive: {on_svg}");
    let _ = std::fs::remove_file(&off_path);
    let _ = std::fs::remove_file(&on_path);
}

#[test]
fn mirror_export_of_achiral_tiling_is_the_reflected_copy() {
    // Achiral (square grid, p4m): the flag still produces the exact
    // reflected copy; a non-symmetric view (--center offset) makes that
    // visibly differ from the off-state bytes.
    let off_path = mirror_tmp("achiral_off");
    let on_path = mirror_tmp("achiral_on");
    let base = ["--tiling", "square", "--center", "2,1"];
    let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    off.extend(["--out".to_string(), off_path.to_string_lossy().to_string()]);
    super::export(&off).expect("off export");
    let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    on.extend(["--mirror".to_string(), "--out".to_string(), on_path.to_string_lossy().to_string()]);
    super::export(&on).expect("on export");
    let off_svg = std::fs::read_to_string(&off_path).expect("SVG readable");
    let on_svg = std::fs::read_to_string(&on_path).expect("SVG readable");
    assert_mirrored(&off_svg, &on_svg, "square + center (achiral)");
    let _ = std::fs::remove_file(&off_path);
    let _ = std::fs::remove_file(&on_path);
}

// ──────────────────────────────────────────────────────────────────
// Parquet deformation (22d): --deform parse policy + resolve_deform.
// ──────────────────────────────────────────────────────────────────

use super::resolve_deform;
use tess_core::strapwork::BuiltInProfile;

#[test]
fn deform_parse_errors_are_honest_and_pre_generation() {
    // Unknown profile name.
    let e = parse_export(&args(&["--tiling", "square", "--deform", "xyz", "1"])).unwrap_err();
    assert!(e.contains("unknown --deform profile 'xyz'"), "{e}");
    assert!(e.contains("linear | radial | sine"), "{e}");
    // Wrong arity — too few.
    let e = parse_export(&args(&["--tiling", "square", "--deform", "linear", "45", "90", "0"]))
        .unwrap_err();
    assert!(e.contains("--deform linear: expected 4 numeric params"), "{e}");
    assert!(e.contains("a b x0 x1"), "{e}");
    // Wrong arity — too many.
    let e = parse_export(&args(&["--tiling", "square", "--deform", "linear", "45", "90", "0", "1", "2"]))
        .unwrap_err();
    assert!(e.contains("expected 4 numeric params"), "{e}");
    // Bad float.
    let e = parse_export(&args(&["--tiling", "square", "--deform", "linear", "45", "90", "0", "abc"]))
        .unwrap_err();
    assert!(e.contains("bad float 'abc'"), "{e}");
    assert!(e.contains("(expected x1)"), "{e}");
    // Non-finite.
    let e = parse_export(&args(&["--tiling", "square", "--deform", "linear", "45", "90", "0", "nan"]))
        .unwrap_err();
    assert!(e.contains("must be a finite float"), "{e}");
    // Degenerate ramp span.
    let e = parse_export(&args(&["--tiling", "square", "--deform", "linear", "45", "90", "2", "2"]))
        .unwrap_err();
    assert!(e.contains("x0 and x1 must differ"), "{e}");
    let e = parse_export(&args(&[
        "--tiling", "square", "--deform", "radial", "45", "90", "0", "0", "1", "1",
    ]))
    .unwrap_err();
    assert!(e.contains("r0 and r1 must differ"), "{e}");
    // Mutually exclusive with --strapwork.
    let e = parse_export(&args(&[
        "--tiling", "square", "--strapwork", "45", "--deform", "sine", "60", "15", "1",
    ]))
    .unwrap_err();
    assert!(e.contains("mutually exclusive"), "{e}");
    // --decoration + --deform (no --strapwork) parses — the gate accepts
    // either overlay flag.
    let a = parse_export(&args(&[
        "--tiling", "square", "--deform", "sine", "60", "15", "1", "--decoration", "outline",
    ]))
    .expect("--decoration with --deform parses");
    assert_eq!(a.decoration, Some(tess_core::strapwork::Decoration::Outline));
    assert!(a.strapwork.is_none());
}

#[test]
fn resolve_deform_policy() {
    // Unknown substrate: no validated envelope → honest named error.
    let e = resolve_deform(
        BuiltInProfile::Linear { a: 45.0, b: 90.0, x0: 0.0, x1: 1.0 },
        None,
        "unknown-substrate",
    )
    .err()
    .expect("no validated envelope is an error");
    assert!(e.contains("no validated δ-envelope"), "{e}");
    assert!(e.contains("unknown-substrate"), "{e}");

    // Entirely disjoint nominal range → named error, envelope listed.
    let e = resolve_deform(
        BuiltInProfile::Linear { a: 120.0, b: 150.0, x0: 0.0, x1: 1.0 },
        Some(&[45.0, 90.0]),
        "square",
    )
    .err()
    .expect("disjoint range is an error");
    assert!(e.contains("params outside envelope"), "{e}");
    assert!(e.contains("45.0°"), "{e}");
    assert!(e.contains("90.0°"), "{e}");
    assert!(e.contains("outside the validated δ-envelope"), "{e}");

    // Partial overlap: envelope intersects the nominal range → OK,
    // points snap to the nearest closed angle (tie → lower).
    let f = resolve_deform(
        BuiltInProfile::Sine { mid: 75.0, amp: 15.0, k: 1.0 },
        Some(&[60.0, 90.0]),
        "trihexagonal",
    )
    .expect("intersecting envelope");
    assert_eq!(f(tess_core::Vec2::new(0.0, 0.0)), 60.0); // 75° tie → lower
    assert_eq!(f(tess_core::Vec2::new(std::f64::consts::FRAC_PI_2, 0.0)), 90.0); // 90° — 60 vs 90: 30 vs 0

    // Partial overlap, values beyond the interpolation span still snap.
    let f = resolve_deform(
        BuiltInProfile::Linear { a: 45.0, b: 90.0, x0: 0.0, x1: 2.0 },
        Some(&[60.0, 90.0]),
        "trihexagonal",
    )
    .expect("envelope intersects nominal range");
    // At x0: raw 45° → 60 (30 vs 45).
    assert_eq!(f(tess_core::Vec2::new(0.0, 0.0)), 60.0);
    // Mid-span: raw 67.5° → 60 (7.5 vs 22.5).
    assert_eq!(f(tess_core::Vec2::new(1.0, 0.0)), 60.0);
    // Beyond the span (x1 < x): raw 112.5° → 90 (30 vs 22.5).
    assert_eq!(f(tess_core::Vec2::new(3.0, 0.0)), 90.0);
}

#[test]
fn pattern_gray_export_emits_only_gray_fills() {
    // End-to-end through the export path: --mode pattern-gray threads
    // parse_export → render_svg_with_options → tile_rgb. Every tile fill
    // in the emitted SVG is monochrome and one of PATTERN_GRAY_PALETTE;
    // no hue palette value appears (index-0 light gray is excluded
    // from the hue set — it is deliberately shared). The same tiling
    // exported in pattern mode emits hue fills — the mode is honored
    // through the same code path.
    let tmp = std::env::temp_dir().join(format!("tess_tui_pg_{}.svg", std::process::id()));
    let tmp_pattern = std::env::temp_dir().join(format!("tess_tui_pg_pattern_{}.svg", std::process::id()));
    let base = ["--tiling", "square", "--width", "640", "--height", "640"];
    let mut argv: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    argv.extend([
        "--mode".to_string(),
        "pattern-gray".to_string(),
        "--out".to_string(),
        tmp.to_string_lossy().to_string(),
    ]);
    super::export(&argv).expect("pattern-gray export succeeds");
    let svg = std::fs::read_to_string(&tmp).expect("SVG readable");

    let table = tess_core::paint::PATTERN_GRAY_PALETTE;
    let hue: std::collections::BTreeSet<(u8, u8, u8)> = tess_core::paint::PALETTE
        .iter()
        .skip(1)
        .map(|&c| tess_core::paint::rgb(c))
        .collect();
    let mut gray_fills = std::collections::BTreeSet::new();
    for fragment in svg.split("<path ").skip(1) {
        let Some(i) = fragment.find("fill=\"rgb(") else { continue };
        let rest = &fragment[i + "fill=\"rgb(".len()..];
        let end = rest.find(')').unwrap();
        let v: Vec<u8> = rest[..end]
            .split(',')
            .map(|s| s.parse().unwrap())
            .collect();
        assert_eq!(v.len(), 3, "fill must be rgb(r,g,b)");
        assert_eq!(v[0], v[1], "fill not monochrome: {v:?}");
        assert_eq!(v[1], v[2], "fill not monochrome: {v:?}");
        assert!(
            !hue.contains(&(v[0], v[1], v[2])),
            "hue palette value leaked: {v:?}"
        );
        let hex = (v[0] as u32) << 16 | (v[1] as u32) << 8 | v[2] as u32;
        assert!(
            table.contains(&hex),
            "fill {hex:#x} not in PATTERN_GRAY_PALETTE"
        );
        gray_fills.insert(hex);
    }
    assert!(
        gray_fills.len() >= 2,
        "checker-seed square should emit both seed-0 and seed-1 fills: {gray_fills:?}"
    );

    let mut argv_p: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    argv_p.extend([
        "--mode".to_string(),
        "pattern".to_string(),
        "--out".to_string(),
        tmp_pattern.to_string_lossy().to_string(),
    ]);
    super::export(&argv_p).expect("pattern export succeeds");
    let svg_p = std::fs::read_to_string(&tmp_pattern).expect("SVG readable");
    let hue_fills: std::collections::BTreeSet<(u8, u8, u8)> = svg_p
        .split("<path ")
        .skip(1)
        .filter_map(|fragment| {
            let i = fragment.find("fill=\"rgb(")?;
            let rest = &fragment[i + "fill=\"rgb(".len()..];
            let end = rest.find(')').unwrap();
            let v: Vec<u8> = rest[..end]
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect();
            (v.len() == 3).then(|| (v[0], v[1], v[2]))
        })
        .collect();
    assert!(
        hue_fills.iter().any(|&f| f.0 != f.1 || f.1 != f.2),
        "pattern mode must emit the hue palette, not the gray ramp"
    );

    let _ = std::fs::remove_file(&tmp);
    let _ = std::fs::remove_file(&tmp_pattern);
}

#[test]
fn fig_3_7_strip_smoke_is_deterministic() {
    // Canonical Fig. 3.7 shape: square substrate, wide-aspect strip
    // window, linear ramp 45° → 90° across the window (tight stars →
    // open crosses along x).
    let svg_a = std::env::temp_dir().join(format!(
        "tess_tui_smoke_a_{}.svg",
        std::process::id()
    ));
    let svg_b = std::env::temp_dir().join(format!(
        "tess_tui_smoke_b_{}.svg",
        std::process::id()
    ));
    let argv = &[
        "--tiling", "square", "--width", "1600", "--height", "400",
        "--deform", "linear", "45", "90", "-40", "40", "--out",
    ];
    for out in [&svg_a, &svg_b] {
        let mut argv2: Vec<String> = argv.iter().map(|s| s.to_string()).collect();
        argv2.push(out.to_string_lossy().to_string());
        super::export(&argv2).expect("Fig. 3.7 strip export succeeds");
    }
    let svg = std::fs::read_to_string(&svg_a).expect("SVG A readable");
    assert!(svg.contains("<line"), "deformed walls must render as <line> elements");
    let bytes_a = std::fs::read(&svg_a).unwrap();
    let bytes_b = std::fs::read(&svg_b).unwrap();
    assert_eq!(bytes_a, bytes_b, "two runs must produce identical bytes");
    let _ = std::fs::remove_file(&svg_a);
    let _ = std::fs::remove_file(&svg_b);
}

#[test]
fn center_flags_parse() {
    // Default: no flag = origin-centered, no panic.
    let a = parse_export(&args(&["--tiling", "square"])).expect("defaults");
    assert_eq!(a.center, None);
    // Acceptance: world coordinates, negative values, whitespace-free.
    let a = parse_export(&args(&[
        "--tiling",
        "square",
        "--center",
        "60,-17.5",
    ]))
    .expect("valid --center");
    assert_eq!(a.center, Some((60.0, -17.5)));
    // Acceptance: decimal x, zero y.
    let a = parse_export(&args(&[
        "--tiling",
        "square",
        "--center",
        "-33.91,0",
    ]))
    .expect("negative x, zero y");
    assert_eq!(a.center, Some((-33.91, 0.0)));
}

#[test]
fn center_flags_reject_bad_values() {
    // Malformed: missing comma.
    let e = parse_export(&args(&["--tiling", "square", "--center", "60"])).unwrap_err();
    assert!(e.contains("expected X,Y"), "{e}");
    // Malformed: bad x.
    let e = parse_export(&args(&["--tiling", "square", "--center", "abc,0"])).unwrap_err();
    assert!(e.contains("--center x"), "{e}");
    // Malformed: bad y.
    let e = parse_export(&args(&["--tiling", "square", "--center", "0,abc"])).unwrap_err();
    assert!(e.contains("--center y"), "{e}");
    // Non-finite must not flow through (same contract as --scale).
    let e = parse_export(&args(&["--tiling", "square", "--center", "NaN,0"])).unwrap_err();
    assert!(e.contains("must be a finite number"), "{e}");
    let e = parse_export(&args(&["--tiling", "square", "--center", "0,inf"])).unwrap_err();
    assert!(e.contains("must be a finite number"), "{e}");
    // Missing value entirely.
    let e = parse_export(&args(&["--tiling", "square", "--center"])).unwrap_err();
    assert!(e.contains("--center"), "{e}");
}

#[test]
fn center_region_translation_is_byte_consistent() {
    // The region math must translate, not recenter: --center 0,0 is
    // byte-identical to the no-flag default, and --center 60,0 differs.
    let svg_a = std::env::temp_dir().join(format!(
        "tess_tui_center_a_{}.svg",
        std::process::id()
    ));
    let svg_b = std::env::temp_dir().join(format!(
        "tess_tui_center_b_{}.svg",
        std::process::id()
    ));
    let svg_c = std::env::temp_dir().join(format!(
        "tess_tui_center_c_{}.svg",
        std::process::id()
    ));
    let base = &["--tiling", "square", "--width", "400", "--height", "300"];
    let mut argv_a: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    argv_a.push("--out".into());
    argv_a.push(svg_a.to_string_lossy().into());
    super::export(&argv_a).expect("origin-centered export succeeds");
    let mut argv_b: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    argv_b.push("--center".into());
    argv_b.push("0,0".into());
    argv_b.push("--out".into());
    argv_b.push(svg_b.to_string_lossy().into());
    super::export(&argv_b).expect("--center 0,0 export succeeds");
    let mut argv_c: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    argv_c.push("--center".into());
    argv_c.push("60,0".into());
    argv_c.push("--out".into());
    argv_c.push(svg_c.to_string_lossy().into());
    super::export(&argv_c).expect("--center 60,0 export succeeds");
    let bytes_a = std::fs::read(&svg_a).unwrap();
    let bytes_b = std::fs::read(&svg_b).unwrap();
    let bytes_c = std::fs::read(&svg_c).unwrap();
    assert_eq!(bytes_a, bytes_b, "--center 0,0 must be byte-identical to the default");
    assert_ne!(bytes_a, bytes_c, "--center 60,0 must shift the view");
    let _ = std::fs::remove_file(&svg_a);
    let _ = std::fs::remove_file(&svg_b);
    let _ = std::fs::remove_file(&svg_c);
}

// ──────────────────────────────────────────────────────────────────
// Dual overlay (C2): --dual-overlay parse policy, named errors and
// the two-group render. The off-state is byte-identical to the plain
// render (guaranteed by construction — the plain arm never touches
// the overlay), and the on-state emits two named groups whose fills
// equal the tile counts.
// ──────────────────────────────────────────────────────────────────

fn dual_tmp(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("tess_tui_dual_{tag}_{}.svg", std::process::id()))
}

/// The balanced-tag interior of the first `<g id="NAME">` group in the
/// SVG: everything between the marker and the matching `</g>`.
fn dual_group_slice<'a>(svg: &'a str, marker: &str) -> &'a str {
    let start = svg.find(marker).unwrap_or_else(|| panic!("missing {marker}")) + marker.len();
    let mut depth = 1usize;
    let mut pos = start;
    loop {
        let next_open = svg[pos..].find("<g ").map(|i| pos + i);
        let next_close = svg[pos..].find("</g>").map(|i| pos + i);
        match (next_open, next_close) {
            (Some(o), Some(c)) if c < o => { depth -= 1; pos = c + 4; }
            (Some(o), _) => { depth += 1; pos = o + 3; }
            (None, Some(c)) => { depth -= 1; pos = c + 4; }
            (None, None) => panic!("unbalanced group {marker:?}"),
        }
        if depth == 0 {
            return &svg[start..pos - 4];
        }
    }
}

/// The (primal, dual) tile counts for `tiling_id` at the default export
/// view (400×400px, scale 1, rotation 0) — the same params and region
/// the CLI builds, replicated here so the test can pin the per-group
/// fill census against the generator's output.
fn dual_expected_tile_counts(tiling_id: &str) -> (usize, usize) {
    use tess_core::Tiling;
    let registry = crate::export_registry();
    let tiling = registry.get(tiling_id).expect("tiling registered");
    let mut params = tess_core::params::ParamSet::default_for(tiling.params());
    params.set(
        tess_tilings::lattice::SCALE_ID,
        tess_core::params::ParamValue::Float(1.0),
    );
    params.set(
        tess_tilings::lattice::ROTATION_ID,
        tess_core::params::ParamValue::Angle(0.0),
    );
    let world_h = 20.0f64;
    let world_w = world_h * 400.0 / 400.0;
    let region = tess_core::BBox::new(
        tess_core::Vec2::new(-world_w / 2.0, -world_h / 2.0),
        tess_core::Vec2::new(world_w / 2.0, world_h / 2.0),
    );
    let result = tiling.generate(&params, &tess_core::Query { region });
    assert!(result.message.is_none(), "primal refused: {:?}", result.message);
    let card = tess_tilings::dual::dual_primal_for(tiling_id).expect("card is not dualizable");
    let dual = tess_tilings::dual::dual(&card, &params).expect("dual is degenerate");
    let dual_result = dual.generate(&params, &tess_core::Query { region });
    assert!(dual_result.message.is_none(), "dual refused: {:?}", dual_result.message);
    (result.tiles.len(), dual_result.tiles.len())
}

#[test]
fn dual_overlay_flag_parses_and_defaults_off() {
    let a = parse_export(&args(&["--tiling", "square", "--dual-overlay"])).expect("flag parses");
    assert!(a.dual_overlay, "the flag must set the export arg");
    let d = parse_export(&args(&["--tiling", "square"])).expect("defaults");
    assert!(!d.dual_overlay, "the flag defaults off");
    // Mutually exclusive with --decoration — named parse error.
    let e = parse_export(&args(&[
        "--tiling", "square", "--strapwork", "45", "--decoration", "fill", "--dual-overlay",
    ]))
    .unwrap_err();
    assert!(e.contains("--dual-overlay"), "{e}");
    assert!(e.contains("--decoration"), "the error must name the collision: {e}");
    // Rejects --medallion-weave with a named parse error.
    let e = parse_export(&args(&[
        "--tiling", "square", "--strapwork", "45", "--medallion-weave", "--dual-overlay",
    ]))
    .unwrap_err();
    assert!(e.contains("--dual-overlay"), "{e}");
    assert!(e.contains("--medallion-weave"), "the error must name the collision: {e}");
}

#[test]
fn dual_overlay_off_state_is_byte_identical_to_plain_render() {
    // No --dual-overlay: the export must be byte-identical to the
    // plain (pre-flag) library render — the flag must never reshape
    // the plain path.
    let out = dual_tmp("off");
    let mut argv: Vec<String> = [
        "--tiling", "tetrakis-square", "--width", "400", "--height", "400",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    argv.extend(["--out".to_string(), out.to_string_lossy().to_string()]);
    super::export(&argv).expect("off export");
    let plain = std::fs::read_to_string(&out).expect("SVG readable");
    assert!(!plain.contains(r#"<g id="primal">"#), "off-state must have no primal group");
    assert!(!plain.contains(r#"<g id="dual">"#), "off-state must have no dual group");

    // Same args through the library directly — the same plain render.
    let registry = crate::export_registry();
    let tiling = registry.get("tetrakis-square").expect("tetrakis-square registered");
    let mut params = tess_core::params::ParamSet::default_for(tiling.params());
    params.set(
        tess_tilings::lattice::SCALE_ID,
        tess_core::params::ParamValue::Float(1.0),
    );
    params.set(
        tess_tilings::lattice::ROTATION_ID,
        tess_core::params::ParamValue::Angle(0.0),
    );
    let region = tess_core::BBox::new(
        tess_core::Vec2::new(-10.0, -10.0),
        tess_core::Vec2::new(10.0, 10.0),
    );
    let result = tiling.generate(&params, &tess_core::Query { region });
    assert!(result.message.is_none(), "primal refused: {:?}", result.message);
    let direct = tess_core::svg::render_svg_with_options(
        &result.tiles,
        &region,
        tess_core::view::ColorMode::Pattern,
        tess_core::svg::RenderOptions::default(),
    );
    assert_eq!(plain, direct, "off-state export must be byte-identical to the plain library render");
    let _ = std::fs::remove_file(&out);
}

#[test]
fn dual_overlay_export_emits_two_named_groups_with_tile_counts() {
    // One machine dual (kuniform-dual-p6m), one Laves-family card
    // (tetrakis-square), and the three isohedral pilots (ih1/ih27/
    // ih77): each emits two named groups, the primal group painting
    // before the dual, and each group's fill/path census equal the
    // generator's tile count (1 fill + 1 outline path per tile).
    // The pilots' (primal, dual) counts are pinned to the review
    // spike-derived numbers at this exact view (400×400px, world
    // 20×20, scale 1, rotation 0).
    const IH_PILOT_PINS: [(&str, (usize, usize)); 3] = [
        ("ih1-p1-hexagon", (367, 724)),
        ("ih27-pgg-pentagon", (676, 937)),
        ("ih77-p6m-triangle", (1560, 743)),
    ];
    for tiling_id in [
        "tetrakis-square",
        "kuniform-dual-p6m",
        "hexagon",
        "ih1-p1-hexagon",
        "ih27-pgg-pentagon",
        "ih77-p6m-triangle",
    ] {
        let out = dual_tmp(tiling_id);
        let mut argv: Vec<String> = [
            "--tiling", tiling_id, "--dual-overlay",
            "--width", "400", "--height", "400",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        argv.extend(["--out".to_string(), out.to_string_lossy().to_string()]);
        super::export(&argv).expect("on export");
        let svg = std::fs::read_to_string(&out).expect("SVG readable");

        let p = svg.find(r#"<g id="primal">"#).expect("primal group");
        let d = svg.find(r#"<g id="dual">"#).expect("dual group");
        assert!(p < d, "{tiling_id}: primal must paint before the dual");

        let (primal_n, dual_n) = dual_expected_tile_counts(tiling_id);
        if let Some((_, want)) =
            IH_PILOT_PINS.iter().find(|(id, _)| *id == tiling_id)
        {
            assert_eq!(
                (primal_n, dual_n),
                *want,
                "{tiling_id}: pinned pilot counts at the default export view"
            );
        }
        let p_slice = dual_group_slice(&svg, r#"<g id="primal">"#);
        let d_slice = dual_group_slice(&svg, r#"<g id="dual">"#);
        assert_eq!(
            p_slice.matches(r#"fill="rgb("#).count(),
            primal_n,
            "{tiling_id}: primal fills must equal the tile count"
        );
        assert_eq!(
            p_slice.matches("<path ").count(),
            2 * primal_n,
            "{tiling_id}: primal paths must be 2 × the tile count"
        );
        assert_eq!(
            d_slice.matches(r#"fill="rgb("#).count(),
            dual_n,
            "{tiling_id}: dual fills must equal the tile count"
        );
        assert_eq!(
            d_slice.matches("<path ").count(),
            2 * dual_n,
            "{tiling_id}: dual paths must be 2 × the tile count"
        );
        let _ = std::fs::remove_file(&out);
    }
}

#[test]
fn dual_overlay_export_is_coercion_free_for_ih27_pgg_pentagon() {
    // Flipped refusal test: ih27-pgg-pentagon — one of the 81
    // isohedral cards — is dualizable now, and exports the two named
    // groups with the spike-pinned counts (primal 676, dual 937 at
    // 400×400 / world 20×20 / scale 1 / rotation 0).
    let out = dual_tmp("ih27-pgg-pentagon");
    let mut argv: Vec<String> = [
        "--tiling", "ih27-pgg-pentagon", "--dual-overlay",
        "--width", "400", "--height", "400",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    argv.extend(["--out".to_string(), out.to_string_lossy().to_string()]);
    super::export(&argv).expect("ih27-pgg-pentagon is dualizable");
    let svg = std::fs::read_to_string(&out).expect("SVG readable");
    let p = svg.find(r#"<g id="primal">"#).expect("primal group");
    let d = svg.find(r#"<g id="dual">"#).expect("dual group");
    assert!(p < d, "primal must paint before the dual");
    let (primal_n, dual_n) = dual_expected_tile_counts("ih27-pgg-pentagon");
    assert_eq!((primal_n, dual_n), (676, 937), "pinned ih27 pilot counts");
    assert_eq!(
        dual_group_slice(&svg, r#"<g id="dual">"#)
            .matches(r#"fill="rgb("#)
            .count(),
        dual_n,
        "dual fills must equal the tile count"
    );
    let _ = std::fs::remove_file(&out);
}

#[test]
fn dual_overlay_refuses_non_dualizable_cards_by_name() {
    // The refusal re-target after the 81 isohedral cards joined the
    // dualizable set: `chair` (a reptile — non-lattice) still refuses
    // with a named error that states the 31 + 81 surface, and no
    // partial SVG is written.
    let out = dual_tmp("chair");
    let mut argv: Vec<String> = [
        "--tiling", "chair", "--dual-overlay",
        "--width", "100", "--height", "100",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    argv.extend(["--out".to_string(), out.to_string_lossy().to_string()]);
    let err = super::export(&argv).expect_err("chair is not dualizable");
    assert!(err.contains("not dualizable"), "{err}");
    assert!(err.contains("chair"), "{err}");
    assert!(err.contains("31 LatticeTiling"), "{err}");
    assert!(err.contains("81 isohedral"), "{err}");
    assert!(!out.exists(), "no partial SVG must be written on refusal");
}

#[test]
fn dual_overlay_on_state_goldens_ih1_ih27() {
    // The new on-state golden pins (house M251 pattern): the two ih
    // pilot dual exports at the recorded argv, byte length + FNV-1a
    // 64. The dual face order is deterministic by construction — the
    // orbit table is a BTreeMap keyed on the 1e6-grid fractional
    // lattice coordinates, faces emitted in key order with each
    // orbit's representative the lexicographically first (a, k)
    // contribution — so the bytes re-derive exactly (re-rendered
    // three times, byte-compared, at pin capture).
    let cases: &[(&str, &[&str], u64, usize)] = &[
        (
            "dual_ih1",
            &[
                "--tiling", "ih1-p1-hexagon", "--dual-overlay",
                "--width", "400", "--height", "400",
            ],
            // Re-pinned at the F6 two-tone fallback: ih1's primal group
            // is an all-slot-0 Pattern render, so its 367 fills now read
            // the two-tone law (183 land on blue). Color-only — the
            // bytes with every ` fill="rgb(…)"` attribute stripped are
            // identical to the pre-fix render (old pin: 387105 B /
            // 4920093126393626606). See tess-tilings/tests/
            // pattern_collapse_fallback.rs.
            16416037410266650217,
            386922,
        ),
        (
            "dual_ih27",
            &[
                "--tiling", "ih27-pgg-pentagon", "--dual-overlay",
                "--width", "400", "--height", "400",
            ],
            5005439763688169238,
            563466,
        ),
    ];
    for (tag, base, want_hash, want_len) in cases {
        let svg = export_svg(tag, base, &[]);
        assert_eq!(
            svg.len(),
            *want_len,
            "{tag}: on-state byte length {} != pinned {want_len}",
            svg.len()
        );
        let got = fnv1a64(svg.as_bytes());
        assert_eq!(
            got,
            *want_hash,
            "{tag}: on-state FNV-1a 64 {got} != pinned {want_hash}"
        );
    }
}

#[test]
fn dual_overlay_composes_with_mirror_end_to_end() {
    // --dual-overlay --mirror: both groups reflect identically about
    // the frame center; the whole file (preamble, primal group, dual
    // group) mirrors exactly. Uses an offset view so the reflected
    // copy is visibly distinct from the off-state.
    let off_path = dual_tmp("mirror_off");
    let on_path = dual_tmp("mirror_on");
    let base = ["--tiling", "square", "--dual-overlay", "--center", "2,1", "--width", "400", "--height", "400"];
    let mut off: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    off.extend(["--out".to_string(), off_path.to_string_lossy().to_string()]);
    super::export(&off).expect("off export");
    let mut on: Vec<String> = base.iter().map(|s| s.to_string()).collect();
    on.extend(["--mirror".to_string(), "--out".to_string(), on_path.to_string_lossy().to_string()]);
    super::export(&on).expect("on export");
    let off_svg = std::fs::read_to_string(&off_path).expect("SVG readable");
    let on_svg = std::fs::read_to_string(&on_path).expect("SVG readable");
    for svg in [&off_svg, &on_svg] {
        assert!(svg.contains(r#"<g id="primal">"#), "primal group present");
        assert!(svg.contains(r#"<g id="dual">"#), "dual group present");
    }
    assert_mirrored(&off_svg, &on_svg, "square + dual-overlay + mirror");
    let _ = std::fs::remove_file(&off_path);
    let _ = std::fs::remove_file(&on_path);
}

#[test]
fn dual_overlay_self_dual_square_writes_svg() {
    // Square is self-dual (the dual is the same grid shifted by half a
    // cell): a render-level note is emitted, never a refusal — the SVG
    // is still written, both groups present.
    let out = dual_tmp("self_dual");
    let mut argv: Vec<String> = [
        "--tiling", "square", "--dual-overlay", "--width", "400", "--height", "400",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    argv.extend(["--out".to_string(), out.to_string_lossy().to_string()]);
    super::export(&argv).expect("self-dual square export must succeed");
    let svg = std::fs::read_to_string(&out).expect("SVG readable");
    assert!(svg.contains(r#"<g id="primal">"#), "primal group present");
    assert!(svg.contains(r#"<g id="dual">"#), "dual group present");
    let _ = std::fs::remove_file(&out);
}

fn strap_tmp(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("tess_tui_strap_{tag}_{}.svg", std::process::id()))
}

#[test]
fn strap_lines_double_export_byte_identical_and_pinned() {
    // Determinism pin for the strap-line style (user ruling
    // 2026-12-04): ah-oct-50-70, 480×480 @ scale 1.0, pattern mode
    // (the export default), flag on — two exports byte-identical,
    // and the bytes pinned (size + FNV-1a-64) so any accidental law
    // change fails here before it reaches a report.
    let p1 = strap_tmp("pin_a");
    let p2 = strap_tmp("pin_b");
    for p in [&p1, &p2] {
        let mut argv: Vec<String> = [
            "--tiling", "ah-oct-50-70",
            "--width", "480", "--height", "480",
            "--scale", "1.0",
            "--strap-lines",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        argv.extend(["--out".to_string(), p.to_string_lossy().to_string()]);
        super::export(&argv).expect("strap-lines export");
    }
    let b1 = std::fs::read(&p1).expect("read pin_a");
    let b2 = std::fs::read(&p2).expect("read pin_b");
    assert_eq!(b1, b2, "the double export must be byte-identical");
    let svg = String::from_utf8(b1.clone()).expect("utf8");
    // The thinned law on the card's 20×20 view: base stroke
    // 0.004·20 = 0.0800, × 0.3 = 0.0240 on the boundary group — and
    // the heavy value gone.
    assert!(
        svg.contains(r#"stroke-width="0.0240""#),
        "the boundary group must carry the thinned stroke law"
    );
    assert!(
        !svg.contains(r#"stroke-width="0.0800""#),
        "the heavy border stroke must not survive the style"
    );
    // The pin.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in &b1 {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    const EXPECTED_BYTES: usize = 247_103;
    const EXPECTED_FNV: u64 = 0x7c676e45_80235810;
    assert_eq!(b1.len(), EXPECTED_BYTES, "byte-size pin drifted");
    assert_eq!(h, EXPECTED_FNV, "FNV-1a-64 pin drifted");
    let _ = std::fs::remove_file(&p1);
    let _ = std::fs::remove_file(&p2);
}
