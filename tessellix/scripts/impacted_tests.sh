#!/usr/bin/env bash
# Impact-scoped test surface: derive the MINIMAL targeted cargo-test commands
# from the files changed between a base revision and the working tree.
#
# User directive 2026-12-11: code and tests must be modular enough that the
# testing surface is limited to what a given change can reasonably impact.
# Tests in this workspace are module-owned (per-module `#[cfg(test)]` blocks,
# named integration binaries per feature), so cargo's substring filters select
# the honest surface. This helper prints those commands instead of defaulting
# to a whole-workspace run.
#
# Usage:
#   scripts/impacted_tests.sh [BASE_REV] [--paths f1 f2 ...]  # print commands
#   scripts/impacted_tests.sh --run [BASE_REV] [--paths ...]  # run them
#
#   BASE_REV   First positional argument in a git checkout; diffed against
#              the working tree. Defaults to unstaged + staged changes.
#   --paths f1 f2 ...
#              Explicit changed-path list, used verbatim (git diff skipped).
#              In a git-less checkout (no .git / git unavailable — review
#              T-3a) positional arguments are read as changed paths instead
#              of BASE_REV, so the tool never dies on a non-git export.
#
# Cross-cutting census/doc/registry sweeps are listed as candidates when
# registry census surfaces move; workers select the ones their change actually
# touches. The command list lives at a unique per-invocation path under
# /tmp/opencode (review T-3b) — parallel fleet workers never collide.
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/.." && pwd)          # tessellix crate root

RUN=0
BASE=""
PATHS=()
POSITIONAL=()
while [ $# -gt 0 ]; do
  arg="$1"; shift
  case "$arg" in
    --run|-r) RUN=1 ;;
    --paths)
      while [ $# -gt 0 ]; do
        case "$1" in --*) break ;; esac
        PATHS+=("$1"); shift
      done
      ;;
    --)
      while [ $# -gt 0 ]; do PATHS+=("$1"); shift; done
      ;;
    --*) echo "impacted_tests.sh: unknown flag '$arg'" >&2; exit 2 ;;
    *) POSITIONAL+=("$arg") ;;
  esac
done

# Git detection (review T-3a): a git-less checkout must degrade to explicit
# changed-path arguments with a clear message, not die at rev-parse.
GITOK=0
if REPO=$(git rev-parse --show-toplevel 2>/dev/null); then
  GITOK=1
fi

if [ "$GITOK" = 1 ] && [ ${#PATHS[@]} -eq 0 ]; then
  # Git checkout without explicit paths: the first positional stays BASE_REV
  # (historical behavior); further positionals ride along as changed paths.
  if [ ${#POSITIONAL[@]} -gt 0 ]; then
    BASE="${POSITIONAL[0]}"
    PATHS+=("${POSITIONAL[@]:1}")
  fi
else
  # Git-less (or explicit paths supplied): every positional is a changed path.
  PATHS+=("${POSITIONAL[@]}")
fi

if [ ${#PATHS[@]} -gt 0 ]; then
  CHANGED=$(printf '%s\n' "${PATHS[@]}")
  if [ "$GITOK" = 1 ]; then
    echo "note: explicit changed paths supplied; git diff skipped" >&2
  fi
else
  if [ "$GITOK" != 1 ]; then
    echo "impacted_tests.sh: not a git checkout (or git unavailable) — cannot derive changed files automatically." >&2
    echo "Pass the changed files explicitly, e.g.:" >&2
    echo "  scripts/impacted_tests.sh --paths crates/tess-tui/src/main.rs docs/USAGE.md" >&2
    echo "  scripts/impacted_tests.sh crates/tess-tilings/src/theta_search.rs   (positional paths)" >&2
    exit 0
  fi
  cd "$REPO"
  if [ -n "$BASE" ]; then
    CHANGED=$(git diff --name-only "$BASE" --)
  else
    CHANGED=$( { git diff --name-only; git diff --cached --name-only; } | sort -u )
  fi
fi

if [ -z "$CHANGED" ]; then
  echo "No changed files against ${BASE:-the working tree}; no impacted test surface to derive."
  exit 0
fi

# Unique per-invocation command list (review T-3b): mktemp under
# /tmp/opencode, never a fixed path — parallel workers' lists cannot
# overwrite each other, and --run consumes exactly this invocation's list.
LIST_DIR=/tmp/opencode
mkdir -p "$LIST_DIR"
CMDLIST=$(mktemp "$LIST_DIR/impacted-test-commands.XXXXXX")
trap 'rm -f "$CMDLIST"' EXIT
echo "command list: $CMDLIST" >&2

CHANGED="$CHANGED" python3 - <<'PY' > "$CMDLIST"
import os, sys, re

changed = os.environ["CHANGED"].splitlines()
# Normalize: repo-relative paths, strip the tessellix/ prefix.
files = []
for p in changed:
    p = p.strip()
    if not p:
        continue
    if p.startswith("tessellix/"):
        p = p[len("tessellix/"):]
    files.append(p)

cmds = []
seen = set()

def add(cmd):
    if cmd not in seen:
        seen.add(cmd)
        cmds.append(cmd)

def note(msg):
    print("# " + msg, file=sys.stderr)

# Named doc/census guard filters (review T-3): the honest, explicitly named
# surface for lib.rs and docs/ changes — replaces the `--lib 'tests::'`
# over-select, which pulled in every lib test instead of the guards a
# registry/docs change can actually break.
DOC_GUARD_FILTERS = [
    "family_docs_match_registrations",
    "tiling_docs_match_registry",
    "readme_matches_registry",
    "census_surface_docs_match_registry",
    "tiling_docs_metadata_tokens_match_registry",
    "registry_groups_are_complete_and_canonically_ordered",
    "census_m_ledger_matches_changelog",
]

# Cross-cutting census binaries: candidates only — the worker selects the
# touched set; never auto-emitted (they are registry-constructing sweeps).
CENSUS_BINARIES = [
    "family_tag_survival_census",
    "polygon_type_census",
    "per_family_palette_census",
    "orbit_mode_census",
    "shape_separation",
    "orientation_separation",
    "level_separation",
    "browse_parallel_identity",
    "palette_index_reachability",
    "view_center_hook",
]

def emit_census_candidates():
    global _census_noted
    if _census_noted:
        return
    _census_noted = True
    note("census-owner candidate binaries (select the touched set):")
    for b in CENSUS_BINARIES:
        note("  cargo test -p tess-tilings --test " + b)

_census_noted = False

# Per-module prefix for tess-tilings source files.
def tilings_prefix(path):
    rel = path[len("crates/tess-tilings/src/"):]
    stem = rel[:-3] if rel.endswith(".rs") else rel
    parts = stem.split("/")
    if parts[-1] == "mod":
        # A module-root file owns the parent module's test set, not a
        # nonexistent `<parent>::mod` test path.
        parts = parts[:-1]
        if not parts:
            return "tests"
    if parts[0] == "families":
        return "families::" + "::".join(parts[1:])
    if parts[0] == "medallion":
        return "medallion::" + "::".join(parts[1:])
    return parts[-1]

# Rust module path for a tess-core source file (review M1): nested modules
# keep their full path (svg/foo.rs → svg::foo); a module-root mod.rs owns its
# parent module with a boundary suffix (abs/mod.rs → "abs::"), so the filter
# selects the parent's test set and nothing outside it. lib.rs is handled by
# the caller.
def core_prefix(path):
    rel = path[len("crates/tess-core/src/"):]
    stem = rel[:-3] if rel.endswith(".rs") else rel
    parts = stem.split("/")
    if parts[-1] == "mod":
        parts = parts[:-1]
        return "::".join(parts) + "::" if parts else ""
    return "::".join(parts)

# UI crates are bin-only (review T-3c): tess-gui/tess-tui have no library
# target, so `--lib` filters are invalid there — every src file maps to the
# bin's test surface with `--bin <crate>`.
UI_CRATES = {"tess-gui": "crates/tess-gui/", "tess-tui": "crates/tess-tui/"}

unowned = []
for path in files:
    if path.startswith("crates/tess-tilings/src/"):
        stem = path[len("crates/tess-tilings/src/"):]
        if stem == "lib.rs":
            # Root doc/census guards by name (review T-3) + census candidates.
            for g in DOC_GUARD_FILTERS:
                add("cargo test -p tess-tilings --lib '" + g + "'")
            emit_census_candidates()
        else:
            prefix = tilings_prefix(path)
            add("cargo test -p tess-tilings --lib '" + prefix + "'")
    elif path.startswith("crates/tess-tilings/tests/"):
        rel = path[len("crates/tess-tilings/tests/"):]
        parts = rel.split("/")
        if len(parts) == 1:
            stem = parts[0][:-3] if parts[0].endswith(".rs") else parts[0]
            add("cargo test -p tess-tilings --test " + stem)
        else:
            # Nested file (review M2): cargo's integration target is the
            # top-level entry — tests/hankin_dod_rescue/faces.rs belongs to
            # --test hankin_dod_rescue, never to a `faces` target.
            add("cargo test -p tess-tilings --test " + parts[0])
    elif path.startswith("crates/tess-core/src/"):
        stem = path[len("crates/tess-core/src/"):]
        if stem == "lib.rs":
            # Honest root mapping (review M3): tess-core's lib.rs only declares
            # modules — there are no root-level tests to select, so no lib
            # filter is emitted; module changes are covered by their own
            # module-owner filters below.
            note("tess-core lib.rs declares modules only (no root-level tests);"
                 " module-owner filters cover per-module changes")
        else:
            prefix = core_prefix(path)
            add("cargo test -p tess-core --lib '" + prefix + "'")
    elif path.startswith("crates/tess-core/tests/"):
        rel = path[len("crates/tess-core/tests/"):]
        parts = rel.split("/")
        if len(parts) == 1:
            stem = parts[0][:-3] if parts[0].endswith(".rs") else parts[0]
            add("cargo test -p tess-core --test " + stem)
        else:
            add("cargo test -p tess-core --test " + parts[0])
    elif path.startswith("crates/tess-gui/src/") or path.startswith("crates/tess-tui/src/"):
        crate = "tess-gui" if path.startswith("crates/tess-gui/") else "tess-tui"
        stem = os.path.basename(path)[:-3] if path.endswith(".rs") else os.path.basename(path)
        if stem == "main":
            if crate == "tess-gui":
                # Production wiring file; the GUI bin's full test surface is
                # the honest one.
                add("cargo test -p tess-gui --bin tess-gui")
            else:
                # CLI/tests surface lives in main.rs under several named test
                # mods (tests_shared holds helpers only — no tests to select).
                for f in ("tests::", "tests_export_contract::", "tests_explore_contract::",
                          "tests_explore::", "tests_theta_contract::"):
                    add("cargo test -p tess-tui --bin tess-tui '" + f + "'")
        else:
            # Bin-only crate (review T-3c): --bin, never --lib.
            add("cargo test -p " + crate + " --bin " + crate + " '" + stem + "'")
    elif path.startswith("crates/tess-gui/tests/") or path.startswith("crates/tess-tui/tests/"):
        crate = "tess-gui" if path.startswith("crates/tess-gui/") else "tess-tui"
        rel = path.split("tests/", 1)[1]
        parts = rel.split("/")
        if len(parts) == 1:
            stem = parts[0][:-3] if parts[0].endswith(".rs") else parts[0]
            add("cargo test -p " + crate + " --test " + stem)
        else:
            add("cargo test -p " + crate + " --test " + parts[0])
    elif path.startswith("docs/"):
        # Doc census/link guards run through the tilings lib test module —
        # by name (review T-3), not via the `tests::` over-select.
        for g in DOC_GUARD_FILTERS:
            add("cargo test -p tess-tilings --lib '" + g + "'")
        emit_census_candidates()
    else:
        # Workspace-level files (AGENTS, Cargo.toml, scripts, Makefile) have
        # no direct test ownership; they are covered by the async insurance
        # pool only.
        unowned.append(path)

if unowned:
    note("no direct test ownership (async insurance pool): " + ", ".join(unowned))

print("# Impact-scoped test commands (run only these):")

# Collapse lib prefix filters that are subsumed by a shorter prefix in the
# same crate (e.g. `families::islamic` covers `families::islamic::<card>`).
lib_cmds = {}
for c in cmds:
    m = re.fullmatch(r"cargo test -p (\S+) --lib '(.*)'", c)
    if m:
        lib_cmds.setdefault(m.group(1), []).append(m.group(2))

keep_prefix = {}
for crate, prefixes in lib_cmds.items():
    keep_prefix[crate] = [
        f for f in prefixes
        if not any(g != f and f.startswith(g) for g in prefixes)
    ]

emitted = []
for c in cmds:
    m = re.fullmatch(r"cargo test -p (\S+) --lib '(.*)'", c)
    if m:
        crate, f = m.group(1), m.group(2)
        if f in keep_prefix[crate]:
            emitted.append(c)
    else:
        emitted.append(c)

for c in emitted:
    print(c)
PY

cat "$CMDLIST"

if [ "$RUN" = "1" ]; then
  echo
  echo "Running impact-scoped commands from $ROOT ..."
  cd "$ROOT"
  while IFS= read -r cmd; do
    case "$cmd" in
      \#*|"") continue ;;
    esac
    echo "== $cmd"
    eval "$cmd"
  done < "$CMDLIST"
fi
