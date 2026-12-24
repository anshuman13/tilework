#!/bin/sh
# Everything a change has to pass. With the name of a part it checks only that: site, gpui or compose.
set -eu
cd "$(dirname "$0")"

site() {
    bun install --frozen-lockfile
    bun run lint
    bun test ./site/site.test.ts
    bun site/build.ts
}

case ${1:-all} in
site) site ;;
gpui | compose) "$1/check.sh" ;;
all)
    site
    gpui/check.sh
    compose/check.sh
    ;;
*)
    echo "usage: ./check.sh [site|gpui|compose]" >&2
    exit 2
    ;;
esac
