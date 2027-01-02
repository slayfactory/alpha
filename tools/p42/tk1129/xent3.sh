#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/exchange-queue.md`, H-649 round 3, srv. `xent3` (looks/src/bin/xent.rs) reads the tape once;
# a cell of a grid is then `xent3 pick` (lot tables) dealt by `alpha-rows` on one deposit. Computes nothing itself.
# usage: xent3.sh pass | feb-jul | read <name> <flight> <feature> <levels>...
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq; cd $W
ROWS=/dev/shm/tk1125-dec31/bin/alpha-rows
T=/tmp/tk1125-rl/tables; DD=/tmp/tk1125-dset
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
RS="2026-02-01_2026-07-31 2026-08-01_2026-09-30 2026-10-01_2026-12-18 2026-12-19_2026-12-29"
span() { # <dir> <feb-jul|oct|other|year>: the tables of a span
  case $2 in
    feb-jul) ls $1/lots-2026-02-01_2026-07-31-*.tsv.zst ;;
    oct) ls $1/lots-2026-10-01_2026-12-18-*.tsv.zst ;;
    other) ls $1/lots-2026-08-01_2026-09-30-*.tsv.zst $1/lots-2026-12-19_2026-12-29-*.tsv.zst ;;
    year) ls $1/lots-*.tsv.zst ;;
  esac
}
row() { # <name> <dir> <span> <row>
  echo "$1: $4" > g/$1.$3.rows
  nice -n 10 $ROWS --threads 1 --extra --one-deposit $B --rows g/$1.$3.rows $(span $2 $3) > g/$1.$3.tsv 2> g/$1.$3.err \
    || { echo FAIL $1 $3; tail -5 g/$1.$3.err; exit 1; }
}
cell() { # <name> <flight> <feature> <levels> <span>
  [ -d c/$1 ] || nice -n 10 ./xent3 pick c/$1 ent3/falls.tsv ent3 $2 $3 $4 > g/$1.pick
  row $1 c/$1 $5 "v4 road=4"
}
s=$(date +%s)
case $1 in
  pass)
    files=; for r in $RS; do files="$files $T/lots-$r-4ms.tsv.zst $T/lots-$r-8ms.tsv.zst"; done
    rm -rf ent3 c g; mkdir -p ent3 c g
    nice -n 10 ./xent3 ent3 3 ent/symbols.txt /data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store $files > ent3-count.tsv
    ;;
  feb-jul)
    mkdir -p c g
    : > cells.list
    for f in 4 11; do
      for ft in ms prints usd sweep gap; do
        echo "$ft-5xx-$f $f $ft 5,0,0"; echo "$ft-x5x-$f $f $ft 0,5,0"; echo "$ft-xx5-$f $f $ft 0,0,5"
      done
      for ft in still side; do echo "$ft-5x-$f $f $ft 5,0"; echo "$ft-x5-$f $f $ft 0,5"; done
      for l in 6 7 8 10; do
        echo "ms-${l}xx-$f $f ms $l,0,0"; echo "ms-x${l}x-$f $f ms 0,$l,0"; echo "ms-xx${l}-$f $f ms 0,0,$l"
      done
      for l in 5 6 7 8 10; do echo "all-$l-$f $f ms $l,$l,$l"; done
    done >> cells.list
    export -f cell row span
    export ROWS B
    xargs -P 3 -n 4 bash -c 'set -euo pipefail; cell $0 $1 $2 $3 feb-jul' < cells.list
    row V48 ent3/V4-8 feb-jul "v4 road=4"
    row V88 ent3/V8-8 feb-jul "v4 road=8"
    row V118lo ent3/V8-8 feb-jul "v4 road=8 first=3"
    ;;
  read)
    name=$2; flight=$3; feature=$4; levels=$5; shift 5
    for sp in "$@"; do
      cell $name $flight $feature $levels $sp
      for v in V48:V4-8:"v4 road=4" V88:V8-8:"v4 road=8" V118lo:V8-8:"v4 road=8 first=3"; do
        IFS=: read -r n d r <<< "$v"
        [ -f g/$n.$sp.tsv ] || row $n ent3/$d $sp "$r"
      done
    done
    ;;
esac
echo "wall $1 $(( $(date +%s) - s )) s"
