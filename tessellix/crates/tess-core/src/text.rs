//! Shared preview/browse text helpers — the ONE copy of the decisions
//! both front ends (TUI and GUI) make over card text (REVIEW R5).
//!
//! Before this module each UI carried its own copy of the same three
//! predicates, and the two copies had drifted: the GUI's two-line
//! title budget let the second line run to `2 × per_line` characters
//! while the TUI's stopped at `per_line`, so the same card could show
//! different text in the two front ends. The front ends now delegate
//! here (`tess-gui/src/ui/{search,text}.rs` and
//! `tess-tui/src/app_ui.rs` are thin forwarders), so preview/browse
//! text cannot drift again.
//!
//! Convergence ruling: **both lines of a wrapped title hold at most
//! `per_line` characters** (the GUI docs already promised this; the
//! `2 × per_line` budget was the outlier), and a fitting one-line name
//! renders as `[name, ""]` — the second line is simply empty, which
//! the renderers skip.

use crate::browse::CardMeta;

/// Case-insensitive card search over name, id, and description — the
/// canonical three fields both UIs filter on. The query is trimmed and
/// lowercased here (an empty or whitespace-only query matches
/// everything), so callers may pass the raw search field.
pub fn search_matches(card: &CardMeta, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    card.name.to_lowercase().contains(&q)
        || card.id.to_lowercase().contains(&q)
        || card.description.to_lowercase().contains(&q)
}

/// Char-safe truncation with an ellipsis: card descriptions and names
/// contain non-ASCII characters (e.g. the en dash in "Ammann–Beenker",
/// CJK or astral-plane glyphs in experimental cards), so byte slicing
/// is never allowed.
///
/// * `s.chars().count() <= max_chars` → `s` unchanged (no ellipsis).
/// * otherwise → the first `max_chars - 1` chars + `…`.
/// * `max_chars == 0` → the empty string (documented and pinned; the
///   historical GUI copy underflow-panicked here and the historical TUI
///   copy returned a lone `…` — neither is reachable from either
///   renderer, and the shared rule is "no room, no text").
pub fn truncate_text(s: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        return s.to_string();
    }
    let mut out: String = chars[..max_chars - 1].iter().collect();
    out.push('…');
    out
}

/// The canonical two-line card-title split (REVIEW R5 convergence):
/// always returns `[String; 2]` — renderers reserve both rows so every
/// card keeps the same height, and an empty second line means "the
/// name fit on one line" (skip painting it).
///
/// Rules:
/// * a name that fits (`chars <= per_line`) → `[name, ""]`;
/// * otherwise the name breaks at the **last word boundary (space)
///   within the first budget**, but not so early (before
///   `(per_line * 2) / 3`) that line 1 degenerates into a stub; a bare
///   character cut at `per_line` when no acceptable boundary exists, so
///   line 2 never starts mid-word when a boundary was reachable;
/// * both lines hold **at most `per_line` characters**: line 2 goes
///   through [`truncate_text`] (a name longer than the 2-line budget
///   ends in `…` on line 2) — the GUI's historical `2 × per_line`
///   second-line budget was the drifted outlier and is gone;
/// * `per_line == 0` → `["", ""]` (safe degenerate; no renderer
///   reaches it — card widths have floors).
///
/// Char-safe throughout (no byte slicing; astral-plane glyphs count as
/// one character).
pub fn title_lines(name: &str, per_line: usize) -> [String; 2] {
    if per_line == 0 {
        return [String::new(), String::new()];
    }
    if name.chars().count() <= per_line {
        return [name.to_string(), String::new()];
    }
    let chars: Vec<char> = name.chars().collect();
    // Prefer the last space in the first budget, but not so early
    // that line 1 degenerates into a stub.
    let min_split = (per_line * 2) / 3;
    let split = (min_split..per_line).rev().find(|&i| chars[i] == ' ');
    let (first, rest): (String, String) = match split {
        Some(i) => (
            chars[..i].iter().collect(),
            chars[i + 1..].iter().collect(),
        ),
        None => (
            chars[..per_line].iter().collect(),
            chars[per_line..].iter().collect(),
        ),
    };
    [first, truncate_text(&rest, per_line)]
}

#[cfg(test)]
mod tests {
    use super::{search_matches, title_lines, truncate_text};
    use crate::browse::CardMeta;
    use crate::classify::TilingClass;
    use crate::category::TilingCategory;

    fn card(id: &'static str, name: &'static str, description: &'static str) -> CardMeta {
        CardMeta {
            id,
            name,
            description,
            category: TilingCategory::Uniform,
            group: None,
            lattice: None,
            notes: None,
            params: 0,
            class: TilingClass::EMPTY,
        }
    }

    // ---- search_matches -------------------------------------------------

    #[test]
    fn empty_and_whitespace_queries_match_everything() {
        let c = card("penrose", "Penrose P3", "Aperiodic Robinson-triangle tilings");
        assert!(search_matches(&c, ""));
        assert!(search_matches(&c, "   "));
        assert!(search_matches(&c, "\t\n "));
    }

    #[test]
    fn search_hits_name_id_description_case_insensitively() {
        let c = card("penrose", "Penrose P3", "Aperiodic Robinson-triangle tilings");
        assert!(search_matches(&c, "penrose"), "id match");
        assert!(search_matches(&c, "PENROSE"), "id match, upper query");
        assert!(search_matches(&c, "robinson"), "description match");
        assert!(search_matches(&c, "P3"), "name match");
        assert!(search_matches(&c, " APERIODIC  "), "query trims before matching");
        assert!(!search_matches(&c, "sphinx"), "no field contains it");
        let other = card("hirschhorn", "Hirschhorn P3", "Binary inflation");
        assert!(!search_matches(&other, "penrose"));
        // The id/name/description triple is the canonical field set:
        // a fact outside it (category) never matches.
        assert!(!search_matches(&c, "uniform"));
    }

    // ---- truncate_text --------------------------------------------------

    #[test]
    fn truncate_respects_the_budget_and_adds_ellipsis_only_when_cut() {
        assert_eq!(truncate_text("abc", 5), "abc", "under budget");
        assert_eq!(truncate_text("abcd", 4), "abcd", "exactly at budget");
        assert_eq!(truncate_text("abcdef", 4), "abc…", "one over budget");
        assert_eq!(truncate_text("abcdef", 1), "…", "budget 1 is a lone ellipsis");
        assert_eq!(truncate_text("", 3), "", "empty string");
    }

    #[test]
    fn truncate_max_zero_is_empty_and_pinned() {
        // Documented degenerate rule: no room, no text. (The historical
        // GUI copy underflow-panicked; the TUI copy returned "…".)
        assert_eq!(truncate_text("abc", 0), "");
        assert_eq!(truncate_text("", 0), "");
    }

    #[test]
    fn truncate_is_char_safe_on_non_ascii() {
        // The en dash in the Ammann–Beenker name: no byte-slice panic,
        // no split glyph.
        let s = "Ammann–Beenker tiling";
        assert_eq!(truncate_text(s, 6), "Amman…");
        assert_eq!(truncate_text(s, s.chars().count()), s);
        // An astral-plane glyph counts as ONE character.
        let star = "Girih 🜁 star";
        assert_eq!(truncate_text(star, star.chars().count()), star);
        assert_eq!(truncate_text(star, 6), "Girih…");
        // max reserves the ellipsis slot: 7 → 6 chars + …; 8 → the
        // astral glyph itself + ….
        assert_eq!(truncate_text(star, 7), "Girih …");
        assert_eq!(truncate_text(star, 8), "Girih 🜁…");
    }

    // ---- title_lines ------------------------------------------------------

    #[test]
    fn title_fitting_name_uses_one_line_and_empty_second() {
        assert_eq!(title_lines("Penrose P3", 24), ["Penrose P3".to_string(), String::new()]);
        // Exactly at budget still fits.
        assert_eq!(title_lines("12345", 5), ["12345".to_string(), String::new()]);
        assert_eq!(title_lines("", 10), [String::new(), String::new()]);
    }

    #[test]
    fn title_splits_at_the_last_acceptable_word_boundary() {
        // per_line = 10 → stub floor = 6; the space at index 6 is
        // exactly the floor, so line 1 breaks there instead of hard-
        // cutting.
        assert_eq!(
            title_lines("golden rhomboid triangle inflation", 10),
            ["golden".to_string(), "rhomboid …".to_string()]
        );
        // per_line = 16: the space at 13 is the last in (10..16), and
        // the remainder still fits the second budget — no ellipsis.
        assert_eq!(
            title_lines("quasiperiodic penrose tiling", 16),
            ["quasiperiodic".to_string(), "penrose tiling".to_string()]
        );
    }

    #[test]
    fn title_hard_cut_when_no_boundary_is_reachable() {
        // per_line = 12, floor = 8: the only spaces sit at 6 and 14 —
        // before the floor / outside the first budget — so line 1 is
        // the bare character cut and line 2 keeps the remainder.
        assert_eq!(
            title_lines("golden rhomboid triangle inflation", 12),
            ["golden rhomb".to_string(), "oid triangl…".to_string()]
        );
        assert_eq!(
            title_lines("supercalifragilistic expialidocious", 12),
            ["supercalifra".to_string(), "gilistic ex…".to_string()]
        );
    }

    #[test]
    fn title_stub_floor_rejects_early_boundaries() {
        // per_line = 12 → min_split = 8. The only space before 12 is
        // at index 3 — below the floor, so line 1 is the hard cut.
        let lines = title_lines("a b cdefghijklm", 12);
        assert_eq!(lines[0], "a b cdefghij");
        assert!(!lines[0].ends_with(' '));
    }

    #[test]
    fn title_second_line_never_exceeds_per_line() {
        // The R5 convergence: a name over 2 × per_line ends with an
        // ellipsis on line 2 — the GUI's old 2 × per_line budget could
        // print double-width line 2.
        let long = "golden rhomboid triangle inflation hierarchy p3 family";
        for per_line in [8usize, 16, 24] {
            let lines = title_lines(long, per_line);
            assert!(
                lines[0].chars().count() <= per_line,
                "line 1 over budget at {per_line}: {:?}",
                lines[0]
            );
            assert!(
                lines[1].chars().count() <= per_line,
                "line 2 over budget at {per_line}: {:?}",
                lines[1]
            );
            assert_eq!(lines.len(), 2);
        }
        // Explicitly over the 2-line budget → ellipsis backstop.
        let lines = title_lines("aaaaaaaaaa bbbbbbbbbb cccccccccc dddddddddd", 10);
        assert!(lines[1].ends_with('…'), "over-budget remainder ellipsizes");
        assert!(lines[1].chars().count() <= 10);
    }

    #[test]
    fn title_per_line_zero_is_safe() {
        assert_eq!(title_lines("anything", 0), [String::new(), String::new()]);
    }

    #[test]
    fn title_is_char_safe_on_non_ascii() {
        // En dash + CJK + astral-plane glyph: counted as characters,
        // never sliced mid-glyph.
        let name = "Ammann–Beenker 花 inflation 🜁 hierarchy";
        let lines = title_lines(name, 12);
        for line in &lines {
            assert!(line.chars().count() <= 12, "over budget: {line:?}");
        }
        // No space at/after the floor (8): hard cut at 12 chars.
        assert_eq!(lines[0], "Ammann–Beenk");
        assert_eq!(lines[1], "er 花 inflat…");
        // A name that fits exactly, astral glyph included.
        let fits = "Girih 🜁 star";
        assert_eq!(
            title_lines(fits, fits.chars().count()),
            [fits.to_string(), String::new()]
        );
    }
}