//! IH68 (cm quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group cm, centered lattice, one aspect, 4-vertex
//! prototile, 1 edge orbit (J — J freeform). 1 freeform parameter(s) pinned as exact decimals
//! of the fitted Tactile defaults.

isohedral_instance! {
    data_ih68,
    id: "ih68-cm-quadrilateral",
    name: "IH68 quadrilateral (cm)",
    description: "IH68 incidence symbol\nKaplan isohedral template IH68 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group cm, \
                  centered lattice, one aspect, 4-vertex prototile, 1 edge orbit (J — J \
                  freeform). 1 freeform parameter(s) pinned as exact decimals of the fitted \
                  Tactile defaults.",
    group: WallpaperGroup::Cm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH68; cm, 1 J edge orbit",
    prefix: "ih68",
    params: [
        ("p1", "ih68-p1", 1.0, 0.105263157895),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)]))]),
        names: (ih68_covers_region, ih68_rotated_scaled, ih68_deterministic, ih68_covers_exactly_once, ih68_shared_edge_identity, ih68_aspect_symmetry, ih68_orbit_d_census, ih68_pinned_transcription_spot_check),
        extras: {
        },
    }
}
