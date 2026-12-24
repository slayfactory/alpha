#!/bin/sh
# TK-1125 / H-542 (PS-1552) on srv: `pulled.sh blind` reads the books (the missing hours into memory, nothing written) and writes what is
# known before the fill; `pulled.sh test` joins the exits to those rows.
set -eu
D=/data/tk1125
P=$D/pulled
R=$D/recheck/run
set -a
. /root/.chft.env
set +a
case "${1:?blind or test}" in
  blind) FLAG= ;;
  test) FLAG=--test ;;
  *) echo "blind or test" >&2; exit 2 ;;
esac
"$P/alpha-look" pulled --run $R/p0 $R/p500 $R/p250 $R/p750 --walk $D/behind/walk-mended.tsv --days $D/blow-elsewhere/days.tsv \
  --b-marks $D/passport/out/passport-marks.tsv --out $P/out --threads 3 $FLAG
