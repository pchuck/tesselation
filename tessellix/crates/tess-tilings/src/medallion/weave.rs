//! Medallion weave wiring — the third-layer surface between the
//! catalog records and the strapwork engine (design doc:
//! `docs/medallion-third-layer-design.md`).
//!
//! The trait hooks [`Tiling::suppressed_seeds`] / [`Tiling::extra_walls`]
//! default to empty for every `LatticeTiling`-backed tiling: the
//! registry and the culling list keep those tilings as *values*, so a
//! value cannot override the hooks. Composition tilings that are
//! values register their layer beside the registry instead, keyed by
//! tiling id ([`medallion_layer_specs`]); [`medallion_wiring`] merges
//! both sources into the fused construction. The engine only ever
//! sees `Vec<Wall>` segments and two opaque labels (design F7) — this
//! module adds no `Tiling` implementation and no registry movement
//! (the 246 built-ins / 341 memberships are untouched).
//!
//! Rows are either ungated — fused by [`medallion_wiring`] /
//! [`fused_weave`] under `--medallion-weave` — or **motif-gated**
//! ([`MedallionLayerSpec::motif`]): a `Some(m)` row fuses only when
//! `--motif m` names it ([`fused_weave_motif`]), so the §22e monster
//! layers stay off-state byte-identical under the plain weave.
//!
//! One row may additionally declare a **declared interstitial
//! secondary** ([`MedallionLayerSpec::interstitial`]): a chosen,
//! parameterized layer over the suppressed interstice tiles
//! ([`InterstitialSel`], selected by `--interstitial-weave`) fused
//! together with the row's primary layer by
//! [`fused_weave_interstitial`] — the secondary rides the same
//! `extra` slice through the same [`walls_layered`] call, so the
//! engine sees one fused layer. The flag is a byte no-op when absent.
//!
//! [`Tiling::suppressed_seeds`]: tess_core::tiling::Tiling::suppressed_seeds
//! [`Tiling::extra_walls`]: tess_core::tiling::Tiling::extra_walls

use tess_core::geometry::BBox;
use tess_core::strapwork::{walls, walls_layered, MedallionContext, Wall};
use tess_core::tiling::{Tiling, Tile};

/// The interstice figure chosen by `--interstitial-weave` — selected
/// by the operator, never inferred from the fused map's contact angle
/// (a selection rule is phase 2, out of scope here): `Plain { deg }`
/// is the generic PIC wall layer re-fired at `deg` on the
/// interstice tiles only, `Star { deg }` the per-interstice 6-point
/// Hankin star at contact angle `deg`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InterstitialSel {
    /// The generic wall layer at contact angle `deg` (interstice
    /// tiles only).
    Plain { deg: f64 },
    /// The 6-point Hankin star at contact angle `deg`.
    Star { deg: f64 },
}

/// One row of the layer table: the composition tiling's id, the two
/// opaque labels the §4.4 gate error names, the suppressed seeds (the
/// hull footprint, design §9.3), and the pure emitter deriving the
/// record segments from the emitted tiles.
pub struct MedallionLayerSpec {
    pub tiling_id: &'static str,
    pub record: &'static str,
    pub absorption: &'static str,
    pub suppressed: &'static [u32],
    /// Motif gate: `None` fuses under `--medallion-weave`; `Some(m)`
    /// fuses only under `--motif m` (the §22e monster layers — the
    /// medallions are vertex-centered and virtual, so `suppressed`
    /// stays empty: every tile is a wall carrier).
    pub motif: Option<&'static str>,
    pub extra: fn(&[Tile]) -> Vec<Wall>,
    /// Declared interstitial secondary: `Some(emitter)` = the row
    /// declares a chosen figure over its suppressed interstice tiles,
    /// selected by `--interstitial-weave` ([`InterstitialSel`]) and
    /// fused by [`fused_weave_interstitial`]; `None` = no declared
    /// secondary (the flag's named refusal on that tiling).
    pub interstitial: Option<fn(&[Tile], InterstitialSel) -> Vec<Wall>>,
}

/// The layer table (see the module docs for why the table exists
/// beside the registry).
pub fn medallion_layer_specs() -> &'static [MedallionLayerSpec] {
    &[
        MedallionLayerSpec {
            tiling_id: "dodecagon-hexagram-honeycomb",
            record: "M172 {12/4} dodecagon \u{2295} {6/2} hexagram",
            absorption: "LandingIdentity",
            suppressed: &[0, 1],
            motif: None,
            extra: crate::families::islamic::dodecagon_hexagram_honeycomb::medallion_extra_walls,
            interstitial: Some(
                crate::families::islamic::dodecagon_hexagram_honeycomb::interstitial_walls,
            ),
        },
        MedallionLayerSpec {
            tiling_id: "khatam-ring-4-8-8",
            record: "M53 {8/2} khatam octagon \u{2295} interstice square (24d instance 2)",
            absorption: "LandingIdentity",
            suppressed: &[0],
            motif: None,
            extra: crate::families::islamic::khatam_ring::medallion_extra_walls,
            interstitial: None,
        },
        MedallionLayerSpec {
            tiling_id: "girih-quasiperiodic",
            record: "P1 {10/3} decagon rosette medallion (Darb-i-Imam interleave)",
            absorption: "LandingIdentity",
            suppressed: &[0],
            motif: None,
            extra: crate::families::islamic::girih_qc_weave::medallion_extra_walls,
            interstitial: Some(
                crate::families::islamic::girih_qc_weave::interstitial_walls,
            ),
        },
        MedallionLayerSpec {
            tiling_id: "ammann-beenker",
            record: "22e {16/8} hexadecagon monster (Ammann-Beenker)",
            absorption: "LandingIdentity",
            suppressed: &[],
            motif: Some("22e"),
            extra: crate::medallion::motif22e::ab_extra_walls,
            interstitial: None,
        },
        MedallionLayerSpec {
            tiling_id: "penrose",
            record: "22e {10/2} decagon monster (Penrose)",
            absorption: "BoundaryInference",
            suppressed: &[],
            motif: Some("22e"),
            extra: crate::medallion::motif22e::penrose_extra_walls,
            interstitial: None,
        },
        MedallionLayerSpec {
            tiling_id: "penrose",
            record: "22e Kepler Aa five-overlap rosette (figure-only)",
            absorption: "BoundaryInference",
            suppressed: &[],
            motif: Some("aa"),
            extra: crate::medallion::motif_aa::aa_extra_walls,
            interstitial: None,
        },
    ]
}

/// The resolved layer for one emission of one tiling: what was
/// suppressed (seeds and tiles, for the gate context) and the fused
/// `extra` segments, with the labels a named error carries.
pub struct MedallionWiring {
    pub record: &'static str,
    pub absorption: &'static str,
    pub suppressed_seeds: Vec<u32>,
    pub suppressed: Vec<Tile>,
    pub extra: Vec<Wall>,
}

/// Merge the trait hooks and the layer table for `t`'s current
/// emission. `None` means no layer at all: the caller must stay on
/// the plain two-layer pipeline (the off-state, byte-identical).
/// Only ungated rows ([`MedallionLayerSpec::motif`] `= None`) take
/// part — motif rows need [`fused_weave_motif`].
pub fn medallion_wiring(t: &dyn Tiling, tiles: &[Tile], region: &BBox) -> Option<MedallionWiring> {
    wiring_with(t, tiles, region, None)
}

/// The shared merge: `motif = None` selects the ungated rows (the
/// `--medallion-weave` wiring), `motif = Some(m)` the rows gated by
/// `--motif m`. Trait hooks always contribute (they are the tiling's
/// own layer, never motif-gated).
fn wiring_with(
    t: &dyn Tiling,
    tiles: &[Tile],
    region: &BBox,
    motif: Option<&str>,
) -> Option<MedallionWiring> {
    let mut seeds = t.suppressed_seeds();
    let mut extra = t.extra_walls(tiles, region);
    let mut labels: Option<(&'static str, &'static str)> = None;
    if !seeds.is_empty() || !extra.is_empty() {
        labels = Some((t.name(), "tiling-supplied"));
    }
    if let Some(spec) = medallion_layer_specs()
        .iter()
        .find(|s| s.tiling_id == t.id() && s.motif == motif)
    {
        for s in spec.suppressed {
            if !seeds.contains(s) {
                seeds.push(*s);
            }
        }
        extra.extend((spec.extra)(tiles));
        labels = Some((spec.record, spec.absorption));
    }
    if seeds.is_empty() && extra.is_empty() {
        return None;
    }
    let suppressed: Vec<Tile> = tiles
        .iter()
        .filter(|x| seeds.contains(&x.seed))
        .cloned()
        .collect();
    let (record, absorption) = labels.unwrap_or(("layer", "unspecified"));
    Some(MedallionWiring {
        record,
        absorption,
        suppressed_seeds: seeds,
        suppressed,
        extra,
    })
}

/// Owned §4.4 gate context (the engine's [`MedallionContext`] borrows;
/// this owns the tile/segment lists so they can travel with a plan).
pub struct OwnedMed {
    pub record: &'static str,
    pub absorption: &'static str,
    pub suppressed: Vec<Tile>,
    pub extra: Vec<Wall>,
}

impl OwnedMed {
    /// Borrow as the engine's gate context.
    pub fn ctx(&self) -> MedallionContext<'_> {
        MedallionContext {
            record: self.record,
            absorption: self.absorption,
            suppressed: &self.suppressed,
            extra: &self.extra,
        }
    }
}

/// The fused third-layer wall emission plus the gate context.
pub struct FusedWeave {
    pub walls: Vec<Wall>,
    /// `None` = off-state (no layer): callers must use the plain
    /// [`tess_core::strapwork::plan_decoration`] path byte-identically.
    pub med: Option<OwnedMed>,
}

/// Fuse `t`'s medallion layer into the wall set at contact angle
/// `delta_deg` (the suppression-filtered generic firing plus the
/// record segments, [`walls_layered`]). With no layer this is exactly
/// `walls(tiles, delta_deg)`.
pub fn fused_weave(
    t: &dyn Tiling,
    tiles: &[Tile],
    region: &BBox,
    delta_deg: f64,
) -> FusedWeave {
    fuse(t, tiles, region, delta_deg, None)
}

/// The row of `tiling_id` gated by motif `motif`, if any.
pub fn motif_layer_spec(tiling_id: &str, motif: &str) -> Option<&'static MedallionLayerSpec> {
    medallion_layer_specs()
        .iter()
        .find(|s| s.tiling_id == tiling_id && s.motif == Some(motif))
}

/// The ids carrying motif `motif` (for the CLI's named refusal).
pub fn motif_carriers(motif: &str) -> Vec<&'static str> {
    medallion_layer_specs()
        .iter()
        .filter(|s| s.motif == Some(motif))
        .map(|s| s.tiling_id)
        .collect()
}

/// The row of `tiling_id` declaring an interstitial secondary, if
/// any. The secondary is fused together with the row's own primary
/// layer, whatever that row's motif gate — so the lookup keys on
/// `interstitial`, not `motif`.
pub fn interstitial_layer_spec(tiling_id: &str) -> Option<&'static MedallionLayerSpec> {
    medallion_layer_specs()
        .iter()
        .find(|s| s.tiling_id == tiling_id && s.interstitial.is_some())
}

/// The ids carrying a declared interstitial secondary (for the CLI's
/// named refusal).
pub fn interstitial_carriers() -> Vec<&'static str> {
    medallion_layer_specs()
        .iter()
        .filter(|s| s.interstitial.is_some())
        .map(|s| s.tiling_id)
        .collect()
}

/// The ids carrying the C2 construction render (islamic expansion,
/// phase 2): the medallion chord layer must be the 15°-grid
/// orientation arrangement the class filter addresses. Measured
/// scope: the honeycomb card only — its `extra_walls` emission dedups
/// to canonical lines that all sit on the 15° grid, and the reaching
/// class families (S avoiding the three forbidden consecutive triples)
/// split into parity-clean maps. Every other tiling is the CLI's named
/// refusal.
pub fn construction_carriers() -> Vec<&'static str> {
    vec!["dodecagon-hexagram-honeycomb"]
}

/// Fuse `t`'s **motif-gated** layer at contact angle `delta_deg`.
/// `None` means `t` carries no row for `motif`: the caller refuses by
/// name ([`motif_carriers`]) — never a silent fall back to the plain
/// pipeline. The ungated rows do not take part; the off-state (no
/// `--motif`) stays on the byte-identical two-layer path.
pub fn fused_weave_motif(
    t: &dyn Tiling,
    tiles: &[Tile],
    region: &BBox,
    delta_deg: f64,
    motif: &str,
) -> Option<FusedWeave> {
    if motif_layer_spec(t.id(), motif).is_none() {
        return None;
    }
    Some(fuse(t, tiles, region, delta_deg, Some(motif)))
}

/// Fuse `t`'s **declared interstitial secondary** at contact angle
/// `delta_deg`: the row's primary layer (as under [`fused_weave`],
/// with the row's own motif gate) plus the chosen interstice figure
/// ([`InterstitialSel`]), both riding the same `extra` slice through
/// one [`walls_layered`] call — zero engine change. `None` means `t`
/// declares no secondary: the caller refuses by name
/// ([`interstitial_carriers`]) — never a silent no-op. The record /
/// absorption labels stay the primary row's: the secondary is part of
/// the same declared layer, and the engine's [`MedallionContext`]
/// carries one record label.
pub fn fused_weave_interstitial(
    t: &dyn Tiling,
    tiles: &[Tile],
    region: &BBox,
    delta_deg: f64,
    sel: InterstitialSel,
) -> Option<FusedWeave> {
    let spec = interstitial_layer_spec(t.id())?;
    let w = wiring_with(t, tiles, region, spec.motif)?;
    let mut extra = w.extra;
    extra.extend((spec.interstitial.expect("carrier row declares an emitter"))(tiles, sel));
    let kept: Vec<Tile> = tiles
        .iter()
        .filter(|x| !w.suppressed_seeds.contains(&x.seed))
        .cloned()
        .collect();
    let walls = walls_layered(&kept, delta_deg, &extra);
    Some(FusedWeave {
        walls,
        med: Some(OwnedMed {
            record: w.record,
            absorption: w.absorption,
            suppressed: w.suppressed,
            extra,
        }),
    })
}

/// The C2 construction render (islamic expansion, phase 2): the
/// carrier's medallion chord layer emitted as **full supporting lines
/// clipped to `region`**, restricted to the orientation-class set
/// `classes` (validated class indices), with the **generic δ-ray layer
/// dropped** — the wall map is δ-free (`delta`-independent). The
/// placement is unchanged per lattice site: the lines pass through the
/// chords' own supporting lines (extension, never re-placement), and
/// the split pass is the engine's own over the bare layer
/// ([`tess_core::strapwork::fuse_extra`]). `None` means `t` carries no
/// construction layer: the caller refuses by name
/// ([`construction_carriers`]) — never a silent no-op. The medallion
/// gate context stays the row's own (record/absorption/suppressed/
/// raw chords), so the decoration gate names the record behind any
/// open end exactly as under [`fused_weave`].
pub fn fused_construction_lines(
    t: &dyn Tiling,
    tiles: &[Tile],
    region: &BBox,
    classes: &[u8],
) -> Option<FusedWeave> {
    if !construction_carriers().contains(&t.id()) {
        return None;
    }
    let w = wiring_with(t, tiles, region, None)?;
    let walls = tess_core::construction::construction_walls(&w.extra, region, classes);
    Some(FusedWeave {
        walls,
        med: Some(OwnedMed {
            record: w.record,
            absorption: w.absorption,
            suppressed: w.suppressed,
            extra: w.extra,
        }),
    })
}

/// The shared fusion: build the [`wiring_with`] layer, drop the
/// suppressed tiles, fuse the record segments through
/// [`walls_layered`].
fn fuse(
    t: &dyn Tiling,
    tiles: &[Tile],
    region: &BBox,
    delta_deg: f64,
    motif: Option<&str>,
) -> FusedWeave {
    match wiring_with(t, tiles, region, motif) {
        None => FusedWeave {
            walls: walls(tiles, delta_deg),
            med: None,
        },
        Some(w) => {
            let kept: Vec<Tile> = tiles
                .iter()
                .filter(|x| !w.suppressed_seeds.contains(&x.seed))
                .cloned()
                .collect();
            let walls = walls_layered(&kept, delta_deg, &w.extra);
            FusedWeave {
                walls,
                med: Some(OwnedMed {
                    record: w.record,
                    absorption: w.absorption,
                    suppressed: w.suppressed,
                    extra: w.extra,
                }),
            }
        }
    }
}
