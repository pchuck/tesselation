//! IH25 (pgg pentagon) — the 1-isohedral pentagon tiling on the V3.3.3.4.4 vertex config (net
//! [33.42], dual: the elongated triangular), wallpaper group pgg, rectangular lattice, four
//! aspects, 5-vertex prototile, 3 edge orbits (J, J, S — J freeform, S mirror-symmetric). 3
//! freeform parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih25,
    id: "ih25-pgg-pentagon",
    name: "IH25 pentagon (pgg)",
    description: "IH25 incidence symbol\nKaplan isohedral template IH25 — the 1-isohedral pentagon tiling on the \
                  V3.3.3.4.4 vertex config (net [33.42], dual: the elongated triangular), \
                  wallpaper group pgg, rectangular lattice, four aspects, 5-vertex prototile, 3 \
                  edge orbits (J, J, S — J freeform, S mirror-symmetric). 3 freeform \
                  parameter(s) pinned as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pgg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH25; pgg, 3 edge orbits (J, J, S)",
    prefix: "ih25",
    params: [
        ("p1", "ih25-p1", 1.0, 0.230769230769),
        ("p2", "ih25-p2", 1.0, 0.5),
        ("p3", "ih25-p3", 1.0, 0.225335752741),
    ],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 162), ((1, "rev"), 160), ((2, "rev"), 100)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)])), (1, BTreeMap::from([("ID", 8)])), (2, BTreeMap::from([("ROT", 4)]))]),
        names: (ih25_covers_region, ih25_rotated_scaled, ih25_deterministic, ih25_covers_exactly_once, ih25_shared_edge_identity, ih25_aspect_symmetry, ih25_orbit_d_census, ih25_pinned_transcription_spot_check),
        extras: {
        },
    }
}
