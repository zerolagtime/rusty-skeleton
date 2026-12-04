#!/usr/bin/env bash
# Coverage gate: fail if workspace line coverage is below the threshold.
#
# Usage: scripts/coverage.sh [min-line-percent]   (default 90)
#
# The only special case: if the workspace has no instrumented code at all
# (llvm-cov reports "no coverage data found", e.g. while the workspace holds
# only an empty placeholder crate), there is nothing to measure, so pass with a
# warning. Any other failure, including coverage below the threshold, fails.
set -euo pipefail

min="${1:-90}"
cd "$(dirname "$0")/.."

log="$(mktemp)"
trap 'rm -f "$log"' EXIT

set +e
cargo llvm-cov --workspace --all-features --fail-under-lines "$min" 2>&1 | tee "$log"
status=${PIPESTATUS[0]}
set -e

if [ "$status" -ne 0 ] && grep -q "no coverage data found" "$log"; then
    echo "coverage: no instrumented code in the workspace; nothing to measure (pass)." >&2
    exit 0
fi
exit "$status"
