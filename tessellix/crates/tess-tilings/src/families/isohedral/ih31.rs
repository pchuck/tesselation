//! IH31 (p6 quadrilateral) — the 1-isohedral quadrilateral tiling on the V3.4.6.4 vertex config
//! (net [3.4.6.4], dual: the rhombitrihexagonal), wallpaper group p6, hexagonal lattice, six
//! aspects, 4-vertex prototile, 2 edge orbits (J, J — J freeform). No shape freedom (np=0): the
//! vertex set is pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih31,
    id: "ih31-p6-quadrilateral",
    name: "IH31 quadrilateral (p6)",
    description: "IH31 incidence symbol\nKaplan isohedral template IH31 — the 1-isohedral quadrilateral tiling on the \
                  V3.4.6.4 vertex config (net [3.4.6.4], dual: the rhombitrihexagonal), \
                  wallpaper group p6, hexagonal lattice, six aspects, 4-vertex prototile, 2 edge \
                  orbits (J, J — J freeform). No shape freedom (np=0): the vertex set is pinned \
                  exact and the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P6,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH31; p6, 2 J edge orbits; np=0",
    prefix: "ih31",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 224), ((1, "rev"), 300)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 12)])), (1, BTreeMap::from([("ID", 12)]))]),
        names: (ih31_covers_region, ih31_rotated_scaled, ih31_deterministic, ih31_covers_exactly_once, ih31_shared_edge_identity, ih31_aspect_symmetry, ih31_orbit_d_census, ih31_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih31_np0_engine_path_smoke, "ih31", 6, 16);
        },
    }
}
