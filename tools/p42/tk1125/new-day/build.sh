#!/bin/bash
# Glue: TK-1125 new-day chain, the branch's readers and engine built on srv from the tree beside this file's run directory.
# usage (srv): systemd-run --unit=tk1125-dec29-build --collect -p MemoryMax=20G bash build.sh [build dir]
set -euo pipefail
export RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo CARGO_INCREMENTAL=0 HOME=/root
export PATH=/opt/rbuild/cargo/bin:$PATH
B=${1:-/dev/shm/tk1125-dec29}
BINS="alpha-look alpha-wickentry sitecount-cli dec28 alpha-rows"
mkdir -p $B/bin; cd $B/src
rc=0
nice -n 5 cargo build --release $(printf -- '--bin %s ' $BINS) --target-dir $B/tgt -j ${JOBS:-8} > $B/build.log 2>&1 || rc=$?
# the count of the bot's left-out coins (TK-1129)
[ $rc != 0 ] || nice -n 5 cargo build --release -p alpha-bot-replay --target-dir $B/tgt -j ${JOBS:-8} >> $B/build.log 2>&1 || rc=$?
if [ $rc = 0 ]; then for b in $BINS alpha-bot-replay; do cp --remove-destination $B/tgt/release/$b $B/bin/; done; fi
echo "BUILD-RC $rc" >> $B/build.log
