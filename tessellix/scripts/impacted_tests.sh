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
#   scripts/impacted_tests.sh [BASE_REV]          # print suggested commands
#   BASE_REV=scripts/impacted_tests.sh --run      # run them sequentially
#   scripts/impacted_tests.sh --run [BASE_REV]
#
# BASE_REV defaults to no argument (unstaged + staged changes). Cross-cutting
# census/doc/registry sweeps are listed as candidates when registry census
# surfaces move; workers select the ones their change actually touches.
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/.." && pwd)          # tessellix crate root
REPO=$(git rev-parse --show-toplevel)

RUN=0
BASE=""
for arg in "$@"; do
  case "$arg" in
    --run|-r) RUN=1 ;;
    *) BASE="$arg" ;;
  esac
done

cd "$REPO"
if [ -n "$BASE" ]; then
  CHANGED=$(git diff --name-only "$BASE" --)
else
  CHANGED=$( { git diff --name-only; git diff --cached --name-only; } | sort -u )
fi

if [ -z "$CHANGED" ]; then
  echo "No changed files against ${BASE:-the working tree}; no impacted test surface to derive."
  exit 0
fi

CHANGED="$CHANGED" python3 - <<'PY' > /tmp/opencode/impacted-test-commands.txt
import os, sys, re

root = os.environ.get("CHANGED_ROOT", "")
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

for path in files:
    if path.startswith("crates/tess-tilings/src/"):
        stem = path[len("crates/tess-tilings/src/"):]
        if stem == "lib.rs":
            add("cargo test -p tess-tilings --lib tests::")
            # Cross-cutting census guards live as integration binaries; the
            # worker selects only those their registry/docs change touches.
            print("# census-owner candidate binaries (select the touched set):", file=sys.stderr)
            for b in CENSUS_BINARIES:
                print("#   cargo test -p tess-tilings --test " + b, file=sys.stderr)
        else:
            prefix = tilings_prefix(path)
            add("cargo test -p tess-tilings --lib '" + prefix + "'")
    elif path.startswith("crates/tess-tilings/tests/"):
        stem = os.path.basename(path)[:-3] if path.endswith(".rs") else os.path.basename(path)
        add("cargo test -p tess-tilings --test " + stem)
    elif path.startswith("crates/tess-core/src/"):
        # Core lib tests are module-prefixed by source module name
        # (registry::tests::…, paint::…, svg::…).
        stem = os.path.basename(path)[:-3] if path.endswith(".rs") else os.path.basename(path)
        add("cargo test -p tess-core --lib '" + stem + "'")
    elif path.startswith("crates/tess-core/tests/"):
        stem = os.path.basename(path)[:-3] if path.endswith(".rs") else os.path.basename(path)
        add("cargo test -p tess-core --test " + stem)
    elif path.startswith("crates/tess-gui/src/"):
        stem = os.path.basename(path)[:-3] if path.endswith(".rs") else os.path.basename(path)
        if stem == "main":
            # Production wiring file; the GUI suite is the honest surface.
            add("cargo test -p tess-gui")
        else:
            add("cargo test -p tess-gui --lib '" + stem + "'")
    elif path.startswith("crates/tess-gui/tests/"):
        stem = os.path.basename(path)[:-3] if path.endswith(".rs") else os.path.basename(path)
        add("cargo test -p tess-gui --test " + stem)
    elif path.startswith("crates/tess-tui/src/"):
        stem = os.path.basename(path)[:-3] if path.endswith(".rs") else os.path.basename(path)
        if stem == "main":
            # CLI/tests surface lives in main.rs under several named test mods.
            for f in ("tests::", "tests_export_contract::", "tests_explore_contract::",
                      "tests_explore::", "tests_theta_contract::"):
                add("cargo test -p tess-tui --lib '" + f + "'")
        else:
            add("cargo test -p tess-tui --lib '" + stem + "'")
    elif path.startswith("crates/tess-tui/tests/"):
        stem = os.path.basename(path)[:-3] if path.endswith(".rs") else os.path.basename(path)
        add("cargo test -p tess-tui --test " + stem)
    elif path.startswith("docs/"):
        # Doc census/link guards run through the tilings lib test module.
        add("cargo test -p tess-tilings --lib tests::")
    # workspace-level files (AGENTS, Cargo.toml, scripts) have no direct test
    # ownership; they are covered by the async insurance pool only.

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

cat /tmp/opencode/impacted-test-commands.txt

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
  done < /tmp/opencode/impacted-test-commands.txt
fi
