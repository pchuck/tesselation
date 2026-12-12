/// Card preview image size in pixels (the TUI thumbnail is 20×16
/// half-block cells = 40×32 px; the GUI uses a larger, crisper card).
pub(super) const CARD_IMG_W: u32 = 120;
pub(super) const CARD_IMG_H: u32 = 90;
/// Target card width for the responsive browse grid: the column count
/// is the number of these that fit in the window width — fully
/// dynamic, no upper bound ([`columns_for_width`]), with this width
/// as the squash floor that keeps the preview and title text
/// comfortable; the cards then stretch to fill their columns,
/// landing around 220–260 px wide on typical windows.
pub(super) const CARD_TARGET_W: f32 = 240.0;
/// Horizontal grid spacing between card columns, in pixels.
pub(super) const GRID_SPX: f32 = 10.0;
/// Character cap applied to descriptions before they reach the
/// card's label: a backstop that keeps the text-layout job short
/// (it matters on very wide single-column windows). Width overflow
/// at normal column widths is handled by the label's own
/// `truncate()` (ellipsis at the card's width), which kicks in
/// first.
pub(super) const DESC_CHARS: usize = 40;
/// Character budget per card-title line: a name longer than this
/// wraps to the card's second title line (still ellipsized at the
/// card's width by the label's own `truncate()`).
pub(super) const NAME_CHARS_PER_LINE: usize = 24;
/// Card inner margin (inset on all four sides), in pixels. The card's
/// content child is bounded by [`card_inner_w`] × [`card_inner_h`],
/// inset by this margin from the card's allocated rect — which IS the
/// grid cell, exactly the column width, so the grid fills the window
/// width without overflowing.
pub(super) const CARD_INNER_MARGIN: f32 = 5.0;
/// Vertical spacing between card rows (image → name line 1 → name
/// line 2 → description → symmetry line), in pixels.
pub(super) const CARD_ROW_SPX: f32 = 3.0;
/// Fixed heights of the card's text rows, in pixels: name (two lines,
/// 16 px strong each), description (13 px), symmetry line (12 px).
/// Each is the galley row height of egui's default proportional font
/// at that size, plus headroom, so the text content always fits the
/// card height ([`card_inner_h`]) (pinned by a unit test against the
/// real galley row heights).
pub(super) const CARD_NAME_LINE_H: f32 = 18.5;
pub(super) const CARD_DESC_LINE_H: f32 = 15.0;
pub(super) const CARD_SYM_LINE_H: f32 = 14.0;
/// Inner content height of a card at an image height of `img_h`:
/// image + the two-line title + description + symmetry line + the row
/// spacings between them. Every card is at least this tall, so all
/// card boxes are the same size and the grid is orthogonal — every
/// card in every row aligns (pinned by a unit test). The default
/// size's value is the historical `CARD_INNER_H` constant (168 px).
pub(super) fn card_inner_h(img_h: u32) -> f32 {
    img_h as f32
        + 2.0 * CARD_NAME_LINE_H
        + CARD_DESC_LINE_H
        + CARD_SYM_LINE_H
        + 4.0 * CARD_ROW_SPX
}
/// Total card height at an image height of `img_h` — the inner
/// content plus the two vertical margins. `draw_card` allocates
/// exactly `col_w` × [`card_total_h`] per cell, so every card is
/// identical and the grid's cell sizes never depend on how the
/// content lays out inside (the LTR-inheritance bug grew cells
/// sideways).
pub(super) fn card_total_h(img_h: u32) -> f32 {
    card_inner_h(img_h) + 2.0 * CARD_INNER_MARGIN
}
/// Card-size zoom bounds: the smallest and largest card target
/// widths reachable through ctrl+wheel / pinch / the +/- keys. The
/// default ([`CARD_TARGET_W`]) sits comfortably inside the window.
pub(super) const CARD_W_MIN: f32 = 150.0;
pub(super) const CARD_W_MAX: f32 = 480.0;
/// Multiplicative zoom factor per physical +/− step on the Render
/// canvas (the TUI's convention), for both the top-strip buttons and
/// the keyboard keys.
pub(super) const RENDER_ZOOM_STEP: f64 = 1.3;
/// The card's preview-image pixel size at a card target width of
/// `target_w`: the default [`CARD_TARGET_W`] renders the historical
/// [`CARD_IMG_W`]×[`CARD_IMG_H`] preview; the size scales linearly
/// with the zoom (keeping the 4:3 preview aspect), so bigger cards
/// get bigger previews. Quantized to whole pixels (the texture cache
/// is keyed by the exact pixel size).
pub(super) fn card_img_size(target_w: f32) -> (u32, u32) {
    let w = ((CARD_IMG_W as f32 * (target_w / CARD_TARGET_W)).round() as u32).max(32);
    (w, w * CARD_IMG_H / CARD_IMG_W)
}

// Card frame colors (dark theme): neutral outline, hover outline, and
// the selected card's fill + cyan stroke (the TUI's cyan-border
// highlight); section headers in bold gray.
pub(super) const CARD_STROKE: egui::Color32 = egui::Color32::from_rgb(72, 76, 94);
pub(super) const HOVER_STROKE: egui::Color32 = egui::Color32::from_rgb(122, 130, 154);
pub(super) const SELECTED_STROKE: egui::Color32 = egui::Color32::from_rgb(94, 186, 255);
pub(super) const SELECTED_FILL: egui::Color32 = egui::Color32::from_rgb(38, 54, 76);
pub(super) const SECTION_COLOR: egui::Color32 = egui::Color32::from_rgb(148, 154, 176);
pub(super) const SYM_COLOR: egui::Color32 = egui::Color32::from_rgb(128, 134, 156);
pub(super) const DESC_COLOR: egui::Color32 = egui::Color32::from_rgb(110, 116, 138);

/// The fixed canonical strapwork contact angle (degrees) the islamic
/// strapwork-bands canvas toggle builds its wall map at on the
/// toggle-only path (registry renders, no entry flags). The GUI has no
/// δ input (the canvas is a pure mesh with additive-overlay toggles), so
/// the toggle pins the angle at the girih classic 60° — the ever-clean
/// angle for the two key islamic cards (girih-star-cross, girih-w85) and
/// the standard girih contact angle. This is the canvas twin of the TUI's
/// `--strapwork-bands` mode (which takes δ from `--strapwork DEG`). A
/// pane-opened entry overrides the pin with its own `--strapwork` value
/// ([`GuiApp::strapwork_delta_deg`] — the pane render fix); this const
/// remains the default and the clear-on-exit reset value.
pub(super) const STRAPWORK_BANDS_GUI_DELTA_DEG: f64 = 60.0;

