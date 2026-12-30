#!/bin/bash
# Glue: TK-1125 fast rows, srv: the lots' tables, once. Reads H-639's stored lots, books and quotes in /tmp/tk1125-dset (the
# paths of its reader.sh, the `cap` stage); writes only into its own directory. usage: [THREADS=4] dump.sh <out> <clocks> <fj|oct>...
set -euo pipefail
export LC_ALL=C
O=$1; CLOCKS=$2; shift 2
W=/tmp/tk1125-dset; TICKS=/data/p42-tk599/tick-store; LOOK=/dev/shm/tk1125-rows/bin/alpha-look
# the reader's book store of a range is a link in the stored lots' directory; without it the books are read elsewhere
mkdir -p "$O"
for R in "$@"; do
  case $R in
    fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31 ;;
    oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18 ;;
    *) echo "range $R"; exit 1 ;;
  esac
  V=$W/$R/v; L="$O/run-$R-${CLOCKS%%:*}.log"; s=$(date +%s)
  "$LOOK" assembly --range $N $FROM $TO $V 0 0 0 --second-range $N $FROM $TO $V 0 0 0 --sticks double-dump \
    --stick-cells $CLOCKS --quotes $W/q/quotes-v4-$R.tsv --tape $TICKS --threads ${THREADS:-4} --out "$O" > "$L" 2>&1 ||
    { tail -20 "$L"; exit 1; }
  grep -E "^(gate|books|dump)" "$L"
  echo "wall dump $R $(( $(date +%s) - s )) s"
done
ls -l "$O"
echo DONE
