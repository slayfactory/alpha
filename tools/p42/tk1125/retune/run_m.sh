#!/usr/bin/env bash
# TK-1125 retune run M (PS-1437 + amendment PS-1438): the limit ladder past the edges of run L (run L's best, cell 373 `ls` 0.6, `lk` 1, `ln` 11, `lr` 1.2, cap none, had `ln` at its clip 12 - `lk`, `lk` at its low edge and cap at its low edge).
# Grid: first rung d1 = `ls` {0.45, 0.525, 0.6, 0.7, 0.8} at `lk` 1 (`LAD_WIDE[1]` = 1, so `ls` IS d1), rung count `ln` {9, 11, 13, 15} (`gen --ln-wide`: not clipped to 12 - `lk`; 13 and 15 are past the old limit),
# geometric spacing `lr` {1.1, 1.15, 1.2, 1.25} (crossed by cells_m.py), same-side cap E14 {0, 8, 12} lots (one lot = 500 $, so the cap is a notional cap per coin and side: 4 000 / 6 000 $); the stop `ihs` stays off;
# every other axis = run J's `edge:0`; plus the centre row and the reference rows (run L 183, 245, 371, 373, run K 2874). Tune months only.
# Glue only: every number is `alpha-wickentry retune gen / run / ladder-tables` and `alpha-wick retune-report`. The tables M1 - M6 are `ladder-tables --run m` (src/wickentry/retune/ladder_m.rs); `md_m.py` only formats them.
# On srv, the engine run is `R=$K bash run_stage.sh edge cells-m.tsv 0,250,500,750` under `flock /data/p42-engine.lock` (README «Run M»):
#   bash run_m.sh gen      -> $K/cells-m.tsv, $K/cells-m-counts.json, $K/eq-old.txt (rows whose base string was already run in run K / run L = the equality controls)
#   bash run_m.sh run      the engine pass under the engine lock (wall and CPU seconds to $K/time-engine.txt)
#   systemd-run --unit=tk1125-retune-m-reduce --collect --wait -p MemoryMax=20G bash run_m.sh reduce
#   bash run_m.sh tables   the Rust tables (`ladder-tables --run m`, the binary BT built from the tables commit), then `md_m.py` formats them
#   bash run_m.sh dump     the dump pass (`--marks --dump-fills`) over `dump-ids.txt` (every `ln` 13 / 15 cell, the top books, 373, 245), then the tables again with FILLS=<dump>/fills.tsv
set -eu
R=${R:-/data/tk1125/retune}; K=${K:-/data/tk1125/retune-m}; PL=${PL:-/data/tk1125/retune-l}; PK=${PK:-/data/tk1125/retune-k}; PJ=${PJ:-/data/tk1125/retune-j}; E=${E:-/data/tk1125/retune-e}
BE=${BE:-$K/bin/alpha-wickentry}; BW=${BW:-$K/bin/alpha-wick}
CEN=${CEN:-$PJ/cells-j.tsv:0}   # run J's best book, `edge:0`
GRID=${GRID:-'E6=0.45,0.525,0.6,0.7,0.8;E8=1;E7=9,11,13,15;E14=0,8,12'}
GROUP=${GROUP:-edge:m:0}
EDGE=${EDGE:-$K/edge}   # the edge-stage dir the reducer reads
OUT=${OUT:-$K}
HERE=$(cd "$(dirname "$0")" && pwd)
TB=${TB:-$K/tables}
BT=${BT:-$K/bin/alpha-wickentry-tables}   # the binary of the tables commit (the engine pass uses BE, the Equiv-probed binary)
case "${1:?gen|run|reduce|tables|dump}" in
gen)
  mkdir -p "$K"; cd "$R"
  "$BE" retune gen --axes axes.tsv --kind joint --ln-wide --centre "$CEN" --levels "$GRID" --group "$GROUP" --first-id 0 --out "$K/cells-lad.tsv"
  python3 "$HERE/cells_m.py" "$K/cells-lad.tsv" "$PK/cells-k.tsv" "$PL/cells-l.tsv" "$K/cells-m.tsv" "$K/cells-m-counts.json" "$K/eq-old.txt"
  sha256sum "$K/cells-m.tsv" "$R/axes.tsv"; md5sum "$BE" "$BW" || true
  ;;
run)
  # one engine pass over every cell, 8 threads, the engine lock (another child may hold it: wait, never kill); `time` of bash = wall, user and sys seconds of the pass
  mkdir -p "$K"
  flock /data/p42-engine.lock systemd-run --unit=tk1125-retune-m --collect --wait -p MemoryMax=40G \
    bash -c "TIMEFORMAT='%R %U %S'; { time env R=$K BE=$BE bash $HERE/run_stage.sh edge $K/cells-m.tsv 0,250,500,750 ; } 2> $K/time-engine.txt"
  cat "$K/time-engine.txt"
  ;;
reduce)
  O=$OUT; mkdir -p "$O"; cd "$R"
  { cat "$E/coin3-all4.tsv"; tail -n +2 "$EDGE/coin3.tsv" | awk -F'\t' 'BEGIN{OFS="\t"} {$1="edge:"$1; print}'; } > "$O/coin3-all5.tsv"
  for spec in registered:100 label:0; do
    n=${spec%%:*}; bar=${spec##*:}
    mkdir -p "$O/$n"
    s=$(date +%s.%N)
    "$BW" retune-report \
      --cells ctrl/cells.tsv,s1/cells.tsv,s1b/cells.tsv,s2/cells.tsv,s2r3/cells.tsv,ring/cells.tsv,"$EDGE/cells.tsv" \
      --book ctrl/book.tsv,s1/book.tsv,s1b/book.tsv,s2/book.tsv,s2r3/book.tsv,ring/book.tsv,"$EDGE/book.tsv" \
      --live ctrl:0,ctrl:1 --coin3 "$O/coin3-all5.tsv" \
      --min-pos-per30 "$bar" --top-plateau 5 --finalist-stage edge --out "$O/$n" > "$O/$n/stdout.txt" 2> "$O/$n/stderr.txt"
    echo "WALL run-m reducer $n bar=$bar $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s $(cat "$O/$n/stdout.txt")" | tee -a "$O/wall.txt"
  done
  ;;
tables)
  # the references R = run L's 373 and 245 (its own `cells-l-scored.tsv`); the equality of the 16 old rows against run J (row 0), run K (0, 243 = 2874) and run L (eq-old.txt)
  mkdir -p "$TB"; s=$(date +%s.%N)
  "$BT" retune ladder-tables --edge "$EDGE" --scored "$OUT/registered/cells-scored.tsv" --ref-scored "${RLS:-$PL/tables/cells-l-scored.tsv}" --ref-best 373 --ref-best2 245 --run m \
    --ref-edge "$PJ/edge" --eq 0=0 --ref-edge2 "$PK/edge" --eq2 "$(sed -n 's/^K //p' "$K/eq-old.txt")" --ref-edge3 "$PL/edge" --eq3 "$(sed -n 's/^L //p' "$K/eq-old.txt")" \
    --dump-first 1 ${FILLS:+--fills "$FILLS"} ${SPEED:+--speed-in "$SPEED"} --out "$TB"
  echo "WALL run-m tables $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$OUT/wall.txt"
  ;;
dump)
  mkdir -p "$K/dump"; s=$(date +%s.%N)
  "$BE" retune gen --axes "$R/axes.tsv" --kind subset --centre "$K/cells-m.tsv" --ids "$TB/dump-ids.txt" --group dump:m --out "$K/dump/cells-dump.tsv"
  flock /data/p42-engine.lock systemd-run --unit=tk1125-retune-m-dump --collect --wait -p MemoryMax=40G \
    bash -c "$BE retune run --stage dump-m --cells $K/dump/cells-dump.tsv --ctx-root ${CTX:-/data/tk1125/retune-v3/ctx/one} --blocks 2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 --phases 0,250,500,750 --threads 8 --d0 10000 --marks --dump-fills --out $K/dump > $K/dump/stdout.json 2> $K/dump/stderr.log"
  echo "WALL run-m dump $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$OUT/wall.txt"
  ;;
esac
