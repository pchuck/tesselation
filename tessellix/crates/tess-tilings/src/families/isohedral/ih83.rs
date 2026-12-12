//! IH83 (cm triangle) — the 1-isohedral triangle tiling on the V6.6.6 vertex config (net [63],
//! dual: the hexagonal), wallpaper group cm, centered lattice, two aspects, 3-vertex prototile,
//! 2 edge orbits (J, I — J freeform, I straight (baseline)). 1 freeform parameter(s) pinned as
//! exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih83,
    id: "ih83-cm-triangle",
    name: "IH83 triangle (cm)",
    description: "IH83 incidence symbol\nKaplan isohedral template IH83 — the 1-isohedral triangle tiling on the V6.6.6 \
                  vertex config (net [63], dual: the hexagonal), wallpaper group cm, centered \
                  lattice, two aspects, 3-vertex prototile, 2 edge orbits (J, I — J freeform, I \
                  straight (baseline)). 1 freeform parameter(s) pinned as exact decimals of the \
                  fitted Tactile defaults.",
    group: WallpaperGroup::Cm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH83; cm, 2 edge orbits (J, I)",
    prefix: "ih83",
    params: [
        ("p1", "ih83-p1", 1.0, 0.196416770201),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 80), ((1, "fwd"), 50)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ROFL", 2)]))]),
        names: (ih83_covers_region, ih83_rotated_scaled, ih83_deterministic, ih83_covers_exactly_once, ih83_shared_edge_identity, ih83_aspect_symmetry, ih83_orbit_d_census, ih83_pinned_transcription_spot_check),
        extras: {
        },
    }
}
