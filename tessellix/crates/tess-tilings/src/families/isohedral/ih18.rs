//! IH18 (p31m hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group p31m, hexagonal lattice, one aspect, 6-vertex
//! prototile, 1 edge orbit (U — U rotationally-paired). No shape freedom (np=0): the vertex set
//! is pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih18,
    id: "ih18-p31m-hexagon",
    name: "IH18 hexagon (p31m)",
    description: "IH18 incidence symbol\nKaplan isohedral template IH18 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  p31m, hexagonal lattice, one aspect, 6-vertex prototile, 1 edge orbit (U — U \
                  rotationally-paired). No shape freedom (np=0): the vertex set is pinned exact \
                  and the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P31m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH18; p31m, 1 U edge orbit; np=0",
    prefix: "ih18",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 112)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 6)]))]),
        names: (ih18_covers_region, ih18_rotated_scaled, ih18_deterministic, ih18_covers_exactly_once, ih18_shared_edge_identity, ih18_aspect_symmetry, ih18_orbit_d_census, ih18_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih18_np0_engine_path_smoke, "ih18", 1, 24);
        },
    }
}
