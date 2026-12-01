#!/usr/bin/env bash
# Cheap sanity checks on files from `cargo build-app`, run before they're published.
# Catches broken downloads packed into a bundle, like an HTML error page cached as
# the AppImage launcher. Usage: .github/scripts/check-release.sh release/*
# Or check an extracted AppImage folder: .github/scripts/check-release.sh --appdir squashfs-root
set -euo pipefail

# The real files are tens of MB. An error page or empty file is a few KB.
MIN_BYTES=$((2 * 1024 * 1024))
ELF_MAGIC="7f454c46"
PE_MAGIC="4d5a" # "MZ"

fail() { echo "::error::$*"; exit 1; }

magic() { head -c "$2" "$1" | od -An -tx1 | tr -d ' \n'; }

check_elf() {
  [ -f "$1" ] || fail "$2: missing"
  [ "$(magic "$1" 4)" = "$ELF_MAGIC" ] || fail "$2 is not an ELF binary (a broken download?)"
}

# The launcher is either an ELF binary, or (Tauri's AppImages) linuxdeploy's shell script
# `AppRun` that runs the downloaded binary `AppRun.wrapped`. That download is what came
# back as an HTML error page once, so it must be a real ELF.
check_appdir() {
  local root=$1 name=$2
  [ -f "$root/AppRun" ] || fail "AppRun inside $name: missing"
  if [ "$(magic "$root/AppRun" 4)" = "$ELF_MAGIC" ]; then
    :
  elif [ "$(head -c 2 "$root/AppRun")" = "#!" ]; then
    check_elf "$root/AppRun.wrapped" "AppRun.wrapped inside $name"
  else
    fail "AppRun inside $name is neither an ELF binary nor a script (a broken download?)"
  fi
  check_elf "$root/usr/bin/blind-rank" "usr/bin/blind-rank inside $name"
}

check_appimage() {
  local file dir
  file=$(realpath "$1")
  check_elf "$file" "$(basename "$file")"
  dir=$(mktemp -d)
  # Extracting needs no FUSE. It runs the AppImage's own runtime, checked as ELF above.
  (cd "$dir" && "$file" --appimage-extract >/dev/null) \
    || fail "$(basename "$file"): couldn't extract it"
  check_appdir "$dir/squashfs-root" "$(basename "$file")"
  rm -rf "$dir"
}

if [ "${1:-}" = --appdir ]; then
  [ $# -eq 2 ] || fail "usage: $0 --appdir DIR"
  check_appdir "$2" "$2"
  echo "ok: $2"
  exit 0
fi

[ $# -gt 0 ] || fail "usage: $0 FILE..."
for file in "$@"; do
  [ -f "$file" ] || fail "$file: not found"
  size=$(wc -c <"$file" | tr -d ' ')
  [ "$size" -ge "$MIN_BYTES" ] || fail "$file is only $size bytes"
  case "$file" in
    *.AppImage) chmod +x "$file"; check_appimage "$file" ;;
    *.exe) [ "$(magic "$file" 2)" = "$PE_MAGIC" ] || fail "$file is not a Windows executable" ;;
    *.dmg) hdiutil verify "$file" >/dev/null || fail "$file failed hdiutil verify" ;;
    *) fail "$file: unexpected file type" ;;
  esac
  echo "ok: $file ($((size / 1024 / 1024)) MB)"
done
