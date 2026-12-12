//! IH56 (p4g quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group p4g, square lattice, eight aspects,
//! 4-vertex prototile, 3 edge orbits (J, I, I — J freeform, I straight (baseline)). 1 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih56,
    id: "ih56-p4g-quadrilateral",
    name: "IH56 quadrilateral (p4g)",
    description: "IH56 incidence symbol\nKaplan isohedral template IH56 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p4g, \
                  square lattice, eight aspects, 4-vertex prototile, 3 edge orbits (J, I, I — J \
                  freeform, I straight (baseline)). 1 freeform parameter(s) pinned as exact \
                  decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::P4g,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH56; p4g, 3 edge orbits (J, I, I)",
    prefix: "ih56",
    params: [
        ("p1", "ih56-p1", 1.0, 0.5),
    ],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 400), ((1, "fwd"), 162), ((2, "fwd"), 162)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 16)])), (1, BTreeMap::from([("ROFL", 8)])), (2, BTreeMap::from([("ROFL", 8)]))]),
        names: (ih56_covers_region, ih56_rotated_scaled, ih56_deterministic, ih56_covers_exactly_once, ih56_shared_edge_identity, ih56_aspect_symmetry, ih56_orbit_d_census, ih56_pinned_transcription_spot_check),
        extras: {
        },
    }
}
