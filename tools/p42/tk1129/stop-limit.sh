#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/stop-limit.md`, H-658, srv. `xstop` (looks/src/bin/xstop.rs) reads the tape one month at a
# time and writes lot tables and counts, `alpha-rows` deals the tables on one deposit with the launch brake. No engine pass;
# computes nothing itself. usage: stop-limit.sh count|rows s1|s2|q|r2 [SPANS] [ARM GLOB], stop-limit.sh controls s1
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-stop; cd $W
X=/root/tk1129-xq
ROWS=/dev/shm/tk1125-dec31/bin/alpha-rows
T=/tmp/tk1125-rl/tables; N=/dev/shm/tk1125-day31/rows/tables; DD=/tmp/tk1125-dset
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
STORE=/data/p42-tk599/tick-store,/dev/shm/tk1125-day29/store
PIECES="02-01:02-28 03-01:03-31 04-01:04-30 05-01:05-31 06-01:06-30 07-01:07-31 08-01:08-31 09-01:09-30 10-01:10-31 11-01:11-30 12-01:12-18 12-19:12-29"
mode=$2
day() { echo $(( $(date -u -d "2026-$1" +%s) / 86400 )); }
files() { # <dir> <span>
  case $2 in
    feb-jul) ls $1/lots-2026-0[2-7]-*.tsv.zst ;;
    aug-sep) ls $1/lots-2026-0[89]-*.tsv.zst ;;
    oct-18dec) ls $1/lots-2026-1[01]-*.tsv.zst $1/lots-2026-12-01_*.tsv.zst ;;
    late-dec) ls $1/lots-2026-12-19_*.tsv.zst ;;
    year) ls $1/lots-*.tsv.zst ;;
  esac
}
row() { # <name> <dir> <row> <span>
  echo "$1: $3" > g/$1.$4.rows
  nice -n 10 $ROWS --threads 1 --extra --one-deposit $B --rows g/$1.$4.rows $(files $2 $4) > g/$1.$4.tsv 2> g/$1.$4.err \
    || { echo FAIL $1 $4; tail -5 g/$1.$4.err; exit 1; }
}
s=$(date +%s)
case $1 in
  count)
    seen=""
    if [ $mode = s1 ]; then
      seen="$(ls $T/lots-2026-{02-01,08-01,10-01,12-19}_*-4ms.tsv.zst $T/sends-2026-12-19_2026-12-29-4ms.tsv.zst \
        $N/sends-2026-{02,08,10}*-4ms.tsv.zst)"
    fi
    rm -rf $mode; mkdir -p $mode
    for p in $PIECES; do
      nice -n 10 ./xstop $mode $mode $(day ${p%:*}) $(day ${p#*:}) 3 $X/ent/symbols.txt $STORE $seen
      echo "piece $p $(( $(date +%s) - s )) s"
    done
    ./xstop sum $mode/count-$mode-*.tsv > $mode-count.tsv
    ;;
  rows)
    mkdir -p g
    export -f row files
    export ROWS B
    {
      for d in $mode/${4:-*}/; do d=${d%/}; for sp in ${3:-feb-jul aug-sep oct-18dec late-dec year}; do echo "$(basename $d) $d 4 $sp"; done; done
    } | xargs -P 3 -n 4 bash -c 'set -euo pipefail; row $0 $1 "v4 road=$2" $3'
    ;;
  controls)
    # version 4's stored lots in the same exit model (xent's tables): (4,4), (4,8), (8,8), (11,8) low
    mkdir -p g
    for sp in feb-jul aug-sep oct-18dec late-dec year; do
      case $sp in
        feb-jul) r=2026-02-01_2026-07-31 ;; aug-sep) r=2026-08-01_2026-09-30 ;; oct-18dec) r=2026-10-01_2026-12-18 ;;
        late-dec) r=2026-12-19_2026-12-29 ;; year) r='*' ;;
      esac
      for c in "V44 V4-4 4" "V48 V4-8 4" "V88 V8-8 8" "V118lo V8-8 8_first=3"; do
        set -- $c
        echo "$1: v4 road=${3/_/ }" > g/$1.$sp.rows
        $ROWS --threads 2 --extra --one-deposit $B --rows g/$1.$sp.rows $X/ent/$2/lots-$r-*.tsv.zst > g/$1.$sp.tsv 2> g/$1.$sp.err
      done
    done
    ;;
esac
echo "wall $1 $mode $(( $(date +%s) - s )) s"
