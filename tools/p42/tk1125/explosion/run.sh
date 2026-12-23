#!/bin/sh
# Glue: TK-1125 H-533 (kb/task/TK-1125/explosion-draft.md): the one pass of `explosion events` under the srv engine lock, then the blind counts
# and the tables from its two files; computes nothing. Outputs on /dev/shm/tk1125-explosion (`/` is at its floor).
# systemd-run --unit=tk1125-explosion -p MemoryMax=40G -p CPUWeight=1000 --collect bash /data/tk1125/explosion/run.sh
set -eu
P=/dev/shm/tk1125-explosion; D=/data/tk1125/explosion; A=/data/tk1125/all-coins
BIN=${BIN:-$D/alpha-wickentry}
mkdir -p $P/run
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
$BIN explosion events --root /data/p42-tk599/tick-store --bars /data/bars/m42 \
  --blocks 2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 \
  --blows /data/tk1125/new-highs/run/events.tsv --out $P/run --threads 8
p42_lock_release
$BIN explosion blind --run $P/run --own /data/tk1125/lev2/out-both/f1/lots.tsv --out $P/blind.tsv
