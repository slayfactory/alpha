#!/bin/bash
# TK-1054 part 1 proof: window m02, campaign batches cells-b1..b4 of TK-1042 — N separate `breakout tick` calls vs ONE call with --jobs (same binary), byte compare.
# Usage: proof-part1.sh <binary> <run dir> "<batches e.g. 1 2 3 4>" ; one engine at a time (flock + no other `breakout tick`).
set -uo pipefail
. /data/tk957/code/windows.sh
BIN=$1; R=$2; BATCHES=$3
W=/data/tk947/w/m02; REAL=/data/tk947/w/ticks; LOG=$R/proof.log
mkdir -p "$R/out"
say() { echo "$(date -u +%FT%TZ) $*" | tee -a "$LOG"; }
exec 9>>/data/p42-engine.lock; flock -w 7000 9 || { say "lock busy"; exit 1; }
idle() { while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" -e "$R/" > /dev/null; do sleep 5; done; }
COMMON=(--cache $W/cache --trades $W/aggtrades --symbols "$(cat $W/symbols.txt)" --threads 7 --cap-gb 8 --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph $P42_GRAPH --keep-orders --ftab @hot)
run_old() { # tag tsdir
  local tag=$1 ts=$2; idle; local s=$(date +%s.%N); local rc=0 rss=0
  for b in $BATCHES; do
    P42_T0=${P42_WT0[m02]} P42_SIDES=short python3 /data/tk1054p1/rss.py $R/out/$tag.rss$b $BIN breakout tick "${COMMON[@]}" --tick-store $ts \
      --variants /data/tk1042/cells-b$b.txt --out $R/out/$tag/b$b > $R/out/$tag-b$b.log 2>&1 || rc=$?
    local r=$(tail -1 $R/out/$tag.rss$b); [ "$r" -gt "$rss" ] && rss=$r
  done
  local e=$(date +%s.%N); say "$tag (${BATCHES// /+} separate calls) rc=$rc wall=$(awk "BEGIN{print $e - $s}") s peakRSS=$((rss/1024)) MB"
}
run_new() { # tag tsdir
  local tag=$1 ts=$2; idle; : > $R/out/$tag.jobs
  for b in $BATCHES; do echo "/data/tk1042/cells-b$b.txt $R/out/$tag/b$b" >> $R/out/$tag.jobs; done
  local s=$(date +%s.%N)
  P42_T0=${P42_WT0[m02]} P42_SIDES=short python3 /data/tk1054p1/rss.py $R/out/$tag.rss $BIN breakout tick "${COMMON[@]}" --tick-store $ts --jobs $R/out/$tag.jobs > $R/out/$tag.log 2>&1
  local rc=$?; local e=$(date +%s.%N)
  say "$tag (one call, --jobs ${BATCHES// /+}) rc=$rc wall=$(awk "BEGIN{print $e - $s}") s peakRSS=$(( $(tail -1 $R/out/$tag.rss)/1024 )) MB"
}
rm -rf $R/ts-A $R/ts-B $R/out/*; cp -al $REAL $R/ts-A; cp -al $REAL $R/ts-B
run_old old1 $R/ts-A      # cold sidecars
run_new new1 $R/ts-B
run_old old2 $R/ts-A      # warm
run_new new2 $R/ts-B
for r in old1 old2; do for n in new1 new2; do
  d=$(diff -rq $R/out/$r $R/out/$n | wc -l); f=$(find $R/out/$n -type f | wc -l); say "diff $r vs $n: $d differing of $f files"
done; done
say "proof done"
