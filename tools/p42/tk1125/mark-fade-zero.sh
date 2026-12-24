#!/bin/sh
# Glue, SRV ONLY: TK-1125 / H-548 item 9, the critic's push recounted with every quiet second (`kb/task/TK-1125/mark-fade/anatomy-zero/`).
# $D/critic = a copy of the critic's folder (its `ext` and `ana`, unchanged: the reproduction), $D/zero = a copy of the recount.
# Everything it builds and writes beside the two texts stands in /dev/shm.
# systemd-run --unit=tk1125-fade-zero --collect -p MemoryMax=24G -p CPUQuota=600% sh /data/tk1125/mark-fade/mark-fade-zero.sh
set -eu
D=/data/tk1125/mark-fade; W=/dev/shm/tk1125-zero
[ -d /data/p42-tk599/tick-store ] || { echo "srv only"; exit 1; }
rm -rf $W; mkdir -p $W/run
export CARGO_TARGET_DIR=$W/target
(cd $D/critic && /root/.cargo/bin/cargo build --release --bin ext --bin ana > $W/build.log 2>&1) || { tail -20 $W/build.log; exit 1; }
(cd $D/zero && /root/.cargo/bin/cargo build --release >> $W/build.log 2>&1) || { tail -30 $W/build.log; exit 1; }
cd $W/run
s=$(date +%s)
$W/target/release/ext > ext.log 2>&1 || { tail -5 ext.log; exit 1; }
$W/target/release/ana > $D/zero/ana.txt 2>&1 || { tail -5 $D/zero/ana.txt; exit 1; }
$W/target/release/zero > $D/zero/zero.txt 2>&1 || { tail -5 $D/zero/zero.txt; exit 1; }
cat ext.log; echo "wall $(( $(date +%s) - s )) s"
rm -rf $W
