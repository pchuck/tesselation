//! IH34 (p6 quadrilateral) — the 1-isohedral quadrilateral tiling on the V3.6.3.6 vertex config
//! (net [3.6.3.6], dual: the trihexagonal), wallpaper group p6, hexagonal lattice, three
//! aspects, 4-vertex prototile, 1 edge orbit (J — J freeform). No shape freedom (np=0): the
//! vertex set is pinned exact and the declared parameters reduce to the two shared view params.

isohedral_instance! {
    data_ih34,
    id: "ih34-p6-quadrilateral",
    name: "IH34 quadrilateral (p6)",
    description: "IH34 incidence symbol\nKaplan isohedral template IH34 — the 1-isohedral quadrilateral tiling on the \
                  V3.6.3.6 vertex config (net [3.6.3.6], dual: the trihexagonal), wallpaper \
                  group p6, hexagonal lattice, three aspects, 4-vertex prototile, 1 edge orbit \
                  (J — J freeform). No shape freedom (np=0): the vertex set is pinned exact and \
                  the declared parameters reduce to the two shared view params.",
    group: WallpaperGroup::P6,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH34; p6, 1 J edge orbit; np=0",
    prefix: "ih34",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 260)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 12)]))]),
        names: (ih34_covers_region, ih34_rotated_scaled, ih34_deterministic, ih34_covers_exactly_once, ih34_shared_edge_identity, ih34_aspect_symmetry, ih34_orbit_d_census, ih34_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih34_np0_engine_path_smoke, "ih34", 3, 16);
        },
    }
}
