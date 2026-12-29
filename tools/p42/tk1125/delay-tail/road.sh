#!/bin/bash
# Glue: TK-1125 H-636, `В-396` (`kb/task/TK-1125/delay-tail.md`), on srv: the road of 7 ms, versions 4 and 1. The 4 ms lots
# walked at 7 and 12 ms and the 7 / 12 ms cells come from srv7.sh / chain7.sh. Computes nothing.
# usage: road.sh <alpha-look> <out dir> ["fj oct"] - a range may run alone (its own out dir files); both = joined
set -euo pipefail
export LC_ALL=C
B=$1; O=$2; RS=${3:-"fj oct"}
H=/tmp/tk1125-po; W=/tmp/tk1125-dt7; L=/data/tk1125/assembly/lots; N=/data/tk1125/newdays; TICKS=/data/p42-tk599/tick-store
NF=$N/2026-02-01_2026-07-31; NO=$N/2026-10-01_2026-12-18-warm
[ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /tmp"; exit 1; }
# the old rule's lots laid out as the reader takes a pass: `sn/`, `walk.tsv`, `store/`
for R in fj oct; do
  mkdir -p $O/old/$R
  ln -sfn $L/$R $O/old/$R/sn; ln -sfn $L/$R/walk.tsv $O/old/$R/walk.tsv; ln -sfn $H/$R/new4/store $O/old/$R/store
done
s=$(date +%s)
# one range per process (the two together were killed for memory); the files are then joined, one header
for V in four one; do
  for R in $RS; do
    if [ $R = fj ]; then D="$NF 2026-02-01 2026-07-31"; else D="$NO 2026-10-01 2026-12-18"; fi
    mkdir -p $O/$V/$R
    nice -n 10 $B assembly --brake --delay-tail --flights 4 $([ $V = one ] && echo --road-one) \
      --range $D $W/$R/four7 0 0 0 --mid-range $D $W/$R/new7 0 0 0 --slow-range $D $H/$R/new8c 0 0 0 --old-range $D $O/old/$R 0 0 0 \
      --tape $TICKS --threads 4 --out $O/$V/$R > $O/$V/$R/run.log 2>&1 || { tail -20 $O/$V/$R/run.log; exit 1; }
  done
done
# the critic's one row (29.12, section 8): cell 7117, its own small run
for R in $RS; do
  if [ $R = fj ]; then D="$NF 2026-02-01 2026-07-31"; else D="$NO 2026-10-01 2026-12-18"; fi
  mkdir -p $O/once/$R
  nice -n 10 $B assembly --brake --delay-tail --flights 4 --road-once \
    --range $D $W/$R/four7 0 0 0 --mid-range $D $W/$R/new7 0 0 0 --slow-range $D $H/$R/new8c 0 0 0 --old-range $D $O/old/$R 0 0 0 \
    --tape $TICKS --threads 4 --out $O/once/$R > $O/once/$R/run.log 2>&1 || { tail -20 $O/once/$R/run.log; exit 1; }
done
# the files of the ranges run, joined under one header
rows() { local head=$1; shift; { head -1 $head; for f in "$@"; do tail -n +2 $f; done; }; }
for f in rows months; do
  list=; for V in four one; do for R in fj oct; do [ -f $O/$V/$R/road-$f.tsv ] && list="$list $O/$V/$R/road-$f.tsv"; done; done
  if [ $f = rows ]; then for R in fj oct; do [ -f $O/once/$R/road-rows.tsv ] && list="$list $O/once/$R/road-rows.tsv"; done; fi
  set -- $list; rows $1 "$@" > $O/road-$f.tsv
done
for f in said robot; do : > $O/road-$f.txt; for V in four one; do for R in fj oct; do [ -f $O/$V/$R/road-$f.txt ] && cat $O/$V/$R/road-$f.txt >> $O/road-$f.txt; done; done; done
echo "wall road $(( $(date +%s) - s )) s"
