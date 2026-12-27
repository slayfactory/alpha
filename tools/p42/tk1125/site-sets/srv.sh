#!/bin/bash
# Glue: TK-1125, the site's books by setting (`kb/task/TK-1125/site-sets.md`), the server side. Computes nothing: `book walk --quotes`
# (the assembly's walk again for live's two cells, with what prices an exit at any size), `alpha-look assembly --site` (every counting
# of the books asked, one process), the site's exporter (the union of a book's lots, their tick files). No engine run.
# usage: srv.sh walk | count <book>... | export <book> | feed      books: 1 2 3 4
# feed: walk, count 4 3 2 1, export 4 3 2 - the whole site from the lots under P (ranges.txt, binaries) and W ({fj,oct}/in, sn,
# store, walk.tsv): P=... W=... srv.sh feed
set -euo pipefail
export LC_ALL=C
P=${P:-/data/tk1125/assembly}; W=${W:-/dev/shm/tk1125-assembly}; O=$P/site; PAGE=/data/pages/ml
Q=$P/alpha-wickentry-q; LOOK=$P/alpha-look-site; TICKS=/data/p42-tk599/tick-store; CODE=$O/code
mkdir -p $O
# DEC=1: October - December to the 25th (`week.sh`) in place of the range to the 18th
OCT=$W/oct; RANGES="$(cat $P/ranges.txt)"; QOCT=$O/quotes-oct.tsv; END=2026-12-18
if [ "${DEC:-0}" = 1 ]; then
  OCT=$W/oct25; QOCT=$O/quotes-oct25.tsv; END=2026-12-25
  RANGES="$(awk '{print $1" "$2" "$3" "$4" "$5" "$6" "$7" "$8}' $P/ranges.txt) --range /data/tk1125/week1225 2026-10-01 2026-12-25 $OCT 0 0 0"
fi
case ${1:?walk|count|export|feed} in
feed)
  for stage in walk 'count 4 3 2 1' 'export 4' 'export 3' 'export 2'; do bash "$0" $stage || exit 1; done ;;
walk)
  for R in fj oct; do
    cd $W/$R; s=$(date +%s)
    $Q book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --cells 3404,7101 --store store --stored-only \
      --stop-at 4,108 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
      --grid-mo 0:125,250:187,500:0,750:62 --threads 4 --out $O/walk-$R.tsv --quotes $O/quotes-$R.tsv > $O/walk-$R.summary 2> $O/walk-$R.err || { tail -20 $O/walk-$R.err; exit 1; }
    # the walk's own numbers of the two cells, against the assembly's (the position and lot numbers and the book's age aside)
    pick() { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2==3404||$2==7101{print $2, $3, $5, $8, $10, $h["real_px"], $h["own_px"], $h["beyond_after"]}' $1 | sort | md5sum | cut -c1-32; }
    a=$(pick $O/walk-$R.tsv); b=$(pick walk.tsv)
    echo "walk $R: $(wc -l < $O/quotes-$R.tsv) quote rows, cells 3404 and 7101 $([ $a = $b ] && echo equal || echo DIFFER) to the assembly's, $(( $(date +%s) - s )) s"
  done ;;
count)
  shift; cd $P; s=$(date +%s)
  for B in "$@"; do rm -rf $O/$B/sets; done
  $LOOK assembly $RANGES --threads 6 --out $O --site "$@" --quotes $O/quotes-fj.tsv $QOCT
  echo "count $*: $(( $(date +%s) - s )) s" ;;
export)
  B=${2:?book}; case $B in 3) L=w8;; 4) L=w9;; 2) L=w11;; 1) L=w12;; *) exit 2;; esac
  R=$O/$B/root; BOOK=wk-v$B; mkdir -p $R/dump
  # the dump of the book's cell, which the exporter draws an order's life from: both ranges, grid 0, under the number its layer knows
  case $B in 1) C=3404;; *) C=7101;; esac
  for f in fills blow-orders; do
    awk -F'\t' -v c=$C 'BEGIN{OFS="\t"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(NR==1) print; next} $h["cell"]==c{$h["cell"]=3404; print}' \
      $W/fj/sn/p0/$f.tsv $OCT/sn/p0/$f.tsv > $R/dump/$f.tsv
  done
  cp $O/$B/lots.tsv $O/$B/take.tsv $R/
  hash() { (cd $PAGE; md5sum index.html; find data/runs -type f ! -path 'data/runs/wk-v*' -print0 | sort -z | xargs -0 md5sum); }
  hash > $O/before.md5
  [ "$(df --output=avail -BG $PAGE | tail -1 | tr -dc 0-9)" -ge 1 ] || { echo 'refused: disk under 1 GB'; exit 4; }
  cd $CODE/tk1125
  PYTHONPATH=$CODE/tk1125 PYTHONDONTWRITEBYTECODE=1 OMP_NUM_THREADS=1 WICK_START=2026-02-01 WICK_END=$END WICK_GZ=1 \
    /data/tk592/venv/bin/python wick_trades_export.py --page $PAGE --layers $L --retune-root $R --stage $R/stage --procs 6 > $R/export.log 2>&1 || { tail -15 $R/export.log; exit 1; }
  grep -E "^$L:|^book:|^WALL|FAIL" $R/export.log | cut -c1-300
  /data/tk592/venv/bin/python macd_site/volumes.py $PAGE/data/runs/$BOOK/trades/index.json $PAGE/data/runs/$BOOK/volumes.json 6
  # the sets are moved, not copied (the disk); the old plain ones of this book go: the page that reads .json.gz goes up right after
  mkdir -p $PAGE/data/runs/$BOOK/sets; mv $O/$B/sets/*.json.gz $PAGE/data/runs/$BOOK/sets/; rm -f $PAGE/data/runs/$BOOK/sets/*.json
  rm -rf $R/stage
  hash > $O/after.md5
  cmp $O/before.md5 $O/after.md5 && echo "byte-equal: $(wc -l < $O/after.md5) files of the other books and index.html"
  du -sh $PAGE/data/runs/$BOOK; df -h $PAGE | tail -1 ;;
*) exit 2 ;;
esac
