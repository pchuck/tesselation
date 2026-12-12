//! IH61 (p4 quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group p4, square lattice, two aspects, 4-vertex
//! prototile, 1 edge orbit (J — J freeform). No shape freedom (np=0): the vertex set is pinned
//! exact and the declared parameters reduce to the two shared view params. The freeform edge
//! orbits carry per-class variant arcs (honest-stop 4: the canonical arc over-realizes,
//! decisive stabilizer 4 against tilesym c2; the variant arc realizes dec 2).

isohedral_instance! {
    data_ih61,
    id: "ih61-p4-quadrilateral",
    name: "IH61 quadrilateral (p4)",
    description: "IH61 incidence symbol\nKaplan isohedral template IH61 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p4, \
                  square lattice, two aspects, 4-vertex prototile, 1 edge orbit (J — J \
                  freeform). No shape freedom (np=0): the vertex set is pinned exact and the \
                  declared parameters reduce to the two shared view params. The freeform edge \
                  orbits carry per-class variant arcs (honest-stop 4: the canonical arc \
                  over-realizes, decisive stabilizer 4 against tilesym c2; the variant arc \
                  realizes dec 2).",
    group: WallpaperGroup::P4,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH61; p4, 1 J edge orbit; np=0, variant arc",
    prefix: "ih61",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 162)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)]))]),
        names: (ih61_covers_region, ih61_rotated_scaled, ih61_deterministic, ih61_covers_exactly_once, ih61_shared_edge_identity, ih61_aspect_symmetry, ih61_orbit_d_census, ih61_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih61_np0_engine_path_smoke, "ih61", 2, 20);
        },
    }
}
