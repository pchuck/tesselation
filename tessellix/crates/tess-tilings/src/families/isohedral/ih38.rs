//! IH38 (p31m triangle) — the 1-isohedral triangle tiling on the V3.12.12 vertex config (net
//! [3.122], dual: the truncated hexagonal), wallpaper group p31m, hexagonal lattice, six
//! aspects, 3-vertex prototile, 2 edge orbits (J, I — J freeform, I straight (baseline)). No
//! shape freedom (np=0): the vertex set is pinned exact and the declared parameters reduce to
//! the two shared view params.

isohedral_instance! {
    data_ih38,
    id: "ih38-p31m-triangle",
    name: "IH38 triangle (p31m)",
    description: "IH38 incidence symbol\nKaplan isohedral template IH38 — the 1-isohedral triangle tiling on the \
                  V3.12.12 vertex config (net [3.122], dual: the truncated hexagonal), wallpaper \
                  group p31m, hexagonal lattice, six aspects, 3-vertex prototile, 2 edge orbits \
                  (J, I — J freeform, I straight (baseline)). No shape freedom (np=0): the \
                  vertex set is pinned exact and the declared parameters reduce to the two \
                  shared view params.",
    group: WallpaperGroup::P31m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH38; p31m, 2 edge orbits (J, I); np=0",
    prefix: "ih38",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 300), ((1, "fwd"), 122)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 12)])), (1, BTreeMap::from([("ROFL", 6)]))]),
        names: (ih38_covers_region, ih38_rotated_scaled, ih38_deterministic, ih38_covers_exactly_once, ih38_shared_edge_identity, ih38_aspect_symmetry, ih38_orbit_d_census, ih38_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih38_np0_engine_path_smoke, "ih38", 6, 9);
        },
    }
}
