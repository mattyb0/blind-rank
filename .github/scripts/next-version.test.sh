#!/usr/bin/env bash
# Tests for next-version.sh. Run: bash .github/scripts/next-version.test.sh
set -euo pipefail
here=$(dirname "$0")
fails=0

check() {
  local want=$1 year=$2 month=$3 tags=$4 got
  got=$(printf '%s' "$tags" | bash "$here/next-version.sh" "$year" "$month")
  if [ "$got" = "$want" ]; then echo "ok: $want"; else echo "FAIL: want $want, got $got (tags: ${tags//$'\n'/,})"; fails=$((fails + 1)); fi
}

check 2026.12.1 2026 12 ""                                           # first release ever
check 2026.12.1 2026 12 $'v2026.11.4\nv2026.11.5'                    # new month starts at 1
check 2026.12.3 2026 12 $'v2026.12.1\nv2026.12.2\nv2026.11.9'        # next in the month
check 2026.12.11 2026 12 $'v2026.12.2\nv2026.12.10\nv2026.12.9'      # numeric, not text order
check 2027.1.1 2027 01 $'v2026.12.7'                                 # no leading zero in month
check 2027.1.2 2027 1 $'2027.1.1'                                    # tags without a "v"
check 2026.12.1 2026 12 $'v0.1.0\nv2026.120.1\nv12026.12.4\nnotes'   # ignores other tags
check 2026.12.2 2026 12 $'v2026.12.1-draft\nv2026.12.1'              # ignores suffixed tags

if printf '' | bash "$here/next-version.sh" 2026 13 2>/dev/null; then echo "FAIL: month 13 accepted"; fails=$((fails + 1)); else echo "ok: month 13 refused"; fi
[ "$fails" -eq 0 ] || { echo "$fails failed"; exit 1; }
