#!/bin/bash
# Glue (TK-1125 H-624 / H-628 / H-629): the feeds and sticks of version 4 (`alpha-look assembly --size`), then the plan counter.
# usage: srv.sh <feeds|check|all>
set -euo pipefail
export LC_ALL=C
S=/tmp/tk1125-ow; Q=/tmp/tk1125-size/q8; W=/tmp/tk1125-site; PO=/tmp/tk1125-po; N=/data/tk1125/newdays; TICKS=/data/p42-tk599/tick-store
NF="$N/2026-02-01_2026-07-31 2026-02-01 2026-07-31"
if [ $1 = feeds ]; then
  nice -n 10 $S/bin/alpha-look assembly --size --site 4 --quotes $W/site/quotes-fj.tsv $W/site/quotes-augsep.tsv $W/site/quotes-oct.tsv \
    --range $NF $W/fj 0 0 0 --range /data/tk1125/augsep 2026-08-01 2026-09-30 $W/augsep 0 0 0 --range /data/tk1125/week1225 2026-10-01 2026-12-25 $W/oct 0 0 0 \
    --tape $TICKS --threads 2 --out $S/f4 > $S/f4.log 2>&1 || { tail -5 $S/f4.log; exit 1; }
  nice -n 10 $S/bin/alpha-look assembly --size --size-flight 8 --site 4 --quotes $Q/quotes-fj.tsv $Q/quotes-oct.tsv \
    --range $NF $PO/fj/new8c 0 0 0 --range $N/2026-10-01_2026-12-18-warm 2026-10-01 2026-12-18 $PO/oct/new8c 0 0 0 \
    --tape $TICKS --threads 2 --out $S/f8 > $S/f8.log 2>&1 || { tail -5 $S/f8.log; exit 1; }
  grep '^size:' $S/f4.log $S/f8.log
  du -sh $S/f4 $S/f8
else
  mkdir -p $S/out-$1
  SECONDS=0; nice -n 10 $S/bin/sizeplan $S/f4/4 $S/f8/4 $S/out-$1 $1 2 > $S/$1.log 2>&1 || { tail $S/$1.log; exit 1; }
  echo "$1 $SECONDS s"
fi
echo DONE
