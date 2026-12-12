//! IH13 (pmg hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group pmg, rectangular lattice, two aspects, 6-vertex
//! prototile, 3 edge orbits (U, S, S — U rotationally-paired, S mirror-symmetric). 3 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih13,
    id: "ih13-pmg-hexagon",
    name: "IH13 hexagon (pmg)",
    description: "IH13 incidence symbol\nKaplan isohedral template IH13 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  pmg, rectangular lattice, two aspects, 6-vertex prototile, 3 edge orbits (U, \
                  S, S — U rotationally-paired, S mirror-symmetric). 3 freeform parameter(s) \
                  pinned as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pmg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH13; pmg, 3 edge orbits (U, S, S)",
    prefix: "ih13",
    params: [
        ("p1", "ih13-p1", 1.0, 0.12239750492),
        ("p2", "ih13-p2", 1.0, 0.225335752741),
        ("p3", "ih13-p3", 1.0, 0.5),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80), ((1, "rev"), 90), ((2, "rev"), 72)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ROT", 4)])), (2, BTreeMap::from([("ROT", 4)]))]),
        names: (ih13_covers_region, ih13_rotated_scaled, ih13_deterministic, ih13_covers_exactly_once, ih13_shared_edge_identity, ih13_aspect_symmetry, ih13_orbit_d_census, ih13_pinned_transcription_spot_check),
        extras: {
        },
    }
}
