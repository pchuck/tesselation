//! IH57 (p2 quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group p2, rectangular lattice, one aspect, 4-vertex
//! prototile, 2 edge orbits (S, S — S mirror-symmetric). 2 freeform parameter(s) pinned as
//! exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih57,
    id: "ih57-p2-quadrilateral",
    name: "IH57 quadrilateral (p2)",
    description: "IH57 incidence symbol\nKaplan isohedral template IH57 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p2, \
                  rectangular lattice, one aspect, 4-vertex prototile, 2 edge orbits (S, S — S \
                  mirror-symmetric). 2 freeform parameter(s) pinned as exact decimals of the \
                  fitted Tactile defaults.",
    group: WallpaperGroup::P2,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH57; p2, 2 S edge orbits",
    prefix: "ih57",
    params: [
        ("p1", "ih57-p1", 1.0, 0.230769230769),
        ("p2", "ih57-p2", 1.0, 0.5),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 40), ((1, "rev"), 40)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 2)])), (1, BTreeMap::from([("ROT", 2)]))]),
        names: (ih57_covers_region, ih57_rotated_scaled, ih57_deterministic, ih57_covers_exactly_once, ih57_shared_edge_identity, ih57_aspect_symmetry, ih57_orbit_d_census, ih57_pinned_transcription_spot_check),
        extras: {
        },
    }
}
