//! Isohedral family: the parameterized isohedral (IH) types —
//! Grünbaum–Shephard's IH1–IH93 monohedral tiling types realized as
//! incidence symbols over their topologies, with shaped edges as
//! exact per-orbit polylines (the "Escher arc", PROPOSED.md §13).
//!
//! Owned here: module declarations, `register` (the family's registry
//! slice, in within-tab order), `classification` arms, the family's
//! lattice-culling entries and the family census pin. The family doc is
//! `docs/families/isohedral.md`. Design doc: `docs/isohedral-generator-design.md`.

use tess_core::Registry;
use tess_core::classify::TilingClass;

/// Submodules: the exact `Q(√3)` field, the generic engine over pinned
/// Tactile type records, the shared `Tiling` plumbing, the generated
/// per-type data tables (`data_ih*`, spike5 codegen), and one module per
/// shipped instance.
pub(crate) mod engine;
pub(crate) mod field;
pub(crate) mod instance;
pub(crate) mod marks;

mod data_ih1;
mod data_ih10;
mod data_ih11;
mod data_ih12;
mod data_ih13;
mod data_ih14;
mod data_ih15;
mod data_ih16;
mod data_ih17;
mod data_ih18;
mod data_ih2;
mod data_ih20;
mod data_ih21;
mod data_ih22;
mod data_ih23;
mod data_ih24;
mod data_ih25;
mod data_ih26;
mod data_ih27;
mod data_ih28;
mod data_ih29;
mod data_ih3;
mod data_ih30;
mod data_ih31;
mod data_ih32;
mod data_ih33;
mod data_ih34;
mod data_ih36;
mod data_ih37;
mod data_ih38;
mod data_ih39;
mod data_ih4;
mod data_ih40;
mod data_ih41;
mod data_ih42;
mod data_ih43;
mod data_ih44;
mod data_ih45;
mod data_ih46;
mod data_ih47;
mod data_ih49;
mod data_ih5;
mod data_ih50;
mod data_ih51;
mod data_ih52;
mod data_ih53;
mod data_ih54;
mod data_ih55;
mod data_ih56;
mod data_ih57;
mod data_ih58;
mod data_ih59;
mod data_ih6;
mod data_ih61;
mod data_ih62;
mod data_ih64;
mod data_ih66;
mod data_ih67;
mod data_ih68;
mod data_ih69;
mod data_ih7;
mod data_ih71;
mod data_ih72;
mod data_ih73;
mod data_ih74;
mod data_ih76;
mod data_ih77;
mod data_ih78;
mod data_ih79;
mod data_ih8;
mod data_ih81;
mod data_ih82;
mod data_ih83;
mod data_ih84;
mod data_ih85;
mod data_ih86;
mod data_ih88;
mod data_ih9;
mod data_ih90;
mod data_ih91;
mod data_ih93;
mod ih1;
mod ih10;
mod ih11;
mod ih12;
mod ih13;
mod ih14;
mod ih15;
mod ih16;
mod ih17;
mod ih18;
mod ih2;
mod ih20;
mod ih21;
mod ih22;
mod ih23;
mod ih24;
mod ih25;
mod ih26;
mod ih27;
mod ih28;
mod ih29;
mod ih3;
mod ih30;
mod ih31;
mod ih32;
mod ih33;
mod ih34;
mod ih36;
mod ih37;
mod ih38;
mod ih39;
mod ih4;
mod ih40;
mod ih41;
mod ih42;
mod ih43;
mod ih44;
mod ih45;
mod ih46;
mod ih47;
mod ih49;
mod ih5;
mod ih50;
mod ih51;
mod ih52;
mod ih53;
mod ih54;
mod ih55;
mod ih56;
mod ih57;
mod ih58;
mod ih59;
mod ih6;
mod ih61;
mod ih62;
mod ih64;
mod ih66;
mod ih67;
mod ih68;
mod ih69;
mod ih7;
mod ih71;
mod ih72;
mod ih73;
mod ih74;
mod ih76;
mod ih77;
mod ih78;
mod ih79;
mod ih8;
mod ih81;
mod ih82;
mod ih83;
mod ih84;
mod ih85;
mod ih86;
mod ih88;
mod ih9;
mod ih90;
mod ih91;
mod ih93;

/// The family's registry slice, in within-tab order.
pub fn register(mut r: Registry) -> Registry {
    r = r.register(ih1::TILING);
    r = r.register(ih2::TILING);
    r = r.register(ih3::TILING);
    r = r.register(ih4::TILING);
    r = r.register(ih5::TILING);
    r = r.register(ih6::TILING);
    r = r.register(ih7::TILING);
    r = r.register(ih8::TILING);
    r = r.register(ih9::TILING);
    r = r.register(ih10::TILING);
    r = r.register(ih11::TILING);
    r = r.register(ih12::TILING);
    r = r.register(ih13::TILING);
    r = r.register(ih14::TILING);
    r = r.register(ih15::TILING);
    r = r.register(ih16::TILING);
    r = r.register(ih17::TILING);
    r = r.register(ih18::TILING);
    r = r.register(ih20::TILING);
    r = r.register(ih21::TILING);
    r = r.register(ih22::TILING);
    r = r.register(ih23::TILING);
    r = r.register(ih24::TILING);
    r = r.register(ih25::TILING);
    r = r.register(ih26::TILING);
    r = r.register(ih27::TILING);
    r = r.register(ih28::TILING);
    r = r.register(ih29::TILING);
    r = r.register(ih30::TILING);
    r = r.register(ih31::TILING);
    r = r.register(ih32::TILING);
    r = r.register(ih33::TILING);
    r = r.register(ih34::TILING);
    r = r.register(ih36::TILING);
    r = r.register(ih37::TILING);
    r = r.register(ih38::TILING);
    r = r.register(ih39::TILING);
    r = r.register(ih40::TILING);
    r = r.register(ih41::TILING);
    r = r.register(ih42::TILING);
    r = r.register(ih43::TILING);
    r = r.register(ih44::TILING);
    r = r.register(ih45::TILING);
    r = r.register(ih46::TILING);
    r = r.register(ih47::TILING);
    r = r.register(ih49::TILING);
    r = r.register(ih50::TILING);
    r = r.register(ih51::TILING);
    r = r.register(ih52::TILING);
    r = r.register(ih53::TILING);
    r = r.register(ih54::TILING);
    r = r.register(ih55::TILING);
    r = r.register(ih56::TILING);
    r = r.register(ih57::TILING);
    r = r.register(ih58::TILING);
    r = r.register(ih59::TILING);
    r = r.register(ih61::TILING);
    r = r.register(ih62::TILING);
    r = r.register(ih64::TILING);
    r = r.register(ih66::TILING);
    r = r.register(ih67::TILING);
    r = r.register(ih68::TILING);
    r = r.register(ih69::TILING);
    r = r.register(ih71::TILING);
    r = r.register(ih72::TILING);
    r = r.register(ih73::TILING);
    r = r.register(ih74::TILING);
    r = r.register(ih76::TILING);
    r = r.register(ih77::TILING);
    r = r.register(ih78::TILING);
    r = r.register(ih79::TILING);
    r = r.register(ih81::TILING);
    r = r.register(ih82::TILING);
    r = r.register(ih83::TILING);
    r = r.register(ih84::TILING);
    r = r.register(ih85::TILING);
    r = r.register(ih86::TILING);
    r = r.register(ih88::TILING);
    r = r.register(ih90::TILING);
    r = r.register(ih91::TILING);
    r = r.register(ih93::TILING);
    r
}

/// The family's classification arms (see `crate::classify` for the
/// composer and the shared constructor helpers).
///
/// Every shipped type is 1-isohedral by definition. The summary line is
/// kept short enough to fit the card width (face configuration + the
/// symbol — no `isohedral` class field, no `dual_of`, no attribution):
/// the IH type number lives in the `method` text ("`IH<n> incidence
/// symbol`"), and the 1-isohedral and dual facts are documented in the
/// family doc and per-tiling docs. Topologies verified by dual census
/// (design doc §6): IH1/6/7/10 on the 6³ honeycomb net (dual:
/// triangular), IH27/29 on the Cairo net V3.3.4.3.4 (dual: snub
/// square) — the 75 phase-2 cards carry their own resolved face
/// configurations in the arms below. All 81 take primary Isohedral and
/// a Laves secondary; no isohedral card carries a PentagonTypes
/// secondary — every card here is an isohedral variant (a deliberate
/// edge deformation, not a pentagon type), the two Cairo-net templates
/// (ih27/ih29) included. The Wallpaper tab is never touched — these are
/// realizations, not group representatives.
pub(crate) fn classification(id: &str) -> Option<TilingClass> {
    use crate::classify::laves;
    Some(match id {
        "ih1-p1-hexagon" => TilingClass {
            method: Some("IH1 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih2-pg-hexagon" => TilingClass {
            method: Some("IH2 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih3-pg-hexagon" => TilingClass {
            method: Some("IH3 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih4-p2-hexagon" => TilingClass {
            method: Some("IH4 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih5-pgg-hexagon" => TilingClass {
            method: Some("IH5 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih6-pgg-hexagon" => TilingClass {
            method: Some("IH6 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih7-p3-hexagon" => TilingClass {
            method: Some("IH7 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih8-p2-hexagon" => TilingClass {
            method: Some("IH8 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih9-pgg-hexagon" => TilingClass {
            method: Some("IH9 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih10-p3-hexagon" => TilingClass {
            method: Some("IH10 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih11-p6-hexagon" => TilingClass {
            method: Some("IH11 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih12-cm-hexagon" => TilingClass {
            method: Some("IH12 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih13-pmg-hexagon" => TilingClass {
            method: Some("IH13 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih14-cm-hexagon" => TilingClass {
            method: Some("IH14 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih15-pmg-hexagon" => TilingClass {
            method: Some("IH15 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih16-p31m-hexagon" => TilingClass {
            method: Some("IH16 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih17-cmm-hexagon" => TilingClass {
            method: Some("IH17 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih18-p31m-hexagon" => TilingClass {
            method: Some("IH18 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih20-p6m-hexagon" => TilingClass {
            method: Some("IH20 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.3.3", "triangular")
        },
        "ih21-p6-pentagon" => TilingClass {
            method: Some("IH21 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.3.6", "snub trihexagonal")
        },
        "ih22-cm-pentagon" => TilingClass {
            method: Some("IH22 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.4.4", "elongated triangular")
        },
        "ih23-p2-pentagon" => TilingClass {
            method: Some("IH23 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.4.4", "elongated triangular")
        },
        "ih24-pmg-pentagon" => TilingClass {
            method: Some("IH24 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.4.4", "elongated triangular")
        },
        "ih25-pgg-pentagon" => TilingClass {
            method: Some("IH25 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.4.4", "elongated triangular")
        },
        "ih26-cmm-pentagon" => TilingClass {
            method: Some("IH26 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.3.4.4", "elongated triangular")
        },
        "ih27-pgg-pentagon" => TilingClass {
            method: Some("IH27 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.4.3.4", "snub square")
        },
        "ih28-p4-pentagon" => TilingClass {
            method: Some("IH28 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.4.3.4", "snub square")
        },
        "ih29-p4g-pentagon" => TilingClass {
            method: Some("IH29 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.3.4.3.4", "snub square")
        },
        "ih30-p31m-quadrilateral" => TilingClass {
            method: Some("IH30 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.4.6.4", "rhombitrihexagonal")
        },
        "ih31-p6-quadrilateral" => TilingClass {
            method: Some("IH31 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.4.6.4", "rhombitrihexagonal")
        },
        "ih32-p6m-quadrilateral" => TilingClass {
            method: Some("IH32 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.4.6.4", "rhombitrihexagonal")
        },
        "ih33-p3-quadrilateral" => TilingClass {
            method: Some("IH33 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.6.3.6", "trihexagonal")
        },
        "ih34-p6-quadrilateral" => TilingClass {
            method: Some("IH34 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.6.3.6", "trihexagonal")
        },
        "ih36-p31m-quadrilateral" => TilingClass {
            method: Some("IH36 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.6.3.6", "trihexagonal")
        },
        "ih37-p6m-quadrilateral" => TilingClass {
            method: Some("IH37 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.6.3.6", "trihexagonal")
        },
        "ih38-p31m-triangle" => TilingClass {
            method: Some("IH38 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.12.12", "truncated hexagonal")
        },
        "ih39-p6-triangle" => TilingClass {
            method: Some("IH39 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.12.12", "truncated hexagonal")
        },
        "ih40-p6m-triangle" => TilingClass {
            method: Some("IH40 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V3.12.12", "truncated hexagonal")
        },
        "ih41-p1-quadrilateral" => TilingClass {
            method: Some("IH41 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih42-pm-quadrilateral" => TilingClass {
            method: Some("IH42 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih43-pg-quadrilateral" => TilingClass {
            method: Some("IH43 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih44-pg-quadrilateral" => TilingClass {
            method: Some("IH44 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih45-cm-quadrilateral" => TilingClass {
            method: Some("IH45 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih46-p2-quadrilateral" => TilingClass {
            method: Some("IH46 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih47-p2-quadrilateral" => TilingClass {
            method: Some("IH47 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih49-pmg-quadrilateral" => TilingClass {
            method: Some("IH49 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih50-pmg-quadrilateral" => TilingClass {
            method: Some("IH50 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih51-pgg-quadrilateral" => TilingClass {
            method: Some("IH51 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih52-pgg-quadrilateral" => TilingClass {
            method: Some("IH52 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih53-pgg-quadrilateral" => TilingClass {
            method: Some("IH53 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih54-cmm-quadrilateral" => TilingClass {
            method: Some("IH54 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih55-p4-quadrilateral" => TilingClass {
            method: Some("IH55 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih56-p4g-quadrilateral" => TilingClass {
            method: Some("IH56 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih57-p2-quadrilateral" => TilingClass {
            method: Some("IH57 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih58-pmg-quadrilateral" => TilingClass {
            method: Some("IH58 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih59-pgg-quadrilateral" => TilingClass {
            method: Some("IH59 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih61-p4-quadrilateral" => TilingClass {
            method: Some("IH61 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih62-p4-quadrilateral" => TilingClass {
            method: Some("IH62 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih64-pm-quadrilateral" => TilingClass {
            method: Some("IH64 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih66-pmg-quadrilateral" => TilingClass {
            method: Some("IH66 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih67-cmm-quadrilateral" => TilingClass {
            method: Some("IH67 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih68-cm-quadrilateral" => TilingClass {
            method: Some("IH68 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih69-pmg-quadrilateral" => TilingClass {
            method: Some("IH69 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih71-p4g-quadrilateral" => TilingClass {
            method: Some("IH71 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih72-pmm-quadrilateral" => TilingClass {
            method: Some("IH72 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih73-p4g-quadrilateral" => TilingClass {
            method: Some("IH73 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih74-cmm-quadrilateral" => TilingClass {
            method: Some("IH74 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih76-p4m-quadrilateral" => TilingClass {
            method: Some("IH76 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.4.4.4", "square")
        },
        "ih77-p6m-triangle" => TilingClass {
            method: Some("IH77 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.6.12", "truncated trihexagonal")
        },
        "ih78-cmm-triangle" => TilingClass {
            method: Some("IH78 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.8.8", "truncated square")
        },
        "ih79-p4-triangle" => TilingClass {
            method: Some("IH79 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.8.8", "truncated square")
        },
        "ih81-p4g-triangle" => TilingClass {
            method: Some("IH81 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.8.8", "truncated square")
        },
        "ih82-p4m-triangle" => TilingClass {
            method: Some("IH82 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V4.8.8", "truncated square")
        },
        "ih83-cm-triangle" => TilingClass {
            method: Some("IH83 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V6.6.6", "hexagonal")
        },
        "ih84-p2-triangle" => TilingClass {
            method: Some("IH84 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V6.6.6", "hexagonal")
        },
        "ih85-pmg-triangle" => TilingClass {
            method: Some("IH85 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V6.6.6", "hexagonal")
        },
        "ih86-pgg-triangle" => TilingClass {
            method: Some("IH86 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V6.6.6", "hexagonal")
        },
        "ih88-p6-triangle" => TilingClass {
            method: Some("IH88 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V6.6.6", "hexagonal")
        },
        "ih90-p6-triangle" => TilingClass {
            method: Some("IH90 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V6.6.6", "hexagonal")
        },
        "ih91-cmm-triangle" => TilingClass {
            method: Some("IH91 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V6.6.6", "hexagonal")
        },
        "ih93-p6m-triangle" => TilingClass {
            method: Some("IH93 incidence symbol"),
            dual_of: None,
            translational: Some("periodic"),
            ..laves(&["Laves"], "V6.6.6", "hexagonal")
        },
        _ => return None,
    })
}

/// This family's entries for the global lattice-culling cross-check
/// (`lattice_culling_tests` in `lib.rs`).
#[cfg(test)]
mod census {
    use super::*;
    use std::collections::BTreeSet;

    /// The family's registry ids — by construction also its
    /// classification arm ids. Update alongside any membership change
    /// (this test fails on drift in either direction: a tiling
    /// registered but not classified, or classified but not
    /// registered).
    const IDS: &[&str] = &[
        "ih1-p1-hexagon",
        "ih2-pg-hexagon",
        "ih3-pg-hexagon",
        "ih4-p2-hexagon",
        "ih5-pgg-hexagon",
        "ih6-pgg-hexagon",
        "ih7-p3-hexagon",
        "ih8-p2-hexagon",
        "ih9-pgg-hexagon",
        "ih10-p3-hexagon",
        "ih11-p6-hexagon",
        "ih12-cm-hexagon",
        "ih13-pmg-hexagon",
        "ih14-cm-hexagon",
        "ih15-pmg-hexagon",
        "ih16-p31m-hexagon",
        "ih17-cmm-hexagon",
        "ih18-p31m-hexagon",
        "ih20-p6m-hexagon",
        "ih21-p6-pentagon",
        "ih22-cm-pentagon",
        "ih23-p2-pentagon",
        "ih24-pmg-pentagon",
        "ih25-pgg-pentagon",
        "ih26-cmm-pentagon",
        "ih27-pgg-pentagon",
        "ih28-p4-pentagon",
        "ih29-p4g-pentagon",
        "ih30-p31m-quadrilateral",
        "ih31-p6-quadrilateral",
        "ih32-p6m-quadrilateral",
        "ih33-p3-quadrilateral",
        "ih34-p6-quadrilateral",
        "ih36-p31m-quadrilateral",
        "ih37-p6m-quadrilateral",
        "ih38-p31m-triangle",
        "ih39-p6-triangle",
        "ih40-p6m-triangle",
        "ih41-p1-quadrilateral",
        "ih42-pm-quadrilateral",
        "ih43-pg-quadrilateral",
        "ih44-pg-quadrilateral",
        "ih45-cm-quadrilateral",
        "ih46-p2-quadrilateral",
        "ih47-p2-quadrilateral",
        "ih49-pmg-quadrilateral",
        "ih50-pmg-quadrilateral",
        "ih51-pgg-quadrilateral",
        "ih52-pgg-quadrilateral",
        "ih53-pgg-quadrilateral",
        "ih54-cmm-quadrilateral",
        "ih55-p4-quadrilateral",
        "ih56-p4g-quadrilateral",
        "ih57-p2-quadrilateral",
        "ih58-pmg-quadrilateral",
        "ih59-pgg-quadrilateral",
        "ih61-p4-quadrilateral",
        "ih62-p4-quadrilateral",
        "ih64-pm-quadrilateral",
        "ih66-pmg-quadrilateral",
        "ih67-cmm-quadrilateral",
        "ih68-cm-quadrilateral",
        "ih69-pmg-quadrilateral",
        "ih71-p4g-quadrilateral",
        "ih72-pmm-quadrilateral",
        "ih73-p4g-quadrilateral",
        "ih74-cmm-quadrilateral",
        "ih76-p4m-quadrilateral",
        "ih77-p6m-triangle",
        "ih78-cmm-triangle",
        "ih79-p4-triangle",
        "ih81-p4g-triangle",
        "ih82-p4m-triangle",
        "ih83-cm-triangle",
        "ih84-p2-triangle",
        "ih85-pmg-triangle",
        "ih86-pgg-triangle",
        "ih88-p6-triangle",
        "ih90-p6-triangle",
        "ih91-cmm-triangle",
        "ih93-p6m-triangle",
    ];

    #[test]
    fn family_census_matches() {
        let r = register(Registry::new());
        assert_eq!(
            r.len(),
            81,
            "isohedral family census — update when adding a tiling to this family"
        );
        let have: BTreeSet<&str> = r.iter().map(|t| t.id()).collect();
        let want: BTreeSet<&str> = IDS.iter().copied().collect();
        assert_eq!(
            have, want,
            "isohedral family membership drift: register() vs IDS"
        );
        for id in IDS {
            assert!(
                classification(id).is_some(),
                "{id} has no classification arm in this family"
            );
        }
    }
}
