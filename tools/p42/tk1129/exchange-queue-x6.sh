#!/bin/bash
# Glue: TK-1129, srv: x6 (8 ms entry sold at 6 ms) from the stored 6 ms quotes; waits for the block's dump unit. Lot tables with an entry's lots (stored `v/` of a 4 or 8 ms engine run)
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
while systemctl is-active -q tk1129-xqd-$R; do sleep 20; done
case $R in
  as|dec) QS=$D/f68/q/quotes-$R.tsv ;;
  fj|oct) QS=$S/q/quotes-v4-$R.tsv ;;
esac
$LOOK assembly --range $N $FROM $TO $B 0 0 0 --second-range $N $FROM $TO $B 0 0 0 --sticks double-dump --stick-cells 6:8508:8708 \
  --quotes $QS --tape $EX --threads 2 --out $W/x6 > $W/q/dump-$R-6.log 2>&1 || { tail -20 $W/q/dump-$R-6.log; exit 1; }
echo DONE x6 $R
