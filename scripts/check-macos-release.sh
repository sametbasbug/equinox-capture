#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 3 ]]; then
    echo 'Usage: check-macos-release.sh <app> <arm64|x86_64> <native|structure>' >&2
    exit 64
fi
app=$1
expected=$2
mode=$3
binary="$app/Contents/MacOS/equinox-capture"
res="$app/Contents/Resources"
engine="$res/ocr/engine/tesseract"
test "$(lipo -archs "$binary")" = "$expected"
test "$(lipo -archs "$engine")" = "$expected"
for notice in ocr/tessdata/eng.traineddata ocr/tessdata/tur.traineddata ocr/engine/licenses/tesseract.txt \
    ocr/engine/licenses/leptonica.txt LICENSE THIRD_PARTY_NOTICES.md third-party/INDEX.md; do
    test -s "$res/$notice"
done
codesign --verify --deep --strict "$app"
otool -L "$engine" | awk 'NR>1 && $1 !~ /^\/(usr\/lib\/|System\/Library\/)/ { print "Unexpected dynamic library: " $1 > "/dev/stderr"; failed=1 } END { exit failed }'
test "$(xcrun vtool -show-build "$engine" | awk '$1=="minos" {print $2}')" = 14.0
case "$mode" in
    structure) exit 0 ;;
    native) test "$(uname -m)" = "$expected" ;;
    *) exit 64 ;;
esac
node "$(dirname "$0")/check-ocr-version.mjs" "$engine"
echo "Native $expected bundled OCR engine launches."
log=$(mktemp -t capture-launch)
"$binary" > "$log" 2>&1 &
pid=$!
cleanup() {
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
    rm -f "$log"
}
trap cleanup EXIT
sleep 4
if ! kill -0 "$pid" 2>/dev/null; then cat "$log"; exit 1; fi
echo "Native $expected production launch passed."
