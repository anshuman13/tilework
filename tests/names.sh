#!/bin/sh
# Fails on the name of the app this library came from, on home folder paths and on addresses of machines.
# The patterns are written so that they do not find themselves.
set -eu
cd "$(dirname "$0")/.."
found=0

search() {
    what=$1 pattern=$2
    shift 2
    status=0
    git grep --untracked -nIiE "$pattern" -- . ':!Cargo.lock' "$@" || status=$?
    case $status in
    0) echo "found: $what" >&2 && found=1 ;;
    1) ;;
    *) exit "$status" ;;
    esac
}

search "the name of an app" '[a]gentview' \
    ':!README.md' ':!AGENTS.md' ':!LICENSE' ':!NOTICES' ':!CHANGELOG.md' ':!docs/moving.md' ':!.gitignore'
search "a home folder" '/[U]sers/|/[h]ome/|(^|[^[:alnum:]])[~]/'
search "the address of a machine" \
    '(^|[^0-9.])([0-9]{1,3}[.]){3}[0-9]{1,3}([^0-9.]|$)|[l]ocalhost|[a-z0-9-][.](ts[.]net|local)([^[:alnum:]_.(]|$)' \
    ':!assets/*.svg'
exit "$found"
