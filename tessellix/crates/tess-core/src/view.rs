//! Viewport (pan/zoom state) and color modes.

use crate::geometry::{BBox, Vec2};

/// How tiles are colored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorMode {
    #[default]
    Single,
    /// Color by the tile's `seed` (pattern chosen by the generator).
    Pattern,
    /// Color by prototile index.
    Proto,
    /// Monochrome variant of `Proto`: the same prototile-class indices
    /// drawn from a gray lightness ramp instead of the color palette —
    /// the print/e-ink mode (structure without hue).
    Gray,
    /// Rec.709 grayscale variant of `Pattern`: the same pattern-indexed
    /// selection (`seed % 8`) drawn from a gray lightness ramp instead of
    /// the color palette — pattern structure without hue. Appended after
    /// `Gray` (not before) so the existing ALL-index pins stay stable.
    PatternGray,
    /// Color by the polygon's geometric shape class: the canonical
    /// representative of the polygon's similarity class (reflex-aware
    /// interior angles + edge lengths normalized by the post-merge maximum,
    /// quantized and taken lexicographic-min over all dihedral traversals —
    /// invariant to rotation, translation, scale, mirror, and vertex order),
    /// folded into the palette index space by constraint-solved weights so
    /// genuinely-distinct co-occurring shapes get distinct tones. Polygonal
    /// shape, NOT the prototile class — the geometric counterpart of
    /// `Proto`, shared by every family. Appended after `PatternGray` so the
    /// existing ALL-index pins stay stable.
    Shape,
    /// Color by the shape role already encoded in the tile's `seed` — the
    /// islamic-family star/petal/background distinction (and the same seed
    /// for any family whose seeds carry a class) — drawn from a dedicated
    /// warm/earth ramp (`paint::ROLE_PALETTE`) instead of the rainbow
    /// palette. Appended after `Shape` so the existing ALL-index pins stay
    /// stable.
    Role,
    /// Color by the aperiodic metatile / cluster classification: cap
    /// metatile type (0..=3), hat cluster role (H/T/P/F, seeds 1..=9),
    /// turtle + spectre matching-rule label (0..=8), with a proto-
    /// class fallback for non-aperiodic tiles. Appended last so the
    /// existing ALL-index pins stay stable.
    Metatile,
    /// Color by the tile's geometric orientation: the polygon's dominant
    /// undirected axis (total edge length per axis direction, the
    /// argmax), quantized into a small set of 45-degree buckets — 0°
    /// (axis-aligned, horizontal), 45° (diagonal), 90° (axis-aligned,
    /// vertical), 135° (anti-diagonal) — drawn from a dedicated
    /// 4-entry ramp. The geometric counterpart of `Shape`: it encodes
    /// *how* the tile is laid, not which shape it is.
    Orientation,
    /// Color by the tile's substitution level (`Tile::level`): the
    /// hierarchy depth tracked by substitution engines — the number of
    /// refinement/expansion rounds that produced the tile. Level 0
    /// (non-hierarchical, or the level-0 seed plane of a fractalizing
    /// family) gets a dedicated neutral tone; levels 1..=8 get ordered
    /// ramp steps, and deeper levels cycle the 8 steps (level-1 mod 8),
    /// so adjacent levels always land on distinct tones. The uniform
    /// engines pick one expansion depth per view, so the mode reads the
    /// patch's position in the family's hierarchy and steps as the view
    /// crosses substitution octaves; the irreptile engines (golden bee,
    /// golden triangle) show genuinely nested levels at once. Appended
    /// last so the existing ALL-index pins stay stable.
    Level,
    /// Color by the isohedral symmetry orbit: the tile's orbit label —
    /// the aspect index the IH engine emits into `seed` (each aspect is
    /// one tile-orbit: IH1 has 1, IH6 has 4, IH7 has 3, IH27 and IH29
    /// have 4) — drawn from a dedicated 4-entry ramp
    /// (`paint::ORBIT_PALETTE`). The `Isohedral` family tag is the gate:
    /// `seed` is overloaded elsewhere (reptile orientations 1..=12,
    /// pinwheel child slots 1..=5), so only IH-tagged tiles read the
    /// orbit path; every other tiling renders the shape-class fallback
    /// folded into the same ramp. A reflected IH tile paints its orbit
    /// tone darkened (multiply-luma 0.75, `paint::orbit_shade`) — a
    /// shade of the same slot, so the orbit identity survives the
    /// mirror. Appended last so the existing ALL-index pins stay stable.
    Orbit,
}

/// The canonical `ColorMode` table — the single enumeration source for
/// the mode cycle (review R4): one row per mode `(variant, parse/label
/// string)`, in canonical cycle order. [`ColorMode::ALL`],
/// [`ColorMode::slot`], [`ColorMode::next`], [`ColorMode::label`], and
/// [`ColorMode::parse`] all derive from it; adding a mode adds one row
/// here (plus its ramp arm in `crate::paint::palette_for` and its class
/// arm in `crate::raster::color_index`) and nothing else — no second
/// index enumeration, no parallel label list. The order is append-only:
/// every slot index is a stable public contract (the ALL-index pins).
const TABLE: [(ColorMode, &'static str); 11] = [
    (ColorMode::Single, "single"),
    (ColorMode::Pattern, "pattern"),
    (ColorMode::Proto, "proto"),
    (ColorMode::Gray, "gray"),
    (ColorMode::PatternGray, "pattern-gray"),
    (ColorMode::Shape, "shape"),
    (ColorMode::Role, "role"),
    (ColorMode::Metatile, "metatile"),
    (ColorMode::Orientation, "orientation"),
    (ColorMode::Level, "level"),
    (ColorMode::Orbit, "orbit"),
];

/// The mode column of the canonical table, as the fixed-size `ALL`
/// array (const-evaluated from [`TABLE`], so the two can never drift).
const fn modes<const N: usize>(table: &[(ColorMode, &'static str); N]) -> [ColorMode; N] {
    let mut out = [ColorMode::Single; N];
    let mut i = 0;
    while i < N {
        out[i] = table[i].0;
        i += 1;
    }
    out
}

impl ColorMode {
    /// The canonical mode order — derived from [`TABLE`], the single
    /// enumeration source. Index positions are the canonical slots
    /// ([`ColorMode::slot`]); append-only order.
    pub const ALL: [ColorMode; 11] = modes(&TABLE);

    /// The canonical slot of this mode: its position in the canonical
    /// table (= its [`ColorMode::ALL`] index). Total over the enum —
    /// [`TABLE`] enumerates every variant. Front ends index their
    /// per-mode tables through this (review R4): one slot lookup
    /// replaces a per-mode match.
    pub fn slot(self) -> usize {
        TABLE
            .iter()
            .position(|&(m, _)| m == self)
            .expect("the canonical table enumerates every ColorMode variant")
    }

    /// The next mode in the canonical cycle, wrapping. Derived from
    /// the slot in [`TABLE`] — never a second index enumeration.
    pub fn next(self) -> ColorMode {
        let idx = self.slot();
        ColorMode::ALL[(idx + 1) % ColorMode::ALL.len()]
    }

    /// The mode's parse label — the canonical table's string column.
    pub fn label(self) -> &'static str {
        TABLE[self.slot()].1
    }

    /// Parse a label string back to its mode (the exact inverse of
    /// [`ColorMode::label`]); `None` for anything outside the table.
    pub fn parse(s: &str) -> Option<ColorMode> {
        TABLE
            .iter()
            .find(|&&(_, label)| label == s)
            .map(|&(m, _)| m)
    }

    /// The mode a small thumbnail should render in. `Single` colors
    /// every tile alike, which makes a thumbnail a featureless slab —
    /// previews fall back to `Proto` (prototile classes), the mode that
    /// reveals structure at thumbnail scale. Every other mode is
    /// self-sufficient (structure without hue included) and previews as
    /// itself. Table-independent by design: adding a mode never changes
    /// this rule.
    pub fn preview_mode(self) -> ColorMode {
        if self == ColorMode::Single {
            ColorMode::Proto
        } else {
            self
        }
    }
}

/// Camera state. `zoom` is screen pixels per world unit.
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    pub center: Vec2,
    pub zoom: f64,
}

impl Viewport {
    pub fn new(zoom: f64) -> Self {
        Self {
            center: Vec2::ZERO,
            zoom,
        }
    }

    /// World-space box covered by a viewport of `w` x `h` pixels.
    pub fn world_bbox(&self, w: u32, h: u32) -> BBox {
        let hw = w as f64 / (2.0 * self.zoom);
        let hh = h as f64 / (2.0 * self.zoom);
        BBox::new(
            self.center - Vec2::new(hw, hh),
            self.center + Vec2::new(hw, hh),
        )
    }

    /// Screen-space pan delta (y-axis points down, as in UIs).
    pub fn pan_screen(&mut self, dx_px: f64, dy_px: f64) {
        self.center.x -= dx_px / self.zoom;
        self.center.y += dy_px / self.zoom;
    }

    /// Zoom by `factor`. If `anchor` (a world point, e.g. under the cursor)
    /// is given it stays fixed on screen; otherwise the center stays fixed.
    pub fn zoom_by(&mut self, factor: f64, anchor: Option<Vec2>) {
        let factor = factor.clamp(1e-4, 1e4);
        if let Some(a) = anchor {
            self.center = a - (a - self.center) / factor;
        }
        self.zoom = (self.zoom * factor).clamp(1e-6, 1e6);
    }

    /// World point under a screen position (y-axis down).
    pub fn screen_to_world(&self, sx: f64, sy: f64, w: f64, h: f64) -> Vec2 {
        Vec2::new(
            self.center.x + (sx - w / 2.0) / self.zoom,
            self.center.y - (sy - h / 2.0) / self.zoom,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bbox_centered() {
        let v = Viewport::new(10.0);
        let b = v.world_bbox(100, 50);
        assert!((b.min.x - (-5.0)).abs() < 1e-12);
        assert!((b.max.x - 5.0).abs() < 1e-12);
        assert!((b.min.y - (-2.5)).abs() < 1e-12);
        assert!((b.max.y - 2.5).abs() < 1e-12);
    }

    #[test]
    fn zoom_anchor_stays() {
        let mut v = Viewport::new(10.0);
        let a = Vec2::new(1.0, 2.0);
        let before = |v: &Viewport| v.screen_to_world(64.0, 32.0, 100.0, 50.0);
        // anchor is at screen (64, 32) currently:
        v.center = a - Vec2::new((64.0 - 50.0) / 10.0, -(32.0 - 25.0) / 10.0);
        let p = before(&v);
        v.zoom_by(2.0, Some(a));
        let q = before(&v);
        assert!((p.x - q.x).abs() < 1e-9);
        assert!((p.y - q.y).abs() < 1e-9);
    }

    #[test]
    fn color_mode_cycle_parse_label_preview() {
        assert_eq!(ColorMode::Single.next(), ColorMode::Pattern);
        assert_eq!(ColorMode::Pattern.next(), ColorMode::Proto);
        assert_eq!(ColorMode::Proto.next(), ColorMode::Gray);
        assert_eq!(ColorMode::Gray.next(), ColorMode::PatternGray);
        assert_eq!(ColorMode::PatternGray.next(), ColorMode::Shape);
        assert_eq!(ColorMode::Shape.next(), ColorMode::Role);
        assert_eq!(ColorMode::Role.next(), ColorMode::Metatile);
        assert_eq!(ColorMode::Metatile.next(), ColorMode::Orientation);
        assert_eq!(ColorMode::Orientation.next(), ColorMode::Level);
        assert_eq!(ColorMode::Level.next(), ColorMode::Orbit);
        assert_eq!(ColorMode::Orbit.next(), ColorMode::Single);
        assert_eq!(ColorMode::parse("gray"), Some(ColorMode::Gray));
        assert_eq!(ColorMode::parse("pattern-gray"), Some(ColorMode::PatternGray));
        assert_eq!(ColorMode::parse("shape"), Some(ColorMode::Shape));
        assert_eq!(ColorMode::parse("role"), Some(ColorMode::Role));
        assert_eq!(ColorMode::parse("metatile"), Some(ColorMode::Metatile));
        assert_eq!(ColorMode::parse("orientation"), Some(ColorMode::Orientation));
        assert_eq!(ColorMode::parse("level"), Some(ColorMode::Level));
        assert_eq!(ColorMode::parse("orbit"), Some(ColorMode::Orbit));
        assert_eq!(ColorMode::parse("nope"), None);
        assert_eq!(ColorMode::Gray.label(), "gray");
        assert_eq!(ColorMode::PatternGray.label(), "pattern-gray");
        assert_eq!(ColorMode::Shape.label(), "shape");
        assert_eq!(ColorMode::Role.label(), "role");
        assert_eq!(ColorMode::Metatile.label(), "metatile");
        assert_eq!(ColorMode::Orientation.label(), "orientation");
        assert_eq!(ColorMode::Level.label(), "level");
        assert_eq!(ColorMode::Orbit.label(), "orbit");
        assert_eq!(
            ColorMode::parse(ColorMode::PatternGray.label()),
            Some(ColorMode::PatternGray)
        );
        assert_eq!(
            ColorMode::parse(ColorMode::Metatile.label()),
            Some(ColorMode::Metatile)
        );
        assert_eq!(
            ColorMode::parse(ColorMode::Orientation.label()),
            Some(ColorMode::Orientation)
        );
        assert_eq!(
            ColorMode::parse(ColorMode::Level.label()),
            Some(ColorMode::Level)
        );
        assert_eq!(
            ColorMode::parse(ColorMode::Orbit.label()),
            Some(ColorMode::Orbit)
        );
        assert_eq!(ColorMode::Gray.preview_mode(), ColorMode::Gray);
        assert_eq!(ColorMode::PatternGray.preview_mode(), ColorMode::PatternGray);
        // The structure modes (Shape, Role, Metatile, Orientation, Level,
        // Orbit) preview as themselves (like Gray/PatternGray) — thumbnails
        // keep their structure and are NOT switched onto a legacy mode.
        assert_eq!(ColorMode::Shape.preview_mode(), ColorMode::Shape);
        assert_eq!(ColorMode::Role.preview_mode(), ColorMode::Role);
        assert_eq!(ColorMode::Metatile.preview_mode(), ColorMode::Metatile);
        assert_eq!(ColorMode::Orientation.preview_mode(), ColorMode::Orientation);
        assert_eq!(ColorMode::Level.preview_mode(), ColorMode::Level);
        assert_eq!(ColorMode::Orbit.preview_mode(), ColorMode::Orbit);
    }

    #[test]
    fn color_mode_all_len_is_eleven() {
        assert_eq!(ColorMode::ALL.len(), 11);
        assert_eq!(ColorMode::ALL[0], ColorMode::Single);
        assert_eq!(ColorMode::ALL[1], ColorMode::Pattern);
        assert_eq!(ColorMode::ALL[2], ColorMode::Proto);
        assert_eq!(ColorMode::ALL[3], ColorMode::Gray);
        assert_eq!(ColorMode::ALL[4], ColorMode::PatternGray);
        assert_eq!(ColorMode::ALL[5], ColorMode::Shape);
        assert_eq!(ColorMode::ALL[6], ColorMode::Role);
        assert_eq!(ColorMode::ALL[7], ColorMode::Metatile);
        assert_eq!(ColorMode::ALL[8], ColorMode::Orientation);
        assert_eq!(ColorMode::ALL[9], ColorMode::Level);
        assert_eq!(ColorMode::ALL[10], ColorMode::Orbit);
    }

    /// Review R4 census: the canonical table drives everything — the
    /// slot of every mode is its ALL position, every mode round-trips
    /// label → parse, and `next` walks ALL in order and wraps. A mode
    /// added to the enum without a TABLE row fails the slot check
    /// loudly (the table is exhaustive by construction); a TABLE row
    /// whose label does not parse back fails the round-trip.
    #[test]
    fn color_mode_canonical_table_census_round_trip_and_cycle() {
        // Census: ALL enumerates every mode exactly once, and slot is
        // the ALL position.
        for (i, &m) in ColorMode::ALL.iter().enumerate() {
            assert_eq!(m.slot(), i, "{m:?}: slot must be its ALL position");
            assert_eq!(
                ColorMode::ALL.iter().filter(|&&x| x == m).count(),
                1,
                "{m:?}: ALL must not repeat a mode"
            );
        }
        assert_eq!(ColorMode::ALL.len(), 11, "census: eleven modes");

        // Round-trip: every mode's label parses back to itself, and
        // every label is unique (the parse table is a bijection).
        let mut labels = std::collections::HashSet::new();
        for m in ColorMode::ALL {
            assert_eq!(ColorMode::parse(m.label()), Some(m), "{m:?}: label round-trip");
            assert!(labels.insert(m.label()), "duplicate label {}", m.label());
        }

        // Cycle: next walks ALL in canonical order and wraps.
        for (i, &m) in ColorMode::ALL.iter().enumerate() {
            assert_eq!(m.next(), ColorMode::ALL[(i + 1) % ColorMode::ALL.len()]);
        }
        // Explicit wrap pins at both ends of the cycle.
        assert_eq!(ColorMode::Orbit.next(), ColorMode::Single);
        assert_eq!(ColorMode::Single.next(), ColorMode::Pattern);
    }
}
