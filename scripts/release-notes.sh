#!/usr/bin/env bash
# Prints the CHANGELOG.md section for a release tag (M9.2).
#
#   bash scripts/release-notes.sh v1.0.0-rc.1 > notes.md
#
# The section starts at `## [<version>]` and ends at the next `## [` heading.
# A tag with no matching section is an error: a release with empty notes is a
# release nobody can read.

set -euo pipefail

tag="${1:-${GITHUB_REF_NAME:-}}"
if [ -z "$tag" ]; then
    echo "usage: GITHUB_REF_NAME=v1.2.3 $0  (or $0 v1.2.3)" >&2
    exit 2
fi
version="${tag#v}"

notes=$(awk -v version="$version" '
    index($0, "## [" version "]") == 1 { found = 1; next }
    found && index($0, "## [") == 1 { exit }
    found { print }
' CHANGELOG.md)

if [ -z "$(printf '%s' "$notes" | tr -d '[:space:]')" ]; then
    echo "::error::CHANGELOG.md has no section for $version" >&2
    exit 1
fi

printf '%s\n' "$notes"
