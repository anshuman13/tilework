#!/bin/sh
# Everything a change has to pass.
set -eu
cd "$(dirname "$0")"

if ! command -v cargo >/dev/null; then
    echo "cargo is not on the PATH; rustup usually puts it in \$HOME/.cargo/bin, or Homebrew in /opt/homebrew/opt/rustup/bin" >&2
    exit 127
fi

sh tests/names.sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo test --locked --doc
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
cargo check --locked --no-default-features
cargo package --locked --allow-dirty

if command -v bun >/dev/null; then
    bun tokens/generate.ts --check
else
    echo "skipped: bun is not here to compare src/colours.rs and src/sizes.rs with the files in tokens/"
fi
if command -v cargo-deny >/dev/null; then
    cargo deny check
else
    echo "skipped: cargo-deny is not here to check the dependencies"
fi
