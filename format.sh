#!/bin/sh
# Formats the site, the Rust and the Kotlin, and fixes what the linters can fix by themselves.
set -eu
cd "$(dirname "$0")"

bun install --frozen-lockfile
bunx biome check --write
(cd gpui && cargo fmt)
(cd compose && ./gradlew detekt -Pformat)
