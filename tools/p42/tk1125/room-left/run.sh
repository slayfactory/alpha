#!/bin/bash
# Glue: TK-1125 `kb/task/TK-1125/room-left.md`, srv: the rows of `rows` and `rows-stress`. Computes nothing: `alpha-rows` does.
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-rl; T=$W/tables; O=$W/out
mkdir -p $O
BLOWS="--blows /tmp/tk1125-dset/fj/v --blows /tmp/tk1125-dset/oct/v --blows $W/dd/as/v --blows $W/dd/dec/v"
on() { # <rows file> <out name> <--one-deposit or nothing> <range from>...
  local rows=$1 name=$2 one=$3; shift 3
  local files= f
  for f in "$@"; do files="$files $(ls $T/lots-${f}_*.tsv.zst $T/sends-${f}_*-4ms.tsv.zst)"; done
  local s=$(date +%s)
  nice -n 10 $W/tgt/release/alpha-rows --threads 4 --extra $one $BLOWS --rows $W/$rows $files > $O/$name.tsv 2> $O/$name.err || { tail -20 $O/$name.err; exit 1; }
  echo "wall $name $(( $(date +%s) - s )) s"
}
# the order lists of the 72 days hold the sends of 3 and 4 ms only: B, sized by the blows, has no 6 ms and no as in life there
grep -v '^B life06:\|^B 6ms:' $W/rows-stress > $W/rows-stress-72
for r in "${@:-rows rows-stress}"; do
  for x in $r; do
    long=$x
    [ $x = rows-stress ] && long=rows-stress-72
    on $x $x-seen "" 2026-02-01 2026-10-01
    on $long $x-days72 --one-deposit 2026-08-01 2026-12-19
    [ $x = rows ] && on $x $x-year --one-deposit 2026-02-01 2026-08-01 2026-10-01 2026-12-19 || true
  done
done
echo RUN-OK
