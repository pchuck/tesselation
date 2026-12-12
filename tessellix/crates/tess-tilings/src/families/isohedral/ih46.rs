//! IH46 (p2 quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group p2, oblique lattice, two aspects, 4-vertex
//! prototile, 4 edge orbits (S, S, S, S — S mirror-symmetric). 4 freeform parameter(s) pinned
//! as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih46,
    id: "ih46-p2-quadrilateral",
    name: "IH46 quadrilateral (p2)",
    description: "IH46 incidence symbol\nKaplan isohedral template IH46 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p2, \
                  oblique lattice, two aspects, 4-vertex prototile, 4 edge orbits (S, S, S, S — \
                  S mirror-symmetric). 4 freeform parameter(s) pinned as exact decimals of the \
                  fitted Tactile defaults.",
    group: WallpaperGroup::P2,
    lattice: LatticeKind::Oblique,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH46; p2, 4 S edge orbits",
    prefix: "ih46",
    params: [
        ("p1", "ih46-p1", 1.0, 0.5),
        ("p2", "ih46-p2", 1.0, 0.230769230769),
        ("p3", "ih46-p3", 1.0, 0.5),
        ("p4", "ih46-p4", 1.0, 0.5),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 50), ((1, "rev"), 40), ((2, "rev"), 40), ((3, "rev"), 32)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 2)])), (1, BTreeMap::from([("ROT", 2)])), (2, BTreeMap::from([("ROT", 2)])), (3, BTreeMap::from([("ROT", 2)]))]),
        names: (ih46_covers_region, ih46_rotated_scaled, ih46_deterministic, ih46_covers_exactly_once, ih46_shared_edge_identity, ih46_aspect_symmetry, ih46_orbit_d_census, ih46_pinned_transcription_spot_check),
        extras: {
        },
    }
}
