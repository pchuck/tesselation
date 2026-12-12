//! IH62 (p4 quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group p4, square lattice, one aspect, 4-vertex
//! prototile, 1 edge orbit (S — S mirror-symmetric). No shape freedom (np=0): the vertex set is
//! pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih62,
    id: "ih62-p4-quadrilateral",
    name: "IH62 quadrilateral (p4)",
    description: "IH62 incidence symbol\nKaplan isohedral template IH62 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p4, \
                  square lattice, one aspect, 4-vertex prototile, 1 edge orbit (S — S \
                  mirror-symmetric). No shape freedom (np=0): the vertex set is pinned exact and \
                  the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P4,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH62; p4, 1 S edge orbit; np=0",
    prefix: "ih62",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)]))]),
        names: (ih62_covers_region, ih62_rotated_scaled, ih62_deterministic, ih62_covers_exactly_once, ih62_shared_edge_identity, ih62_aspect_symmetry, ih62_orbit_d_census, ih62_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih62_np0_engine_path_smoke, "ih62", 1, 20);
        },
    }
}
