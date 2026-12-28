#!/bin/bash
# Glue: TK-1125 H-632 (`kb/task/TK-1125/second-order.md`): builds the two binaries on srv from the sources in /tmp/tk1125-so/src, into
# tmpfs (the repository's build target is on the full system disk). Computes nothing.
# systemd-run --unit=tk1125-so-build --collect -p MemoryMax=16G bash /tmp/tk1125-so/src/tools/p42/tk1125/second-order/build.sh
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-so; B=/opt/rbuild; export RUSTUP_HOME=$B/rustup CARGO_HOME=$B/cargo PATH=$B/cargo/bin:$PATH
cd $W/src
CARGO_INCREMENTAL=0 cargo build --release --bin alpha-wickentry --bin alpha-look --target-dir $W/tgt -j 4 > $W/build.log 2>&1
mkdir -p $W/bin && cp $W/tgt/release/alpha-wickentry $W/tgt/release/alpha-look $W/bin/
