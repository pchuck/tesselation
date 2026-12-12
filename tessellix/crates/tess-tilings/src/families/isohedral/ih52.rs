//! IH52 (pgg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group pgg, rectangular lattice, four aspects,
//! 4-vertex prototile, 2 edge orbits (J, J — J freeform). 1 freeform parameter(s) pinned as
//! exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih52,
    id: "ih52-pgg-quadrilateral",
    name: "IH52 quadrilateral (pgg)",
    description: "IH52 incidence symbol\nKaplan isohedral template IH52 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pgg, \
                  rectangular lattice, four aspects, 4-vertex prototile, 2 edge orbits (J, J — J \
                  freeform). 1 freeform parameter(s) pinned as exact decimals of the fitted \
                  Tactile defaults.",
    group: WallpaperGroup::Pgg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH52; pgg, 2 J edge orbits",
    prefix: "ih52",
    params: [
        ("p1", "ih52-p1", 1.0, 0.230769230769),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 180), ((1, "fwd"), 180)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)])), (1, BTreeMap::from([("ID", 8)]))]),
        names: (ih52_covers_region, ih52_rotated_scaled, ih52_deterministic, ih52_covers_exactly_once, ih52_shared_edge_identity, ih52_aspect_symmetry, ih52_orbit_d_census, ih52_pinned_transcription_spot_check),
        extras: {
        },
    }
}
