#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/exchange-queue.md`, srv. Lot tables with an entry's lots (stored `v/` of a 4 or 8 ms engine run)
# sold at another flight (the stored walk holds every sale): x8 = 4 ms entry / 8 ms exit (cells 8504, 8704), x16 = 8 / 16 and
# x0 = 8 / at the stop print (cells 8508, 8708). Books at the exits by `book walk --quotes`, the tables by the reader; no engine
# pass, computes nothing itself. The flight written inside a table stays the exit's. Run: exchange-queue-dump.sh <as|dec|fj|oct>
set -euo pipefail
export LC_ALL=C
R=$1; W=/root/tk1129-xq; D=/tmp/tk1125-dd; S=/tmp/tk1125-dset; TICKS=/data/p42-tk599/tick-store
LOOK=/dev/shm/tk1125-dec31/bin/alpha-look; SITE=/tmp/tk1125-site/bin/alpha-wickentry
SIGNAL="mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42"; GRIDMO=0:125,250:187,500:0,750:62
TAPE=; EX=$TICKS
case $R in
  as) N=/data/tk1125/augsep; FROM=2026-08-01; TO=2026-09-30; A=$D/as/v; B=$D/f68/as/v; Q=$SITE ;;
  dec) DAY=/dev/shm/tk1125-day29; N=$DAY/range; FROM=2026-12-19; TO=2026-12-29; A=$D/dec/v; B=$D/f68/dec/v
       Q=/dev/shm/tk1125-dec29/bin/alpha-wickentry; TAPE="--tape $DAY/store"; EX=$DAY/store ;;
  fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31; A=$S/fj/v; B=$S/fj/v; Q=$SITE ;;
  oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18; A=$S/oct/v; B=$S/oct/v; Q=$SITE ;;
  *) echo "range $R"; exit 2 ;;
esac
mkdir -p $W/q $W/x8 $W/x16 $W/x0
quotes() { # <v dir> <cells> <stops> <name>
  [ -f $W/q/done-$4 ] && return 0
  local s=$(date +%s)
  (cd $1 && $Q book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --cells $2 \
    --store store --stored-only $TAPE --stop-at $3 --ticks $EX --signal "$SIGNAL" --grid-mo $GRIDMO --threads 2 \
    --out $W/q/walk-$4.tsv --quotes $W/q/quotes-$4.tsv > $W/q/$4.summary 2> $W/q/$4.err) || { echo FAIL $4; tail -5 $W/q/$4.err; exit 1; }
  rm -f $W/q/walk-$4.tsv; touch $W/q/done-$4
  echo "wall quotes $4 $(( $(date +%s) - s )) s"
}
dump() { # <v dir> <out> <quotes name> <clock>
  local s=$(date +%s)
  $LOOK assembly --range $N $FROM $TO $1 0 0 0 --second-range $N $FROM $TO $1 0 0 0 --sticks double-dump --stick-cells $4 \
    --quotes $W/q/quotes-$3.tsv --tape $EX --threads 2 --out $2 > $W/q/dump-$3-${4%%:*}.log 2>&1 || { echo FAIL dump $3 $4; tail -20 $W/q/dump-$3-${4%%:*}.log; exit 1; }
  echo "wall dump $R $4 $(( $(date +%s) - s )) s"
}
quotes $A 8504 8,116 $R-a
dump $A $W/x8 $R-a 8:8504:8704
quotes $B 8508 0,16,132 $R-b
dump $B $W/x16 $R-b 16:8508:8708
dump $B $W/x0 $R-b 0:8508:8708
echo DONE $R
