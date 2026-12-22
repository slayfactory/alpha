#!/usr/bin/env bash
# TK-1125 blow elsewhere, after the run (6 cells x 4 grids): step 0 (MAIN 1 in the model, no book); the walk of the main cell and of
# a-be4-w1000 (an hour the store lacks is fetched, answered from memory and thrown away); `book elsewhere` (the two main questions read
# group O = N and H with one deposit). Step 0 not above 0: only the stopped lots are walked (MAIN 2 and the later sales).
# systemd-run --unit=tk1125-elsewhere-read --collect -p MemoryMax=16G bash /data/tk1125/elsewhere-read/read-elsewhere.sh [RUN_DIR [OUT_DIR]]
set -eu
RUN=${1:-/data/tk1125/blow-elsewhere/run}; P=${2:-/data/tk1125/elsewhere-read/new}
B=${B:-/data/tk1125/elsewhere-read/alpha-wickentry}
NAMES=${NAMES:-/data/tk1125/blow-map/cells-read.tsv}
# the run's context with the price steps (<block>/ticks.tsv); empty for a run without them
CTX=${CTX-/data/tk1125/blow-elsewhere/ctx}
# --stored-only for a run whose hours are all in the store (the map run)
MODE=${MODE:---discard}
# go | stop: overrides step 0 (the map run has no group O)
GO=${GO:-}
# the runs' signal exit and order delay
SIGNAL='mx=1;mr=P;mi=0;mo=125;mw=250;ml=100;mt=2;mf=12;ms=104;mg=42'
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
for p in 0 250 500 750; do [ -s $RUN/p$p/run.json ] || { echo "grid $p is not there"; exit 1; }; done
free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 20 ] || { echo "only $free GB free"; exit 1; }
mkdir -p $P; cd $P
awk -F'\t' 'NR==1||$2~/^(q-be4-w1000|a-be4-w1000|q-be3-w1000-bb2|q-be4-w250|q-be4-w2000|q-be5-w1000-bb2)$/' $NAMES > names.tsv
[ "$(wc -l < names.tsv)" -eq 7 ] || { echo "names: not the six cells in $NAMES"; exit 1; }
cells=$(awk -F'\t' '$2=="q-be4-w1000"||$2=="a-be4-w1000"{print $1}' names.tsv | paste -sd,)
runs="$RUN/p0 $RUN/p250 $RUN/p500 $RUN/p750"
fills=$(for d in $runs; do echo $d/fills.tsv; done)
elsewhere() {
  $B book elsewhere --run $runs --names names.tsv --old-ctx /data/tk1125/retune-v3/ctx/one --blocks $BLOCKS --list /data/tk1125/blow-elsewhere --ticks /data/p42-tk599/tick-store ${CTX:+--ctx-ticks $CTX} --out out "$@" > elsewhere.log 2>&1 || { tail -20 elsewhere.log; exit 1; }
  cat elsewhere.log
}
s=$(date +%s%N)
elsewhere --model-only
echo "step0 wall=$(( ($(date +%s%N)-s)/1000000 )) ms"
[ -n "$GO" ] || GO=$(grep -oE '(go|stop)$' elsewhere.log)
only=; part=
if [ "$GO" != go ]; then only='--only-how 4'; part=--stops-only; echo "MAIN 1 is not above 0 in the model: the stopped lots alone"; fi
if [ "$MODE" = --discard ]; then set -a; . /root/.chft.env; set +a; fi
s=$(date +%s%N)
$B book walk --fills $fills --cells $cells --store /data/tk1125/book-store $MODE $only --spread --entry-cols --later-ms 150 --stop-at 100,150,250,350,500,1000,2000 --ticks /data/p42-tk599/tick-store --signal "$SIGNAL" --threads 6 --streams 16 --out walk.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
echo "walk wall=$(( ($(date +%s%N)-s)/1000000 )) ms"
grep -E "^stop-at" walk.summary
s=$(date +%s%N)
elsewhere --walk walk.tsv $part
echo "elsewhere wall=$(( ($(date +%s%N)-s)/1000000 )) ms"
md5sum $B walk.tsv out/*.tsv; du -sh $P; df -h / | tail -1
