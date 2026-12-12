//! IH81 (p4g triangle) — the 1-isohedral triangle tiling on the V4.8.8 vertex config (net
//! [4.82], dual: the truncated square), wallpaper group p4g, square lattice, eight aspects,
//! 3-vertex prototile, 2 edge orbits (J, I — J freeform, I straight (baseline)). No shape
//! freedom (np=0): the vertex set is pinned exact and the declared parameters reduce to the two
//! shared view params.

isohedral_instance! {
    data_ih81,
    id: "ih81-p4g-triangle",
    name: "IH81 triangle (p4g)",
    description: "IH81 incidence symbol\nKaplan isohedral template IH81 — the 1-isohedral triangle tiling on the V4.8.8 \
                  vertex config (net [4.82], dual: the truncated square), wallpaper group p4g, \
                  square lattice, eight aspects, 3-vertex prototile, 2 edge orbits (J, I — J \
                  freeform, I straight (baseline)). No shape freedom (np=0): the vertex set is \
                  pinned exact and the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P4g,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH81; p4g, 2 edge orbits (J, I); np=0",
    prefix: "ih81",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 400), ((1, "fwd"), 162)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 16)])), (1, BTreeMap::from([("ROFL", 8)]))]),
        names: (ih81_covers_region, ih81_rotated_scaled, ih81_deterministic, ih81_covers_exactly_once, ih81_shared_edge_identity, ih81_aspect_symmetry, ih81_orbit_d_census, ih81_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih81_np0_engine_path_smoke, "ih81", 8, 9);
        },
    }
}
