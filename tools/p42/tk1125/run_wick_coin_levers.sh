#!/bin/bash
# TK-1125 coin levers (PS-1420) on srv, glue only: the walker and the block null are Rust (В-339).
#   systemd-run --unit=tk1125-coin-<stage> --collect -p MemoryMax=20G -p Nice=10 -E P42_MODE=shared bash run_wick_coin_levers.sh <stage> <alpha-wick> <alpha-wickfit> [threads <= 3] [seeds]
# stages (each reads the previous one's files; one stage = one engine-lock hold):
#   prep   watch table (alpha-wickfit watch), its rank against the stored watch.npz, the cells / coin-cells / runs files
#   eq     S+off: the whole G56 cells file walked with an all-zero coin-cells line, rows.f64 and m.f64 cmp the STORED G56 walk, 8 parts
#   walk   the 16 cells (S, 3 controls, 12 lever cells; V1 not run) on the 8 parts with --coin-cells --watch, then the control checks and the floor pre-count
#   null   alpha-wick blocknull, ONE call over the 12 lever cells, --unrun 1, 1 000 draws, labels.csv
# Writes /data/tk1125/wickwalk/coin/{out,logs,null}; the lock helper and the glue sit next to this script.
ST=${1:?stage}; B=${2:?alpha-wick}; BF=${3:?alpha-wickfit}; TH=${4:-3}; SEEDS=${5:-1000}
W=/data/tk1125/wickwalk; G=$W/g56; C=$W/coin; WATCH=/data/tk1125/watch
PY=/data/tk592/venv/bin/python
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/engine-lock.sh"
p42_lock_acquire || { echo "engine lock not taken"; exit 1; }
mkdir -p "$C/out" "$C/logs" "$C/null"
PARTS="r3-ph0 r2-ph0 r3-ph250 r2-ph250 r3-ph500 r2-ph500 r3-ph750 r2-ph750"
LEVERS="L1,L2,L3,L4,D1,D2,D3,D4,B1,B2,Q1,Q2"
wall() { local s; s=$(date +%s.%N); "$@"; local rc=$?; local e; e=$(date +%s.%N); echo "WALL $ST $* rc=$rc $(awk -v a="$s" -v b="$e" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$C/logs/wall-$ST.txt"; return $rc; }
echo "cores $(nproc) load $(cut -d' ' -f1-3 /proc/loadavg) threads $TH stage $ST binary $(md5sum "$B" | cut -c1-12) $(date -u +%FT%TZ)" | tee "$C/logs/wall-$ST.txt"
case "$ST" in
prep)
  [ -s "$WATCH/q24.f64" ] || wall "$BF" watch --out "$WATCH" > "$C/logs/watch.out" 2>&1
  "$PY" "$HERE/coin_levers_glue.py" rank "$WATCH" /data/tk1125/levers/watch/watch.npz | tee "$C/logs/rank-check.json"
  "$PY" "$HERE/coin_levers_glue.py" cells "$G/cells-g56.tsv" "$C" | tee "$C/logs/cells.json"
  "$PY" "$HERE/coin_levers_glue.py" runs "$G" "$C/out" "$C/runs.tsv"
  ;;
eq)
  : > "$C/logs/equality-s-off.txt"
  for t in $PARTS; do
    wall "$B" walk --fills "$W/in/fills-$t.tsv" --cache "$W/cache/$t.bin" --cells "$G/cells-g56.tsv" --coin-cells "$C/coin-cells-off.tsv" --out "$C/out/eq-$t" --threads "$TH" > "$C/logs/eq-$t.out" 2>&1
    for f in rows.f64 m.f64 cells.txt; do
      if cmp -s "$C/out/eq-$t/$f" "$G/out/g56-$t/$f"; then echo "EQ $t $f identical"; else echo "EQ $t $f DIFFERENT"; fi
    done | tee -a "$C/logs/equality-s-off.txt"
  done
  echo "eq_max_diff: $(grep -c DIFFERENT "$C/logs/equality-s-off.txt") of $(wc -l < "$C/logs/equality-s-off.txt") files differ" | tee -a "$C/logs/equality-s-off.txt"
  ;;
walk)
  for t in $PARTS; do
    wall "$B" walk --fills "$W/in/fills-$t.tsv" --cache "$W/cache/$t.bin" --cells "$C/cells-coin.tsv" --coin-cells "$C/coin-cells.tsv" --watch "$WATCH" --out "$C/out/coin-$t" --threads "$TH" > "$C/logs/walk-$t.out" 2> "$C/logs/walk-$t.err"
  done
  D=""; for t in $PARTS; do D="$D $C/out/coin-$t"; done
  # shellcheck disable=SC2086
  "$PY" "$HERE/coin_levers_glue.py" ctl $D | tee "$C/logs/controls.jsonl"
  # shellcheck disable=SC2086
  "$PY" "$HERE/coin_levers_glue.py" count $D | tee "$C/logs/precount.jsonl"
  ;;
null)
  wall "$B" blocknull --runs "$C/runs.tsv" --cells "$C/cells-coin.tsv" --base stk-rgk0.25-offw --test "$LEVERS" --unrun 1 --out "$C/null" --seeds "$SEEDS" --seed 7 --threads "$TH" > "$C/logs/blocknull.out" 2> "$C/logs/blocknull.err"
  ;;
*) echo "stage: prep|eq|walk|null"; exit 2 ;;
esac
echo "DONE $ST $(date -u +%FT%TZ)" | tee -a "$C/logs/wall-$ST.txt"
