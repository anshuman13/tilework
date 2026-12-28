#!/bin/sh
# Makes a GitHub release of one library: ./release.sh gpui or ./release.sh compose.
# The version comes from Cargo.toml or gradle.properties, the text from CHANGELOG.md.
set -eu
cd "$(dirname "$0")"

lib=${1:-}
case $lib in
gpui) version=$(sed -n 's/^version = "\(.*\)"/\1/p' gpui/Cargo.toml | head -n 1) ;;
compose) version=$(sed -n 's/^version=//p' compose/gradle.properties) ;;
*)
    echo "usage: ./release.sh gpui|compose" >&2
    exit 2
    ;;
esac
tag=$lib-v$version

git fetch -q origin main
if [ -n "$(git status --porcelain)" ] || [ "$(git rev-parse HEAD)" != "$(git rev-parse FETCH_HEAD)" ]; then
    echo "merge to main with a pull request and check out that commit first" >&2
    exit 1
fi
notes=$(mktemp)
trap 'rm -f "$notes"' EXIT
awk -v head="## [$version]" 'index($0, "## [") == 1 { on = index($0, head) == 1; next } /^\[.*\]: / { on = 0 } on' "$lib/CHANGELOG.md" >"$notes"
if ! grep -q '[^[:space:]]' "$notes"; then
    echo "$lib/CHANGELOG.md has no text for $version" >&2
    exit 1
fi

"$lib/check.sh"
git tag "$tag"
git push -q origin "$tag"
gh release create "$tag" --verify-tag --title "$tag" --notes-file "$notes"

# The upload waits in the Central Portal for a last look.
if [ "$lib" = compose ] && [ -n "${CENTRAL_TOKEN:-}" ] && [ -n "${SIGNING_KEY:-}" ]; then
    cd compose
    rm -rf build/maven build/bundle.zip
    ./gradlew :tilework:publish
    (cd build/maven && zip -qr ../bundle.zip . -x '*maven-metadata*')
    curl --fail --silent --show-error --max-time 300 \
        -H "Authorization: Bearer $CENTRAL_TOKEN" \
        -F bundle=@build/bundle.zip \
        "https://central.sonatype.com/api/v1/publisher/upload?name=$tag&publishingType=USER_MANAGED"
fi
