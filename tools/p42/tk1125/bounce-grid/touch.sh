#!/bin/bash
# Glue: TK-1125, the touch test (`kb/task/TK-1125/bounce-grid.md`), on the server. Computes nothing: `alpha-look bounce-grid --stage touch` does.
# usage: touch.sh <fj|oct> list | warm            (first phase: live's stored orders, no near lots; needs EnvironmentFile for warm)
set -euo pipefail
export LC_ALL=C
R=$1; STAGE=$2
P=/data/tk1125/bounce-grid; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
case $R in
  fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; D="--from 2026-02-01 --to 2026-07-31" ;;
  oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; D="--from 2026-10-01 --to 2026-12-18" ;;
  *) echo "range: fj | oct"; exit 2 ;;
esac
B=/dev/shm/tk1125-bounce-grid/books
look() { $P/alpha-look bounce-grid --stage touch --dir $N $D --runs $N/run/p0 $N/run/p500 $N/run/p250 $N/run/p750 --tape /data/p42-tk599/tick-store --out $P/touch-$R "$@"; }
cd $P
s=$(date +%s)
case $STAGE in
  list) look ;;
  warm)
    [ "$(df --output=avail -BM /dev/shm | tail -1 | tr -dc 0-9)" -ge 1500 ] || { echo "STOP: under 1500 MB free on /dev/shm"; exit 1; }
    mkdir -p $B
    $NEW book warm --list $P/touch-$R/moments.tsv --store $B --warm-min 90 --threads 4 > touch-$R/warm.tsv 2> touch-$R/warm.err || { tail -20 touch-$R/warm.err; exit 1; }
    cat touch-$R/warm.tsv; du -sh $B
    look --books $B ;;
  *) echo "stage: list | warm"; exit 2 ;;
esac
echo "wall $R touch-$STAGE $(( $(date +%s) - s )) s" | tee -a $P/wall.tsv
echo DONE
