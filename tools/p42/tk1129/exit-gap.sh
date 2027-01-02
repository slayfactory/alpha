#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/exit-gap.md`, srv (beside `money-by-ms.sh`): `xdoor gap` one month a piece (the engine's stored
# 4 ms lots against this reader's sale of the same send, with the engine's `walk.tsv`), the sums, then the years anchored on our own
# 9A sale (`ctl-walk`; `parts`: the colour sale in parts, its `lim` arm the base; `year`: `maker`). Computes nothing itself.
# usage: X=<xdoor> exit-gap.sh gap|year|parts|stops
set -euo pipefail
export LC_ALL=C X=${X:?the xdoor binary} THREADS=${THREADS:-5} MONEY=${MONEY:-/root/tk1129-mk/money}
W=/root/tk1129-xq2; O=/root/tk1129-mk/gap; M=$(dirname "$0")/money-by-ms.sh
T=/dev/shm/tk1125-day31/rows/tables
STORE=/data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store,/dev/shm/tk1125-day31/store
R=/data/tk1125/ramout
WALKS=$R/tk1125-dset/fj/v/walk.tsv,/tmp/tk1125-dd/as/v/walk.tsv,$R/tk1125-dset/oct/v/walk.tsv,/tmp/tk1125-dd/dec/v/walk.tsv

gap() {
  mkdir -p $O
  while read -r m first last; do
    [ -f $O/p$m/done ] && continue
    rm -rf $O/p$m; mkdir -p $O/p$m
    $X gap $O/p$m $first $last $THREADS /root/tk1129-xq/ent/symbols.txt $STORE /dev/shm/tk1125-day31/site-new/4/root/lots.tsv \
      $WALKS $T/lots-*-4ms.tsv.zst
    touch $O/p$m/done
    echo "piece $m"
  done <<'EOF'
02 20485 20512
03 20513 20543
04 20544 20573
05 20574 20604
06 20605 20634
07 20635 20665
08 20666 20696
09 20697 20726
10 20727 20757
11 20758 20787
12a 20788 20805
12b 20806 20818
EOF
  $X gap-sum $O/p*/gap-*.tsv > $O/sum.tsv
}

# H-661 again by the engine's exits, anchored on our own 9A sale (the base year is `parts`'s `lim` arm)
year() {
  local k=4,11,294:maker arms=()
  $M run $k
  for a in lim t100 ceil up1; do arms+=(maker-$a-v4 maker-$a-c); done
  $M engine $k $k "${arms[@]}"
}

# H-662 and the dead line (`kb/task/TK-1129/stop-further.md`): the stop on the exchange at its level, beyond it or absent, on the
# door's crowd wait and on 6 ms (the first day's dummies); the dead-line cells on the door only
stops() {
  local d=4,11,294:stop,stophalf,stop6,stophalf6 arms=() s a
  $M run $d
  for a in own lim far25 far50 far100; do
    for s in stop stop6; do arms+=($s-$a-v4 $s-$a-c); done
    arms+=(stophalf-$a-c stophalf6-$a-c)
  done
  for a in owns1 owns10 lims1 lims10 far50s1 far50s10; do arms+=(stop-$a-v4 stop-$a-c); done
  $M engine $d $d "${arms[@]}"
}

# the colour sale in parts (PS-1582): all three sets, by the engine's exits
parts() {
  local d=4,11,294:parts,partshalf
  $M run $d
  local arms=()
  for a in lim p2g100 p2g50 p2g250 p3g50 p3g100 p3g250 pv; do arms+=(parts-$a-v4 parts-$a-c partshalf-$a-c); done
  $M engine $d $d "${arms[@]}"
}

"$@"
