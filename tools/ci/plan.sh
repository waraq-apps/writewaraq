#!/usr/bin/env bash
# Decides what a CI run builds and pictures, and prints `mode=` and `shots=` lines for $GITHUB_OUTPUT.
#
#   mode=release  the full picture set and the release profile as it is (lto thin): a manual run with full or publish
#                 set, a run whose commits change the workspace version, or one with nothing to compare against.
#   mode=work     a working build: only the pictures of the areas the changed files touch (tools/ci/shot-groups.tsv),
#                 and a release profile without LTO, for speed.
#
# Inputs (environment): FULL, PUBLISH (the run's inputs), BEFORE (the push's previous commit). A manual working run
# compares with the last Waraq release tag. Shared by the Waraq programs: copy it with shot-groups.sh and the table.
set -euo pipefail
here=$(dirname "$0")

release() {
  echo "mode=release"
  echo "shots=all"
  exit 0
}

[ "${FULL:-false}" = true ] && release
[ "${PUBLISH:-false}" = true ] && release

base=""
if [ -n "${BEFORE:-}" ] && ! [[ "$BEFORE" =~ ^0+$ ]] && git cat-file -e "${BEFORE}^{commit}" 2> /dev/null; then
  base=$BEFORE
else
  base=$(git describe --tags --abbrev=0 --match 'v*-waraq.*' HEAD 2> /dev/null || true)
fi
[ -z "$base" ] && release

# A version bump is a release: the workspace version line changes in Cargo.toml.
if git diff "$base" HEAD -- Cargo.toml | grep -Eq '^\+version *= *"'; then
  release
fi

echo "mode=work"
git diff --name-only "$base" HEAD | bash "$here/shot-groups.sh" "$here/shot-groups.tsv"
