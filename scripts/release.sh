#!/usr/bin/env bash
# **************************************************************************** #
#                                                                              #
#   File:    scripts/release.sh                                                #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2027/01/01                                                        #
#   Project: control-panel                                                     #
#   Purpose: raises the version, commits and pushes main; the release workflow #
#            tags and publishes it                                             #
#                                                                              #
# **************************************************************************** #

# scripts/release.sh            1.0.1 -> 1.0.2
# scripts/release.sh minor      1.0.1 -> 1.1.0
# scripts/release.sh major      1.0.1 -> 2.0.0
# scripts/release.sh 1.0.1      exactly this version
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

die() { echo "error: $*" >&2; exit 1; }

bump="${1:-patch}"
[[ -z "$(git status --porcelain --untracked-files=no)" ]] || die "commit or discard your changes first"
[[ "$(git branch --show-current)" == main ]] || die "switch to the main branch first"
git pull --ff-only

old="$(sed -n 's/^version = "\([0-9]*\.[0-9]*\.[0-9]*\)".*/\1/p' Cargo.toml | head -n 1)"
[[ -n "$old" ]] || die "no version found in Cargo.toml"
IFS=. read -r a b c <<<"$old"
case "$bump" in
    patch) new="$a.$b.$((c + 1))" ;;
    minor) new="$a.$((b + 1)).0" ;;
    major) new="$((a + 1)).0.0" ;;
    *)
        [[ "$bump" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "use patch, minor, major or a version such as 1.0.1"
        new="$bump"
        ;;
esac
tag="v$new"

[[ "$new" != "$old" ]] || die "$tag is already the version in Cargo.toml"
[[ -z "$(git ls-remote --tags origin "refs/tags/$tag")" ]] || die "$tag already exists on GitHub"

sed -i.bak "s/^version = \"$old\"/version = \"$new\"/" Cargo.toml
sed -i.bak "s/^project(control-panel VERSION $old /project(control-panel VERSION $new /" CMakeLists.txt
# The section of this version becomes the release notes.
sed -i.bak "s/^## \[Unreleased\]$/## [$new] - $(date -u +%F)/" CHANGELOG.md
rm -f Cargo.toml.bak CMakeLists.txt.bak CHANGELOG.md.bak
grep -qF "## [$new]" CHANGELOG.md || die "CHANGELOG.md has no [Unreleased] or [$new] section"
cargo update --workspace
git add Cargo.toml Cargo.lock CMakeLists.txt CHANGELOG.md
git commit -m "Release $tag"
git push origin main
echo "pushed; GitHub builds, tags and publishes $tag: https://github.com/onurdrsn/control-panel/actions"
