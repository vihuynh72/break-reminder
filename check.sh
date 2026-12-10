#!/bin/sh
# Runs every check that CI runs. Use it before each commit.
set -e
cd "$(dirname "$0")"
command -v cargo >/dev/null || PATH="$HOME/.cargo/bin:$PATH"

(cd game && cargo fmt --all --check && cargo test --workspace --exclude pitstop-game && cargo check -p pitstop-game)
(cd app && swift test)
