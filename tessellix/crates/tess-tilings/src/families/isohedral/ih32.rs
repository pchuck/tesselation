//! IH32 (p6m quadrilateral) — the 1-isohedral quadrilateral tiling on the V3.4.6.4 vertex
//! config (net [3.4.6.4], dual: the rhombitrihexagonal), wallpaper group p6m, hexagonal
//! lattice, six aspects, 4-vertex prototile, 2 edge orbits (I, I — I straight (baseline)). No
//! shape freedom (np=0): the vertex set is pinned exact and the declared parameters reduce to
//! the two shared view params.

isohedral_instance! {
    data_ih32,
    id: "ih32-p6m-quadrilateral",
    name: "IH32 quadrilateral (p6m)",
    description: "IH32 incidence symbol\nKaplan isohedral template IH32 — the 1-isohedral quadrilateral tiling on the \
                  V3.4.6.4 vertex config (net [3.4.6.4], dual: the rhombitrihexagonal), \
                  wallpaper group p6m, hexagonal lattice, six aspects, 4-vertex prototile, 2 \
                  edge orbits (I, I — I straight (baseline)). No shape freedom (np=0): the \
                  vertex set is pinned exact and the declared parameters reduce to the two \
                  shared view params.",
    group: WallpaperGroup::P6m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH32; p6m, 2 I edge orbits; np=0",
    prefix: "ih32",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 300), ((1, "fwd"), 260)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROFL", 12)])), (1, BTreeMap::from([("ROFL", 12)]))]),
        names: (ih32_covers_region, ih32_rotated_scaled, ih32_deterministic, ih32_covers_exactly_once, ih32_shared_edge_identity, ih32_aspect_symmetry, ih32_orbit_d_census, ih32_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih32_np0_engine_path_smoke, "ih32", 6, 4);
        },
    }
}
