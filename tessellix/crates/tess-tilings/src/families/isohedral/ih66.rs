//! IH66 (pmg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group pmg, rectangular lattice, two aspects,
//! 4-vertex prototile, 2 edge orbits (U, S — U rotationally-paired, S mirror-symmetric). 1
//! freeform parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih66,
    id: "ih66-pmg-quadrilateral",
    name: "IH66 quadrilateral (pmg)",
    description: "IH66 incidence symbol\nKaplan isohedral template IH66 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pmg, \
                  rectangular lattice, two aspects, 4-vertex prototile, 2 edge orbits (U, S — U \
                  rotationally-paired, S mirror-symmetric). 1 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pmg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH66; pmg, 2 edge orbits (U, S)",
    prefix: "ih66",
    params: [
        ("p1", "ih66-p1", 1.0, 0.230769230769),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80), ((1, "rev"), 90)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ROT", 4)]))]),
        names: (ih66_covers_region, ih66_rotated_scaled, ih66_deterministic, ih66_covers_exactly_once, ih66_shared_edge_identity, ih66_aspect_symmetry, ih66_orbit_d_census, ih66_pinned_transcription_spot_check),
        extras: {
        },
    }
}
