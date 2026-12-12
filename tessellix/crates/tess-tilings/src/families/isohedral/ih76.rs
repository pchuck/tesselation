//! IH76 (p4m quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group p4m, square lattice, one aspect,
//! 4-vertex prototile, 1 edge orbit (I — I straight (baseline)). No shape freedom (np=0): the
//! vertex set is pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih76,
    id: "ih76-p4m-quadrilateral",
    name: "IH76 quadrilateral (p4m)",
    description: "IH76 incidence symbol\nKaplan isohedral template IH76 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p4m, \
                  square lattice, one aspect, 4-vertex prototile, 1 edge orbit (I — I straight \
                  (baseline)). No shape freedom (np=0): the vertex set is pinned exact and the \
                  declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P4m,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH76; p4m, 1 I edge orbit; np=0",
    prefix: "ih76",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)]))]),
        names: (ih76_covers_region, ih76_rotated_scaled, ih76_deterministic, ih76_covers_exactly_once, ih76_shared_edge_identity, ih76_aspect_symmetry, ih76_orbit_d_census, ih76_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih76_np0_engine_path_smoke, "ih76", 1, 4);
        },
    }
}
