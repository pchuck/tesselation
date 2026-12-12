//! IH71 (p4g quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group p4g, square lattice, four aspects,
//! 4-vertex prototile, 1 edge orbit (J — J freeform). No shape freedom (np=0): the vertex set
//! is pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih71,
    id: "ih71-p4g-quadrilateral",
    name: "IH71 quadrilateral (p4g)",
    description: "IH71 incidence symbol\nKaplan isohedral template IH71 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p4g, \
                  square lattice, four aspects, 4-vertex prototile, 1 edge orbit (J — J \
                  freeform). No shape freedom (np=0): the vertex set is pinned exact and the \
                  declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P4g,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH71; p4g, 1 J edge orbit; np=0",
    prefix: "ih71",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 360)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 16)]))]),
        names: (ih71_covers_region, ih71_rotated_scaled, ih71_deterministic, ih71_covers_exactly_once, ih71_shared_edge_identity, ih71_aspect_symmetry, ih71_orbit_d_census, ih71_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih71_np0_engine_path_smoke, "ih71", 4, 16);
        },
    }
}
