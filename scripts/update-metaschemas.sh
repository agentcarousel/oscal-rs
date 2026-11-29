#!/usr/bin/env bash
# Run from the oscal-rs repository root with a released NIST tag.
set -euo pipefail

tag=${1:?Usage: scripts/update-metaschemas.sh vMAJOR.MINOR.PATCH}
if [[ ! "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Expected a stable NIST release tag, got $tag" >&2
  exit 2
fi
version=${tag#v}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

curl -fsSL "https://github.com/usnistgov/OSCAL/archive/refs/tags/$tag.tar.gz" -o "$work/oscal.tar.gz"
tar -xzf "$work/oscal.tar.gz" -C "$work"
files=("$work/OSCAL-$version/src/metaschema/"oscal_*_metaschema.xml)
test -f "${files[0]}"
for file in "${files[@]}"; do
  if ! grep -Fq "<schema-version>$version</schema-version>" "$file"; then
    echo "Version mismatch in $file" >&2
    exit 1
  fi
done

# Replace the previously pinned set so deleted upstream models cannot linger.
rm -f metaschemas/oscal_*_metaschema.xml
cp "${files[@]}" metaschemas/
python3 - "$version" <<'PYTHON'
import re
import sys
from pathlib import Path

library = Path("crates/oscal/src/lib.rs")
source, count = re.subn(
    r'pub const OSCAL_VERSION: &str = "[^"]+";',
    f'pub const OSCAL_VERSION: &str = "{sys.argv[1]}";',
    library.read_text(),
)
if count != 1:
    raise SystemExit("Could not update OSCAL_VERSION")
library.write_text(source)
PYTHON
cargo run -p oscal-metaschema-gen
cargo fmt --all
