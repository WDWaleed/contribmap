#!/usr/bin/env bash
# The release workflow refuses to run unless the pushed tag equals the version
# in Cargo.toml (M9.2).
#
#   GITHUB_REF_NAME=v1.0.0-rc.1 bash scripts/check-release-tag.sh
#   bash scripts/check-release-tag.sh v1.0.0-rc.1
#
# The tag is the version with a leading `v`, so `v1.0.0-rc.1` must meet
# `version = "1.0.0-rc.1"` in [workspace.package].

set -euo pipefail

tag="${1:-${GITHUB_REF_NAME:-}}"
if [ -z "$tag" ]; then
    echo "usage: GITHUB_REF_NAME=v1.2.3 $0  (or $0 v1.2.3)" >&2
    exit 2
fi

version=$(awk -F'"' '/^version = / { print $2; exit }' Cargo.toml)
if [ -z "$version" ]; then
    echo "::error::no version line found in Cargo.toml" >&2
    exit 1
fi

if [ "$tag" != "v$version" ]; then
    echo "::error::tag $tag does not match Cargo.toml version v$version" >&2
    exit 1
fi

echo "tag $tag matches Cargo.toml version $version"
