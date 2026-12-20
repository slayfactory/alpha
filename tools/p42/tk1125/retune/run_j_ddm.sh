#!/usr/bin/env bash
# TK-1125 retune run J, step 4 (the owner's drawdown questions «а как так просадка такая небольшая. это реально?», «почему реальная просадка не посчитана?) по нереализованной прибыли же можно смаржинколиться тоже»):
# the books of the turbo-critic list (D1 - D7) with `--marks`: every lot marked at each 1-s close and at the worst print of the second, each calendar month from 0 (Oct, Nov, Dec 1-18), per phase;
# the same books at the end-of-tape time `--timeout-s` 600 (the engine's default; run I also ran 3 600 and 21 600 for D6 — not repeated here). Kept windows (the stored rules), 4 phases, tune months only. Glue only: every number is `alpha-wickentry retune run`.
# usage (srv): flock /data/p42-engine.lock systemd-run --unit=tk1125-retune-j-ddm --collect --wait -p MemoryMax=40G -E BE=<alpha-wickentry> bash run_j_ddm.sh <cells-ddm.tsv> [timeouts, default "600" = the engine's end-of-tape time; the margin label reads positions, so no longer tapes are run here]
set -u
CELLS=${1:?cells-ddm.tsv}; TIMEOUTS=${2:-"600"}
BE=${BE:?BE: the alpha-wickentry binary}
I=${I:-/data/tk1125/retune-j}; CTX=${CTX:-/data/tk1125/retune-v3/ctx/one}; TH=${THREADS:-8}; O=$I/ddm
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
mkdir -p "$O"; : > "$O/wall.txt"; cp "$CELLS" "$O/cells-ddm.tsv"
t() { date +%s.%N; }
for T in $TIMEOUTS; do
  o=$O/t$T; mkdir -p "$o"; s=$(t)
  "$BE" retune run --stage "ddm-$T" --cells "$CELLS" --ctx-root "$CTX" --blocks "$BLOCKS" --phases 0,250,500,750 --threads "$TH" --d0 10000 --marks --timeout-s "$T" --out "$o" > "$o/stdout.json" 2> "$o/stderr.log"; rc=$?
  echo "WALL ddm timeout=$T rc=$rc $(awk -v a=$s -v b=$(t) 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$O/wall.txt"
  [ $rc -eq 0 ] || { echo "timeout $T failed, see $o/stderr.log"; tail -3 "$o/stderr.log"; }
done
