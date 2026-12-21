#!/bin/bash
# Publish the PHP package to its split repository, which Packagist reads.
#
# Splits bindings/php out of this repository, adds the native libinky
# libraries on top as one commit, and pushes that commit as the split
# repository's main branch and as the release tag.
#
# The libraries are not kept in this repository, so the commit that adds
# them exists only in the split repository. main is force-pushed: each
# release replaces the previous libraries commit.
#
# The commit is built with a temporary index. Nothing is checked out, and
# the working tree and index of this repository are not touched.
#
# Usage: bin/php-split.sh [--allow-missing] <tarball dir> <remote> <tag>
#
#   <tarball dir>  holds libinky-<rust target>.tar.gz for every system
#                  bin/php-package.sh lists
#   <remote>       URL of the split repository
#   <tag>          tag to create there, for example v2.0.0-beta.12
#
# --allow-missing is for local testing only: see bin/php-package.sh.

set -euo pipefail

PACKAGE_ARGS=()
if [ "${1:-}" = "--allow-missing" ]; then
    PACKAGE_ARGS+=(--allow-missing)
    shift
fi

if [ $# -ne 3 ]; then
    echo "Usage: bin/php-split.sh [--allow-missing] <tarball dir> <remote> <tag>" >&2
    exit 1
fi

TARBALLS=$(cd "$1" && pwd)
REMOTE=$2
TAG=$3
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

echo "==> Splitting bindings/php"
SPLIT_SHA=$(git subtree split --quiet --prefix=bindings/php HEAD)

echo "==> Adding the native libraries"
bin/php-package.sh ${PACKAGE_ARGS[@]+"${PACKAGE_ARGS[@]}"} "$TARBALLS" "$WORK/package"

export GIT_INDEX_FILE="$WORK/index"
git read-tree "$SPLIT_SHA"
while IFS= read -r file; do
    blob=$(git hash-object -w "$WORK/package/$file")
    git update-index --add --cacheinfo "100644,$blob,$file"
done < <(cd "$WORK/package" && find lib -type f | sort)
TREE=$(git write-tree)
unset GIT_INDEX_FILE

PACKAGE_SHA=$(
    GIT_AUTHOR_NAME="${GIT_AUTHOR_NAME:-github-actions[bot]}" \
    GIT_AUTHOR_EMAIL="${GIT_AUTHOR_EMAIL:-github-actions[bot]@users.noreply.github.com}" \
    GIT_COMMITTER_NAME="${GIT_COMMITTER_NAME:-github-actions[bot]}" \
    GIT_COMMITTER_EMAIL="${GIT_COMMITTER_EMAIL:-github-actions[bot]@users.noreply.github.com}" \
    git commit-tree "$TREE" -p "$SPLIT_SHA" -m "Add native libraries for ${TAG}"
)

echo "==> Pushing ${PACKAGE_SHA} to main and ${TAG}"
git push --force "$REMOTE" "${PACKAGE_SHA}:refs/heads/main"
git push "$REMOTE" "${PACKAGE_SHA}:refs/tags/${TAG}"

echo "==> PHP package ${TAG} published to the split repository"
