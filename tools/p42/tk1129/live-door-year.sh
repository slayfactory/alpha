#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/live-door.md` item 4a, srv: the stored door lots (money-by-ms, 4,11,294) by the engine's exits
# (`xdoor anchor` of branch t3/tk1129-late-exits), without one market group at a time (`xlive cut`), dealt by `alpha-rows` with
# money-by-ms's rows. No engine pass. Computes nothing itself.
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-door; M=/root/tk1129-xq2/money/4,11,294; A=/root/tk1129-xq2/xdoor.near; E=$W/engine
ARMS="door-lim-v4 door-lim-c door-own-v4 door-own-c"
rm -rf $E $W/cut; mkdir -p $E
$A anchor $M $M $E $ARMS > $W/anchor.log
# the signals of the lots (sticks too): the market's second of each, by the tick store
$W/xlive year $W/moments-lots.tsv 3 /root/tk1129-xq/ent/symbols.txt /data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store,/dev/shm/tk1125-day31/store $E/p*/door-*/lots-*
for k in 220 360 575; do $W/xlive cut $W/moments-lots.tsv $k $E $W/cut/$k $ARMS > $W/cut-$k.tsv; done
printf 'k\tcut\tarm\tside\tfall_pct\trisk_reward\tusd\tlots\n' > $W/cut-rows.tsv
for k in 220 360 575; do
  for g in none no-usual no-busy no-storm; do
    # `none` and the calm cuts are read at the middle k only
    [ $k != 360 ] && [ $g != no-storm ] && continue
    for a in $ARMS; do
      d=$W/cut/$k/rows; mkdir -p $d
      row='v4 road=4'
      case $a in *-c) row='d4 life=40 caps=300 room=500 road=4' ;; esac
      printf 'V %s: %s\n' $a "$row" > $d/$g-$a.rows
      /dev/shm/tk1125-dec31/bin/alpha-rows --threads 2 --extra --one-deposit --rows $d/$g-$a.rows $W/cut/$k/$g/p*/$a/lots-*.tsv.zst > $d/$g-$a.tsv 2> $d/$g-$a.err
      awk -F'\t' -v k=$k -v g=$g -v a=$a 'BEGIN{OFS="\t"} $1=="row"{print k, g, a, $4, $7, $9, $10, $12}' $d/$g-$a.tsv >> $W/cut-rows.tsv
    done
  done
done
cat $W/anchor.log; cat $W/cut-360.tsv; cat $W/cut-rows.tsv
