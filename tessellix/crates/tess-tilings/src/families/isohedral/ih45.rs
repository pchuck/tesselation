//! IH45 (cm quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group cm, centered lattice, two aspects, 4-vertex
//! prototile, 3 edge orbits (J, I, I — J freeform, I straight (baseline)). 2 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih45,
    id: "ih45-cm-quadrilateral",
    name: "IH45 quadrilateral (cm)",
    description: "IH45 incidence symbol\nKaplan isohedral template IH45 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group cm, \
                  centered lattice, two aspects, 4-vertex prototile, 3 edge orbits (J, I, I — J \
                  freeform, I straight (baseline)). 2 freeform parameter(s) pinned as exact \
                  decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Cm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH45; cm, 3 edge orbits (J, I, I)",
    prefix: "ih45",
    params: [
        ("p1", "ih45-p1", 1.0, 0.230769230769),
        ("p2", "ih45-p2", 1.0, 0.869565217391),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 90), ((1, "fwd"), 40), ((2, "fwd"), 32)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ROFL", 2)])), (2, BTreeMap::from([("ROFL", 2)]))]),
        names: (ih45_covers_region, ih45_rotated_scaled, ih45_deterministic, ih45_covers_exactly_once, ih45_shared_edge_identity, ih45_aspect_symmetry, ih45_orbit_d_census, ih45_pinned_transcription_spot_check),
        extras: {
        },
    }
}
