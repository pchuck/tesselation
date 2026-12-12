//! IH43 (pg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group pg, rectangular lattice, two aspects, 4-vertex
//! prototile, 2 edge orbits (J, J — J freeform). 2 freeform parameter(s) pinned as exact
//! decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih43,
    id: "ih43-pg-quadrilateral",
    name: "IH43 quadrilateral (pg)",
    description: "IH43 incidence symbol\nKaplan isohedral template IH43 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pg, \
                  rectangular lattice, two aspects, 4-vertex prototile, 2 edge orbits (J, J — J \
                  freeform). 2 freeform parameter(s) pinned as exact decimals of the fitted \
                  Tactile defaults.",
    group: WallpaperGroup::Pg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH43; pg, 2 J edge orbits",
    prefix: "ih43",
    params: [
        ("p1", "ih43-p1", 1.0, 0.230769230769),
        ("p2", "ih43-p2", 1.0, 0.5),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80), ((1, "fwd"), 90)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ID", 4)]))]),
        names: (ih43_covers_region, ih43_rotated_scaled, ih43_deterministic, ih43_covers_exactly_once, ih43_shared_edge_identity, ih43_aspect_symmetry, ih43_orbit_d_census, ih43_pinned_transcription_spot_check),
        extras: {
        },
    }
}
