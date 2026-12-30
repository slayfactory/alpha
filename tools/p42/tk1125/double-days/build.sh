#!/bin/bash
# Glue: TK-1125 В-402, the dump program and the replay program on srv from fast-rows' warm build. Runs under a unit that binds
# copies of their src/ and tgt/ over the same paths, so the library is not compiled again and theirs is not touched:
#   systemd-run -p BindPaths=/dev/shm/tk1125-dd/src:/dev/shm/tk1125-rows/src -p BindPaths=/dev/shm/tk1125-dd/tgt:/dev/shm/tk1125-rows/tgt
set -euo pipefail
. /dev/shm/tk1125-rows/env.sh
cd /dev/shm/tk1125-rows/src
cargo build --release -p alpha-looks --bin alpha-look -j 6
cargo build --release -p alpha-rows -j 6
echo BUILT
