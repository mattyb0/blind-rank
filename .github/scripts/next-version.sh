#!/usr/bin/env bash
# Prints the next calendar version: YEAR.MONTH.N, where N counts releases within that
# month, starting at 1 (2026.12.1, 2026.12.2, then 2027.1.1). No leading zeros, so it's
# valid semver everywhere (Tauri, Cargo, Windows file versions, macOS bundles).
#
# Usage: next-version.sh YEAR MONTH < existing-tags
# Existing tags come one per line on stdin, with or without a leading "v". Tags that
# aren't calendar versions for that month are ignored.
set -euo pipefail

[ $# -eq 2 ] || { echo "usage: $0 YEAR MONTH < tags" >&2; exit 2; }
year=$((10#$1))
month=$((10#$2))
[ "$month" -ge 1 ] && [ "$month" -le 12 ] || { echo "bad month: $2" >&2; exit 2; }

last=0
while IFS= read -r tag || [ -n "$tag" ]; do
  tag=${tag#v}
  if [[ $tag =~ ^${year}\.${month}\.([0-9]+)$ ]]; then
    n=$((10#${BASH_REMATCH[1]}))
    [ "$n" -gt "$last" ] && last=$n
  fi
done
echo "$year.$month.$((last + 1))"
