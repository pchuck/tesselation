//! IH88 (p6 triangle) — the 1-isohedral triangle tiling on the V6.6.6 vertex config (net [63],
//! dual: the hexagonal), wallpaper group p6, hexagonal lattice, six aspects, 3-vertex
//! prototile, 2 edge orbits (J, S — J freeform, S mirror-symmetric). No shape freedom (np=0):
//! the vertex set is pinned exact and the declared parameters reduce to the two shared view
//! params.

isohedral_instance! {
    data_ih88,
    id: "ih88-p6-triangle",
    name: "IH88 triangle (p6)",
    description: "IH88 incidence symbol\nKaplan isohedral template IH88 — the 1-isohedral triangle tiling on the V6.6.6 \
                  vertex config (net [63], dual: the hexagonal), wallpaper group p6, hexagonal \
                  lattice, six aspects, 3-vertex prototile, 2 edge orbits (J, S — J freeform, S \
                  mirror-symmetric). No shape freedom (np=0): the vertex set is pinned exact and \
                  the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P6,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH88; p6, 2 edge orbits (J, S); np=0",
    prefix: "ih88",
    params: [],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 300), ((1, "rev"), 112)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 12)])), (1, BTreeMap::from([("ROT", 6)]))]),
        names: (ih88_covers_region, ih88_rotated_scaled, ih88_deterministic, ih88_covers_exactly_once, ih88_shared_edge_identity, ih88_aspect_symmetry, ih88_orbit_d_census, ih88_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih88_np0_engine_path_smoke, "ih88", 6, 13);
        },
    }
}
