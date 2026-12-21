#!/usr/bin/env bash
# TK-1125 retune run L: the limit ladder past the edges of run K (run K's best, cell 2874, sat at the top of `ls` and the bottom of `lr`): rung scale E6 `ls` {0.3, 0.35, 0.4, 0.45, 0.5, 0.6, 0.7}, inner start E8 `lk` {1, 2, 3}, rung count E7 `ln` {8, 10, 12} (clipped to 12 - lk by the engine),
# geometric spacing `lr` {1.1, 1.15, 1.2, 1.25, 1.3}, same-side cap E14 {none, 6}; the stop `ihs` stays off; every other axis = run J's `edge:0` (= run K's centre); plus the centre row (the equality control against run J's `edge:0`).
# Tune months only. Glue only: every number is `alpha-wickentry retune gen / run / ladder-tables` and `alpha-wick retune-report`.
# On srv, the engine run is `R=$K bash run_stage.sh edge cells-l.tsv 0,250,500,750` under `flock /data/p42-engine.lock` (README «Run L»):
#   bash run_l.sh gen      -> $K/cells-l.tsv, $K/eq-k.txt (rows whose base string was already run in run K = the second equality control)
#   bash run_l.sh run      the engine pass under the engine lock (wall and CPU seconds to $K/time-engine.txt)
#   systemd-run --unit=tk1125-retune-l-reduce --collect --wait -p MemoryMax=20G bash run_l.sh reduce
#   bash run_l.sh tables   the Rust tables (`alpha-wickentry retune ladder-tables`), then `md_l.py` formats them (no arithmetic)
#   bash run_l.sh dump     the dump pass (`--marks --dump-fills`) over the cells of `dump-ids.txt`, then the tables again with `fills.tsv`
set -eu
R=${R:-/data/tk1125/retune}; K=${K:-/data/tk1125/retune-l}; PK=${PK:-/data/tk1125/retune-k}; PJ=${PJ:-/data/tk1125/retune-j}; E=${E:-/data/tk1125/retune-e}
BE=${BE:-$K/bin/alpha-wickentry}; BW=${BW:-$K/bin/alpha-wick}
CEN=${CEN:-$PJ/cells-j.tsv:0}   # run J's best book, `edge:0`
GRID=${GRID:-'E6=0.3,0.35,0.4,0.45,0.5,0.6,0.7;E8=1,2,3;E7=8,10,12;E14=0,6'}
GROUP=${GROUP:-edge:l:0}
EDGE=${EDGE:-$K/edge}   # the edge-stage dir the reducer reads
OUT=${OUT:-$K}
HERE=$(cd "$(dirname "$0")" && pwd)
TB=${TB:-$K/tables}
case "${1:?gen|run|reduce|tables|dump}" in
gen)
  mkdir -p "$K"; cd "$R"
  "$BE" retune gen --axes axes.tsv --kind joint --centre "$CEN" --levels "$GRID" --group "$GROUP" --first-id 0 --out "$K/cells-lad.tsv"
  python3 "$HERE/cells_l.py" "$K/cells-lad.tsv" "$PK/cells-k.tsv" "$K/cells-l.tsv" "$K/cells-l-counts.json" "$K/eq-k.txt"
  sha256sum "$K/cells-l.tsv" "$R/axes.tsv"; md5sum "$BE" "$BW" || true
  ;;
run)
  # one engine pass over every cell, 8 threads, the engine lock (another child may hold it: wait, never kill); `time` of bash = wall, user and sys seconds of the pass
  mkdir -p "$K"
  flock /data/p42-engine.lock systemd-run --unit=tk1125-retune-l --collect --wait -p MemoryMax=40G \
    bash -c "TIMEFORMAT='%R %U %S'; { time env R=$K BE=$BE bash $HERE/run_stage.sh edge $K/cells-l.tsv 0,250,500,750 ; } 2> $K/time-engine.txt"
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
    echo "WALL run-l reducer $n bar=$bar $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s $(cat "$O/$n/stdout.txt")" | tee -a "$O/wall.txt"
  done
  ;;
tables)
  # every number of the report is computed by the Rust subcommand; md_l.py only formats. FILLS = the dump pass's fills.tsv (second call), SPEED = the walls TSV
  mkdir -p "$TB"; s=$(date +%s.%N)
  "$BE" retune ladder-tables --edge "$EDGE" --scored "$OUT/registered/cells-scored.tsv" --ref-scored "${RKS:-$K/ref/cells-k-scored.tsv}" --ref-best 2874 --ref-best2 2901 --run l \
    --ref-edge "$PJ/edge" --eq 0=0 --ref-edge2 "$PK/edge" --eq2 "$(cat "$K/eq-k.txt")" --dump-first 1 --dump-top "${DUMP_TOP:-12}" ${FILLS:+--fills "$FILLS"} ${SPEED:+--speed-in "$SPEED"} --out "$TB"
  echo "WALL run-l tables $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$OUT/wall.txt"
  ;;
dump)
  # the dump pass over the cells of dump-ids.txt (the centre, its cross and the top books): marks and fills, 4 phases, tune months, one engine pass under the lock
  mkdir -p "$K/dump"; s=$(date +%s.%N)
  "$BE" retune gen --axes "$R/axes.tsv" --kind subset --centre "$K/cells-l.tsv" --ids "$TB/dump-ids.txt" --group dump:l --out "$K/dump/cells-dump.tsv"
  flock /data/p42-engine.lock systemd-run --unit=tk1125-retune-l-dump --collect --wait -p MemoryMax=40G \
    bash -c "$BE retune run --stage dump-l --cells $K/dump/cells-dump.tsv --ctx-root ${CTX:-/data/tk1125/retune-v3/ctx/one} --blocks 2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 --phases 0,250,500,750 --threads 8 --d0 10000 --marks --dump-fills --out $K/dump > $K/dump/stdout.json 2> $K/dump/stderr.log"
  echo "WALL run-l dump $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$OUT/wall.txt"
  ;;
esac
