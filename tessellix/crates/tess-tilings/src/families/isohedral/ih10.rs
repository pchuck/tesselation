//! IH10 (p3 hexagon) — the 1-isohedral tiling by the REGULAR hexagon:
//! zero shape freedom (np=0, the first shipped np=0 card), one freeform
//! (J) edge orbit drawn with the per-class variant arc (the shipped IH7
//! J arc, verbatim rationals), wallpaper group p3, one aspect. The
//! vertex set is the exact regular hexagon in Q(√3); the tiling is the
//! honeycomb, and the single J orbit carries the whole "Escher"
//! decoration. Honest limit (FITTING-PLAN §4 honest-stop 4): IH10 has no
//! parameter freedom, so with canonical letter arcs the drawn marking
//! over-realizes the symmetry (dec 6 vs Kaplan 3); the variant arc
//! within the letter family (the IH7 precedent) realizes exactly the
//! Kaplan tilesym c3 at the Tactile defaults.

isohedral_instance! {
    data_ih10,
    id: "ih10-p3-hexagon",
    name: "IH10 hexagon (p3)",
    description: "IH10 incidence symbol\nKaplan isohedral template IH10 — the regular hexagon \
                  on the 6³ honeycomb net: no shape freedom (np=0, the exact regular vertex \
                  set in Q(√3)), one freeform (J) edge orbit drawn with the per-class variant \
                  arc, wallpaper group p3, one aspect. With canonical letter arcs the drawn \
                  marking over-realizes the symmetry; the variant arc (the shipped IH7 J arc) \
                  realizes exactly the Kaplan tilesym c3.",
    group: WallpaperGroup::P3,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH10; p3, 1 J edge orbit; np=0 (regular hexagon, variant arc)",
    prefix: "ih10",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 112)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 6)]))]),
        names: (ih10_covers_region, ih10_rotated_scaled, ih10_deterministic, ih10_covers_exactly_once, ih10_shared_edge_identity, ih10_aspect_symmetry, ih10_orbit_d_census, ih10_pinned_transcription_spot_check),
        extras: {
            use tess_core::params::ParamSet;
            use tess_core::tiling::Query;
            #[test]
                fn ih10_np0_engine_path_smoke() {
                    // honest-stop 5 (FITTING-PLAN §4): the engine np=0 path was
                    // unexercised by any shipped card before this one. (a) Shape
                    // wiring degrades to nothing: no ids, no defaults, only the two
                    // shared view params are declared. (b) resolve_params at np=0
                    // short-circuits without touching the ParamSet or the ids slice.
                    // (c) The tiling GENERATES at its defaults (empty pinned
                    // parameter vector), and the census helpers hold at that point.
                    assert_eq!(DATA.np, 0);
                    assert_eq!(SHAPE_IDS.len(), 0);
                    assert_eq!(DEFAULTS.len(), 0);
                    assert_eq!(PARAMS.len(), 0);
                    assert_eq!(TILING.params().len(), 2, "only the shared view params");
                    let p = super::super::engine::resolve_params(
                        &DATA,
                        &DEFAULTS,
                        &ParamSet::EMPTY,
                        &SHAPE_IDS,
                    );
                    assert!(p.is_empty(), "np=0 must resolve to the empty pinned vector");
                    let out = TILING.generate(
                        &ParamSet::default_for(TILING.params()),
                        &Query {
                            region: super::super::instance::region(-2.0, -2.0, 4.0, 4.0),
                        },
                    );
                    assert!(
                        !out.tiles.is_empty(),
                        "ih10 (np=0) generated no tiles at its defaults"
                    );
                    // One aspect ⇒ every emitted tile carries aspect-class 0 in its
                    // seed packing; the polygon carries the J arc (more points than
                    // the bare hexagon).
                    let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
                    assert_eq!(g.aspects.len(), 1);
                    assert!(out
                        .tiles
                        .iter()
                        .all(|t| t.poly.pts.len() > NV + 2)); // J arc interior points
                }
        },
    }
}
