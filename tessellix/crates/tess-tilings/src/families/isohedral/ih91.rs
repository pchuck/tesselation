//! IH91 (cmm triangle) — the 1-isohedral triangle tiling on the V6.6.6 vertex config (net [63],
//! dual: the hexagonal), wallpaper group cmm, centered lattice, two aspects, 3-vertex
//! prototile, 2 edge orbits (S, I — S mirror-symmetric, I straight (baseline)). 1 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih91,
    id: "ih91-cmm-triangle",
    name: "IH91 triangle (cmm)",
    description: "IH91 incidence symbol\nKaplan isohedral template IH91 — the 1-isohedral triangle tiling on the V6.6.6 \
                  vertex config (net [63], dual: the hexagonal), wallpaper group cmm, centered \
                  lattice, two aspects, 3-vertex prototile, 2 edge orbits (S, I — S \
                  mirror-symmetric, I straight (baseline)). 1 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Cmm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH91; cmm, 2 edge orbits (S, I)",
    prefix: "ih91",
    params: [
        ("p1", "ih91-p1", 1.0, 0.196416770201),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80), ((1, "rev"), 50)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ROT", 2)]))]),
        names: (ih91_covers_region, ih91_rotated_scaled, ih91_deterministic, ih91_covers_exactly_once, ih91_shared_edge_identity, ih91_aspect_symmetry, ih91_orbit_d_census, ih91_pinned_transcription_spot_check),
        extras: {
        },
    }
}
