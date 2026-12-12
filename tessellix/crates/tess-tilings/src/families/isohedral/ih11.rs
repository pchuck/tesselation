//! IH11 (p6 hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group p6, hexagonal lattice, one aspect, 6-vertex
//! prototile, 1 edge orbit (S — S mirror-symmetric). No shape freedom (np=0): the vertex set is
//! pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih11,
    id: "ih11-p6-hexagon",
    name: "IH11 hexagon (p6)",
    description: "IH11 incidence symbol\nKaplan isohedral template IH11 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  p6, hexagonal lattice, one aspect, 6-vertex prototile, 1 edge orbit (S — S \
                  mirror-symmetric). No shape freedom (np=0): the vertex set is pinned exact and \
                  the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P6,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH11; p6, 1 S edge orbit; np=0",
    prefix: "ih11",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 112)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 6)]))]),
        names: (ih11_covers_region, ih11_rotated_scaled, ih11_deterministic, ih11_covers_exactly_once, ih11_shared_edge_identity, ih11_aspect_symmetry, ih11_orbit_d_census, ih11_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih11_np0_engine_path_smoke, "ih11", 1, 30);
        },
    }
}
