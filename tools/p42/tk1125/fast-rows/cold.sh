#!/bin/bash
# Glue: TK-1125 fast rows, srv: `alpha-rows` built from cold into a fresh target, its wall.
set -euo pipefail
. /dev/shm/tk1125-rows/env.sh
cd $W/src
rm -rf $W/cold
s=$(date +%s)
cargo build --release -p alpha-rows --target-dir $W/cold -j 8
echo "wall cold $(( $(date +%s) - s )) s"
mkdir -p $W/bin && cp $W/cold/release/alpha-rows $W/bin/
