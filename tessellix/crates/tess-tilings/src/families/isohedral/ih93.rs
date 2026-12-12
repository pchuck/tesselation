//! IH93 (p6m triangle) — the 1-isohedral triangle tiling on the V6.6.6 vertex config (net [63],
//! dual: the hexagonal), wallpaper group p6m, hexagonal lattice, two aspects, 3-vertex
//! prototile, 1 edge orbit (I — I straight (baseline)). No shape freedom (np=0): the vertex set
//! is pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih93,
    id: "ih93-p6m-triangle",
    name: "IH93 triangle (p6m)",
    description: "IH93 incidence symbol\nKaplan isohedral template IH93 — the 1-isohedral triangle tiling on the V6.6.6 \
                  vertex config (net [63], dual: the hexagonal), wallpaper group p6m, hexagonal \
                  lattice, two aspects, 3-vertex prototile, 1 edge orbit (I — I straight \
                  (baseline)). No shape freedom (np=0): the vertex set is pinned exact and the \
                  declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P6m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH93; p6m, 1 I edge orbit; np=0",
    prefix: "ih93",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 130)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 6)]))]),
        names: (ih93_covers_region, ih93_rotated_scaled, ih93_deterministic, ih93_covers_exactly_once, ih93_shared_edge_identity, ih93_aspect_symmetry, ih93_orbit_d_census, ih93_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih93_np0_engine_path_smoke, "ih93", 2, 3);
        },
    }
}
