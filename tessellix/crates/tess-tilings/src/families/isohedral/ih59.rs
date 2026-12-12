//! IH59 (pgg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group pgg, rectangular lattice, two aspects,
//! 4-vertex prototile, 1 edge orbit (J — J freeform). 1 freeform parameter(s) pinned as exact
//! decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih59,
    id: "ih59-pgg-quadrilateral",
    name: "IH59 quadrilateral (pgg)",
    description: "IH59 incidence symbol\nKaplan isohedral template IH59 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pgg, \
                  rectangular lattice, two aspects, 4-vertex prototile, 1 edge orbit (J — J \
                  freeform). 1 freeform parameter(s) pinned as exact decimals of the fitted \
                  Tactile defaults.",
    group: WallpaperGroup::Pgg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH59; pgg, 1 J edge orbit",
    prefix: "ih59",
    params: [
        ("p1", "ih59-p1", 1.0, 0.105263157895),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 162)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)]))]),
        names: (ih59_covers_region, ih59_rotated_scaled, ih59_deterministic, ih59_covers_exactly_once, ih59_shared_edge_identity, ih59_aspect_symmetry, ih59_orbit_d_census, ih59_pinned_transcription_spot_check),
        extras: {
        },
    }
}
