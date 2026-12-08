#!/bin/bash
set -euo pipefail
umask 077

home=$1
parent=$2
language=$3
saved=$4
uid=$(/usr/bin/id -u)
bundle_id=dev.sametbasbug.equinox-capture
bundle="$home/Applications/Equinox Capture.app"
library="$home/Library"

failed() {
  if [ "${CI:-}" != true ]; then
    case "$language" in
      tr) message='Capture kaldırılamadı. Açık Capture pencerelerini kapatıp yeniden dene.' ;;
      *) message='Capture could not be uninstalled. Close any open Capture windows and try again.' ;;
    esac
    /usr/bin/osascript -e 'on run argv' \
      -e 'display alert "Equinox Capture" message (item 1 of argv) as critical' \
      -e 'end run' "$message" >/dev/null 2>&1 || true
  fi
}
trap failed ERR

safe_dir() {
  [ -d "$1" ] && [ ! -L "$1" ] && [ "$(/usr/bin/stat -f '%u' "$1")" = "$uid" ]
}
case "$home" in /*) ;; *) exit 1 ;; esac
case "$parent" in ''|*[!0-9]*) exit 1 ;; esac
if [ "$uid" -eq 0 ] || ! safe_dir "$home" || ! safe_dir "$home/Applications" || ! safe_dir "$library"; then
  failed
  exit 1
fi

# Use the same lock as the shell installer so entire-app removal and update
# cannot race with a new bootstrap install.
lock="$home/Applications/.equinox-capture-install-lock"
/bin/mkdir "$lock"
trap '/bin/rmdir "$lock" 2>/dev/null || true' EXIT
for ((attempt = 0; attempt < 100; attempt++)); do
  /bin/kill -0 "$parent" 2>/dev/null || break
  /bin/sleep 0.2
done
if /bin/kill -0 "$parent" 2>/dev/null; then failed; exit 1; fi
if ! safe_dir "$bundle" || [ -L "$bundle/Contents" ] ||
   [ "$(/usr/bin/plutil -extract CFBundleIdentifier raw -o - "$bundle/Contents/Info.plist")" != "$bundle_id" ]; then
  failed
  exit 1
fi

paths=(
  "$library/Application Support/$bundle_id"
  "$library/Caches/$bundle_id"
  "$library/Logs/$bundle_id"
  "$library/WebKit/$bundle_id"
  "$library/HTTPStorages/$bundle_id"
  "$library/HTTPStorages/$bundle_id.binarycookies"
  "$library/Preferences/$bundle_id.plist"
  "$library/Saved Application State/$bundle_id.savedState"
)
for path in "${paths[@]}" "$bundle"; do
  case "$saved/" in "$path/"*) failed; exit 1 ;; esac
  parent_dir=${path%/*}
  if [ -L "$parent_dir" ] || { [ -e "$parent_dir" ] && ! safe_dir "$parent_dir"; }; then
    failed
    exit 1
  fi
done
# No user-selected directory is passed to rm. An app-private symlink is
# removed as a link, not followed, since the literal path has no trailing slash.
/bin/rm -rf -- "${paths[@]}" "$bundle"
