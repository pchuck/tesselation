//! IH27 (pgg pentagon) — the 1-isohedral pentagon template on the Cairo
//! net (V3.3.4.3.4, dual of the snub square), wallpaper group pgg, four
//! aspects. Pinned exact parameters (7/50, 7/15, 8/15); rational
//! coefficients.

isohedral_instance! {
    data_ih27,
    id: "ih27-pgg-pentagon",
    name: "IH27 (pgg)",
    description: "IH27 incidence symbol\nKaplan isohedral template IH27 — pentagon with one rotationally-paired (U) \
                  edge orbit and two freeform (J) orbits, wallpaper group pgg, four aspects; \
                  Cairo-net topology (V3.3.4.3.4, dual of the snub square) with exact \
                  per-orbit edge curves. Isohedral variant — the waviness of the curved/notched \
                  per-orbit edge polylines is a deliberate deformation of the IH27 incidence \
                  structure, not a pentagon type.",
    group: WallpaperGroup::Pgg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH27; pgg, 1 U + 2 J edge orbits; wavy (curved/notched) edges are \
                     deliberate deformations of the incidence structure",
    prefix: "ih27",
    params: [
        ("p1 (vertex A offset)", "ih27-p1", 1.0, 0.14),
        ("p2 (vertex B offset)", "ih27-p2", 1.0, 7.0 / 15.0),
        ("p3 (edge C shape)", "ih27-p3", 1.0, 8.0 / 15.0),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-1.5, -1.5, 2.5, 2.0), 14, 11,
        edge: BTreeMap::from([((0, "rev"), 82), ((1, "fwd"), 180), ((2, "fwd"), 180)]),
        orbit: BTreeMap::from([
                (0, BTreeMap::from([("ROT", 4)])),
                (1, BTreeMap::from([("ID", 8)])),
                (2, BTreeMap::from([("ID", 8)])),
            ]),
        names: (ih27_covers_region, ih27_rotated_scaled, ih27_deterministic, ih27_covers_exactly_once, ih27_shared_edge_identity, ih27_aspect_symmetry, ih27_orbit_d_census, ih27_pinned_transcription_spot_check),
        extras: {
            #[test]
                fn ih27_pentagon_tiles_on_cairo_net() {
                    // Topology cross-check (McLean: IH26–29 are topological type
                    // 3².4.3.4): every interior tile has exactly 5 edges (pentagons).
                    let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
                    assert_eq!(DATA.nv, 5, "ih27 tiles are pentagons");
                    // The lattice vectors span a non-degenerate cell.
                    let det = g.t1.0.mul(g.t2.1).sub(g.t1.1.mul(g.t2.0));
                    assert!(
                        det.to_f64().abs() > 1.0,
                        "ih27 lattice cell degenerate: {det:?}"
                    );
                }
        },
    }
}
