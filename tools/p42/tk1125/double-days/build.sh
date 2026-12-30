#!/bin/bash
# Glue: TK-1125 В-402, the dump program and the replay program on srv from fast-rows' warm build (their `look.sh`). Runs under a
# unit that binds copies of their source and target over the paths the library was built at, so it is not compiled again:
#   systemd-run -p BindPaths=/dev/shm/tk1125-dd/src:/tmp/tk1125-dset/src5 -p BindPaths=/dev/shm/tk1125-dd/tgt:/dev/shm/tk1125-dset/tgt
set -euo pipefail
. /dev/shm/tk1125-rows/env.sh
cd /tmp/tk1125-dset/src5
T=/dev/shm/tk1125-dset/tgt
[ -f looks/lots/src/roads.rs ] && [ -f $T/.tk1125-rows ] || { echo "STOP: not bound"; exit 1; }
# `build.sh rows` = the replay program alone
[ "${1:-}" = rows ] || cargo build --release -p alpha-looks --bin alpha-look --target-dir $T -j 6
cargo build --release -p alpha-rows --target-dir $T -j 6
echo BUILT
