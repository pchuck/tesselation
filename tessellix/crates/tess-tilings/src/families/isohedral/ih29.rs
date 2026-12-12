//! IH29 (p4g pentagon) — the 1-isohedral pentagon template on the Cairo
//! net (V3.3.4.3.4, dual of the snub square), wallpaper group p4g, four
//! aspects. Its base edge orbit pairs through BOTH ROT and ROFL (the
//! Klein four-group), forcing the base edge straight (design doc §1.2);
//! the second orbit is freeform (J). Pinned exact parameter (3/8);
//! rational coefficients.

isohedral_instance! {
    data_ih29,
    id: "ih29-p4g-pentagon",
    name: "IH29 (p4g)",
    description: "IH29 incidence symbol\nKaplan isohedral template IH29 — pentagon whose base edge orbit pairs through \
                  both rotation and reflection (Klein group, forcing a straight edge) plus one \
                  freeform (J) orbit, wallpaper group p4g, four aspects; Cairo-net topology \
                  (V3.3.4.3.4, dual of the snub square). Isohedral variant — the waviness of the curved/\
                  notched per-orbit edge polylines is a deliberate deformation of the IH29 incidence \
                  structure, not a pentagon type.",
    group: WallpaperGroup::P4g,
    lattice: LatticeKind::Square,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH29; p4g, straight base edge (Klein-paired orbit) + J orbit; \
                     wavy (curved/notched) edges are deliberate deformations of the incidence structure",
    prefix: "ih29",
    params: [
        ("p1 (vertex A offset)", "ih29-p1", 1.0, 0.375),
    ],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 2.5, 2.0), 12, 10,
        edge: BTreeMap::from([
                ((0, "fwd"), 32),
                ((0, "rev"), 50),
                ((1, "fwd"), 180),
                ((1, "rev"), 180),
            ]),
        orbit: BTreeMap::from([
                // The mixed orbit: both generators appear among the four
                // base-edge pairings — the case that forces a straight
                // canonical curve (design doc §1.2).
                (0, BTreeMap::from([("ROFL", 2), ("ROT", 2)])),
                (1, BTreeMap::from([("ID", 16)])),
            ]),
        names: (ih29_covers_region, ih29_rotated_scaled, ih29_deterministic, ih29_covers_exactly_once, ih29_shared_edge_identity, ih29_aspect_symmetry, ih29_orbit_d_census, ih29_pinned_transcription_spot_check),
        extras: {
            use super::super::field::Q;
            #[test]
                fn ih29_base_edge_is_straight() {
                    // The Klein-paired orbit (orbit 0) pins a straight edge: its
                    // canonical curve must have no interior control points.
                    let base = DATA.curves[0];
                    assert_eq!(base.len(), 4, "orbit 0 curve = endpoints only, flat (x,y)");
                    assert_eq!(
                        (base[0], base[1], base[2], base[3]),
                        (Q::zero(), Q::zero(), Q::one(), Q::zero()),
                        "orbit 0 canonical curve is the unit baseline"
                    );
                }
        },
    }
}
