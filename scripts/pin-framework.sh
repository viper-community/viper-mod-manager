#!/usr/bin/env bash
# pin-framework.sh <git-tag-or-rev>
#
# Switches [workspace.dependencies] in Cargo.toml from the local sibling checkout
# (../viper-framework) to the published GitHub repository https://github.com/viper-community/viper
# pinned at <git-tag-or-rev> (e.g. v0.3.12 or a 40-char commit SHA).
set -euo pipefail
REF="${1:-}"
[ -n "$REF" ] || { echo "usage: pin-framework.sh <tag-or-rev>" >&2; exit 2; }
ROOT="$(cd "$(dirname "$0")/.." && pwd -P)"
if [[ "$REF" =~ ^v[0-9] ]]; then
  KEY="tag = \"$REF\""
else
  KEY="rev = \"$REF\""
fi
python3 - "$ROOT/Cargo.toml" "$KEY" <<'PY'
import pathlib, re, sys
p = pathlib.Path(sys.argv[1])
key = sys.argv[2]
text = p.read_text()
for crate in ("viper-layout", "viper-loader", "viper-rt"):
    text = re.sub(
        rf'^{crate}\s*=\s*\{{[^}}]+\}}',
        f'{crate} = {{ git = "https://github.com/viper-community/viper", {key} }}',
        text,
        flags=re.M,
    )
p.write_text(text)
PY
echo "Pinned viper-layout, viper-loader, viper-rt in Cargo.toml to https://github.com/viper-community/viper ($KEY)"
