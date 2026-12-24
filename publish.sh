#!/bin/sh
# Checks the site and puts it on GitHub Pages, which serves the branch gh-pages.
set -eu
cd "$(dirname "$0")"
root=$PWD

if [ -n "$(git status --porcelain)" ]; then
    echo "commit your changes first, so that the site matches a commit" >&2
    exit 1
fi
./check.sh site
# Pages serves the site from a folder with the name of the repository.
BASE=/tilework bun site/build.ts
touch site/build/.nojekyll

parent=
if git ls-remote --exit-code origin refs/heads/gh-pages >/dev/null; then
    git fetch -q origin gh-pages
    parent=$(git rev-parse FETCH_HEAD)
fi
folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT
export GIT_INDEX_FILE="$folder/index"
(cd site/build && git --git-dir="$root/.git" --work-tree=. add -Af .)
tree=$(git write-tree)
if [ -n "$parent" ] && [ "$tree" = "$(git rev-parse "$parent^{tree}")" ]; then
    echo "the site has not changed"
    exit 0
fi
commit=$(git commit-tree "$tree" ${parent:+-p "$parent"} -m "Publish $(git rev-parse --short HEAD)")
git push -q origin "$commit:refs/heads/gh-pages"
echo "published; https://anshuman13.github.io/tilework/ follows in a minute or two"
