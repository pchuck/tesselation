//! IH40 (p6m triangle) — the 1-isohedral triangle tiling on the V3.12.12 vertex config (net
//! [3.122], dual: the truncated hexagonal), wallpaper group p6m, hexagonal lattice, six
//! aspects, 3-vertex prototile, 2 edge orbits (I, I — I straight (baseline)). No shape freedom
//! (np=0): the vertex set is pinned exact and the declared parameters reduce to the two shared
//! view params.

isohedral_instance! {
    data_ih40,
    id: "ih40-p6m-triangle",
    name: "IH40 triangle (p6m)",
    description: "IH40 incidence symbol\nKaplan isohedral template IH40 — the 1-isohedral triangle tiling on the \
                  V3.12.12 vertex config (net [3.122], dual: the truncated hexagonal), wallpaper \
                  group p6m, hexagonal lattice, six aspects, 3-vertex prototile, 2 edge orbits \
                  (I, I — I straight (baseline)). No shape freedom (np=0): the vertex set is \
                  pinned exact and the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P6m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH40; p6m, 2 I edge orbits; np=0",
    prefix: "ih40",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 300), ((1, "rev"), 130)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROFL", 12)])), (1, BTreeMap::from([("ROT", 6)]))]),
        names: (ih40_covers_region, ih40_rotated_scaled, ih40_deterministic, ih40_covers_exactly_once, ih40_shared_edge_identity, ih40_aspect_symmetry, ih40_orbit_d_census, ih40_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih40_np0_engine_path_smoke, "ih40", 6, 3);
        },
    }
}
