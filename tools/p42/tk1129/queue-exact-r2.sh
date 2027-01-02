#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queue-exact.md` round 2, srv: one month after another, one unit. Entry 11 ms; version 4 (3511), the
# send at the first print 2 % back (3811), the whole ms 1.5 % / 1 % back (3111 / 3211), the stop read from the extreme at the fill
# (3911, H-653: February only - it needs a pass cell and a walk, dropped after it); exits by walk at 8 ms; the exchange's stop (`xq xstop`) and the flying share (`xq flying`) on the month's tables.
# Month directories go after the tables are kept. Computes nothing. usage: queue-exact-r2.sh <range>:<YYYY-MM | -> ...
set -euo pipefail
export LC_ALL=C
T=/root/tk1129-xq2; W=$T/r2; mkdir -p $W/keep $W/log
A=/data/tk1125/all-coins; . $A/engine-lock.sh
export W ENGINE=$T/alpha-wickentry.xf CELLS=${CELLS_R2:-"3511 3811 3111 3211"} JUDGED="3511 3811 3111 3211"
CHAIN=$T/queue-exact.sh
# <arm name> <dump clock> <cell>
DUMPS_R2=$'8 8511:8511 w20\n8 8811:8811 f20\n8 8111:8111 w15\n8 8211:8211 w10\n6 8511:8511 c6\n0 8511:8511 c0'

month() { # <range> <month | ->
  local R=$1 m=$2 S tag K ticks=/data/p42-tk599/tick-store x how d s
  if [ $m = - ]; then tag=$R; S=$W/$R; unset M; else tag=$R-$m; S=$W/$tag; export M=$m; fi
  [ $R != dec ] || ticks=/dev/shm/tk1125-day31/store
  K=$W/keep/$tag
  [ ! -f $K/done ] || { echo "$tag kept already"; return 0; }
  # a month whose passes are done is not passed again
  if [ ! -f $S/passed ]; then PAR=${PAR:-2} THREADS=4 bash $CHAIN $R prep pass1 judge1 splice2; echo 2 > $S/last; touch $S/passed; fi
  POSTNOW=1 WALK_PAR=${WALK_PAR:-4} WALK_THREADS=2 THREADS=4 STOPS=0,2,3,4,6,8,16,100,103,104,106,108,112,116,132 QSTOPS=0,4,6,8 \
    DUMPS=$DUMPS_R2 bash $CHAIN $R news walk quotes dump
  rm -rf $K; mkdir -p $K/t
  for x in w20 f20 w15 w10 c6 c0; do mkdir -p $K/t/$x; cp $S/t/$x/lots-*.tsv.zst $K/t/$x/; done
  cp $S/counts*.tsv $K/
  # what `xq xstop` reads, kept: a month is not walked again to read its stop another way
  zstd -q -f $S/v/walk.tsv -o $K/walk.tsv.zst
  for x in $S/v/sn/p*; do zstd -q -f $x/blow-orders.tsv -o $K/blow-orders-${x##*/}.tsv.zst; done
  # the exchange's stop: stands from the send + s ms, acts d ms after its print (d = 8 is our own sale's clock)
  for how in market limit; do
    for x in "0 4 c0" "0 11 c0" "6 4 c6" "8 4 w20"; do
      set -- $x; d=$1; s=$2
      $T/xq xstop $how $ticks 11 $s 8511 $d $S/v/walk.tsv $K/t/c0/lots-*.zst $K/t/w20/lots-*.zst $K/t/$3/lots-*.zst $K/t/$how-d$d-s$s $S/v/sn/p*/blow-orders.tsv >> $K/xstop.tsv
    done
  done
  $T/xq flying $ticks $K/t/{w20,f20,w15,w10}/lots-*.zst > $K/flying.tsv
  touch $K/done
  rm -rf "${S:?}"
  echo "month $tag done $(date -u +%T), disk $(df -h --output=avail / | tail -1)"
}

for spec in "$@"; do
  [ $(df --output=avail / | tail -1) -gt 6000000 ] || { echo "disk under 6 GB, stop before $spec"; exit 1; }
  PRIORITY=research LOCK_WAIT=7200 P42_LOCKPY=$A/engine_lock.py p42_lock_acquire
  s0=$(date +%s); echo "== $spec lock $(date -u +%T)"
  month ${spec%%:*} ${spec##*:} 2>&1 | tee $W/log/${spec/:/-}.log
  echo "== $spec wall $(( $(date +%s) - s0 )) s"
  p42_lock_release; exec 9>&-
done
echo "ALL DONE $(date -u +%T)"
