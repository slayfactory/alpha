#!/bin/bash
# TK-1125 gaps 5 / 6 follow-up: the MTM selection null of `stk-rgk0.25-offw` on `stk-rgk0.25`, on srv (alpha-wick selnull). Glue only (the computation is Rust, В-339).
#   systemd-run --unit=tk1125-mtmnull --collect -p MemoryMax=20G -p Nice=10 -E P42_MODE=shared bash wick_g56_mtmnull_srv.sh <binary alpha-wick> [threads <= 3] [seeds]
# P42_MODE=shared: a correctness run (the null counts); the wall is printed with the user cpu seconds and is not a clean timing when srv has neighbours.
# Writes /data/tk1125/wickwalk/g56/mtm-null/{runs.tsv, mtm-null.csv, mtm-null-draws.csv, wall.txt, selnull.out, check.json}; the lock helper sits next to this script (tools/p42/tk1054/engine-lock.sh + engine_lock.py).
B=${1:?binary alpha-wick}; TH=${2:-3}; SEEDS=${3:-200}
W=/data/tk1125/wickwalk; G=$W/g56; O=$G/mtm-null
PY=/data/tk592/venv/bin/python
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/engine-lock.sh"
p42_lock_acquire || { echo "engine lock not taken"; exit 1; }
mkdir -p "$O"
: > "$O/runs.tsv"
for tag in r3-ph0 r2-ph0 r3-ph250 r2-ph250 r3-ph500 r2-ph500 r3-ph750 r2-ph750; do
  base=${tag%%-*}; ph=${tag##*ph}; [ "$base" = r3 ] && bn=r0 || bn=W10s10
  printf '%s\t%s\t%s\n' "$bn-ph$ph" "$W/in/fills-$tag.tsv" "$W/cache/$tag.bin" >> "$O/runs.tsv"
done
echo "cores $(nproc) load $(cut -d' ' -f1-3 /proc/loadavg) threads $TH seeds $SEEDS binary $(md5sum "$B" | cut -c1-12)" | tee "$O/wall.txt"
TIMEFORMAT="STEP-WALL wall=%R s user=%U s sys=%S s"
time "$B" selnull --runs "$O/runs.tsv" --cells "$G/cells-g56.tsv" --out "$O" --base stk-rgk0.25 --test stk-rgk0.25-offw --seeds "$SEEDS" --seed 7 --threads "$TH" > "$O/selnull.out" 2>> "$O/wall.txt"
rc=$?
echo "rc=$rc" >> "$O/wall.txt"
[ $rc -eq 0 ] && "$PY" "$HERE/wick_g56_mtmnull_check.py" "$O/mtm-null.csv" "$G/tables/tables.csv" > "$O/check.json" 2>&1
echo "DONE $(date -u +%FT%TZ)" >> "$O/wall.txt"
