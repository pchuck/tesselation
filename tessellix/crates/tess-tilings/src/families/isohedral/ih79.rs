//! IH79 (p4 triangle) — the 1-isohedral triangle tiling on the V4.8.8 vertex config (net
//! [4.82], dual: the truncated square), wallpaper group p4, square lattice, four aspects,
//! 3-vertex prototile, 2 edge orbits (J, S — J freeform, S mirror-symmetric). No shape freedom
//! (np=0): the vertex set is pinned exact and the declared parameters reduce to the two shared
//! view params.

isohedral_instance! {
    data_ih79,
    id: "ih79-p4-triangle",
    name: "IH79 triangle (p4)",
    description: "IH79 incidence symbol\nKaplan isohedral template IH79 — the 1-isohedral triangle tiling on the V4.8.8 \
                  vertex config (net [4.82], dual: the truncated square), wallpaper group p4, \
                  square lattice, four aspects, 3-vertex prototile, 2 edge orbits (J, S — J \
                  freeform, S mirror-symmetric). No shape freedom (np=0): the vertex set is \
                  pinned exact and the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P4,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH79; p4, 2 edge orbits (J, S); np=0",
    prefix: "ih79",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 200), ((1, "rev"), 80)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)])), (1, BTreeMap::from([("ROT", 4)]))]),
        names: (ih79_covers_region, ih79_rotated_scaled, ih79_deterministic, ih79_covers_exactly_once, ih79_shared_edge_identity, ih79_aspect_symmetry, ih79_orbit_d_census, ih79_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih79_np0_engine_path_smoke, "ih79", 4, 13);
        },
    }
}
