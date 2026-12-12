//! IH84 (p2 triangle) — the 1-isohedral triangle tiling on the V6.6.6 vertex config (net [63],
//! dual: the hexagonal), wallpaper group p2, centered lattice, two aspects, 3-vertex prototile,
//! 3 edge orbits (S, S, S — S mirror-symmetric). 2 freeform parameter(s) pinned as exact
//! decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih84,
    id: "ih84-p2-triangle",
    name: "IH84 triangle (p2)",
    description: "IH84 incidence symbol\nKaplan isohedral template IH84 — the 1-isohedral triangle tiling on the V6.6.6 \
                  vertex config (net [63], dual: the hexagonal), wallpaper group p2, centered \
                  lattice, two aspects, 3-vertex prototile, 3 edge orbits (S, S, S — S \
                  mirror-symmetric). 2 freeform parameter(s) pinned as exact decimals of the \
                  fitted Tactile defaults.",
    group: WallpaperGroup::P2,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH84; p2, 3 S edge orbits",
    prefix: "ih84",
    params: [
        ("p1", "ih84-p1", 1.0, 0.5),
        ("p2", "ih84-p2", 1.0, 0.196416770201),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 50), ((1, "rev"), 40), ((2, "rev"), 40)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 2)])), (1, BTreeMap::from([("ROT", 2)])), (2, BTreeMap::from([("ROT", 2)]))]),
        names: (ih84_covers_region, ih84_rotated_scaled, ih84_deterministic, ih84_covers_exactly_once, ih84_shared_edge_identity, ih84_aspect_symmetry, ih84_orbit_d_census, ih84_pinned_transcription_spot_check),
        extras: {
        },
    }
}
