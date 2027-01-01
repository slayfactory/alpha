#!/bin/sh
# TK-1129, В-407, item 1 of the second pass, on srv: the prints before the real sends of 28.12 and 14.04.
set -e
export PATH=/root/.cargo/bin:$PATH
cd /root/tk1129-full/work
cargo build --release -j3 -p alpha-bot-replay --example before 2>&1 | tail -20
O=/root/tk1129-verify-road/out-r-doors
for a in "/dev/shm/tk1125-day30/store 2026-12-28" "/data/p42-tk599/tick-store 2026-04-14"; do
  set -- $a
  nice target/release/examples/before "$1" "$2" "$O/$2-flat-live.tsv"
done
echo END
