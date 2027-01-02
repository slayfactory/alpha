#!/bin/bash
# Runs on srv only (systemd unit tk1129-chat-build): `alpha-rows` of this branch from a copy of the sources without git, and its
# tests of the `--runs` reading.
set -e
export PATH=/root/.cargo/bin:$PATH
mkdir -p /root/tk1129-chat
cd /root/tk1129-chat
tar xzf /root/bot-chat.tgz
find src looks bot -name '*.rs' -exec touch {} +
cargo build --release -j 6 -p alpha-rows
cargo test --release -j 6 -p alpha-rows runs
echo BUILD-DONE
