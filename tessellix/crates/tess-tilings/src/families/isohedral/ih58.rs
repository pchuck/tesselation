//! IH58 (pmg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group pmg, rectangular lattice, two aspects,
//! 4-vertex prototile, 2 edge orbits (S, I — S mirror-symmetric, I straight (baseline)). 2
//! freeform parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih58,
    id: "ih58-pmg-quadrilateral",
    name: "IH58 quadrilateral (pmg)",
    description: "IH58 incidence symbol\nKaplan isohedral template IH58 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pmg, \
                  rectangular lattice, two aspects, 4-vertex prototile, 2 edge orbits (S, I — S \
                  mirror-symmetric, I straight (baseline)). 2 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pmg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH58; pmg, 2 edge orbits (S, I)",
    prefix: "ih58",
    params: [
        ("p1", "ih58-p1", 1.0, 0.230769230769),
        ("p2", "ih58-p2", 1.0, 0.5),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80), ((1, "fwd"), 90)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ROFL", 4)]))]),
        names: (ih58_covers_region, ih58_rotated_scaled, ih58_deterministic, ih58_covers_exactly_once, ih58_shared_edge_identity, ih58_aspect_symmetry, ih58_orbit_d_census, ih58_pinned_transcription_spot_check),
        extras: {
        },
    }
}
