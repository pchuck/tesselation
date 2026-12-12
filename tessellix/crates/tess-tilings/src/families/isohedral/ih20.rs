//! IH20 (p6m hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group p6m, hexagonal lattice, one aspect, 6-vertex
//! prototile, 1 edge orbit (I — I straight (baseline)). No shape freedom (np=0): the vertex set
//! is pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih20,
    id: "ih20-p6m-hexagon",
    name: "IH20 hexagon (p6m)",
    description: "IH20 incidence symbol\nKaplan isohedral template IH20 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  p6m, hexagonal lattice, one aspect, 6-vertex prototile, 1 edge orbit (I — I \
                  straight (baseline)). No shape freedom (np=0): the vertex set is pinned exact \
                  and the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P6m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH20; p6m, 1 I edge orbit; np=0",
    prefix: "ih20",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 112)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 6)]))]),
        names: (ih20_covers_region, ih20_rotated_scaled, ih20_deterministic, ih20_covers_exactly_once, ih20_shared_edge_identity, ih20_aspect_symmetry, ih20_orbit_d_census, ih20_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih20_np0_engine_path_smoke, "ih20", 1, 6);
        },
    }
}
