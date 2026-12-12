//! IH53 (pgg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group pgg, rectangular lattice, four aspects,
//! 4-vertex prototile, 3 edge orbits (J, S, S — J freeform, S mirror-symmetric). 3 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih53,
    id: "ih53-pgg-quadrilateral",
    name: "IH53 quadrilateral (pgg)",
    description: "IH53 incidence symbol\nKaplan isohedral template IH53 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pgg, \
                  rectangular lattice, four aspects, 4-vertex prototile, 3 edge orbits (J, S, S \
                  — J freeform, S mirror-symmetric). 3 freeform parameter(s) pinned as exact \
                  decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pgg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH53; pgg, 3 edge orbits (J, S, S)",
    prefix: "ih53",
    params: [
        ("p1", "ih53-p1", 1.0, 0.5),
        ("p2", "ih53-p2", 1.0, 0.102564102564),
        ("p3", "ih53-p3", 1.0, 0.102564102564),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 180), ((1, "rev"), 82), ((2, "rev"), 64)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)])), (1, BTreeMap::from([("ROT", 4)])), (2, BTreeMap::from([("ROT", 4)]))]),
        names: (ih53_covers_region, ih53_rotated_scaled, ih53_deterministic, ih53_covers_exactly_once, ih53_shared_edge_identity, ih53_aspect_symmetry, ih53_orbit_d_census, ih53_pinned_transcription_spot_check),
        extras: {
        },
    }
}
