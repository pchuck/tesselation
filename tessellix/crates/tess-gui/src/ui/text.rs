use tess_core::params::ParamKind;

/// Character-safe truncation with an ellipsis (descriptions contain
/// non-ASCII characters, e.g. the en dash in "Ammann–Beenker", so byte
/// slicing is not allowed).
pub(super) fn truncate_text(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        return s.to_string();
    }
    let mut out: String = chars[..max - 1].iter().collect();
    out.push('…');
    out
}

/// The card title in exactly two lines of at most
/// `NAME_CHARS_PER_LINE` characters each: the whole name on line 1
/// (line 2 empty) when it fits the budget, otherwise the name broken
/// at the last word boundary inside the first budget (a bare
/// character cut only when no boundary is reachable), so line two
/// never starts mid-word (a name longer than the 2-line budget
/// truncates on its second line). Both lines keep label-level
/// ellipsis truncation as a backstop at the card's width, and both
/// rows are always reserved so every card keeps the same height.
pub(super) fn title_lines(name: &str, per_line: usize) -> [String; 2] {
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
    [first, truncate_text(&rest, per_line * 2)]
}

/// The per-tiling doc path shown in the detail view (PART 2) — a
/// single helper on purpose: the E13 follow-up ("move citations to the
/// detail view") relocates the attribution lines with one edit here
/// rather than one edit per call site.
pub(super) fn tiling_doc_path(id: &str) -> String {
    format!("docs/tilings/{id}.md")
}

/// The Islamic family's library doc — cross-linked by the F3 block,
/// never duplicated inside the per-tiling PART 2 doc line.
pub(super) const ISLAMIC_FAMILY_DOC: &str = "docs/families/islamic.md";

/// The library section label for an Islamic tiling is *derived*, not
/// tabulated: [`tess_core::browse::islamic_section_key`] maps each
/// `CardMeta` to the five sections of `docs/families/islamic.md` (§1
/// Classic compositions, §2 Girih tiles, §3 Hankin constructions,
/// §4 Najm templates, Andritz σ-frame walks) from the declared
/// classification facts (the construction `method` plus the `[p,q]`
/// substrate `base_tiling`). The F3 block below consumes that single
/// entry point — the same one the browse grid uses to section the
/// Islamic tab — so the label the detail view prints can never drift
/// from the section the card would sort under. The 37 `Islamic`-family
/// cards partition 7 + 8 + 15 + 3 + 4 = 37 (the 7 off-tab family
/// members, primary Quasiperiodic/Nonperiodic, still derive their
/// §-key); held honest by `islamic_section_keys_partition_the_registry`.

/// The depth-kind parameter predicate (PART 4).
pub(super) const DEPTH_PARAM_ID: &str = "depth";

/// The PART 4 predicate: `Int` ParamSpecs named `"depth"` — the three
/// current declarers (`golden-bee` / `golden-triangle` / `glb-binary-n7`)
/// all use this exact id, kind and type. There is no dedicated
/// `ParamKind::Depth`, so the predicate is id+kind; a future depth-kind
/// param (e.g. the `fractalizing-3-12-12` E16 arm) composes only if it
/// too is named `"depth"` with an `Int` kind — or this predicate is
/// broadened.
pub(super) fn is_depth_param(spec: &tess_core::params::ParamSpec) -> bool {
    matches!(spec.kind, ParamKind::Int { .. }) && spec.id.as_str() == DEPTH_PARAM_ID
}

/// The per-tiling citation segment `summary_line` composes from the
/// classification record — `{source} {year}` / `{source}` / `{year}`,
/// skipped (like every other segment) when the card name already
/// echoes it. E13: this is the one schema segment the card no longer
/// paints — the citation lives in the detail view's PART 2 source
/// line (and the Islamic F3 block), never on the card. `None` when
/// the card declares no citation at all.
pub(super) fn citation_segment(card: &tess_core::CardMeta) -> Option<String> {
    let class = &card.class;
    let seg = match (class.source, class.year) {
        (Some(s), Some(y)) => format!("{s} {y}"),
        (Some(s), None) => s.to_string(),
        (None, Some(y)) => y.to_string(),
        (None, None) => return None,
    };
    let seg = seg.trim().to_string();
    if seg.is_empty() || card.name.to_lowercase().contains(&seg.to_lowercase()) {
        return None;
    }
    Some(seg)
}

/// Drop the citation segment from a composed summary line. Segments
/// are " · "-joined and the citation is the only schema segment that
/// can equal the citation string (every other segment is a distinct
/// declared fact — a card whose name echoes the citation already
/// skips it in `summary_line`, so nothing is present to drop), so an
/// exact-match filter is safe. An empty result is the caller's
/// signal to fall back to the description fragment — the same
/// treatment an empty summary already gets.
pub(super) fn strip_citation(summary: &str, citation: Option<&str>) -> String {
    let Some(cite) = citation else {
        return summary.to_string();
    };
    let kept: Vec<&str> = summary
        .split(" · ")
        .filter(|s| *s != cite)
        .collect();
    kept.join(" · ")
}
