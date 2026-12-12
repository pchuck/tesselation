//! IH36 (p31m quadrilateral) — the 1-isohedral quadrilateral tiling on the V3.6.3.6 vertex
//! config (net [3.6.3.6], dual: the trihexagonal), wallpaper group p31m, hexagonal lattice,
//! three aspects, 4-vertex prototile, 1 edge orbit (J — J freeform). No shape freedom (np=0):
//! the vertex set is pinned exact and the declared parameters reduce to the two shared view
//! params.

isohedral_instance! {
    data_ih36,
    id: "ih36-p31m-quadrilateral",
    name: "IH36 quadrilateral (p31m)",
    description: "IH36 incidence symbol\nKaplan isohedral template IH36 — the 1-isohedral quadrilateral tiling on the \
                  V3.6.3.6 vertex config (net [3.6.3.6], dual: the trihexagonal), wallpaper \
                  group p31m, hexagonal lattice, three aspects, 4-vertex prototile, 1 edge orbit \
                  (J — J freeform). No shape freedom (np=0): the vertex set is pinned exact and \
                  the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P31m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH36; p31m, 1 J edge orbit; np=0",
    prefix: "ih36",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 172), ((0, "rev"), 90)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 12)]))]),
        names: (ih36_covers_region, ih36_rotated_scaled, ih36_deterministic, ih36_covers_exactly_once, ih36_shared_edge_identity, ih36_aspect_symmetry, ih36_orbit_d_census, ih36_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih36_np0_engine_path_smoke, "ih36", 3, 16);
        },
    }
}
