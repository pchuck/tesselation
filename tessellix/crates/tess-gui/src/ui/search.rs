// ---------------------------------------------------------------------------
// Pure browser logic (the egui-free core of the tab/card browser). These
// are unit-tested below without constructing any egui types. The search
// predicate itself lives in `tess_core::text` — shared with the TUI
// (REVIEW R5: the two front ends used to carry drifting copies).
// ---------------------------------------------------------------------------

/// Case-insensitive card search over name, id, and description — a thin
/// forwarder to [`tess_core::text::search_matches`], the single
/// predicate both UIs filter on (empty/whitespace query matches all;
/// the query is trimmed and lowercased by the shared function).
pub(super) fn search_matches(card: &tess_core::CardMeta, query: &str) -> bool {
    tess_core::text::search_matches(card, query)
}

/// Number of cards in `tab` matching `query`.
pub(super) fn tab_match_count(tab: &tess_core::Tab, query: &str) -> usize {
    tab.cards.iter().filter(|c| search_matches(c, query)).count()
}

/// Index (position in `TilingCategory::ALL` order) of the first tab
/// with at least one match for `query`; `None` for an empty query or
/// when nothing matches anywhere.
pub(super) fn first_matching_tab(tabs: &[tess_core::Tab], query: &str) -> Option<usize> {
    if query.trim().is_empty() {
        return None;
    }
    tabs.iter().position(|t| t.cards.iter().any(|c| search_matches(c, query)))
}

/// One maximal run of a card list sharing one `section_key`.
/// `header` is `""` for runs without a header: cards in tabs with no
/// sections, and cards without the declared facts behind their tab's
/// sections (e.g. a Wallpaper card with no declared group).
pub(super) struct CardSection<'a> {
    pub(super) header: &'static str,
    pub(super) cards: &'a [tess_core::CardMeta],
}

/// Split a card list into maximal runs of equal
/// [`tess_core::section_key`], in first-appearance order. On the
/// Wallpaper tab this yields the crystal-system sections
/// (oblique/rectangular/centered/square/hexagonal, in that order); on
/// the Laves tab it yields the three rank bands (self-dual regulars &
/// Catalan duals, isohedral variants, 2-uniform duals); every other
/// tab is a single headerless run. `tab_category` is the tab the
/// cards are displayed in — the section key is a property of the
/// (tab, card) pair, since the Wallpaper tab's cards are secondary
/// members whose primary category is their own family.
pub(super) fn sectionize<'a>(
    tab_category: tess_core::TilingCategory,
    cards: &'a [tess_core::CardMeta],
) -> Vec<CardSection<'a>> {
    let mut out: Vec<CardSection<'a>> = Vec::new();
    let mut i = 0;
    while i < cards.len() {
        let key = tess_core::section_key(tab_category, &cards[i]);
        let mut j = i + 1;
        while j < cards.len() && tess_core::section_key(tab_category, &cards[j]) == key {
            j += 1;
        }
        out.push(CardSection { header: key, cards: &cards[i..j] });
        i = j;
    }
    out
}

/// The card to select when (re-)entering a tab: the remembered
/// selection if it is still in the tab, else the first card, else
/// `None` (empty tab — the caller keeps the current selection).
pub(super) fn entry_selection(tab: &tess_core::Tab, remembered: Option<&str>) -> Option<&'static str> {
    if let Some(r) = remembered {
        if tab.card_index_of(r).is_some() {
            return Some(tab.cards[tab.card_index_of(r).unwrap()].id);
        }
    }
    tab.cards.first().map(|c| c.id)
}
