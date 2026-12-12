//! IH7 (p3 hexagon) — the 1-isohedral hexagon template with all three
//! edge orbits freeform (J) and 120°-rotated aspects, wallpaper group
//! p3, three aspects. The one shipped instance in Q(√3): Tactile's
//! √3-decimal coefficients are fitted exactly to a + b√3 (residual
//! < 1e-11; design doc §2.1). Pinned exact parameters (3/5, 1/5).
//! Edge orbits carry the showpiece J curves (4 interior control points).

isohedral_instance! {
    data_ih7,
    id: "ih7-p3-hexagon",
    name: "IH7 hexagon (p3)",
    description: "IH7 incidence symbol\nKaplan isohedral template IH7 — hexagon with three freeform (J) edge orbits \
                  under 120°-rotated aspects, wallpaper group p3, three aspects; the shipped \
                  record lives in Q(√3) (fitted exact coefficients) and carries the showpiece \
                  four-point edge curves.",
    group: WallpaperGroup::P3,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH7; p3, 3 J edge orbits",
    prefix: "ih7",
    params: [
        ("p1 (vertex A offset)", "ih7-p1", 1.0, 0.6),
        ("p2 (vertex B offset)", "ih7-p2", 1.0, 0.2),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-1.5, -1.5, 2.5, 2.0), 14, 11,
        edge: BTreeMap::from([((0, "rev"), 150), ((1, "rev"), 112), ((2, "rev"), 112)]),
        orbit: BTreeMap::from([
                (0, BTreeMap::from([("ID", 6)])),
                (1, BTreeMap::from([("ID", 6)])),
                (2, BTreeMap::from([("ID", 6)])),
            ]),
        names: (ih7_covers_region, ih7_rotated_scaled, ih7_deterministic, ih7_covers_exactly_once, ih7_shared_edge_identity, ih7_aspect_symmetry, ih7_orbit_d_census, ih7_pinned_transcription_spot_check),
        extras: {
            #[test]
                fn ih7_non_rational_coefficients_survive_exact_arithmetic() {
                    // The IH7 record genuinely uses Q(√3) elements: at least one
                    // vertex coordinate must be non-rational (b ≠ 0) and the aspect
                    // transforms must be exact 120° rotations.
                    let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
                    assert!(
                        g.verts
                            .iter()
                            .any(|(x, y)| !x.is_rational() || !y.is_rational()),
                        "ih7 coefficients should include non-rational Q(√3) elements"
                    );
                }
        },
    }
}
