#!/bin/sh
# Glue: TK-1125 H-537 step 0 on srv. $1 = hours | fetch <wall ...> | read | exits | reading | wide-hours | wide-fetch | stand. Computes nothing: the hours, the mark stream's fetch (compact files in /dev/shm, floor 4 GB free there) and the blind tables
# are `alpha-wickentry new-highs before-wall*` / `wall-fetch`.
# systemd-run --unit=tk1125-bw --collect -p MemoryMax=16G -p EnvironmentFile=/root/.chft.env sh /data/tk1125/beforewall/run.sh hours
set -eu
W=/data/tk1125/beforewall; BIN=${BIN:-$W/alpha-wickentry-bw}; M=/dev/shm/tk1125-mark; L=/data/p42-tk621/universe/symbols-crypto.txt; E=/data/tk1125/exinfo-20261222.json
THREADS=${THREADS:-6}; M8=/dev/shm/tk1125-mark8
cd $W
s=$(date +%s); mode=$1; shift
case $mode in
  hours)
    $BIN new-highs before-wall-hours --symbols $L --exinfo $E --markm /dev/shm/tk1125-bw/markm --mark $M --threads $THREADS --out $W/hours > hours.log 2> hours.err || { tail -20 hours.err; exit 1; }
    cat hours.log ;;
  fetch)
    for wall in "$@"; do
      free=$(df --output=avail -BG /dev/shm | tail -1 | tr -dc 0-9); [ "$free" -ge 4 ] || { echo "only $free GB free in /dev/shm"; exit 1; }
      $BIN new-highs wall-fetch --list $W/hours/need-$wall.tsv --out $M > fetch-$wall.tsv 2> fetch-$wall.err || { tail -5 fetch-$wall.err; exit 1; }
      echo "DONE fetch $wall"; cat fetch-$wall.tsv; du -sm $M | cut -f1
    done ;;
  read)
    $BIN new-highs before-wall --symbols $L --exinfo $E --mark $M --lots /data/tk1125/spot/lots/lots.tsv --threads $THREADS --out $W/tables > read.log 2> read.err || { tail -20 read.err; exit 1; }
    cat read.log ;;
  exits)
    $BIN new-highs before-wall-exits --rows $W/tables/bw-rows.tsv --refused $W/tables/bw-refused.tsv --exinfo $E --threads $THREADS --out $W/exits > exits.log 2> exits.err || { tail -20 exits.err; exit 1; }
    cat exits.log $W/exits/power.tsv ;;
  reading)
    $BIN new-highs before-wall-reading --lots $W/exits/lots.tsv --after $W/exits/after.tsv --live /data/tk1125/spot/lots/lots.tsv --exinfo $E --out $W/reading > reading.log 2> reading.err || { tail -20 reading.err; exit 1; }
    cat reading.log ;;
  wide-hours)
    # the hours within 8 % of the wall that the mark store of step 0 does not hold, counted against a copy of it
    [ -d $M8 ] || cp -r $M $M8
    $BIN new-highs before-wall-hours --near 0.08 --symbols $L --exinfo $E --markm /dev/shm/tk1125-bw/markm --mark $M8 --threads $THREADS --out $W/hours8 > hours8.log 2> hours8.err || { tail -20 hours8.err; exit 1; }
    cat hours8.log ;;
  wide-fetch)
    free=$(df --output=avail -BG /dev/shm | tail -1 | tr -dc 0-9); [ "$free" -ge 6 ] || { echo "only $free GB free in /dev/shm"; exit 1; }
    $BIN new-highs wall-fetch --list $W/hours8/need-true.tsv --out $M8 > fetch8.tsv 2> fetch8.err || { tail -5 fetch8.err; exit 1; }
    cat fetch8.tsv; du -sm $M8 | cut -f1 ;;
  stand)
    $BIN new-highs before-wall-stand --symbols $L --exinfo $E --mark $M --mark-wide $M8 --lots $W/exits/lots.tsv --threads $THREADS --out $W/stand > stand.log 2> stand.err || { tail -20 stand.err; exit 1; }
    cat stand.log ;;
esac
echo "DONE $mode $(( $(date +%s) - s )) s"
