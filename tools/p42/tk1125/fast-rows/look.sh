#!/bin/bash
# Glue: TK-1125 fast rows, srv: the reader with the dump stage. Run with the unit's BindPaths so that the source and the target
# stand where the parent branch built them (H-639), and `alpha` stays compiled.
set -euo pipefail
. /dev/shm/tk1125-rows/env.sh
cd /tmp/tk1125-dset/src5
# without the binds these two are the parent's own: stop before anything is written there
[ -f looks/lots/Cargo.toml ] && [ -f /dev/shm/tk1125-dset/tgt/.tk1125-rows ] || { echo "STOP: not bound"; exit 1; }
s=$(date +%s)
cargo build --release --bin alpha-look --target-dir /dev/shm/tk1125-dset/tgt -j 6
echo "wall look $(( $(date +%s) - s )) s"
cp /dev/shm/tk1125-dset/tgt/release/alpha-look $W/bin/
