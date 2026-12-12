//! IH39 (p6 triangle) — the 1-isohedral triangle tiling on the V3.12.12 vertex config (net
//! [3.122], dual: the truncated hexagonal), wallpaper group p6, hexagonal lattice, six aspects,
//! 3-vertex prototile, 2 edge orbits (J, S — J freeform, S mirror-symmetric). No shape freedom
//! (np=0): the vertex set is pinned exact and the declared parameters reduce to the two shared
//! view params.

isohedral_instance! {
    data_ih39,
    id: "ih39-p6-triangle",
    name: "IH39 triangle (p6)",
    description: "IH39 incidence symbol\nKaplan isohedral template IH39 — the 1-isohedral triangle tiling on the \
                  V3.12.12 vertex config (net [3.122], dual: the truncated hexagonal), wallpaper \
                  group p6, hexagonal lattice, six aspects, 3-vertex prototile, 2 edge orbits \
                  (J, S — J freeform, S mirror-symmetric). No shape freedom (np=0): the vertex \
                  set is pinned exact and the declared parameters reduce to the two shared view \
                  params.",
    group: WallpaperGroup::P6,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH39; p6, 2 edge orbits (J, S); np=0",
    prefix: "ih39",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 300), ((1, "rev"), 122)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 12)])), (1, BTreeMap::from([("ROT", 6)]))]),
        names: (ih39_covers_region, ih39_rotated_scaled, ih39_deterministic, ih39_covers_exactly_once, ih39_shared_edge_identity, ih39_aspect_symmetry, ih39_orbit_d_census, ih39_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih39_np0_engine_path_smoke, "ih39", 6, 13);
        },
    }
}
