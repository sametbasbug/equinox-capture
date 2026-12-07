#!/usr/bin/env bash
set -euo pipefail

if [[ $# != 3 ]]; then
    echo "Usage: $0 /absolute/path/to/vcpkg /absolute/install/directory triplet" >&2
    exit 64
fi
vcpkg=$1
install_dir=$2
triplet=$3
host_arch=$(uname -m)
case "$host_arch" in
    arm64) host_triplet=arm64-osx ;;
    x86_64) host_triplet=x64-osx ;;
    *) echo "Unsupported macOS host architecture." >&2; exit 65 ;;
esac
cross=0
case "$triplet:$host_triplet" in
    arm64-osx:arm64-osx) expected=arm64 ;;
    x64-osx:x64-osx) expected=x86_64 ;;
    x64-osx:arm64-osx)
        if [[ "${CAPTURE_OCR_CROSS:-0}" != 1 ]]; then
            echo "Cross builds require separate native Intel tests." >&2
            exit 65
        fi
        expected=x86_64
        cross=1
        ;;
    *) echo "Unsupported host and OCR target combination." >&2; exit 65 ;;
esac
root="$(cd "$(dirname "$0")/.." && pwd -P)"
engine="$root/src-tauri/ocr/engine"
data="$root/src-tauri/ocr/tessdata"
fixture="$root/src-tauri/fixtures/ocr-demo.png"
cache="$root/.ci-cache/vcpkg"
mkdir -p "$cache" "$engine/licenses"
export MACOSX_DEPLOYMENT_TARGET=14.0
export VCPKG_BINARY_SOURCES="clear;files,$cache,readwrite"
export VCPKG_DISABLE_METRICS=1
"$vcpkg" install --x-manifest-root="$root" --x-install-root="$install_dir" \
    --overlay-triplets="$root/scripts/vcpkg-triplets" --triplet="$triplet" --host-triplet="$host_triplet" --disable-metrics
installed="$install_dir/$triplet"
staged="$engine/tesseract"
install -m 755 "$installed/tools/tesseract/tesseract" "$staged"

while IFS= read -r -d '' notice; do
    package="$(basename "$(dirname "$notice")")"
    install -m 644 "$notice" "$engine/licenses/$package.txt"
done < <(find "$installed/share" -mindepth 2 -maxdepth 2 -type f -name copyright -print0)
test -s "$engine/licenses/tesseract.txt"
test -s "$engine/licenses/leptonica.txt"
printf '%s\n' 'Built from the vcpkg.json revision without network or archive support.' > "$engine/BUILD.txt"

test "$(lipo -archs "$staged")" = "$expected"
# Reject third-party runtime links so a clean Mac can launch the bundled binary.
otool -L "$staged" | awk 'NR>1 && $1 !~ /^\/(usr\/lib\/|System\/Library\/)/ { print "Unexpected dynamic library: " $1 > "/dev/stderr"; failed=1 } END { exit failed }'
minimum_os=$(xcrun vtool -show-build "$staged" | awk '$1=="minos" {print $2}')
test "$minimum_os" = 14.0
codesign --force --sign - "$staged"
codesign --verify --strict "$staged"
if ((cross)); then
    echo 'The Intel OCR executable is staged; native execution is checked by the Intel job.'
    exit 0
fi
version=$(env -i PATH=/usr/bin:/bin "$staged" --version)
printf '%s\n' "$version"
recognized=$(cd "$data" && env -i PATH=/usr/bin:/bin LANG=en_US.UTF-8 \
    "$staged" stdin stdout --tessdata-dir . -l tur+eng --psm 11 < "$fixture")
grep -Fq 'English: Capture the moment.' <<< "$recognized"
grep -Fq 'Sağlıklı' <<< "$recognized"
echo "The static OCR engine recognized both languages without a system installation."
