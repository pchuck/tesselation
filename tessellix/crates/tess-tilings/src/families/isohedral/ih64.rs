//! IH64 (pm quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group pm, rectangular lattice, one aspect, 4-vertex
//! prototile, 2 edge orbits (U, I — U rotationally-paired, I straight (baseline)). 1 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih64,
    id: "ih64-pm-quadrilateral",
    name: "IH64 quadrilateral (pm)",
    description: "IH64 incidence symbol\nKaplan isohedral template IH64 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pm, \
                  rectangular lattice, one aspect, 4-vertex prototile, 2 edge orbits (U, I — U \
                  rotationally-paired, I straight (baseline)). 1 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pm,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH64; pm, 2 edge orbits (U, I)",
    prefix: "ih64",
    params: [
        ("p1", "ih64-p1", 1.0, 0.230769230769),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 40), ((1, "rev"), 40)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 2)])), (1, BTreeMap::from([("ROFL", 2)]))]),
        names: (ih64_covers_region, ih64_rotated_scaled, ih64_deterministic, ih64_covers_exactly_once, ih64_shared_edge_identity, ih64_aspect_symmetry, ih64_orbit_d_census, ih64_pinned_transcription_spot_check),
        extras: {
        },
    }
}
