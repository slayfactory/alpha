#!/bin/sh
# Runs on srv from a copy of the repository: `sh bot/live/srv.sh` - lint, test, release build of this crate.
set -eu
export PATH="/root/.cargo/bin:$PATH"
cargo clippy -p alpha-bot-live --all-targets -q -- -D warnings
cargo test -p alpha-bot-live -q
cargo build -p alpha-bot-live --release -q
