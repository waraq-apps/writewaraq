#!/usr/bin/env bash
# Stage the WriteWaraq Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.writewaraq-nightly"
mv "$stage/bin/writewaraq" "$stage/bin/.writewaraq-nightly/writewaraq"
cp "$here/nightly-launcher.sh" "$stage/bin/writewaraq"
chmod 755 "$stage/bin/writewaraq"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
