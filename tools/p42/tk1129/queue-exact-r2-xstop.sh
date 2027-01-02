#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queue-exact.md` round 2, srv: a kept month's exchange-stop tables again, from its kept walk, blow
# orders and lot tables (`queue-exact-r2.sh`). Computes nothing. usage: queue-exact-r2-xstop.sh <tag>...
set -euo pipefail
export LC_ALL=C
T=/root/tk1129-xq2; W=$T/r2
for tag in "$@"; do
  K=$W/keep/$tag; O=/dev/shm/tk1129-xstop/$tag; ticks=/data/p42-tk599/tick-store
  [ ${tag%%-*} != dec ] || ticks=/dev/shm/tk1125-day31/store
  mkdir -p $O; rm -f $K/xstop.tsv
  zstd -dqf $K/walk.tsv.zst -o $O/walk.tsv
  for g in 0 250 500 750; do zstd -dqf $K/blow-orders-p$g.tsv.zst -o $O/blows$g.tsv; done
  # the stand's table by the clock it acts at: 0, 6, 8 ms after the print
  for how in market limit; do
    for x in "0 4 c0" "0 11 c0" "6 4 c6" "8 4 w20"; do
      set -- $x; d=$1; s=$2
      $T/xq xstop $how $ticks 11 $s 8511 $d $O/walk.tsv $K/t/c0/lots-*.zst $K/t/w20/lots-*.zst $K/t/$3/lots-*.zst $K/t/$how-d$d-s$s $O/blows*.tsv >> $K/xstop.tsv
    done
  done
  rm -rf $O
  echo "xstop $tag: $(grep -c . $K/xstop.tsv) lines"; grep '^touched' $K/xstop.tsv | sort | uniq -c
done
