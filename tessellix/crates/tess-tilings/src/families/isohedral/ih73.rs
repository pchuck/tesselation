//! IH73 (p4g quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group p4g, square lattice, two aspects,
//! 4-vertex prototile, 1 edge orbit (U — U rotationally-paired). No shape freedom (np=0): the
//! vertex set is pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih73,
    id: "ih73-p4g-quadrilateral",
    name: "IH73 quadrilateral (p4g)",
    description: "IH73 incidence symbol\nKaplan isohedral template IH73 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p4g, \
                  square lattice, two aspects, 4-vertex prototile, 1 edge orbit (U — U \
                  rotationally-paired). No shape freedom (np=0): the vertex set is pinned exact \
                  and the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P4g,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH73; p4g, 1 U edge orbit; np=0",
    prefix: "ih73",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 162)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)]))]),
        names: (ih73_covers_region, ih73_rotated_scaled, ih73_deterministic, ih73_covers_exactly_once, ih73_shared_edge_identity, ih73_aspect_symmetry, ih73_orbit_d_census, ih73_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih73_np0_engine_path_smoke, "ih73", 2, 16);
        },
    }
}
