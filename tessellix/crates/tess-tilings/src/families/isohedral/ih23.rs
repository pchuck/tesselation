//! IH23 (p2 pentagon) — the 1-isohedral pentagon tiling on the V3.3.3.4.4 vertex config (net
//! [33.42], dual: the elongated triangular), wallpaper group p2, centered lattice, two aspects,
//! 5-vertex prototile, 4 edge orbits (S, S, J, S — S mirror-symmetric, J freeform). 4 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih23,
    id: "ih23-p2-pentagon",
    name: "IH23 pentagon (p2)",
    description: "IH23 incidence symbol\nKaplan isohedral template IH23 — the 1-isohedral pentagon tiling on the \
                  V3.3.3.4.4 vertex config (net [33.42], dual: the elongated triangular), \
                  wallpaper group p2, centered lattice, two aspects, 5-vertex prototile, 4 edge \
                  orbits (S, S, J, S — S mirror-symmetric, J freeform). 4 freeform parameter(s) \
                  pinned as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::P2,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH23; p2, 4 edge orbits (S, S, J, S)",
    prefix: "ih23",
    params: [
        ("p1", "ih23-p1", 1.0, 0.230769230769),
        ("p2", "ih23-p2", 1.0, 0.5),
        ("p3", "ih23-p3", 1.0, 0.225335752741),
        ("p4", "ih23-p4", 1.0, 0.5),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 50), ((1, "rev"), 40), ((2, "rev"), 80), ((3, "rev"), 40)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 2)])), (1, BTreeMap::from([("ROT", 2)])), (2, BTreeMap::from([("ID", 4)])), (3, BTreeMap::from([("ROT", 2)]))]),
        names: (ih23_covers_region, ih23_rotated_scaled, ih23_deterministic, ih23_covers_exactly_once, ih23_shared_edge_identity, ih23_aspect_symmetry, ih23_orbit_d_census, ih23_pinned_transcription_spot_check),
        extras: {
        },
    }
}
