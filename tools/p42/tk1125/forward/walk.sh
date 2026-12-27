#!/bin/bash
# Glue: TK-1125 H-619 (`kb/task/TK-1125/forward.md`): the assembly's walk once more over the same stored lots and books, with the
# sales the stop variants ask (the resting stop at 0 / 1 ms, the limit's waits of 20 / 100 / 500 ms). No engine run.
# usage: systemd-run --unit=tk1125-fwd-walk --collect -p MemoryMax=20G bash walk.sh
set -euo pipefail
export LC_ALL=C
P=/data/tk1125/forward; A=/dev/shm/tk1125-assembly; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
TICKS=/data/p42-tk599/tick-store
mkdir -p $P
for R in oct fj; do
  s=$(date +%s); S=$A/$R; cd $S
  $NEW book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store --stored-only \
    --stop-at 0,1,4,8,16,28,36,108,116,132,508,516 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
    --grid-mo 0:125,250:187,500:0,750:62 --threads 3 --out $P/walk-$R.tsv > $P/walk-$R.summary 2> $P/walk-$R.err || { tail -20 $P/walk-$R.err; exit 1; }
  echo "wall $R walk $(( $(date +%s) - s )) s rows $(wc -l < $P/walk-$R.tsv)"
done
echo DONE
