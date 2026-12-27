#!/bin/bash
# Glue: TK-1125 H-607 / H-608 (`kb/task/TK-1125/bounce-grid.md`), the readings on the server. Computes nothing: `alpha-look bounce-grid` does.
# usage: read.sh <fj|oct> <out name> [spec file] [-- extra reader flags, e.g. --mix long=ROW,short=ROW]
# A spec file is the engine's second step (lines `id bounce offset`); without it the page's 29 cells.
set -euo pipefail
export LC_ALL=C
R=$1; NAME=$2; shift 2
SPECFILE=; [ $# -gt 0 ] && [ "$1" != -- ] && { SPECFILE=$1; shift; }
[ "${1:-}" = -- ] && shift
P=/data/tk1125/bounce-grid
case $R in
  fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; D="--from 2026-02-01 --to 2026-07-31 --gate 2141.191 1119.75 68.059" ;;
  oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; L=/data/tk1125/line-wait
    D="--from 2026-10-01 --to 2026-12-18 --gate 954.357 406.25 52.408 --charge-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 --charge-walk $L/walk.tsv --charge-cell 504" ;;
  *) echo "range: fj | oct"; exit 2 ;;
esac
S=/dev/shm/tk1125-bounce-grid/$R${SPECFILE:+-2}
cells=
if [ -n "$SPECFILE" ]; then
  cells=$(awk 'NF==3{printf "%d:%s:%s ", $1+1000, $2, $3}' "$SPECFILE")
else
  i=7000
  for b in 1 1.2 1.4 1.6 1.8 2.2 2.5 3; do i=$((i + 1)); cells="$cells $i:$b:0"; done
  for o in -1.5 -1 -0.7 -0.5 -0.3 -0.15 0.15 0.3 0.5; do i=$((i + 1)); cells="$cells $i:2:$o"; done
  for b in 1 1.5 3; do for o in -0.7 -0.5 -0.3 0.3; do i=$((i + 1)); cells="$cells $i:$b:$o"; done; done
fi
cd $P
s=$(date +%s)
./alpha-look bounce-grid --dir $N $D --runs $S/sn/p0 $S/sn/p500 $S/sn/p250 $S/sn/p750 --walk $S/walk.tsv --cell $cells \
  --tape /data/p42-tk599/tick-store --threads 6 --out $P/$NAME "$@"
echo "wall $R read-$NAME $(( $(date +%s) - s )) s" | tee -a $P/wall.tsv
echo DONE
