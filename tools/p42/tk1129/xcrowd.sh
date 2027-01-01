#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/exchange-queue.md`, the crowd known at the send, srv. `xcrowd` (looks/src/bin/xcrowd.rs) counts
# and cuts lot tables; `alpha-rows` deals them. 3 threads, nice 10. Computes nothing itself. usage: xcrowd.sh count | rows <feature>
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq; cd $W
ROWS=/dev/shm/tk1125-dec31/bin/alpha-rows
T=/tmp/tk1125-rl/tables; N=/dev/shm/tk1125-day31/rows/tables; DD=/tmp/tk1125-dset
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
RS="2026-02-01_2026-07-31 2026-08-01_2026-09-30 2026-10-01_2026-12-18 2026-12-19_2026-12-29"
lots=; for r in $RS; do lots="$lots $T/lots-$r-4ms.tsv.zst $T/lots-$r-8ms.tsv.zst"; done
sends="$(ls $N/sends-2026-02*-4ms.tsv.zst $N/sends-2026-08*-4ms.tsv.zst $N/sends-2026-10*-4ms.tsv.zst) $T/sends-2026-12-19_2026-12-29-4ms.tsv.zst"
span() { # <dir> <feb-jul|oct|year>
  case $2 in
    feb-jul) ls $1/lots-2026-02-01_2026-07-31-*.tsv.zst ;;
    oct) ls $1/lots-2026-10-01_2026-12-18-*.tsv.zst ;;
    year) ls $1/lots-*.tsv.zst ;;
  esac
}
row() { # <dir> <span>
  local n=$(echo ${1#x/} | tr / _)
  echo "$n: v4 road=4" > gx/$n.$2.rows
  nice -n 10 $ROWS --threads 1 --extra --one-deposit $B --rows gx/$n.$2.rows $(span $1 $2) > gx/$n.$2.tsv 2> gx/$n.$2.err \
    || { echo FAIL $n $2; tail -5 gx/$n.$2.err; exit 1; }
}
s=$(date +%s)
case $1 in
  count)
    nice -n 10 ./xcrowd count moments.tsv 3 ent/symbols.txt /data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store ent3/falls.tsv $lots $sends
    ./xcrowd thirds moments.tsv > thirds.tsv
    ;;
  rows)
    ft=$2
    rm -rf x gx; mkdir -p x gx
    ./xcrowd split moments.tsv $ft x $lots > gx/split.txt
    # item 4: H-649's rule and version 4 in the same exit model, on the same crowded sticks; (11,8) low = 8 ms lots waiting > 3
    ./xcrowd sticks moments.tsv $ft ent3/falls.tsv x/s R4=c/rule8-4 R11=c/rule8-11 V48=ent3/V4-8 V88=ent3/V8-8 > gx/sticks.txt
    export -f row span
    export ROWS B
    dirs="$(ls -d x/p*/* x/mix* x/s/*)"
    for d in $dirs; do for sp in feb-jul oct year; do echo "$d $sp"; done; done | xargs -P 3 -n 2 bash -c 'set -euo pipefail; row $0 $1'
    # version 4 (11,8) low on the same sticks: the 8 ms model lots with first=3
    for k in a b; do for sp in feb-jul oct year; do
      n=s_V118-$k
      echo "$n: v4 road=4 first=3" > gx/$n.$sp.rows
      nice -n 10 $ROWS --threads 1 --extra --one-deposit $B --rows gx/$n.$sp.rows $(span x/s/V88-$k $sp) > gx/$n.$sp.tsv 2> gx/$n.$sp.err
    done; done
    ;;
esac
echo "wall $1 $(( $(date +%s) - s )) s"
