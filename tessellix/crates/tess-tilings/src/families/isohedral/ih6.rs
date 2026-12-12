//! IH6 (pgg hexagon) — the 1-isohedral hexagon template with two pairs
//! of rotationally-paired (U) edges and two freeform (J) orbits, wall-
//! paper group pgg, four aspects. Pinned exact parameters
//! (1/8, 1/2, 9/40, 5/8, 1/2); rational coefficients.

isohedral_instance! {
    data_ih6,
    id: "ih6-pgg-hexagon",
    name: "IH6 hexagon (pgg)",
    description: "IH6 incidence symbol\nKaplan isohedral template IH6 — hexagon with two rotationally-paired (U) \
                  edge pairs and two freeform (J) orbits, wallpaper group pgg, four aspects; \
                  incidence symbol over the 6³ honeycomb net with exact per-orbit edge curves.",
    group: WallpaperGroup::Pgg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH6; pgg, 2 U + 2 J edge orbits",
    prefix: "ih6",
    params: [
        ("p1 (vertex A offset)", "ih6-p1", 1.0, 0.125),
        ("p2 (vertex B offset)", "ih6-p2", 1.0, 0.5),
        ("p3 (edge C shape)", "ih6-p3", 1.0, 0.225),
        ("p4 (vertex D offset)", "ih6-p4", 1.0, 0.625),
        ("p5 (edge E shape)", "ih6-p5", 1.0, 0.5),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-1.5, -1.5, 2.5, 2.0), 14, 11,
        edge: BTreeMap::from([
                ((0, "rev"), 82),
                ((1, "fwd"), 180),
                ((2, "rev"), 80),
                ((3, "fwd"), 180),
            ]),
        orbit: BTreeMap::from([
                (0, BTreeMap::from([("ROT", 4)])),
                (1, BTreeMap::from([("ID", 8)])),
                (2, BTreeMap::from([("ROT", 4)])),
                (3, BTreeMap::from([("ID", 8)])),
            ]),
        names: (ih6_covers_region, ih6_rotated_scaled, ih6_deterministic, ih6_covers_exactly_once, ih6_shared_edge_identity, ih6_aspect_symmetry, ih6_orbit_d_census, ih6_pinned_transcription_spot_check),
        extras: {
        },
    }
}
