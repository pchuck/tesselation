//! IH90 (p6 triangle) — the 1-isohedral triangle tiling on the V6.6.6 vertex config (net [63],
//! dual: the hexagonal), wallpaper group p6, hexagonal lattice, two aspects, 3-vertex
//! prototile, 1 edge orbit (S — S mirror-symmetric). No shape freedom (np=0): the vertex set is
//! pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih90,
    id: "ih90-p6-triangle",
    name: "IH90 triangle (p6)",
    description: "IH90 incidence symbol\nKaplan isohedral template IH90 — the 1-isohedral triangle tiling on the V6.6.6 \
                  vertex config (net [63], dual: the hexagonal), wallpaper group p6, hexagonal \
                  lattice, two aspects, 3-vertex prototile, 1 edge orbit (S — S \
                  mirror-symmetric). No shape freedom (np=0): the vertex set is pinned exact and \
                  the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P6,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH90; p6, 1 S edge orbit; np=0",
    prefix: "ih90",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 130)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 6)]))]),
        names: (ih90_covers_region, ih90_rotated_scaled, ih90_deterministic, ih90_covers_exactly_once, ih90_shared_edge_identity, ih90_aspect_symmetry, ih90_orbit_d_census, ih90_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih90_np0_engine_path_smoke, "ih90", 2, 15);
        },
    }
}
