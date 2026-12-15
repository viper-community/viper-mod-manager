#!/usr/bin/env bash
# package-zip.sh <version> <viper-mod-manager.exe> [out-dir]
#
# Builds viper-mod-manager.zip and viper-mod-manager-<version>.zip for the GitHub release
# v<version>: install.bat, update.bat and README.txt from packaging/zip, with the version, tag
# and viper-mod-manager.exe's SHA-256 filled in, CRLF line endings, and NO executable inside
# (a zip holding only these downloads clean in browsers and AV). install.bat fetches
# viper-mod-manager.exe from the same release with curl and checks it against the baked hash.
set -euo pipefail
VERSION="${1:-}"; EXE="${2:-}"; OUT="${3:-dist}"
[ -n "$VERSION" ] && [ -f "$EXE" ] || { echo "usage: package-zip.sh <version> <viper-mod-manager.exe> [out-dir]" >&2; exit 2; }
ROOT="$(cd "$(dirname "$0")/.." && pwd -P)"
SHA="$(shasum -a 256 "$EXE" | cut -c1-64)"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
for f in install.bat update.bat README.txt; do
  sed -e "s/@VERSION@/$VERSION/g" -e "s/@TAG@/v$VERSION/g" -e "s/@SHA256@/$SHA/g" "$ROOT/packaging/zip/$f" |
    sed -e 's/\r$//' -e 's/$/\r/' > "$STAGE/$f"
  if grep -q '@[A-Z0-9]*@' "$STAGE/$f"; then echo "package-zip: unfilled placeholder in $f" >&2; exit 1; fi
  if LC_ALL=C grep -q '[^[:print:][:space:]]' "$STAGE/$f"; then echo "package-zip: $f must be ASCII" >&2; exit 1; fi
done
mkdir -p "$OUT"
OUT_ABS="$(cd "$OUT" && pwd -P)"
ZIP_PLAIN="$OUT_ABS/viper-mod-manager.zip"
ZIP_VER="$OUT_ABS/viper-mod-manager-$VERSION.zip"
rm -f "$ZIP_PLAIN" "$ZIP_VER"
(cd "$STAGE" && TZ=UTC touch -t 202601010000 install.bat update.bat README.txt && zip -q -X -9 "$ZIP_PLAIN" install.bat update.bat README.txt)
cp "$ZIP_PLAIN" "$ZIP_VER"
echo "viper-mod-manager.exe sha256 $SHA"
echo "$ZIP_PLAIN sha256 $(shasum -a 256 "$ZIP_PLAIN" | cut -c1-64)"
echo "$ZIP_VER sha256 $(shasum -a 256 "$ZIP_VER" | cut -c1-64)"
