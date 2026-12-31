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
sha256_of() {
  if command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | cut -c1-64
  else
    sha256sum "$1" | cut -c1-64
  fi
}
SHA="$(sha256_of "$EXE")"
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
if command -v zip >/dev/null 2>&1; then
  (cd "$STAGE" && TZ=UTC touch -t 202601010000 install.bat update.bat README.txt && zip -q -X -9 "$ZIP_PLAIN" install.bat update.bat README.txt)
else
  python3 - "$STAGE" "$ZIP_PLAIN" <<'PYZIP'
import os, sys, zipfile
stage, out_zip = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(out_zip, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
    for name in ("install.bat", "update.bat", "README.txt"):
        zi = zipfile.ZipInfo(name, date_time=(2026, 1, 1, 0, 0, 0))
        zi.compress_type = zipfile.ZIP_DEFLATED
        with open(os.path.join(stage, name), "rb") as fh:
            zf.writestr(zi, fh.read())
PYZIP
fi
cp "$ZIP_PLAIN" "$ZIP_VER"
echo "viper-mod-manager.exe sha256 $SHA"
echo "$ZIP_PLAIN sha256 $(sha256_of "$ZIP_PLAIN")"
echo "$ZIP_VER sha256 $(sha256_of "$ZIP_VER")"
