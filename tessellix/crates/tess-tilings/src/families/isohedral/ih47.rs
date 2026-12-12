//! IH47 (p2 quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group p2, rectangular lattice, two aspects, 4-vertex
//! prototile, 3 edge orbits (J, S, S — J freeform, S mirror-symmetric). 2 freeform parameter(s)
//! pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih47,
    id: "ih47-p2-quadrilateral",
    name: "IH47 quadrilateral (p2)",
    description: "IH47 incidence symbol\nKaplan isohedral template IH47 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p2, \
                  rectangular lattice, two aspects, 4-vertex prototile, 3 edge orbits (J, S, S — \
                  J freeform, S mirror-symmetric). 2 freeform parameter(s) pinned as exact \
                  decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::P2,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH47; p2, 3 edge orbits (J, S, S)",
    prefix: "ih47",
    params: [
        ("p1", "ih47-p1", 1.0, 0.230769230769),
        ("p2", "ih47-p2", 1.0, 0.5),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80), ((1, "rev"), 50), ((2, "rev"), 40)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ROT", 2)])), (2, BTreeMap::from([("ROT", 2)]))]),
        names: (ih47_covers_region, ih47_rotated_scaled, ih47_deterministic, ih47_covers_exactly_once, ih47_shared_edge_identity, ih47_aspect_symmetry, ih47_orbit_d_census, ih47_pinned_transcription_spot_check),
        extras: {
        },
    }
}
