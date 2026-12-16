//! AH-DOD-RESCUE — the INTERIOR-GATE rescue cards on the two uniform
//! regular-dodecagon substrates: two shallow uniforms (`ah-dod-5`,
//! `ah-dod-b-5`), a parity two-class field (`ah-dod-25-45`,
//! `ah-dod-b-25-45`) and a tricolor three-class field
//! (`ah-dod-tri-25-45-65`, `ah-dod-b-tri-20-30-45`). Like every card in
//! this register the label is the ENGINE field angle θe measured from the
//! edge INWARD NORMAL; the Kaplan reading is θK = 90° − θe, stated beside
//! every card:
//!
//! | card | substrate | field (θe) | field (θK) | faces |
//! |---|---|---|---|---|
//! | `ah-dod-5` | (A) 3.12.12 | 5° uniform | 85° | 9 |
//! | `ah-dod-b-5` | (B) 4.6.12 | 5° uniform | 85° | 12 |
//! | `ah-dod-25-45` | (A) parity supercell | 25° / 45° | 65° / 45° | 32 |
//! | `ah-dod-b-25-45` | (B) parity supercell | 25° / 45° | 65° / 45° | 38 |
//! | `ah-dod-tri-25-45-65` | (A) tricolor supercell | 25° / 45° / 65° | 65° / 45° / 25° | 63 |
//! | `ah-dod-b-tri-20-30-45` | (B) tricolor supercell | 20° / 30° / 45° | 70° / 60° / 45° | 42 |
//!
//! ## What the interior gate buys here
//!
//! The five landed `ah-dod-*` cards run the default completeness gate of
//! [`hankin::build_cells_ray_lines`]: the closing patch must pair EVERY
//! ray of the sampled box. That gate has a measured failure mode — a rim
//! layer of box-boundary rays whose candidates were all paired earlier by
//! cheaper local geometry (a greedy steal-chain), so no patch size makes
//! the whole box complete even though the periodic interior closes
//! exactly. The engine's interior-completeness gate
//! ([`hankin::build_cells_ray_lines_interior`], the M299 rescue of the
//! shallow uniform-octagon Kaplan registers) measures completeness where
//! it is defined: every ray whose MIDPOINT is strictly inside the
//! ±(k−1) box must pair edge-to-edge with a partner whose midpoint is
//! also inside, AND the patch's orbit census must satisfy the exact
//! Σ-orbit-area = |det L| witness. Rim rays may strand: by that witness
//! identity no emitted face depends on them.
//!
//! USER DIRECTIVE (engine-rescue brief, 2026-12-05): run the
//! interior-gated ray field over the regular-dodecagon substrates at
//! shallow angles and at the multi-class supercell fields that refuse the
//! default entry. Measured evidence (dod-probe2 battery, base `79c2c3f`,
//! plus the per-card re-measurement in this job's kit):
//!
//! * **Shallow uniforms.** θe = 5° on both substrates: the interior gate
//!   closes at the first permitted patch k = 3 (Σ = |det| to 2 ulp on
//!   (A), 8 ulp on (B)), while the DEFAULT entry refuses the same field
//!   (`hankin: extended-ray pairing incomplete at closing patch k = 3`,
//!   verbatim, and the refusal persists at budget k ≤ 8 — re-measured
//!   per card in this job's probe and kit).
//! * **Parity two-class field.** Dodecagons are classed by the PARITY of
//!   (m, n) on the substrate basis; the field is periodic on the parity
//!   supercell `⟨2a₁, a₂ − a₁⟩` (index 2), class 0 at θe = 25°, class 1
//!   at θe = 45°. On (A) dodecagons share edges along the six lattice
//!   steps ±a₁, ±a₂, ±(a₁ − a₂): the parity differs along ±a₁ and ±a₂
//!   (the strap bends |θᵢ − θⱼ| = 20° crossing those edges) and matches
//!   along ±(a₁ − a₂) (straps run straight there); on (B) dodecagons
//!   never share an edge (unit squares and hexagons separate them), so
//!   the parity is a class assignment on the dodecagon-centre lattice
//!   that fixes which ray lines every midpoint fires and where the strap
//!   bends between successive dodecagon crossings. The COMPOSITE register
//!   is what refuses the default entry (measured verbatim on both
//!   substrates, k ≤ 8) and what the interior gate closes with the exact
//!   Σ = |det| witness; no claim is made here about the two angles'
//!   uniform behaviour individually, except that θe = 45 uniform is of
//!   course the landed `ah-dod-45` angle, which closes on the PRIMITIVE
//!   lattice. HONEST COLORING STATUS: parity is an **improper** split of
//!   the (A) dodecagon-contact graph — that graph contains triangles
//!   ((0,0), (1,0), (0,1) pairwise share an edge), which no 2-coloring
//!   can resolve; parity is a sub-lattice split, not a proper map
//!   coloring, and the word "proper" is not used for it anywhere in this
//!   register. On (B) the contact graph has no dodecagon edges at all,
//!   so propriety is vacuous there. The geometry does not depend on any
//!   of this: the strap bends by |θᵢ − θⱼ| wherever successive
//!   dodecagons along it disagree.
//! * **Tricolor three-class field.** The coloring
//!   `c(m, n) = (m + 2n) mod 3` of the dodecagon-centre lattice (the
//!   field-theory coloring of [`super::hankin_hex_field`]) IS a **proper**
//!   coloring of the (A) dodecagon-contact graph: the six edge-steps
//!   ±a₁, ±a₂, ±(a₁ − a₂) shift `c` by ±1 or ±2 mod 3, never 0, so
//!   dodecagons sharing an edge always receive different classes (each
//!   3.12.12 vertex hosts two dodecagons of DIFFERENT classes; two
//!   classes never all three, since only two dodecagons meet there). On
//!   (B) dodecagons never share an edge, so propriety is vacuous and the
//!   formula's role is the periodic class assignment itself. The field
//!   is periodic on the tricolor supercell `⟨3a₁, a₁ + a₂⟩` (its kernel
//!   is the hexagonal sublattice {m ≡ n mod 3}, e.g. ⟨(1,1), (2,−1)⟩)
//!   and each class carries its own angle; because the angle ordering
//!   follows class INDEX the cards are asymmetric by construction, with
//!   successive-class kink magnitudes |θᵢ − θⱼ| ∈ {20°, 40°} on (A) and
//!   {10°, 15°, 25°} on (B).
//!
//! ## Angles and registers NOT emitted
//!
//! The probe battery also closed θe = 10, 12.5 and 15 uniforms on both
//! substrates; those are re-parameterizations of the same card geometry
//! (one knob, no new composition) and are deliberately not registered —
//! the registry's flag route offers them. No (A) FULL (dodecagon + gap
//! triangle) policy exists: it is structurally dead and is not attempted
//! here either. The (A) θe = 60 parallel-family hole and the (B) θ > 50
//! never-closed band are outside every card's angle set.
//!
//! ## δ = 60 status
//!
//! Measured per card, not assumed (the probe battery did not test
//! δ = 60 on these fields): all six FAIL the two-wall fill exactly,
//! through the honest interior diagnosis — each card's δ = 60 wall graph
//! has odd-degree vertices inside the view, which `plan_decoration` names
//! (the kit's refusal gate pins the verbatim error kind for each id).
//! They are therefore registered in the crate's `NEVER_CLEAN_60` list
//! exactly like the five landed `ah-dod-*` cards. δ = 0 is their working
//! mode, where the same ray law closes and emits edge-to-edge cells.
//!
//! ## Originality
//!
//! Inherited machinery: the Hankin ray law, greedy pairing, arrangement
//! and canonicalization ([`hankin`]), including the interior-completeness
//! gate; the two substrate lattices and the side-1 dodecagon template,
//! re-declared here bit-identically to the landed substrate cards
//! `hankin-3-12-12` and `hankin-4-6-12`. Creative composition: the shallow
//! interior-gated registers and the class-resolved dodecagon θ-fields —
//! the parity and proper-tricolor supercell colorings with per-class
//! angle prescriptions, which give the refused 25° angle a closing home.
//! The lattice literals in the cards ARE the supercell basis vectors
//! derived from the substrate basis; no magic numbers. Unproven: no
//! published validation exists for these cards.

use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;
use tess_core::TilingCategory;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{Cell, LatticeTiling, SeedPattern, similarity_map, SIMILARITY_PARAMS};

/// Regular dodecagon, side 1, vertices at 15° + 30°k, centred at the
/// origin — the single template class of the DOD-ONLY midpoint policy,
/// bit-identical (at identical vertex index) to the unit dodecagon cell of
/// the landed uniform cards `truncated-hexagonal` (3.12.12) and
/// `truncated-trihexagonal` (4.6.12), and to the dodecagon prototile of
/// the landed Hankin substrate cards `hankin-3-12-12` / `hankin-4-6-12`.
/// Declared locally so this module stands on its own; the kit pins the
/// identity against the uniform cards, whose dodecagon is a registered
/// cell (the substrate cards' `cells` carry their strapwork faces).
pub static TILE_DOD: [Vec2; 12] = [
    Vec2::new(1.8660254037844386, 0.5),
    Vec2::new(1.3660254037844386, 1.3660254037844386),
    Vec2::new(0.5, 1.8660254037844386),
    Vec2::new(-0.5, 1.8660254037844386),
    Vec2::new(-1.3660254037844386, 1.3660254037844386),
    Vec2::new(-1.8660254037844386, 0.5),
    Vec2::new(-1.8660254037844386, -0.5),
    Vec2::new(-1.3660254037844386, -1.3660254037844386),
    Vec2::new(-0.5, -1.8660254037844386),
    Vec2::new(0.5, -1.8660254037844386),
    Vec2::new(1.3660254037844386, -1.3660254037844386),
    Vec2::new(1.8660254037844386, -0.5),
];

/// Substrate (A) — truncated hexagonal 3.12.12 dodecagon-centre lattice:
/// ⟨(3/2+√3, 1+√3/2), (0, 2+√3)⟩, |det| = 6 + 7√3/2. `pub` so the kit can
/// pin the literal against the closed form.
pub const LAT_A: [Vec2; 2] = [
    Vec2::new(3.232050807568877, 1.8660254037844386),
    Vec2::new(0.0, 3.732050807568877),
];

/// Substrate (B) — great rhombitrihexagonal 4.6.12 dodecagon-centre
/// lattice: ⟨(3+√3, 0), ((3+√3)/2, (3+√3)√3/2)⟩, |det| = 9 + 6√3.
pub const LAT_B: [Vec2; 2] = [
    Vec2::new(4.732050807568878, 0.0),
    Vec2::new(2.366025403784439, 4.098076211353316),
];

/// The closing patch the six cards are built at: the engine scans from
/// k = 3 upward and the probe measured k = 3 as the FIRST closing patch
/// for every one of the six fields, so the cards pin `kmax = 3` — a card
/// whose interior stops closing at k = 3 fails loudly instead of silently
/// deepening its budget. `pub` so the kit pins the same constant.
pub const K_CLOSE: i64 = 3;

/// Engine field angle of the shallow uniform cards `ah-dod-5` /
/// `ah-dod-b-5` (Kaplan θK = 85°).
pub const THETA_U5: f64 = 5.0;
/// Field angles of the parity cards `ah-dod-25-45` / `ah-dod-b-25-45`,
/// indexed by parity class (0 = even (m + n), 1 = odd).
/// Kaplan θK = {65°, 45°}.
pub const THETA_PARITY: [f64; 2] = [25.0, 45.0];
/// Field angles of the tricolor card `ah-dod-tri-25-45-65`, indexed by
/// the tricolor class `c = (m + 2n) mod 3`. Kaplan θK = {65°, 45°, 25°}.
pub const THETA_TRI_A: [f64; 3] = [25.0, 45.0, 65.0];
/// Field angles of the tricolor card `ah-dod-b-tri-20-30-45`, indexed by
/// the tricolor class `c = (m + 2n) mod 3`. Kaplan θK = {70°, 60°, 45°}.
pub const THETA_TRI_B: [f64; 3] = [20.0, 30.0, 45.0];

/// Translates a template by `v` (componentwise float addition — bit-exact
/// for the representable sums used here).
fn shifted(poly: &'static [Vec2], v: Vec2) -> Vec<Vec2> {
    poly.iter().map(|p| Vec2::new(p.x + v.x, p.y + v.y)).collect()
}

/// The parity supercell basis of a substrate with basis `a`:
/// `⟨2a₁, a₂ − a₁⟩`, |det| = 2·|det a|.
///
/// This is the period of the 2-coloring "class = (m + n) mod 2": a
/// translation `m·a₁ + n·a₂` preserves every class exactly when `m + n`
/// is even, and the even class-sum set {m + n ≡ 0} is precisely the
/// integral span of `2a₁` and `a₂ − a₁` (= the span of `a₁ + a₂` and
/// `2a₁` as well; the two bases generate the same index-2 sublattice).
/// `pub` so the kit pins the literal against this closed form.
pub fn parity_basis(a: [Vec2; 2]) -> [Vec2; 2] {
    [
        Vec2::new(2.0 * a[0].x, 2.0 * a[0].y),
        Vec2::new(a[1].x - a[0].x, a[1].y - a[0].y),
    ]
}

/// The tricolor supercell basis of a substrate with basis `a`:
/// `⟨3a₁, a₁ + a₂⟩`, |det| = 3·|det a|.
///
/// This is the period of the proper 3-coloring `c(m, n) = (m + 2n) mod 3`:
/// the basis vectors satisfy 3·1 + 0·2 ≡ 0 and 1·1 + 1·2 ≡ 0 (mod 3), so
/// `c` descends to the supercell, and the six edge-steps ±a₁, ±a₂,
/// ±(a₁ − a₂) shift `c` by ±1 or ±2 (never 0), which is what makes the
/// coloring proper. `pub` so the kit pins the literal.
pub fn tricolor_basis(a: [Vec2; 2]) -> [Vec2; 2] {
    [
        Vec2::new(3.0 * a[0].x, 3.0 * a[0].y),
        Vec2::new(a[0].x + a[1].x, a[0].y + a[1].y),
    ]
}

/// The class-representative templates of the parity field on substrate
/// `a`: the dodecagon at the origin (class 0, (m, n) = (0, 0)) and the
/// dodecagon translated by `a₁` (class 1, (m, n) = (1, 0)). Translating
/// these two by the parity supercell reproduces the whole 2-colored
/// dodecagon set: `2Z·a₁ ⊕ Z(a₂ − a₁)` covers the even classes and its
/// `a₁` coset the odd ones.
pub fn parity_templates(a: [Vec2; 2]) -> Vec<Vec<Vec2>> {
    vec![TILE_DOD.to_vec(), shifted(&TILE_DOD, a[0])]
}

/// The class-representative templates of the tricolor field on substrate
/// `a`: the dodecagons at (m, n) = (0, 0), (1, 0), (0, 1) — classes
/// `c = 0, 1, 2` respectively. Translating them by the tricolor supercell
/// `⟨3a₁, a₁ + a₂⟩` covers every dodecagon of its class exactly once.
pub fn tricolor_templates(a: [Vec2; 2]) -> Vec<Vec<Vec2>> {
    vec![
        TILE_DOD.to_vec(),
        shifted(&TILE_DOD, a[0]),
        shifted(&TILE_DOD, a[1]),
    ]
}

/// Builds one rescue card: `basis` is the PERIOD of the field (the
/// substrate lattice for a uniform field, the parity or tricolor supercell
/// otherwise), `templates` the class-representative dodecagons in class
/// order and `theta_e` the per-class engine field angle list (one entry
/// per template — the θ-field convention of
/// [`hankin::build_cells_theta_field`]). Completeness is measured by the
/// interior gate at [`K_CLOSE`]; a field whose interior does not close
/// propagates the engine's honest panic ("… interior pairing incomplete
/// at closing patch k = 3") — the card is not emitted.
fn rescue_card(
    id: &'static str,
    name: &'static str,
    description: &'static str,
    basis: [Vec2; 2],
    templates: &[Vec<Vec2>],
    theta_e: &[f64],
    group: WallpaperGroup,
    lattice_kind: LatticeKind,
) -> LatticeTiling {
    let refs: Vec<&[Vec2]> = templates.iter().map(|t| t.as_slice()).collect();
    let (cells, report): (Vec<Cell>, HankinReport) =
        hankin::build_cells_ray_lines_interior(&refs, theta_e, 0.0, basis, K_CLOSE);
    debug_assert!(
        report.complete,
        "hankin_dod_rescue: interior pairing incomplete for {id}"
    );
    debug_assert!(
        !cells.is_empty(),
        "hankin_dod_rescue: no cells emitted for {id}"
    );
    LatticeTiling {
        id,
        name,
        description,
        lattice: basis,
        cells,
        offset: Vec2::ZERO,
        group,
        lattice_kind,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The uniform-field cards (the shallow θe = 5° registers): a single
/// dodecagon class on the PRIMITIVE substrate lattice.
fn uniform(
    id: &'static str,
    lattice: [Vec2; 2],
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    rescue_card(
        id,
        name,
        description,
        lattice,
        &[TILE_DOD.to_vec()],
        &[THETA_U5],
        WallpaperGroup::P6m,
        LatticeKind::Hexagonal,
    )
}

/// The interior-gated uniform construction at an editable engine field
/// angle, exposed for the parametric consolidation (2026-12-15
/// directive): the SAME build as the `uniform()` shape below — a single
/// dodecagon class on the given primitive substrate lattice, rays
/// through [`hankin::build_cells_ray_lines_interior`] pinned at patch
/// k = [`K_CLOSE`] — with the angle parameterized instead of the fixed
/// [`THETA_U5`]. The caller owns the closure gate (the parametric card's
/// builder refuses honestly on an incomplete report or empty cell set);
/// additive entry — every fixed-register constructor is unchanged.
pub fn cells_uniform_interior(
    lattice: [Vec2; 2],
    theta_e_deg: f64,
) -> (Vec<Cell>, HankinReport) {
    let refs: Vec<&[Vec2]> = vec![&TILE_DOD[..]];
    hankin::build_cells_ray_lines_interior(&refs, &[theta_e_deg], 0.0, lattice, K_CLOSE)
}

/// The card `ah-dod-5`: side-1 dodecagons on the truncated-hexagonal
/// (3.12.12) lattice at the SHALLOW uniform engine field angle θe = 5°
/// (Kaplan θK = 85°, δ = 0, DOD-ONLY midpoint policy — the substrate's
/// gap triangles fire nothing), closed through the interior-completeness
/// gate at k = 3. The DEFAULT whole-box entry refuses the same field on
/// its rim of greedy steal-chains; here the interior pairs every ray and
/// the orbit census satisfies Σ = |det| = 6 + 7√3/2 to 2 ulp. Nine orbit
/// faces: eight hexagons and the single 24-gon that is the dodecagon
/// interior at this shallow angle.
pub fn ah_dod_5() -> LatticeTiling {
    uniform(
        "ah-dod-5",
        LAT_A,
        "Interior-gated Hankin θ-field on the truncated-hexagonal dodecagon grid (5)",
        "Truncated-hexagonal dodecagon grid (3.12.12 substrate, side-1 dodecagons, triangular lattice basis [(3/2+√3, 1+√3/2), (0, 2+√3)]) with every dodecagon edge midpoint's Hankin rays EXTENDED across the substrate at the SHALLOW uniform engine field angle θe = 5° (Kaplan θK = 85°, δ = 0; DOD-ONLY midpoint policy — the gap triangles fire nothing). Closed through the engine's INTERIOR-completeness gate at patch k = 3: every ray with its midpoint in the patch interior pairs edge-to-edge and the orbit census satisfies Σ = |det| = 6+7√3/2 to 2 ulp, while the DEFAULT whole-box gate refuses the same field on a constant rim of greedy steal-chains (the mechanism that refused `ah-oct-k70`/`ah-oct-k80` before their rescue). Nine orbit faces — eight hexagons plus the 24-gon dodecagon interior; corner histogram {6: 8, 24: 1}. Measured never-clean at δ = 60 (odd-degree vertices in the view). Orbit census, angles and refusals pinned in the kit. Unproven.",
    )
}

/// The card `ah-dod-b-5`: the same shallow uniform θe = 5° (Kaplan
/// θK = 85°) on the great-rhombitrihexagonal (4.6.12) lattice,
/// interior-gated at k = 3 with Σ = |det| = 9 + 6√3 to 8 ulp (the honest
/// strict-ulp caveat: inside the engine's 1e-12·|det| witness, beyond the
/// two-ulp audit line). Twelve orbit faces — three quadrilaterals, two
/// hexagons, six octagons and the 24-gon dodecagon interior.
pub fn ah_dod_b_5() -> LatticeTiling {
    uniform(
        "ah-dod-b-5",
        LAT_B,
        "Interior-gated Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (5)",
        "Great-rhombitrihexagonal dodecagon grid (4.6.12 substrate, side-1 dodecagons, triangular lattice basis [(3+√3, 0), ((3+√3)/2, (3+√3)√3/2)]) with every dodecagon edge midpoint's Hankin rays EXTENDED across the substrate at the SHALLOW uniform engine field angle θe = 5° (Kaplan θK = 85°, δ = 0; DOD-ONLY midpoint policy — the gap squares and hexagons fire nothing). Closed through the engine's INTERIOR-completeness gate at patch k = 3: the interior pairs every ray and the orbit census satisfies Σ = |det| = 9+6√3 to 8 ulp (inside the engine's 1e-12·|det| witness, beyond the stricter two-ulp audit — stated, not smoothed), while the DEFAULT whole-box gate refuses the same field on the same constant rim of greedy steal-chains. Twelve orbit faces — three quadrilaterals, two hexagons, six octagons plus the 24-gon dodecagon interior; corner histogram {4: 3, 6: 2, 8: 6, 24: 1}. Measured never-clean at δ = 60 (odd-degree vertices in the view). Orbit census, angles and refusals pinned in the kit. Unproven.",
    )
}

/// The parity two-class cards: the dodecagons of both parity classes on
/// the parity supercell of `a`, class 0 at θe = 25°, class 1 at θe = 45°.
fn parity(
    id: &'static str,
    a: [Vec2; 2],
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    rescue_card(
        id,
        name,
        description,
        parity_basis(a),
        &parity_templates(a),
        &THETA_PARITY,
        // Measured, not assumed (render-level scan p12 + polygon-level
        // scan p14, 2026-12-05): the parity-superlattice translations
        // {2a1, 2a2, a1+a2, a1-a2} are periods and NOTHING finer is (the
        // declared basis is primitive — a1/2, a2/2 fail), 2-fold
        // rotations at the four half-cell centres of the declared basis,
        // and mirror families in the TWO PERPENDICULAR superlattice
        // directions — the (A) pair at 60/150 degrees, the (B) pair at
        // 30/120, each 2-fold centre at an intersection of the two
        // families. No 3- or 6-fold rotation survives, no other mirror
        // direction (out of a full 0..165 step-15 scan) survives, and
        // the quarter-cell centres that a cmm would put 2-fold rotations
        // on are measured out: rectangular pmm.
        WallpaperGroup::Pmm,
        LatticeKind::Rectangular,
    )
}

/// The card `ah-dod-25-45`: the PARITY two-class Hankin θ-field on the
/// truncated-hexagonal (3.12.12) dodecagon grid — class 0 (even (m + n))
/// at θe = 25° (Kaplan θK = 65°), class 1 (odd) at θe = 45° (θK = 45°),
/// periodic on the parity supercell `⟨2a₁, a₂ − a₁⟩`, interior-gated at
/// k = 3 with Σ = |det| = 12 + 7√3 to 5 ulp (engine witness margin
/// 1.4e3; honest strict-ulp caveat). 32 orbit faces.
///
/// HONEST COLORING STATUS: the 2-coloring is **IMPROPER** — the dodecagon
/// contact graph on this substrate contains triangles, e.g. the
/// dodecagons at (0,0), (1,0) and (0,1), which pairwise share edges and
/// which no 2-coloring can resolve. Parity is a sub-lattice split, not a
/// proper map coloring; the card's geometry never claims otherwise (the
/// strap bends by |θᵢ − θⱼ| = 20° at the dodecagon edges it crosses and
/// runs straight within a class).
pub fn ah_dod_25_45() -> LatticeTiling {
    parity(
        "ah-dod-25-45",
        LAT_A,
        "Parity two-class Hankin θ-field on the truncated-hexagonal dodecagon grid",
        "Truncated-hexagonal dodecagon grid (3.12.12 substrate, side-1 dodecagons) carrying a TWO-CLASS Hankin θ-field: dodecagons are classed by the parity of (m, n) on the basis [(3/2+√3, 1+√3/2), (0, 2+√3)], the field is periodic on the parity supercell [2a₁, a₂−a₁] (index 2, |det| = 12+7√3), class 0 runs θe = 25° (Kaplan θK = 65°) and class 1 θe = 45° (θK = 45°), δ = 0, DOD-ONLY midpoint policy. The strap crosses a dodecagon edge whose two sides differ by bending |θᵢ−θⱼ| = 20° and runs straight within a class. HONEST STATUS: this 2-coloring is IMPROPER — the dodecagon contact graph contains triangles ((0,0), (1,0), (0,1) pairwise share edges), which no 2-coloring resolves; it is a sub-lattice split, not a proper map coloring. The COMPOSITE register refuses the default whole-box entry (measured verbatim, persistent to budget k ≤ 8); no per-angle uniform refusal is claimed. Closed through the engine's INTERIOR-completeness gate at k = 3 with Σ = |det| to 5 ulp (inside the engine's 1e-12·|det| witness, beyond the stricter two-ulp audit — stated, not smoothed). 32 orbit faces; corner histogram {3: 4, 4: 12, 6: 4, 7: 4, 8: 1, 10: 4, 12: 1, 14: 2}. Measured never-clean at δ = 60 (odd-degree vertices in the view). Orbit census pinned in the kit. Unproven.",
    )
}

/// The card `ah-dod-b-25-45`: the parity two-class field on the great
/// rhombitrihexagonal (4.6.12) dodecagon grid — same class rule, same
/// angles, supercell `⟨2b₁, b₂ − b₁⟩`, interior-gated at k = 3 with
/// Σ = |det| = 18 + 12√3 to 1 ulp (engine-order sum; the probe battery
/// saw exact equality under its summation order — ulp is order-
/// dependent, both recorded). 38 orbit faces, including two 28-gons
/// (the widest face class in the register). Coloring honesty: on (B)
/// dodecagons NEVER share an edge (unit squares and hexagons separate
/// them), so the parity here is a class assignment on the dodecagon-
/// centre lattice and the proper/improper vocabulary is vacuous — the
/// card never claims propriety.
pub fn ah_dod_b_25_45() -> LatticeTiling {
    parity(
        "ah-dod-b-25-45",
        LAT_B,
        "Parity two-class Hankin θ-field on the great-rhombitrihexagonal dodecagon grid",
        "Great-rhombitrihexagonal dodecagon grid (4.6.12 substrate, side-1 dodecagons) carrying a TWO-CLASS Hankin θ-field: dodecagons are classed by the parity of (m, n) on the basis [(3+√3, 0), ((3+√3)/2, (3+√3)√3/2)], the field is periodic on the parity supercell [2b₁, b₂−b₁] (index 2, |det| = 18+12√3), class 0 runs θe = 25° (Kaplan θK = 65°) and class 1 θe = 45° (θK = 45°), δ = 0, DOD-ONLY midpoint policy. The strap crosses a dodecagon edge whose two sides differ by bending 20° and runs straight within a class. COLORING HONESTY: on (B) dodecagons never share an edge (unit squares and hexagons separate them), so the parity is a class assignment on the dodecagon-centre lattice — the proper/improper vocabulary is vacuous here and propriety is not claimed; the same rule on (A) is an IMPROPER sub-lattice split (the (A) contact graph has triangles). The COMPOSITE register refuses the default whole-box entry (measured verbatim, persistent to budget k ≤ 8); no per-angle uniform refusal is claimed. Closed through the engine's INTERIOR-completeness gate at k = 3 with Σ = |det| = 18+12√3 to 1 ulp under the engine-order sum (the probe battery saw 0 ulp under its summation order — ulp is order-dependent, both measured, stated). 38 orbit faces — 24 quadrilaterals plus 7-, 8-, 9-gons and two 28-gons; corner histogram {4: 24, 7: 4, 8: 4, 9: 4, 28: 2}. Measured never-clean at δ = 60 (odd-degree vertices in the view). Orbit census pinned in the kit. Unproven.",
    )
}

/// The tricolor three-class cards: the three class representatives on the
/// tricolor supercell of `a`, one engine angle per class from `theta_e`.
fn tricolor(
    id: &'static str,
    a: [Vec2; 2],
    theta_e: &[f64; 3],
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    rescue_card(
        id,
        name,
        description,
        tricolor_basis(a),
        &tricolor_templates(a),
        theta_e,
        // Measured, not assumed (render-level scan p12 + polygon-level
        // scan p14, 2026-12-05): the tricolor-kernel translations {3a1,
        // a1+a2} are periods and nothing finer is, 3-fold rotations at
        // the three class-0 dodecagon centres per declared cell and
        // NOTHING of order 2 or 6 anywhere in the scan grid, and three
        // mirror families through those centres 60 degrees apart — the
        // (A) triple at 30/90/150 degrees, the (B) triple at 0/60/120.
        // No other mirror direction (full 0..165 step-15 scan) survives
        // and the triangle-centre 3-fold candidates fail, which rules
        // p31m out: hexagonal p3m1. The kernel {m = n mod 3} is a
        // hexagonal point set (its six shortest vectors have equal length
        // at 60 degrees) even though the declared basis is not the
        // canonical equal-length pair.
        WallpaperGroup::P3m1,
        LatticeKind::Hexagonal,
    )
}

/// The card `ah-dod-tri-25-45-65`: the tricolor three-class Hankin
/// θ-field on the truncated-hexagonal (3.12.12) dodecagon grid — class
/// `c = (m + 2n) mod 3` runs θe = {25°, 45°, 65°} (Kaplan θK = {65°, 45°,
/// 25°}), periodic on the tricolor supercell `⟨3a₁, a₁ + a₂⟩`,
/// interior-gated at k = 3 with Σ = |det| = 18 + 21√3/2 to 12 ulp (the
/// honest caveat: engine witness 4.2e3 inside 1e-12·|det|, beyond the
/// two-ulp audit). 63 orbit faces. Unlike the parity cards this coloring
/// IS **proper** on this substrate — the six edge-steps shift
/// `(m + 2n) mod 3` by ±1 or ±2, never 0 — so dodecagons sharing an edge
/// always differ (each 3.12.12 vertex hosts exactly two dodecagons, of
/// DIFFERENT classes).
pub fn ah_dod_tri_25_45_65() -> LatticeTiling {
    tricolor(
        "ah-dod-tri-25-45-65",
        LAT_A,
        &THETA_TRI_A,
        "Tricolor three-class Hankin θ-field on the truncated-hexagonal dodecagon grid",
        "Truncated-hexagonal dodecagon grid (3.12.12 substrate, side-1 dodecagons) carrying a THREE-CLASS Hankin θ-field on the PROPER tricoloring c(m, n) = (m + 2n) mod 3 of the dodecagon-centre lattice [(3/2+√3, 1+√3/2), (0, 2+√3)]: the six edge-steps ±a₁, ±a₂, ±(a₁−a₂) shift c by ±1 or ±2 (never 0), so dodecagons sharing an edge always differ (each 3.12.12 vertex hosts exactly two dodecagons, of different classes). The field is periodic on the tricolor supercell [3a₁, a₁+a₂] (index 3, |det| = 18+21√3/2) and runs θe = 25°/45°/65° on classes 0/1/2 (Kaplan θK = 65°/45°/25°), δ = 0, DOD-ONLY midpoint policy. Because the angle ordering follows the class INDEX, the strap bends by 20° or 40° depending on the ordered pair of classes it crosses, and the card is asymmetric by construction. The COMPOSITE register refuses the default whole-box entry (measured verbatim, persistent to budget k ≤ 8); no per-angle uniform refusal is claimed (θe = 45 uniform is the landed ah-dod-45, θe = 65 lies in the landed (A) closing window). Closed through the engine's INTERIOR-completeness gate at k = 3 with Σ = |det| to 12 ulp (inside the engine's 1e-12·|det| witness, beyond the stricter two-ulp audit — stated, not smoothed). 63 orbit faces; corner histogram {3: 6, 4: 21, 5: 6, 6: 13, 8: 12, 10: 3, 12: 2}. Measured never-clean at δ = 60 (odd-degree vertices in the view). Orbit census pinned in the kit. Unproven.",
    )
}

/// The card `ah-dod-b-tri-20-30-45`: the tricolor three-class field on
/// the great rhombitrihexagonal (4.6.12) dodecagon grid — class
/// `c = (m + 2n) mod 3` runs θe = {20°, 30°, 45°} (Kaplan θK = {70°, 60°,
/// 45°}), periodic on the tricolor supercell `⟨3b₁, b₁ + b₂⟩`,
/// interior-gated at k = 3 with Σ = |det| = 27 + 18√3 exact (0 ulp under
/// both the probe battery's and this kit's summation orders).
/// 42 orbit faces. Proper for the same reason as [`ah_dod_tri_25_45_65`];
/// the kink set here is {10°, 15°, 25°}.
pub fn ah_dod_b_tri_20_30_45() -> LatticeTiling {
    tricolor(
        "ah-dod-b-tri-20-30-45",
        LAT_B,
        &THETA_TRI_B,
        "Tricolor three-class Hankin θ-field on the great-rhombitrihexagonal dodecagon grid",
        "Great-rhombitrihexagonal dodecagon grid (4.6.12 substrate, side-1 dodecagons) carrying a THREE-CLASS Hankin θ-field on the PROPER tricoloring c(m, n) = (m + 2n) mod 3 of the dodecagon-centre lattice [(3+√3, 0), ((3+√3)/2, (3+√3)√3/2)]: the six edge-steps ±b₁, ±b₂, ±(b₁−b₂) shift c by ±1 or ±2 (never 0), so the coloring is PROPER wherever dodecagons are edge-adjacent; on (B) dodecagons never share an edge (squares and hexagons separate them), so propriety is vacuous and the formula's role is the periodic class assignment. The field is periodic on the tricolor supercell [3b₁, b₁+b₂] (index 3, |det| = 27+18√3) and runs θe = 20°/30°/45° on classes 0/1/2 (Kaplan θK = 70°/60°/45°), δ = 0, DOD-ONLY midpoint policy. Because the angle ordering follows the class INDEX the strap bends by 10°, 15° or 25° depending on the ordered class pair, and the card is asymmetric by construction. The COMPOSITE register refuses the default whole-box entry (measured verbatim, persistent to budget k ≤ 8); no per-angle uniform refusal is claimed (θe = 45 uniform is the landed ah-dod-b-45). Closed through the engine's INTERIOR-completeness gate at k = 3 with Σ = |det| = 27+18√3 EXACTLY (zero ulp). 42 orbit faces; corner histogram {3: 6, 4: 15, 7: 6, 8: 6, 10: 6, 24: 3}. Measured never-clean at δ = 60 (odd-degree vertices in the view). Orbit census pinned in the kit. Unproven.",
    )
}
