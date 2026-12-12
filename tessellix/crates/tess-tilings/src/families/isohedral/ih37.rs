//! IH37 (p6m quadrilateral) — the 1-isohedral quadrilateral tiling on the V3.6.3.6 vertex
//! config (net [3.6.3.6], dual: the trihexagonal), wallpaper group p6m, hexagonal lattice,
//! three aspects, 4-vertex prototile, 1 edge orbit (I — I straight (baseline)). No shape
//! freedom (np=0): the vertex set is pinned exact and the declared parameters reduce to the two
//! shared view params.

isohedral_instance! {
    data_ih37,
    id: "ih37-p6m-quadrilateral",
    name: "IH37 quadrilateral (p6m)",
    description: "IH37 incidence symbol\nKaplan isohedral template IH37 — the 1-isohedral quadrilateral tiling on the \
                  V3.6.3.6 vertex config (net [3.6.3.6], dual: the trihexagonal), wallpaper \
                  group p6m, hexagonal lattice, three aspects, 4-vertex prototile, 1 edge orbit \
                  (I — I straight (baseline)). No shape freedom (np=0): the vertex set is pinned \
                  exact and the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P6m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH37; p6m, 1 I edge orbit; np=0",
    prefix: "ih37",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 180), ((0, "rev"), 82)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROFL", 12)]))]),
        names: (ih37_covers_region, ih37_rotated_scaled, ih37_deterministic, ih37_covers_exactly_once, ih37_shared_edge_identity, ih37_aspect_symmetry, ih37_orbit_d_census, ih37_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih37_np0_engine_path_smoke, "ih37", 3, 4);
        },
    }
}
