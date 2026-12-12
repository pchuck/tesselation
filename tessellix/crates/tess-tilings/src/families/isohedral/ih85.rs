//! IH85 (pmg triangle) — the 1-isohedral triangle tiling on the V6.6.6 vertex config (net [63],
//! dual: the hexagonal), wallpaper group pmg, rectangular lattice, four aspects, 3-vertex
//! prototile, 3 edge orbits (I, S, S — I straight (baseline), S mirror-symmetric). 2 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih85,
    id: "ih85-pmg-triangle",
    name: "IH85 triangle (pmg)",
    description: "IH85 incidence symbol\nKaplan isohedral template IH85 — the 1-isohedral triangle tiling on the V6.6.6 \
                  vertex config (net [63], dual: the hexagonal), wallpaper group pmg, \
                  rectangular lattice, four aspects, 3-vertex prototile, 3 edge orbits (I, S, S \
                  — I straight (baseline), S mirror-symmetric). 2 freeform parameter(s) pinned \
                  as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pmg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH85; pmg, 3 edge orbits (I, S, S)",
    prefix: "ih85",
    params: [
        ("p1", "ih85-p1", 1.0, 0.5),
        ("p2", "ih85-p2", 1.0, 0.196416770201),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 90), ((1, "rev"), 100), ((2, "rev"), 80)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROFL", 4)])), (1, BTreeMap::from([("ROT", 4)])), (2, BTreeMap::from([("ROT", 4)]))]),
        names: (ih85_covers_region, ih85_rotated_scaled, ih85_deterministic, ih85_covers_exactly_once, ih85_shared_edge_identity, ih85_aspect_symmetry, ih85_orbit_d_census, ih85_pinned_transcription_spot_check),
        extras: {
        },
    }
}
