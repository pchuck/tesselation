//! IH77 (p6m triangle) — the 1-isohedral triangle tiling on the V4.6.12 vertex config (net
//! [4.6.12], dual: the truncated trihexagonal), wallpaper group p6m, hexagonal lattice, twelve
//! aspects, 3-vertex prototile, 3 edge orbits (I, I, I — I straight (baseline)). No shape
//! freedom (np=0): the vertex set is pinned exact and the declared parameters reduce to the two
//! shared view params.

isohedral_instance! {
    data_ih77,
    id: "ih77-p6m-triangle",
    name: "IH77 triangle (p6m)",
    description: "IH77 incidence symbol\nKaplan isohedral template IH77 — the 1-isohedral triangle tiling on the \
                  V4.6.12 vertex config (net [4.6.12], dual: the truncated trihexagonal), \
                  wallpaper group p6m, hexagonal lattice, twelve aspects, 3-vertex prototile, 3 \
                  edge orbits (I, I, I — I straight (baseline)). No shape freedom (np=0): the \
                  vertex set is pinned exact and the declared parameters reduce to the two \
                  shared view params.",
    group: WallpaperGroup::P6m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH77; p6m, 3 I edge orbits; np=0",
    prefix: "ih77",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 224), ((1, "fwd"), 300), ((2, "fwd"), 300)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROFL", 12)])), (1, BTreeMap::from([("ROFL", 12)])), (2, BTreeMap::from([("ROFL", 12)]))]),
        names: (ih77_covers_region, ih77_rotated_scaled, ih77_deterministic, ih77_covers_exactly_once, ih77_shared_edge_identity, ih77_aspect_symmetry, ih77_orbit_d_census, ih77_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih77_np0_engine_path_smoke, "ih77", 12, 3);
        },
    }
}
