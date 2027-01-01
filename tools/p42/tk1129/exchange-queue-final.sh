#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/exchange-queue.md`, srv, after `xqd` / `xqx` units: the composite and crowd tables by `xq`, the rows
# by `alpha-rows`. 1.02 - 29.12. usage: exchange-queue-final.sh <x8|x16|c|crowd>...
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq; cd $W
ROWS=/dev/shm/tk1125-dec31/bin/alpha-rows; XQ=$W/xq; TICKS=/data/p42-tk599/tick-store
T=/tmp/tk1125-rl/tables; DD=/tmp/tk1125-dset
B="--blows $DD/fj/v --blows $DD/oct/v --blows /tmp/tk1125-rl/dd/as/v --blows /dev/shm/tk1125-day31/rows/dd/dec/v"
RS="2026-02-01_2026-07-31 2026-08-01_2026-09-30 2026-10-01_2026-12-18 2026-12-19_2026-12-29"
mkdir -p out
rows() { # <name> <rows file> <tables>...
  local n=$1 f=$2; shift 2
  $ROWS --threads 8 --extra --one-deposit $B --rows $f "$@" > out/$n.tsv 2> out/$n.err || { tail -20 out/$n.err; exit 1; }
}
x8() { rows x8 exchange-queue-x8.rows x8/lots-*.tsv.zst; }
x16() {
  for f in x16/lots-*.tsv.zst; do $XQ relabel $f 8 x16as8; done
  rows x16 exchange-queue-x16.rows x16as8/lots-*.tsv.zst
}
c() {
  local r
  rm -rf stop6; : > out/stop35.txt
  for r in $RS; do
    $XQ stop35 x6/lots-$r-6ms.tsv.zst $T/lots-$r-8ms.tsv.zst x6/lots-$r-6ms.tsv.zst stop6 >> out/stop35.txt
  done
  rows stop6 exchange-queue-c.rows stop6/lots-*.tsv.zst
}
crowd() {
  rm -rf crowd4 crowd8
  local sends="$(ls /dev/shm/tk1125-day31/rows/tables/sends-2026-02* /dev/shm/tk1125-day31/rows/tables/sends-2026-08* /dev/shm/tk1125-day31/rows/tables/sends-2026-10* $T/sends-2026-12-19_2026-12-29-4ms.tsv.zst)"
  $XQ crowd $TICKS crowd4 $sends -- $T/lots-*-4ms.tsv.zst > out/crowd.txt
  $XQ crowd $TICKS crowd8 $sends -- $T/lots-*-8ms.tsv.zst >> out/crowd.txt
  for k in 1 2 3; do
    rows third$k exchange-queue-third.rows crowd4/c$k/lots-*.tsv.zst
    rows third8-$k exchange-queue-third8.rows crowd8/c$k/lots-*.tsv.zst
  done
}
for s in "$@"; do t=$(date +%s); $s; echo "wall $s $(( $(date +%s) - t )) s"; done
