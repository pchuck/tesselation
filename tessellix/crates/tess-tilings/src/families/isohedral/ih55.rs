//! IH55 (p4 quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group p4, square lattice, four aspects, 4-vertex
//! prototile, 2 edge orbits (J, J — J freeform). No shape freedom (np=0): the vertex set is
//! pinned exact and the declared parameters reduce to the two shared view params. The freeform
//! edge orbits carry per-class variant arcs (honest-stop 4: the canonical arc over-realizes,
//! decisive stabilizer 4 against tilesym c1; the variant arc realizes dec 1).

isohedral_instance! {
    data_ih55,
    id: "ih55-p4-quadrilateral",
    name: "IH55 quadrilateral (p4)",
    description: "IH55 incidence symbol\nKaplan isohedral template IH55 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p4, \
                  square lattice, four aspects, 4-vertex prototile, 2 edge orbits (J, J — J \
                  freeform). No shape freedom (np=0): the vertex set is pinned exact and the \
                  declared parameters reduce to the two shared view params. The freeform edge \
                  orbits carry per-class variant arcs (honest-stop 4: the canonical arc \
                  over-realizes, decisive stabilizer 4 against tilesym c1; the variant arc \
                  realizes dec 1).",
    group: WallpaperGroup::P4,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH55; p4, 2 J edge orbits; np=0, variant arc",
    prefix: "ih55",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 200), ((1, "rev"), 160)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)])), (1, BTreeMap::from([("ID", 8)]))]),
        names: (ih55_covers_region, ih55_rotated_scaled, ih55_deterministic, ih55_covers_exactly_once, ih55_shared_edge_identity, ih55_aspect_symmetry, ih55_orbit_d_census, ih55_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih55_np0_engine_path_smoke, "ih55", 4, 18);
        },
    }
}
