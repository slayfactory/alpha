#!/bin/bash
# Glue: TK-1125 26 - 28.12, the branch's readers and engine built on srv from the tree under `W/src` into `W/bin`.
# usage (srv): systemd-run --unit=tk1125-d28-build --collect -p MemoryMax=20G bash build.sh <log name> <bin>...
set -euo pipefail
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo CARGO_INCREMENTAL=0 HOME=/root
export PATH=/opt/rbuild/cargo/bin:$PATH
W=/dev/shm/tk1125-dec28
LOG=$W/$1
shift
bins=()
for b in "$@"; do bins+=(--bin "$b"); done
cd $W/src
rc=0
nice -n 5 cargo build --release "${bins[@]}" --target-dir $W/tgt -j 8 >"$LOG" 2>&1 || rc=$?
if [ $rc = 0 ]; then for b in "$@"; do cp "$W/tgt/release/$b" $W/bin/; done; fi
echo "BUILD-RC $rc" >>"$LOG"
