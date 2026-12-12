//! IH49 (pmg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group pmg, rectangular lattice, four aspects,
//! 4-vertex prototile, 4 edge orbits (I, S, I, S — I straight (baseline), S mirror-symmetric).
//! 3 freeform parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih49,
    id: "ih49-pmg-quadrilateral",
    name: "IH49 quadrilateral (pmg)",
    description: "IH49 incidence symbol\nKaplan isohedral template IH49 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pmg, \
                  rectangular lattice, four aspects, 4-vertex prototile, 4 edge orbits (I, S, I, \
                  S — I straight (baseline), S mirror-symmetric). 3 freeform parameter(s) pinned \
                  as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pmg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH49; pmg, 4 edge orbits (I, S, I, S)",
    prefix: "ih49",
    params: [
        ("p1", "ih49-p1", 1.0, 0.230769230769),
        ("p2", "ih49-p2", 1.0, 0.5),
        ("p3", "ih49-p3", 1.0, 0.230769230769),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 100), ((1, "rev"), 90), ((2, "fwd"), 80), ((3, "rev"), 72)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROFL", 4)])), (1, BTreeMap::from([("ROT", 4)])), (2, BTreeMap::from([("ROFL", 4)])), (3, BTreeMap::from([("ROT", 4)]))]),
        names: (ih49_covers_region, ih49_rotated_scaled, ih49_deterministic, ih49_covers_exactly_once, ih49_shared_edge_identity, ih49_aspect_symmetry, ih49_orbit_d_census, ih49_pinned_transcription_spot_check),
        extras: {
        },
    }
}
