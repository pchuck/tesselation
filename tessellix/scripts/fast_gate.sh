#!/usr/bin/env bash
# Fast merge-cycle gate — regression smoke for iterative development.
#
# NOT the landing insurance: the raster/byte/distinctness batteries and the
# registry-wide doc census sweep stay in the full suite. Target budget:
# <5 minutes incremental including compile, at steady ambient load.
#
# Usage:
#   scripts/fast_gate.sh                  # default fast tier
#   scripts/fast_gate.sh hankin_oct_field # + cheap tests of one kit (skip raster)
#   FAST_DOCS=1 scripts/fast_gate.sh      # + registry-wide doc/range guards (~10 min)
#
# Measured on the dod landing tree (2026-12-07, loadavg 26-30): compile bar
# ~1 s incremental; tess-core lib 0.77 s; the fast tier's two registry guards
# run concurrently, wall bounded by the slower one; the five millisecond
# guards cost ~0.03 s total. Full default tier: 129 s wall / 218 s user
# (2 m 11 s including compile and core) at loadavg 27. On the current main tip
# (fewer cards, loadavg 15) the same tier measured 16 s wall / 25 s user.
# The dod tree adds six expensive dodecagon factories to Registry::new().
# Admission: every cargo call runs via scripts/build_slot.sh (BUILD_SLOTS=4 default; sccache, CARGO_INCREMENTAL=0).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

FAMILY="${1:-}"
START=$(date +%s)

say() { printf '\n== %s\n' "$*"; }

say "compile bar: cargo check --workspace --all-targets"
scripts/build_slot.sh cargo check --workspace --all-targets

# T-9 gating hygiene: every family is a cargo feature, so partial-feature
# builds must compile clean (the regressed property the review caught —
# `make check-no-features` only covers the all-off lib). Two surfaces:
# all features off, and one partial (islamic — the family with the
# medallion/weave cross-couplings). Check-only, ~1 min combined at
# steady load, inside the <5 min budget.
say "T-9 gating: tess-tilings --no-default-features --all-targets"
scripts/build_slot.sh cargo check -p tess-tilings --no-default-features --all-targets
say "T-9 gating: tess-tilings --features islamic (partial) --all-targets"
scripts/build_slot.sh cargo check -p tess-tilings --no-default-features --features islamic --all-targets

say "tess-core lib (browse fixture pins included)"
scripts/build_slot.sh cargo test -p tess-core --lib

# Fast tier — two live-registry guards (parallel within one libtest run) plus
# the millisecond-class doc/anchor guards. Registry construction costs ~110-150 s
# CPU per guard, so their concurrent wall bounds this tier.
FAST_TESTS=(
  registry_groups_are_complete_and_canonically_ordered
  registry_params_well_formed
  census_m_ledger_matches_changelog
  tiling_doc_claims_match_constructors
  kuniform_dual_doc_claims_match_constructors
  design_md_self_describing_claim_anchored
  readme_and_agents_self_describing_anchors_present
)

say "tess-tilings lib fast tier (${#FAST_TESTS[@]} filters, parallel)"
scripts/build_slot.sh cargo test -p tess-tilings --lib -- "${FAST_TESTS[@]}"

# Optional slow tier — registry-wide doc/range/census guards (~118-290 s each).
# Run on cycles that change registry membership or doc census numbers.
if [ "${FAST_DOCS:-0}" = "1" ]; then
  SLOW_TESTS=(
    readme_matches_registry
    census_surface_docs_match_registry
    tiling_docs_match_registry
    tiling_docs_metadata_tokens_match_registry
    family_docs_match_registrations
    registry_params_round_trip
    registry_fingerprint_stability_sensitivity_order_sensitivity
    glb_binary_n7_fingerprint_locks_appended_spec
    hexagram_declaration_order_is_scale_then_rotation
    readme_scale_and_rotation_ranges_match_registry
    readme_third_parameter_ranges_match_registry
    scope_gate_covers_exactly
  )
  say "tess-tilings lib slow doc tier (${#SLOW_TESTS[@]} filters, parallel)"
  scripts/build_slot.sh cargo test -p tess-tilings --lib -- "${SLOW_TESTS[@]}"
fi

# Optional per-change family smoke: cheap kit tests only, never raster/byte/
# distinctness batteries. Multiple --skip flags are supported by libtest.
if [ -n "$FAMILY" ]; then
  KIT="crates/tess-tilings/tests/${FAMILY}.rs"
  if [ ! -f "$KIT" ]; then
    echo "fast_gate: unknown kit '$FAMILY' (expected crates/tess-tilings/tests/<name>.rs)" >&2
    exit 2
  fi
  say "family smoke: $FAMILY (skipping raster/byte/distinctness suites)"
  scripts/build_slot.sh cargo test -p tess-tilings --test "$FAMILY" -- \
    --skip distinctness --skip byte --skip fnv --skip raster \
    --skip render --skip export --skip shape --skip sweep
fi

END=$(date +%s)
say "fast gate complete in $((END - START)) s — regression smoke only; landing insurance is separate"
