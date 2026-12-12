//! IH82 (p4m triangle) — the 1-isohedral triangle tiling on the V4.8.8 vertex config (net
//! [4.82], dual: the truncated square), wallpaper group p4m, square lattice, four aspects,
//! 3-vertex prototile, 2 edge orbits (I, I — I straight (baseline)). No shape freedom (np=0):
//! the vertex set is pinned exact and the declared parameters reduce to the two shared view
//! params.

isohedral_instance! {
    data_ih82,
    id: "ih82-p4m-triangle",
    name: "IH82 triangle (p4m)",
    description: "IH82 incidence symbol\nKaplan isohedral template IH82 — the 1-isohedral triangle tiling on the V4.8.8 \
                  vertex config (net [4.82], dual: the truncated square), wallpaper group p4m, \
                  square lattice, four aspects, 3-vertex prototile, 2 edge orbits (I, I — I \
                  straight (baseline)). No shape freedom (np=0): the vertex set is pinned exact \
                  and the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P4m,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH82; p4m, 2 I edge orbits; np=0",
    prefix: "ih82",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 200), ((1, "rev"), 80)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROFL", 8)])), (1, BTreeMap::from([("ROT", 4)]))]),
        names: (ih82_covers_region, ih82_rotated_scaled, ih82_deterministic, ih82_covers_exactly_once, ih82_shared_edge_identity, ih82_aspect_symmetry, ih82_orbit_d_census, ih82_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih82_np0_engine_path_smoke, "ih82", 4, 3);
        },
    }
}
