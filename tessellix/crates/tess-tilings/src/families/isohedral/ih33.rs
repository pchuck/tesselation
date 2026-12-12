//! IH33 (p3 quadrilateral) — the 1-isohedral quadrilateral tiling on the V3.6.3.6 vertex config
//! (net [3.6.3.6], dual: the trihexagonal), wallpaper group p3, hexagonal lattice, three
//! aspects, 4-vertex prototile, 2 edge orbits (J, J — J freeform). No shape freedom (np=0): the
//! vertex set is pinned exact and the declared parameters reduce to the two shared view params.
//! The freeform edge orbits carry per-class variant arcs (honest-stop 4: the canonical arc
//! over-realizes, decisive stabilizer 2 against tilesym c1; the variant arc realizes dec 1).

isohedral_instance! {
    data_ih33,
    id: "ih33-p3-quadrilateral",
    name: "IH33 quadrilateral (p3)",
    description: "IH33 incidence symbol\nKaplan isohedral template IH33 — the 1-isohedral quadrilateral tiling on the \
                  V3.6.3.6 vertex config (net [3.6.3.6], dual: the trihexagonal), wallpaper \
                  group p3, hexagonal lattice, three aspects, 4-vertex prototile, 2 edge orbits \
                  (J, J — J freeform). No shape freedom (np=0): the vertex set is pinned exact \
                  and the declared parameters reduce to the two shared view params. The freeform \
                  edge orbits carry per-class variant arcs (honest-stop 4: the canonical arc \
                  over-realizes, decisive stabilizer 2 against tilesym c1; the variant arc \
                  realizes dec 1).",
    group: WallpaperGroup::P3,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH33; p3, 2 J edge orbits; np=0, variant arc",
    prefix: "ih33",
    params: [],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 150), ((1, "rev"), 112)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 6)])), (1, BTreeMap::from([("ID", 6)]))]),
        names: (ih33_covers_region, ih33_rotated_scaled, ih33_deterministic, ih33_covers_exactly_once, ih33_shared_edge_identity, ih33_aspect_symmetry, ih33_orbit_d_census, ih33_pinned_transcription_spot_check),
        extras: {
            ih_np0_smoke!(ih33_np0_engine_path_smoke, "ih33", 3, 18);
        },
    }
}
