//! IH44 (pg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group pg, rectangular lattice, two aspects, 4-vertex
//! prototile, 2 edge orbits (J, J — J freeform). 2 freeform parameter(s) pinned as exact
//! decimals of the fitted Tactile defaults (v2-searched pin).

isohedral_instance! {
    data_ih44,
    id: "ih44-pg-quadrilateral",
    name: "IH44 quadrilateral (pg)",
    description: "IH44 incidence symbol\nKaplan isohedral template IH44 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pg, \
                  rectangular lattice, two aspects, 4-vertex prototile, 2 edge orbits (J, J — J \
                  freeform). 2 freeform parameter(s) pinned as exact decimals of the fitted \
                  Tactile defaults (v2-searched pin).",
    group: WallpaperGroup::Pg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH44; pg, 2 J edge orbits",
    prefix: "ih44",
    params: [
        ("p1", "ih44-p1", 1.0, 0.625),
        ("p2", "ih44-p2", 1.0, 0.727564102564),
    ],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 90), ((1, "fwd"), 72)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ID", 4)]))]),
        names: (ih44_covers_region, ih44_rotated_scaled, ih44_deterministic, ih44_covers_exactly_once, ih44_shared_edge_identity, ih44_aspect_symmetry, ih44_orbit_d_census, ih44_pinned_transcription_spot_check),
        extras: {
        },
    }
}
