//! IH41 (p1 quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group p1, rectangular lattice, one aspect, 4-vertex
//! prototile, 2 edge orbits (J, J — J freeform). 2 freeform parameter(s) pinned as exact
//! decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih41,
    id: "ih41-p1-quadrilateral",
    name: "IH41 quadrilateral (p1)",
    description: "IH41 incidence symbol\nKaplan isohedral template IH41 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p1, \
                  rectangular lattice, one aspect, 4-vertex prototile, 2 edge orbits (J, J — J \
                  freeform). 2 freeform parameter(s) pinned as exact decimals of the fitted \
                  Tactile defaults.",
    group: WallpaperGroup::P1,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH41; p1, 2 J edge orbits",
    prefix: "ih41",
    params: [
        ("p1", "ih41-p1", 1.0, 0.230769230769),
        ("p2", "ih41-p2", 1.0, 0.5),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 40), ((1, "rev"), 40)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 2)])), (1, BTreeMap::from([("ID", 2)]))]),
        names: (ih41_covers_region, ih41_rotated_scaled, ih41_deterministic, ih41_covers_exactly_once, ih41_shared_edge_identity, ih41_aspect_symmetry, ih41_orbit_d_census, ih41_pinned_transcription_spot_check),
        extras: {
        },
    }
}
