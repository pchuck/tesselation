//! IH78 (cmm triangle) — the 1-isohedral triangle tiling on the V4.8.8 vertex config (net
//! [4.82], dual: the truncated square), wallpaper group cmm, centered lattice, four aspects,
//! 3-vertex prototile, 3 edge orbits (I, S, I — I straight (baseline), S mirror-symmetric). 1
//! freeform parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih78,
    id: "ih78-cmm-triangle",
    name: "IH78 triangle (cmm)",
    description: "IH78 incidence symbol\nKaplan isohedral template IH78 — the 1-isohedral triangle tiling on the V4.8.8 \
                  vertex config (net [4.82], dual: the truncated square), wallpaper group cmm, \
                  centered lattice, four aspects, 3-vertex prototile, 3 edge orbits (I, S, I — I \
                  straight (baseline), S mirror-symmetric). 1 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Cmm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH78; cmm, 3 edge orbits (I, S, I)",
    prefix: "ih78",
    params: [
        ("p1", "ih78-p1", 1.0, 0.230769230769),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 72), ((1, "rev"), 100), ((2, "fwd"), 90)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROFL", 4)])), (1, BTreeMap::from([("ROT", 4)])), (2, BTreeMap::from([("ROFL", 4)]))]),
        names: (ih78_covers_region, ih78_rotated_scaled, ih78_deterministic, ih78_covers_exactly_once, ih78_shared_edge_identity, ih78_aspect_symmetry, ih78_orbit_d_census, ih78_pinned_transcription_spot_check),
        extras: {
        },
    }
}
