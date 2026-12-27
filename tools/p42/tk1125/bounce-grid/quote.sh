#!/bin/bash
# Glue: TK-1125, the quote at the arrival (`kb/task/TK-1125/bounce-grid.md`), on the server, from the kept lots. No engine run.
# Computes nothing: `alpha-look bounce-grid --stage quote` does. Needs EnvironmentFile for the book warm-up.
# usage: quote.sh <fj|oct> <4|8> [again]      (the flight of the lots, ms)
set -euo pipefail
export LC_ALL=C
R=$1; F=$2
P=/data/tk1125/bounce-grid; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
case $R in
  fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; D="--from 2026-02-01 --to 2026-07-31 --gate 2141.191 1119.75 68.059" ;;
  oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; L=/data/tk1125/line-wait
    D="--from 2026-10-01 --to 2026-12-18 --gate 954.357 406.25 52.408 --charge-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 --charge-walk $L/walk.tsv --charge-cell 504" ;;
  *) echo "range: fj | oct"; exit 2 ;;
esac
case $F in 4) live=3404 near=7101 ;; 8) live=3408 near=7108 ;; *) echo "flight: 4 | 8"; exit 2 ;; esac
S=/dev/shm/tk1125-bounce-grid/$R; B=/dev/shm/tk1125-bounce-grid/books-$R; O=$P/quote$F-$R
mkdir -p $O
[ "$(df --output=avail -BM /dev/shm | tail -1 | tr -dc 0-9)" -ge 1200 ] || { echo "STOP: under 1200 MB free on /dev/shm"; exit 1; }
# the kept lots, unpacked
if [ ! -f $S/walk.tsv ]; then
  for p in 0 500 250 750; do mkdir -p $S/sn/p$p; for f in $P/lots/$R/sn/p$p/*.gz; do n=${f##*/}; zcat $f > $S/sn/p$p/${n%.gz}; done; done
  zcat $P/lots/$R/walk.tsv.gz > $S/walk.tsv
fi
# the look's warm store, its own copy (a warm-up writes a new file and renames, the look's stays)
[ -d $B ] || cp -as $N/warm-store $B
look() { $P/alpha-look bounce-grid --stage quote --dir $N $D --runs $S/sn/p0 $S/sn/p500 $S/sn/p250 $S/sn/p750 --walk $S/walk.tsv \
  --cell 7101:2:-0.05 7108:2:-0.05 3408:2:0 --order-cell $live --near $near --flight $F --tape /data/p42-tk599/tick-store --out $O "$@"; }
warm() { $NEW book warm --list $1 --store $B --warm-min 90 --threads 4 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }; cat $O/warm.tsv; }
s=$(date +%s)
# `again`: the books are warmed, only what the pass misses is
if [ "${3:-}" != again ]; then
  look
  warm $O/moments.tsv
fi
look --books $B > $O/first.log
if [ "$(wc -l < $O/missing.tsv)" -gt 1 ]; then
  { cat $O/moments.tsv; tail -n +2 $O/missing.tsv; } > $O/all.tsv
  warm $O/all.tsv
fi
look --books $B
du -sh $B $S
echo "wall $R quote$F $(( $(date +%s) - s )) s" | tee -a $P/wall.tsv
echo DONE
