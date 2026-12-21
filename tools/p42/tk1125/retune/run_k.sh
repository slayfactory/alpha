#!/usr/bin/env bash
# TK-1125 retune run K: the limit ladder around run J's best book (`edge:0` of run J = run I's `edge:36`): rung scale E6 `ls` {0.15, 0.2, 0.225, 0.25, 0.275, 0.3, 0.35}, inner start E8 `lk` {0, 1, 2, 3}, rung count E7 `ln` {6, 8, 10, 12} (clipped to 12 - lk by the engine),
# spacing `lr` {the stored list, geometric 1.25 / 1.4 / 1.6 / 2}, same-side cap E14 {none, 6} (the full product is above 2 000 cells), impulse-extreme stop `ihs` {off, 0.1 %, 0.2 %}; plus the one-axis cross at the centre (cap 10 and the other levels) and the centre with each stop.
# Tune months only. Glue only: every number is `alpha-wickentry retune gen / run` and `alpha-wick retune-report`.
# On srv, the engine run is `R=$K bash run_stage.sh edge cells-k.tsv 0,250,500,750` under `flock /data/p42-engine.lock` (README «Run K»):
#   bash run_k.sh gen      -> $K/cells-k.tsv
#   bash run_k.sh run      the engine pass under the engine lock (wall and CPU seconds to $K/time-engine.txt)
#   bash run_k.sh perf     one `perf record -g` sample (60 s) of the running engine, the top 15 by self time to $K/perf-top.tsv
#   systemd-run --unit=tk1125-retune-k-reduce --collect --wait -p MemoryMax=20G bash run_k.sh reduce
#   bash run_k.sh tables   the Rust tables (`alpha-wickentry retune ladder-tables`), then `md_k.py` formats them (no arithmetic)
#   bash run_k.sh dump     the dump pass (`--marks --dump-fills`) over the cells of `dump-ids.txt`, then the tables again with `fills.tsv`
set -eu
R=${R:-/data/tk1125/retune}; K=${K:-/data/tk1125/retune-k}; PJ=${PJ:-/data/tk1125/retune-j}; E=${E:-/data/tk1125/retune-e}
BE=${BE:-$K/bin/alpha-wickentry}; BW=${BW:-$K/bin/alpha-wick}
CEN=${CEN:-$PJ/cells-j.tsv:0}   # run J's best book, `edge:0`
GRID=${GRID:-'E6=0.15,0.2,0.225,0.25,0.275,0.3,0.35;E8=0,1,2,3;E7=6,8,10,12;E14=0,6'}
CROSS=${CROSS:-'E6=0.15,0.2,0.225,0.275,0.3,0.35;E8=0,1,3;E7=6,8;E14=4'}
GROUP=${GROUP:-edge:k:0}
EDGE=${EDGE:-$K/edge}   # the edge-stage dir the reducer reads
OUT=${OUT:-$K}
HERE=$(cd "$(dirname "$0")" && pwd)
TB=${TB:-$K/tables}; RJ=${RJ:-/data/tk1125/retune-j}
case "${1:?gen|run|perf|reduce|tables|dump}" in
gen)
  mkdir -p "$K"; cd "$R"
  "$BE" retune gen --axes axes.tsv --kind joint --centre "$CEN" --levels "$GRID" --group "$GROUP" --first-id 0 --out "$K/cells-lad.tsv"
  "$BE" retune gen --axes axes.tsv --kind edge --centre "$CEN" --levels "$CROSS" --group "$GROUP" --first-id 0 --out "$K/cells-cross.tsv"
  python3 "$HERE/cells_k.py" "$K/cells-lad.tsv" "$K/cells-cross.tsv" "$K/cells-k.tsv" "$K/cells-k-counts.json"
  sha256sum "$K/cells-k.tsv" "$R/axes.tsv"; md5sum "$BE" "$BW" || true
  ;;
run)
  # one engine pass over every cell, 8 threads, the engine lock (another child may hold it: wait, never kill); `time` of bash = wall, user and sys seconds of the pass
  mkdir -p "$K"
  flock /data/p42-engine.lock systemd-run --unit=tk1125-retune-k --collect --wait -p MemoryMax=40G \
    bash -c "TIMEFORMAT='%R %U %S'; { time env R=$K bash /data/tk1125/retune/run_stage.sh edge $K/cells-k.tsv 0,250,500,750 ; } 2> $K/time-engine.txt"
  cat "$K/time-engine.txt"
  ;;
perf)
  # the sample waits until the engine process burns at least 600 % CPU (the cells, not the tape decode), then 60 s at 99 Hz with call graphs
  mkdir -p "$K"
  pid=""
  for _ in $(seq 1 1800); do
    pid=$(pgrep -f 'alpha-wickentry retune run' | head -1 || true)
    if [ -n "$pid" ]; then
      c=$(ps -o pcpu= -p "$pid" | awk '{printf "%d", $1}')
      [ "${c:-0}" -ge 600 ] && break
    fi
    sleep 5
  done
  [ -n "$pid" ] || { echo "no engine process"; exit 1; }
  perf record -F 99 -g -p "$pid" -o "$K/perf.data" -- sleep 60 > "$K/perf-record.log" 2>&1
  perf report -i "$K/perf.data" --no-children --sort symbol --stdio 2> /dev/null | grep -v '^#' | grep -v '^$' | grep -E '^ +[0-9]' | head -15 \
    | awk 'BEGIN{OFS="\t"; print "self %", "symbol"} {p=$1; $1=""; $2=""; sub(/^ +/, ""); print p, $0}' > "$K/perf-top.tsv"
  cat "$K/perf-top.tsv"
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
    echo "WALL run-k reducer $n bar=$bar $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s $(cat "$O/$n/stdout.txt")" | tee -a "$O/wall.txt"
  done
  ;;
tables)
  # every number of the report is computed by the Rust subcommand; md_k.py only formats. FILLS = the dump pass's fills.tsv (second call), SPEED = the walls TSV
  mkdir -p "$TB"; s=$(date +%s.%N)
  "$BE" retune ladder-tables --edge "$EDGE" --scored "$OUT/registered/cells-scored.tsv" --ref-scored "$HERE/../../../../kb/task/TK-1125/retune/result/run-j/cells-j-scored.tsv" \
    --ref-edge "$PJ/edge" --eq 0=0,1=15,4=23 --dump-first 51 ${FILLS:+--fills "$FILLS"} ${SPEED:+--speed-in "$SPEED"} --out "$TB"
  echo "WALL run-k tables $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$OUT/wall.txt"
  ;;
dump)
  # the dump pass over the cells of dump-ids.txt (the centre, its cross and the top books): marks and fills, 4 phases, tune months, one engine pass under the lock
  mkdir -p "$K/dump"; s=$(date +%s.%N)
  "$BE" retune gen --axes "$R/axes.tsv" --kind subset --centre "$K/cells-k.tsv" --ids "$TB/dump-ids.txt" --group dump:k --out "$K/dump/cells-dump.tsv"
  flock /data/p42-engine.lock systemd-run --unit=tk1125-retune-k-dump --collect --wait -p MemoryMax=40G \
    bash -c "$BE retune run --stage dump-k --cells $K/dump/cells-dump.tsv --ctx-root ${CTX:-/data/tk1125/retune-v3/ctx/one} --blocks 2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 --phases 0,250,500,750 --threads 8 --d0 10000 --marks --dump-fills --out $K/dump > $K/dump/stdout.json 2> $K/dump/stderr.log"
  echo "WALL run-k dump $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" | tee -a "$OUT/wall.txt"
  ;;
esac
