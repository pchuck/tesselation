//! IH22 (cm pentagon) — the 1-isohedral pentagon tiling on the V3.3.3.4.4 vertex config (net
//! [33.42], dual: the elongated triangular), wallpaper group cm, centered lattice, two aspects,
//! 5-vertex prototile, 3 edge orbits (J, J, I — J freeform, I straight (baseline)). 3 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih22,
    id: "ih22-cm-pentagon",
    name: "IH22 pentagon (cm)",
    description: "IH22 incidence symbol\nKaplan isohedral template IH22 — the 1-isohedral pentagon tiling on the \
                  V3.3.3.4.4 vertex config (net [33.42], dual: the elongated triangular), \
                  wallpaper group cm, centered lattice, two aspects, 5-vertex prototile, 3 edge \
                  orbits (J, J, I — J freeform, I straight (baseline)). 3 freeform parameter(s) \
                  pinned as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Cm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH22; cm, 3 edge orbits (J, J, I)",
    prefix: "ih22",
    params: [
        ("p1", "ih22-p1", 1.0, 0.230769230769),
        ("p2", "ih22-p2", 1.0, 0.5),
        ("p3", "ih22-p3", 1.0, 0.225335752741),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 80), ((1, "rev"), 64), ((2, "fwd"), 50)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ID", 4)])), (2, BTreeMap::from([("ROFL", 2)]))]),
        names: (ih22_covers_region, ih22_rotated_scaled, ih22_deterministic, ih22_covers_exactly_once, ih22_shared_edge_identity, ih22_aspect_symmetry, ih22_orbit_d_census, ih22_pinned_transcription_spot_check),
        extras: {
        },
    }
}
