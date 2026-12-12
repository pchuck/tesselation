//! IH86 (pgg triangle) — the 1-isohedral triangle tiling on the V6.6.6 vertex config (net [63],
//! dual: the hexagonal), wallpaper group pgg, rectangular lattice, four aspects, 3-vertex
//! prototile, 2 edge orbits (J, S — J freeform, S mirror-symmetric). 1 freeform parameter(s)
//! pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih86,
    id: "ih86-pgg-triangle",
    name: "IH86 triangle (pgg)",
    description: "IH86 incidence symbol\nKaplan isohedral template IH86 — the 1-isohedral triangle tiling on the V6.6.6 \
                  vertex config (net [63], dual: the hexagonal), wallpaper group pgg, \
                  rectangular lattice, four aspects, 3-vertex prototile, 2 edge orbits (J, S — J \
                  freeform, S mirror-symmetric). 1 freeform parameter(s) pinned as exact \
                  decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pgg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH86; pgg, 2 edge orbits (J, S)",
    prefix: "ih86",
    params: [
        ("p1", "ih86-p1", 1.0, 0.196416770201),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 180), ((1, "rev"), 90)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)])), (1, BTreeMap::from([("ROT", 4)]))]),
        names: (ih86_covers_region, ih86_rotated_scaled, ih86_deterministic, ih86_covers_exactly_once, ih86_shared_edge_identity, ih86_aspect_symmetry, ih86_orbit_d_census, ih86_pinned_transcription_spot_check),
        extras: {
        },
    }
}
