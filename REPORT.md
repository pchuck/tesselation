# REPORT — rosette-transform-next: Kaplan §3.8 rosette card on the 3.6.3.6 substrate

Branch: `review-rosettetest` (base c65f6472a0fe657cb7150fda996d0bb619225d83)
Job: fleet job rosette-transform-next — land ONE new rosette-transform card.

## What landed

**`rosette-transform-trihexagonal`** — "Rosette Transform (Trihexagonal)":
Kaplan dissertation §3.8's rosette map applied to the periodic trihexagonal
3.6.3.6 substrate — the periodic sibling of the two quasiperiodic
rosette-transform cards (`rosette-transform-penrose`,
`rosette-transform-ammann-beenker`), and the only rosette-transform card
whose substrate is a periodic lattice tiling.

- **Rule dispatch** (both rules fire, so the method string carries no rule
  suffix): hexagon (n = 6 ≥ 5, CCW) → rule 1 regular geometry — inner
  hexagon rotated 30° at radius √3/3 + 6 pentagons, spokes s′/2 = √3/6
  (7 faces, 0 intersections); each triangle (n = 3, stored CW — the engine
  reverses internally) → rule 2 truncated perpendicular bisectors, all 3
  bisector intersections concur at the centroid (1 cluster; triangle 3→1)
  → 3 kites of area √3/12 each.
- **Exact geometry**: 13 faces per ⟨(2,0),(1,√3)⟩ cell = 1 inner hexagon
  (√3/2) + 6 pentagons (√3/6) + 6 kites (√3/12); Σ = 2√3 = |det| exact over
  Q(√3); all vertices on the (p+q√3)/12 grid (x all rational — mirror
  symmetry); 0 T-junctions; p6m / hexagonal lattice; `LatticeTiling` data
  table, no Hankin inference.
- **Staging**: Experimental-primary from birth (M371 lane), family Islamic
  unchanged; tab Experimental 14 → 15; Islamic family 80 → 81; Islamic tab
  68 unchanged (off-tab). Ungated module (engine + lattice machinery only).

## Files

- NEW `crates/tess-tilings/src/families/islamic/rosette_transform_trihexagonal.rs`
  (module + 4 tests incl. the machine-emitted exact /12-grid table pin).
- NEW `docs/tilings/rosette-transform-trihexagonal.md` (H1 == `t.name()`).
- `families/islamic.rs`: mod decl (ungated), `built_*` fn, TILINGS row
  (append after AB), LATTICE_ORDER append (62 → 63) + doc, classify arm
  (after AB arm), family_census 80/78 → 81/79.
- `lib.rs`: sizes vec last 14 → 15, r.len 304 → 305, memberships 399 → 400,
  lattice class 160 → 161, ISLAMIC_IDS [&str; 80] → 81 + id, scope_gate
  rename _80_ → _81_ + doc/error strings, census delta comment, INDEX
  anchor "304 files" → "305 files", metadata-token guard 304 → 305.
- `tests/islamic_browse_schema.rs`: 80 → 81, full partition [9,9,53,5,4] →
  [10,9,53,5,4] (on-tab [6,6,51,5,0] unchanged), header.
- `tests/family_tag_survival_census.rs`: 304 → 305.
- `tess-tui/src/app_ui.rs`: totals 399 → 400 / 304 → 305, counts vec last
  14 → 15, gate-(b) ids vec append, tab-bar "Experimental (14)" → (15) ×2,
  doc comments.
- `tess-gui/src/ui/tests.rs`: sweep 304 → 305, islamic partition 80 → 81,
  §1 9 → 10, sum 80 → 81, off-tab comments 12 → 13.
- `tess-core/src/experimental.rs`: pane-note census 304/399 → 305/400.
- Docs: README (305/400, Experimental (15, family table islamic 81,
  built-ins prose), INDEX (305 files, islamic row 81), TAXONOMY (15/400/305,
  staging bullet), DESIGN.md (All 161 lattice tilings), aperiodic.md (M168
  line 305/400), islamic.md (heading 81, intro, §1 catalog row, §83 block,
  per-tiling link).

Untouched (per brief): `hankin.rs` (md5 e88a7030e7ef732e19b23403420de286
re-verified before and after), the three shipped rosette-transform modules,
`docs/history/CHANGELOG.md`, Cargo.toml/Cargo.lock, REVIEW-*.md. No M-number
assigned, nothing pushed.

## Derivations (checkpointed)

`.scratch/rosette-next/` (worktree): PLAN.md, premise_check.py,
premise_output.txt (premise battery — all green), exact_table_dump.txt
(machine-emitted /12-grid face table transcribed into the module pin).

Premise battery key numbers (C1, 3.6.3.6): hexagon → 7 faces (inner hex
√3/2 + 6 pentagons √3/6); each triangle → 3 kites √3/12; Σ = 2√3 = |det|;
0 T-junctions; parity {2:702, 1:96}; 378 interior vertices exactly 2π;
coverage 400/400; rosette spoke √3/6 = s′/2; concurrency triangle 3→1;
patch ±2: 325 faces = 13/cell × 25.

## Gates

(all via `scripts/build_slot.sh`; uptime recorded beside each measurement)

- [x] `cargo test -p tess-tilings --lib --features research` (FULL bin):
      **2402 passed; 0 failed; 0 ignored** in 904.57s — wall 15:30.35,
      user 8686.05s, load avg 2.63 at start. Zero warnings. Covers all
      doc guards (README/INDEX/DESIGN/aperiodic/family/tiling-docs/
      metadata-tokens), every census (sizes vec, memberships, lattice
      class 161, ISLAMIC_IDS 81, scope_gate _81_), family_census 81, and
      the four new per-card tests (census pin, CCW/grid12, coverage +
      determinism + rotated, exact /12-grid table).
- [x] `cargo test -p tess-tilings --features research --test islamic_browse_schema --test family_tag_survival_census --test shape_separation`:
      **all green** — family_tag_survival_census 4 passed (203.97 s),
      islamic_browse_schema 1 passed (118.06 s), shape_separation 4 passed
      (93.02 s); wall 7:10.99, user 1019.99 s, load avg 20.68 at start.
- [x] `cargo test -p tess-gui --bin tess-gui -- card_generation_sweep_covers_full_registry islamic_section_keys_partition_the_registry`:
      **2 passed; 0 failed; 98 filtered out** (203.42 s) — wall 3:44.66,
      user 360.26 s, load avg 14.27 at start.
- [x] `cargo test -p tess-tui --bin tess-tui` (FULL bin) — first run
      176 passed / **1 failed**: `tab_bar_shows_all_categories_with_counts`
      caught a third "Experimental (14)" pin the sweep had missed — tuple
      form `("Experimental", 14)` at app_ui.rs:2246 (the string-literal
      pins were updated; the tuple form was not). Fixed to 15; targeted
      rerun 1 passed (79.06 s); FULL-bin rerun: **177 passed; 0 failed;
      0 ignored** (302.79 s), zero warnings, exit 0 — wall from 05:20:21,
      load avg 2.76.
- [x] `cargo check --workspace --all-targets`: exit 0, **ZERO warnings** —
      first run wall 0:15.56 / user 20.87 s (load 3.72); post-fix rerun
      also exit 0, zero warnings (from 05:25:24, load 13.26).
- [x] byte identity: `tess-tui list` **+1 row exactly** — diff shows one
      insertion (`223a224`, the `rosette-transform-trihexagonal` row),
      385 → 386 lines; all four untouched-tiling export dumps
      **cmp-identical** vs the clean c65f647 baseline build (baseline from
      a temporary worktree at c65f647, hankin.rs md5 verified
      e88a7030e7ef732e19b23403420de286): ammann-beenker 2628 tiles /
      pic-square-45 3308 / pic-3-6-3-6 2251 / hankin-4-8-8-rosette-
      transform 10140 — CMP OK ×4.
- [ ] hankin.rs md5 re-verified post-edits — **done**: e88a7030e7ef732e19b23403420de286
      (plus the four shipped rosette modules verified unmodified:
      rosette_transform.rs 3789ddd5…, rosette_transform_penrose.rs
      6c2a7923…, rosette_transform_ammann_beenker.rs 3acd69cc…,
      hankin_4_8_8_rosette_transform.rs 4017857a…)