#!/bin/bash
# Glue: TK-1125, the switch-off line at the road (`kb/task/TK-1125/launch.md`), on srv only: builds `alpha-look` of the source tree
# $W/src and runs `assembly --brake-road` over H-623's stored lots of version 4 at 4, 6 and 8 ms (read only). Computes nothing.
# Waits for 8 GB of free RAM. Outputs in $W/out.   usage: road.sh
set -euo pipefail
export LC_ALL=C RUSTUP_HOME=/opt/rbuild/rustup CARGO_HOME=/opt/rbuild/cargo PATH=/opt/rbuild/cargo/bin:$PATH CARGO_INCREMENTAL=0
W=/tmp/tk1125-l2; ES=/tmp/tk1125-es; N=/data/tk1125/newdays
cd $W/src
cargo build --release -p alpha-looks --bin alpha-look --target-dir $W/tgt -j 4 > $W/build.log 2>&1 || { grep -A8 -m3 "^error" $W/build.log; exit 1; }
mkdir -p $W/bin $W/out
cp $W/tgt/release/alpha-look $W/bin/alpha-look
while [ "$(free -g | awk '/^Mem/{print $7}')" -lt 8 ]; do sleep 30; done
[ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 1000 ] || { echo "STOP: under 1000 MB on /tmp"; exit 1; }
s=$(date +%s)
nice -n 10 $W/bin/alpha-look assembly --brake-road --flights 4 \
  --range $N/2026-02-01_2026-07-31 2026-02-01 2026-07-31 $ES/fj/v 0 0 0 \
  --range $N/2026-10-01_2026-12-18-warm 2026-10-01 2026-12-18 $ES/oct/v 0 0 0 \
  --tape /data/p42-tk599/tick-store --threads 4 --out $W/out > $W/out/run.log 2>&1 || { tail -20 $W/out/run.log; exit 1; }
echo "wall $(( $(date +%s) - s )) s"
