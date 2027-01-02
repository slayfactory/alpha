#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/month-ladder.md` (H-660), srv. Computes nothing: `money-by-ms.sh` deals no rows here, `xdoor
# money` / `anchor` write the base's lots and `xdoor month` counts every 30-day window of them.
# The base is one setting: DOOR and NAMES (the scenarios of `money`: `stop` = the exchange's stop at its level on the door's
# crowd wait, `stop6` = the same on 6 ms); a change of the base is one re-run of `lots` and `month`.
# usage: X=<xdoor> month-ladder.sh lots | month
set -euo pipefail
export LC_ALL=C X=${X:?the xdoor binary} THREADS=${THREADS:-8}
DOOR=${DOOR:-4,11,294}; NAMES=${NAMES:-stop,stop6}
H=${H:-/root/tk1129-month}; MONEY=$H/money; M=${M:-/root/tk1129-mk/money-by-ms.sh}
T=/dev/shm/tk1125-day31/rows/tables
D=$DOOR:$NAMES

lots() {
  MONEY=$MONEY $M run $D
  local arms=() s
  for s in ${NAMES//,/ }; do arms+=($s-lim-v4 $s-lim-c); done
  $X anchor $MONEY/$D $MONEY/$D $MONEY/base "${arms[@]}" > $H/anchor.log
}

# 1 February - 31 December 2026, epoch days
month() {
  $X month $H/month.tsv 20485 20818 $THREADS $MONEY/base $NAMES $T/lots-*-4ms.tsv.zst
}

"$@"
