//! IH4 (p2 hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group p2, rectangular lattice, two aspects, 6-vertex
//! prototile, 5 edge orbits (S, J, S, S, S — S mirror-symmetric, J freeform). 6 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih4,
    id: "ih4-p2-hexagon",
    name: "IH4 hexagon (p2)",
    description: "IH4 incidence symbol\nKaplan isohedral template IH4 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  p2, rectangular lattice, two aspects, 6-vertex prototile, 5 edge orbits (S, J, \
                  S, S, S — S mirror-symmetric, J freeform). 6 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::P2,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH4; p2, 5 edge orbits (S, J, S, S, S)",
    prefix: "ih4",
    params: [
        ("p1", "ih4-p1", 1.0, 0.12239750492),
        ("p2", "ih4-p2", 1.0, 0.5),
        ("p3", "ih4-p3", 1.0, 0.315470053838),
        ("p4", "ih4-p4", 1.0, 0.5),
        ("p5", "ih4-p5", 1.0, 0.315470053838),
        ("p6", "ih4-p6", 1.0, 0.5),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 50), ((1, "rev"), 80), ((2, "rev"), 32), ((3, "rev"), 40), ((4, "rev"), 40)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 2)])), (1, BTreeMap::from([("ID", 4)])), (2, BTreeMap::from([("ROT", 2)])), (3, BTreeMap::from([("ROT", 2)])), (4, BTreeMap::from([("ROT", 2)]))]),
        names: (ih4_covers_region, ih4_rotated_scaled, ih4_deterministic, ih4_covers_exactly_once, ih4_shared_edge_identity, ih4_aspect_symmetry, ih4_orbit_d_census, ih4_pinned_transcription_spot_check),
        extras: {
        },
    }
}
