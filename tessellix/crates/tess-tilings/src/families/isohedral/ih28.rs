//! IH28 (p4 pentagon) — the 1-isohedral pentagon tiling on the V3.3.4.3.4 vertex config (net
//! [32.4.3.4], dual: the snub square), wallpaper group p4, square lattice, four aspects,
//! 5-vertex prototile, 3 edge orbits (S, J, J — S mirror-symmetric, J freeform). 2 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih28,
    id: "ih28-p4-pentagon",
    name: "IH28 pentagon (p4)",
    description: "IH28 incidence symbol\nKaplan isohedral template IH28 — the 1-isohedral pentagon tiling on the \
                  V3.3.4.3.4 vertex config (net [32.4.3.4], dual: the snub square), wallpaper \
                  group p4, square lattice, four aspects, 5-vertex prototile, 3 edge orbits (S, \
                  J, J — S mirror-symmetric, J freeform). 2 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::P4,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH28; p4, 3 edge orbits (S, J, J)",
    prefix: "ih28",
    params: [
        ("p1", "ih28-p1", 1.0, 0.452827026611),
        ("p2", "ih28-p2", 1.0, 0.5),
    ],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 100), ((1, "rev"), 162), ((2, "rev"), 162)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ID", 8)])), (2, BTreeMap::from([("ID", 8)]))]),
        names: (ih28_covers_region, ih28_rotated_scaled, ih28_deterministic, ih28_covers_exactly_once, ih28_shared_edge_identity, ih28_aspect_symmetry, ih28_orbit_d_census, ih28_pinned_transcription_spot_check),
        extras: {
        },
    }
}
