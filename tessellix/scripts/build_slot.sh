#!/usr/bin/env bash
# Fleet build admission control: run `cargo ...` inside one of N flock slots.
#
# Why: every agent worktree has its own target/ and each cargo invocation
# already saturates cores; 8 concurrent fleet builds oversubscribe the box
# (observed loadavg 20-50). This wrapper takes a slot from a shared lock dir
# before exec'ing the command, so at most BUILD_SLOTS cargo processes compile
# at once. The slot fd stays open across exec — the lock is released when the
# wrapped command exits.
#
# sccache: the wrapper forces `CARGO_INCREMENTAL=0` (sccache cannot cache
# incremental compilation) and sets `RUSTC_WRAPPER=sccache` so identical
# dependency crates across nearby commits hit one shared local cache.
# Resulting per-worktree target/ dirs are disposable: prune them after a
# branch lands and let sccache re-populate cheaply.
#
# Usage:
#   scripts/build_slot.sh cargo test -p tess-core --lib
#   BUILD_SLOTS=2 scripts/build_slot.sh cargo check --workspace --all-targets
#
# Env knobs:
#   BUILD_SLOTS       concurrent cargo slots (default 4; N ~ cores/jobs-per-build)
#   BUILD_SLOT_DIR    lock directory (default /tmp/opencode/build-slots)
#   SCCACHE_DISABLE=1 opt out of sccache (RUSTC_WRAPPER cleared)
#   BUILD_SLOT_QUIET=1 do not print the acquisition line
#
# Portable to worker hosts: only bash, flock and mkdir are needed.
set -u

SLOTS=${BUILD_SLOTS:-4}
DIR=${BUILD_SLOT_DIR:-/tmp/opencode/build-slots}
QUIET=${BUILD_SLOT_QUIET:-0}

if [ "$#" -eq 0 ]; then
    echo "usage: $0 <command> [args...]" >&2
    exit 2
fi
case "$SLOTS" in
    ''|*[!0-9]*|0) echo "BUILD_SLOTS must be a positive integer" >&2; exit 2 ;;
esac
mkdir -p "$DIR" || { echo "cannot create lock dir $DIR" >&2; exit 2; }

if [ "${SCCACHE_DISABLE:-0}" != "1" ]; then
    export RUSTC_WRAPPER=${RUSTC_WRAPPER:-sccache}
fi
export CARGO_INCREMENTAL=0

acquire() {
    local i fd
    for ((i = 1; i <= SLOTS; i++)); do
        exec {fd}>"$DIR/slot-$i"
        if flock -n "$fd"; then
            BUILD_SLOT=$i
            BUILD_SLOT_FD=$fd
            return 0
        fi
        exec {fd}>&-
    done
    return 1
}

while ! acquire; do
    sleep 0.2
done

if [ "$QUIET" != "1" ]; then
    printf 'build-slot %d/%d acquired%s\n' "$BUILD_SLOT" "$SLOTS" \
        "${RUSTC_WRAPPER:+ (RUSTC_WRAPPER=$RUSTC_WRAPPER)}" >&2
fi

# exec replaces this shell: the open slot fd survives, holding the flock
# until the wrapped command finishes.
exec "$@"
