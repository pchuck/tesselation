//! IH51 (pgg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group pgg, rectangular lattice, four aspects,
//! 4-vertex prototile, 3 edge orbits (J, S, S — J freeform, S mirror-symmetric). 3 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih51,
    id: "ih51-pgg-quadrilateral",
    name: "IH51 quadrilateral (pgg)",
    description: "IH51 incidence symbol\nKaplan isohedral template IH51 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pgg, \
                  rectangular lattice, four aspects, 4-vertex prototile, 3 edge orbits (J, S, S \
                  — J freeform, S mirror-symmetric). 3 freeform parameter(s) pinned as exact \
                  decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pgg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH51; pgg, 3 edge orbits (J, S, S)",
    prefix: "ih51",
    params: [
        ("p1", "ih51-p1", 1.0, 0.5),
        ("p2", "ih51-p2", 1.0, 0.5),
        ("p3", "ih51-p3", 1.0, 0.6),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 180), ((1, "rev"), 90), ((2, "rev"), 90)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)])), (1, BTreeMap::from([("ROT", 4)])), (2, BTreeMap::from([("ROT", 4)]))]),
        names: (ih51_covers_region, ih51_rotated_scaled, ih51_deterministic, ih51_covers_exactly_once, ih51_shared_edge_identity, ih51_aspect_symmetry, ih51_orbit_d_census, ih51_pinned_transcription_spot_check),
        extras: {
        },
    }
}
