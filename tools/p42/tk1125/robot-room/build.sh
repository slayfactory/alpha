#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/robot-room.md`, srv: the rows program and the reader of this branch's sources in $W/src.
# Computes nothing. Run on srv only.
set -euo pipefail
W=/tmp/tk1125-room
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH
export CARGO_INCREMENTAL=0 HOME=/root CARGO_TARGET_DIR=$W/tgt
cd $W/src
nice -n 10 cargo build --release -p alpha-rows -p alpha-looks -j 6
ls -l $W/tgt/release/alpha-rows $W/tgt/release/alpha-look
echo BUILD-OK
