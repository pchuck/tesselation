# Gallery taxonomy

M76 restructured the browse gallery into ten tabs
(`TilingCategory::ALL`) — eleven since 2026-11-24, when the Isohedral
tab was added for the Kaplan IH instances, twelve since 2026-11-29, when
the Experimental staging tab joined —: **Uniform** (12) · **Two-Uniform** (20) ·
**Duals & variants** (112) · **Wallpaper** (17) · **Pentagon
Types** (15) · **Isohedral** (81) · **Islamic** (55) · **Bonds & dissections** (8) ·
**Quasiperiodic** (23) · **Aperiodic** (6) · **Nonperiodic** (25) ·
**Experimental** (31) —
405 memberships over the 310 implemented tilings; the 95 extra are
secondary memberships. (Counts at this commit; the per-tab figures
are pinned by `registry_groups_are_complete_and_canonically_ordered`.)

- **Experimental staging tab (M254).** The twelfth tab holds shipped,
  registered cards re-homed out of a taxonomy tab while their gallery
  placement is under review — currently `rosette-transform-penrose`
  (moved from Quasiperiodic; its `Islamic` + `Quasiperiodic` *family*
  tag and its module location are unchanged, so the family docs and the
  islamic-family census still count it) plus the two CARD-11 spaced
  cards `ah-oct-sp-cb-50-70` / `ah-oct-sp-tri-50-70-50p0001`
  (Experimental-primary from birth, Islamic-*family* members via
  classify, unproven pending user evaluation), plus the Fig. 3.42d
  Kaplan rule-2 rosette transform on the Ammann–Beenker A5 substrate
  (`rosette-transform-ammann-beenker`, kinship-gated on `quasiperiodic`,
  Experimental-primary pending user evaluation), plus the Kaplan
  rosette transform on the periodic trihexagonal (3.6.3.6) substrate
  (`rosette-transform-trihexagonal`, ungated, Experimental-primary
  pending user evaluation), plus the sixteen spaced-grid Hankin
  gap-grid cards registered at M436 (16 Experimental-primary,
  Islamic-*family* members via classify; hexagon / octagon / dodecagon
  bases, oriented hexagon picks, and the four universal g = 0.5 members;
  unproven pending user evaluation), plus the ten uniform
  star tilings of the G&S Table 12.3.1 / McNeill 22-form catalogue —
  `star-dodecagonal` (4*π/3), `star-octagonal` (4*π/4),
  `hexagram-hexagon-triangle` (3.6.6*π/3.6), `star-square-hexagon`
  (4.6.4*π/6.6), `tristar-dodecagonal` ((12.3*π/6)²),
  `dodecagram-triangle` (3.3.3.12*π/6.3.3.12*π/6),
  `dodecagram-triangle-square-hexagon` (3.4.6.3.12*π/6),
  `heavy-star-square-triangle` (3.3.8*π/12.3.4.3.8*π/12),
  `heavy-star-tetrastar-triangle` (3.3.8*π/12.4*π/3.8*π/12),
  `heavy-star-octagon-square-triangle` (3.4.8.3.8*π/12) —
  Uniform-*family*
  members, Experimental-primary from birth, unproven pending user
  evaluation. A registry category, listed in
  `TilingCategory::ALL` after `Nonperiodic` and rendered as any other
  tab; **not** the TUI's trailing `EXPERIMENTAL` pane (M253), which is a
  curated table of unregistered design configurations and adds no card.

- **Multi-tab membership.** `Tiling::secondary_categories()` (default
  `&[]`) lets a tiling appear in additional tabs: `triangle`,
  `square` and `hexagon` also appear under Laves (self-dual regular
  patterns), and seventeen tilings appear under the Wallpaper
  catalog.
  `browse_tabs` appends secondary categories to each card's tabs and
  sorts each tab by `section_key`, which now guards on the *tab's*
  category, not the card's (a Wallpaper tab is all-secondary).
  The ratatui UI pins the twelve-tab layout and per-tab counts, and the headless
  egui geometry test pins the new card budget (2-line card titles,
  no clipping at 1200×900, 640×800 and 2560×900).
- **Wallpaper catalog.** The Wallpaper tab is a group catalog, not a
  motif list: one card per realized wallpaper group — all 17:
  p1 → stepped-hexominoes, p2 → pentagon-3, p3 → chiral-cut-honeycomb,
  p31m → split-triangle-grid,
  p3m1 → alcove-cut-grid,
  pg → glide-hexagon-strips,
  pm → trapezoid-courses, cm → wavy-courses,
  pmg → shifted-trapezoid-courses,
  pmm → kuniform-pmm, pgg → herringbone, p4 → windmill,
  p4m → truncated-square, p4g → snub-square, p6 →
  snub-trihexagonal, p6m → hexagon, cmm →
  elongated-triangular. The catalog is complete since M85 (the
  alcove-cut grid closed the p3m1 gap); the shared note
  (`tess_core::browse::wallpaper_gap_note`) rendered at the top of
  the tab in both UIs now reports the completed catalog — no
  placeholder cards. (Historic bug fixed in
  M76: the 17th group is **pmg**, not cmc — Cmc is a 3D space group;
  the misnamed `WallpaperGroup::Cmc` variant is now `Pmg`.)
- **LatticeKind::CenteredRectangular.** A fifth lattice kind. The
  legality test
  (`declared_symmetry_is_legal_and_matches_the_measured_lattice`)
  pins each declared (group, lattice kind) against the 17-group
  table and re-measures the lattice from the declared basis vectors
  alone (hexagonal probe → orthogonal unimodular pair →
  centered-rectangular probe; tol 1e-6), never calling `generate()`.
  Re-declarations: pentagon-10 → centered, basis (3,3)/(−2,5);
  running-bond → centered, basis (2,0)/(1,1) 1-domino cell — the
  only declared-c-rect whose measured lattice is a √2-degenerate
  square lattice, the test's documented exception (point group 2mm,
  no 4-fold); girih-shesh-band → centered (p2); girih-star-cross →
  centered with group corrected pmm → cmm (the (77,45)/(0,90) basis
  is a primitive cell of the centered rectangular lattice);
  elongated-triangular and prismatic-pentagonal → centered;
  herringbone → rectangular, basis normalized to (2,2)/(1,−1).
- **Cairo merge.** `cairo-collinear` was the same Laves pattern
  (V3.3.4.3.4, dual of snub-square) as `cairo-pentagonal` with a
  different pentagon shape, so it was dropped as a separate card;
  `cairo-pentagonal` is named "Type 4 · Cairo (V3.3.4.3.4)" (was "Cairo
  Pentagonal (V3.3.4.3.4)" before M200, then "Type 4 · Cairo" after it;
  E5 restored the V-config alongside the Type-N name; the floret dual is
  likewise "Type 5 · Floret (V3.3.3.3.6)")
  and its description documents the collinear-vertex variant
  (143.13/108.43/108.43/90/90°, edges 4×√10 + 4, integral vertices,
  square 72-area cell). 62 → 61 tilings.
