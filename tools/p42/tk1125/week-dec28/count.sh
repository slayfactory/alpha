#!/bin/bash
# Glue: TK-1125, the page's feeds of the four books at the 4 ms road (`assembly --site`, grid 0): `old` = the stored passes to 25.12
# (the gate against the stored 4 ms set), `new` = the same February - September with October - 28.12 of this run.
# usage (srv): count.sh old|new
set -euo pipefail
export LC_ALL=C
W=/dev/shm/tk1125-dec28; N=/data/tk1125/newdays; Q=/tmp/tk1125-site/site; FJ=/tmp/tk1125-po/fj/new4; AS=/tmp/tk1125-exam2/B/new
case ${1:?old|new} in
  old) OR=/data/tk1125/week1225; END=2026-12-25; OC=/tmp/tk1125-exam2/A/all; QO=$Q/quotes-oct.tsv; TICKS=/data/p42-tk599/tick-store ;;
  new) OR=$W/range; END=2026-12-28; OC=$W/pass/all; QO=$W/pass/all/quotes-oct.tsv; TICKS=$W/store ;;
  *) exit 2 ;;
esac
O=$W/site-$1; rm -rf $O; mkdir -p $O; s=$(date +%s)
while [ "$(free -g | awk '/^Mem/{print $7}')" -lt 8 ]; do sleep 30; done
$W/bin/alpha-look assembly --bars $W/m42 --range $N/2026-02-01_2026-07-31 2026-02-01 2026-07-31 $FJ 0 0 0 --range /data/tk1125/augsep 2026-08-01 2026-09-30 $AS 0 0 0 \
  --range $OR 2026-10-01 $END $OC 0 0 0 --site-flight 4 --tape $TICKS --threads 4 --out $O --site 4 3 2 1 --quotes $Q/quotes-fj.tsv $Q/quotes-augsep.tsv $QO > $O/count.log 2>&1 ||
  { tail -8 $O/count.log; exit 1; }
grep '^still-short' $O/count.log | sort -u > $O/still-short.tsv || true
for b in 1 2 3 4; do gunzip -c $O/$b/feed.tsv.gz > $O/$b/feed.tsv; done
printf 'all 0 1 f 0 0 500 100 0.3333333333333333\nshare10 0 1 p 1000 100 500 10 0.3333333333333333\n' > $O/spec4
printf 'all 0 1 f 0 0 500 100 0.5\nshare10 0 1 p 1000 100 500 10 0.5\n' > $O/spec123
for b in 1 2 3 4; do sp=$O/spec123; [ $b = 4 ] && sp=$O/spec4; $W/bin/sitecount-cli $O/$b/feed.tsv $sp > $O/$b/rows.tsv; echo "v$b"; cat $O/$b/rows.tsv; done
echo "count $1 $(( $(date +%s) - s )) s"
