use super::cards::CARD_W_MIN;
use tess_core::view::ColorMode;

/// Responsive column count for the browse grid: how many `card_w`-wide
/// columns fit in `width` — fully dynamic, with no upper bound (`card_w`
/// is the squash floor: wider windows get more columns, not ever
/// wider cards); at least one (a very narrow window still shows a
/// single column). Pure, unit-tested.
pub(super) fn columns_for_width(width: f32, card_w: f32) -> usize {
    let raw = if width.is_finite() && card_w.is_finite() && card_w > 0.0 {
        (width / card_w).floor() as usize
    } else {
        1
    };
    raw.max(1)
}

/// The card target width that lays the grid out as exactly `cols`
/// columns at `avail` — the inverse of [`columns_for_width`] taken at
/// the regime's upper edge (`avail/cols` floors back to `cols`); a
/// relative epsilon guards the f32 division from rounding one ulp
/// below the count. Column-count stepping (the `−`/`+` buttons and
/// keys) lands the target exactly here, so every step reflows the grid
/// visibly — unlike raw width steps, which sit invisible inside a
/// column regime. Pure, unit-tested.
pub(super) fn card_target_for_cols(avail: f32, cols: usize) -> f32 {
    if cols == 0 {
        return CARD_W_MIN;
    }
    avail / cols as f32 * (1.0 - 1e-5)
}

/// Column width for a browse grid of `cols` columns given `avail`
/// available width: budget the inter-column spacing and split the
/// rest among the columns. Each card's outer rect (the grid cell,
/// [`card_outer_w`]) is exactly this wide, so the grid's total width
/// `cols·col_w + (cols−1)·spacing` equals `avail` — the grid fills
/// the window width exactly instead of overflowing. Pure,
/// unit-tested.
pub(super) fn card_col_w(avail: f32, cols: usize, spacing: f32) -> f32 {
    if cols == 0 {
        return 0.0;
    }
    ((avail - (cols - 1) as f32 * spacing) / cols as f32).max(0.0)
}

/// The card's inner ui width for a `col_w`-wide column: the column
/// minus the frame's two inner margins. Constraining the inner ui to
/// this width makes the frame's outer rect — which egui computes as
/// inner + 2·margin — exactly `col_w` (the inverse of
/// [`card_col_w`]'s budget), so no card is wider than its column.
/// Pure, unit-tested.
pub(super) fn card_inner_w(col_w: f32, margin: f32) -> f32 {
    (col_w - 2.0 * margin).max(0.0)
}

/// The card frame's outer (grid-cell) width for an inner ui width:
/// the inner width plus the frame's two inner margins — the inverse
/// of [`card_inner_w`] (for widths not clamped at zero). Used by the
/// width-math unit tests; the production path consumes
/// [`card_inner_w`] directly.
#[allow(dead_code)] // only the unit tests reference this inverse
pub(super) fn card_outer_w(inner_w: f32, margin: f32) -> f32 {
    inner_w + 2.0 * margin
}

/// Next card index when walking `step` (±1; any integer wraps the
/// same way) from `cur` in a tab of `n` cards — the TUI's render-mode
/// prev/next. `None` for an empty tab; a missing or out-of-range
/// `cur` starts at the first card.
pub(super) fn walk_index(n: usize, cur: Option<usize>, step: i32) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let cur = cur.unwrap_or(0).min(n - 1) as i32;
    Some(((cur + step).rem_euclid(n as i32)) as usize)
}

/// The `1`–`9`/`0` tab-jump table (G5, the TUI's Browse digits mirrored
/// at `app_ui.rs` `handle_key`: `'1'..='9' → c − '1'`, `'0' → 9`). Tabs
/// past the tenth have no digit — the same ceiling the TUI keeps (since
/// M254 the eleventh and twelfth are click/walk only), and the reason
/// the lookup is a table rather than arithmetic on the key.
pub(super) const BROWSE_TAB_KEYS: [(egui::Key, usize); 10] = [
    (egui::Key::Num1, 0),
    (egui::Key::Num2, 1),
    (egui::Key::Num3, 2),
    (egui::Key::Num4, 3),
    (egui::Key::Num5, 4),
    (egui::Key::Num6, 5),
    (egui::Key::Num7, 6),
    (egui::Key::Num8, 7),
    (egui::Key::Num9, 8),
    (egui::Key::Num0, 9),
];

/// The explicit id of the Browse search field: the `/` key focuses it
/// through [`egui::Memory::request_focus`] without knowing its rect,
/// and the headless focus test asserts exactly this id.
pub(super) fn browse_search_id() -> egui::Id {
    egui::Id::new("browse-search")
}

/// The explicit id of the G2a render-bar center field, so the headless
/// Enter-commit test can focus it the same way `/` focuses the search
/// field.
pub(super) fn center_input_id() -> egui::Id {
    egui::Id::new("center-input")
}

/// The G2a center-field parse — the CLI `--center` shape: split on the
/// first comma, both components finite `f64` (mirrors the `tess-tui`
/// parse: `split_once(',')` + `finite()`). GUI-only refinement: each
/// side is trimmed, because a text box collects stray spaces the
/// argv never sees. `None` = malformed or non-finite — the caller
/// keeps the current center.
pub(super) fn parse_center_input(s: &str) -> Option<(f64, f64)> {
    let (x, y) = s.split_once(',')?;
    let x: f64 = x.trim().parse().ok()?;
    let y: f64 = y.trim().parse().ok()?;
    (x.is_finite() && y.is_finite()).then_some((x, y))
}

/// The shared color-mode selector row: all eleven modes in
/// [`ColorMode::ALL`] order as selectable labels, `Some(current)`
/// highlighting the active one, optionally led by a `default` label
/// (option `None`) — the Browse band's "follow each tiling's own
/// default" choice. Both mode-selection sites draw through here — the
/// Render detail panel and the Browse preview band — so the option
/// list and click semantics cannot drift; each caller applies the
/// clicked option through [`GuiApp::set_preview_mode`], the single
/// state funnel (canvas `app.color_mode` + preview override together).
/// Returns each option's `(mode, rect, clicked)`; the rects feed the
/// headless click test (the `card_rects` precedent).
pub(super) fn mode_selector_row(
    ui: &mut egui::Ui,
    current: Option<ColorMode>,
    include_default: bool,
) -> Vec<(Option<ColorMode>, egui::Rect, bool)> {
    let mut out = Vec::with_capacity(ColorMode::ALL.len() + 1);
    ui.horizontal(|ui| {
        if include_default {
            let r = ui.selectable_label(current.is_none(), "default");
            out.push((None, r.rect, r.clicked()));
        }
        for m in ColorMode::ALL {
            let r = ui.selectable_label(current == Some(m), m.label());
            out.push((Some(m), r.rect, r.clicked()));
        }
    });
    out
}
