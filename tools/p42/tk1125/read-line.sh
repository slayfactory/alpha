#!/usr/bin/env bash
# TK-1125 the working line (PS-1482), after `run-line.sh`: the book walk over the new fills (stored hours from the store, a missing one is
# fetched, answered from memory and thrown away), then `book line` (gates, table, MAIN 2, the timer, the months, the coin left out).
# systemd-run --unit=tk1125-line-read --collect -p MemoryMax=16G bash /data/tk1125/line/read-line.sh
set -eu
P=/data/tk1125/line; R=/data/tk1125/blow-map; B=$P/alpha-wickentry; cd $P
# `--discard` (a fetched hour is never written to the disk) is in the reader of the elsewhere run, not on this branch
W=${W:-/data/tk1125/elsewhere-read/alpha-wickentry}
for p in 0 250 500 750; do [ -s $P/run/p$p/run.json ] || { echo "grid $p is not there"; exit 1; }; done
free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 20 ] || { echo "only $free GB free"; exit 1; }
runs=""; stored=""; lyn=""; fills=""
for p in 0 250 500 750; do runs="$runs $P/run/p$p"; stored="$stored $R/run/p$p"; lyn="$lyn $P/run-lyn/p$p"; fills="$fills $P/run/p$p/fills.tsv"; done
if [ ! -s walk.tsv ]; then
  set -a; . /root/.chft.env; set +a
  s=$(date +%s)
  $W book walk --fills $fills --store /data/tk1125/book-store --discard --threads 6 --streams 8 --out walk.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; }
  echo "walk wall=$(( $(date +%s)-s ))s"
fi
s=$(date +%s)
$B book line --run $runs --stored $stored --lyn $lyn --names cells-read.tsv --walk walk.tsv --ticks /data/p42-tk599/tick-store --out out > line.log 2>&1 || { tail -30 line.log; exit 1; }
cat line.log; echo "line wall=$(( $(date +%s)-s ))s"
md5sum $W $B walk.tsv out/*.tsv; du -sh $P; df -h / | tail -1
