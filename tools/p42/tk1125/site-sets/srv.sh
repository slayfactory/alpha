#!/bin/bash
# Glue: TK-1125, the site's books by setting (`kb/task/TK-1125/site-sets.md`), the server side. Computes nothing: `book walk --quotes`
# (the walk again for live's two cells, with what prices an exit at any size), `alpha-look assembly --site` (every counting of the
# books asked, one process), the site's exporter (the union of a book's lots, their tick files). No engine run.
# usage: srv.sh walk | count <book>... | room | export <book> | page | feed      books: 1 2 3 4
#   feed: walk, count 4 3 2 1, the room check, export 4 3 2 1, the page - the whole site from the lots under W
# Ranges (`RS`, in order): fj = February - July, augsep = August - September (only after its one reading), oct = October 1 -
# December 25. W/<range> = the pass's directory (in/, sn/, store, walk.tsv). Outputs in W/site (tmpfs; the sets are moved to the page).
set -euo pipefail
export LC_ALL=C
W=${W:-/tmp/tk1125-site}; RS=${RS:-fj augsep oct}; O=$W/site; PAGE=${PAGE:-/data/pages/ml}
Q=$W/bin/alpha-wickentry; LOOK=$W/bin/alpha-look; TICKS=/data/p42-tk599/tick-store; CODE=$W/src/tools/p42/tk1125
N=/data/tk1125/newdays; END=2026-12-25
mkdir -p $O
span() { # <range>: the days and the directory of its study
  case $1 in
    fj) echo "$N/2026-02-01_2026-07-31 2026-02-01 2026-07-31" ;;
    augsep) echo "/data/tk1125/augsep 2026-08-01 2026-09-30" ;;
    oct) echo "/data/tk1125/week1225 2026-10-01 $END" ;;
    *) echo "range: $1" >&2; exit 2 ;;
  esac
}
case ${1:?walk|count|room|export|page|feed} in
feed)
  for stage in walk 'count 4 3 2 1' room 'export 4' 'export 3' 'export 2' 'export 1' page; do bash "$0" $stage || exit 1; done ;;
room) # all four books' sets must fit before one is replaced, or the page would be left half new
  need=40960
  for B in 1 2 3 4; do need=$(( need + $(du -sk $O/$B/sets | cut -f1) - $(du -sk $PAGE/data/runs/wk-v$B/sets 2>/dev/null | cut -f1 || echo 0) )); done
  free=$(df --output=avail -k $PAGE | tail -1 | tr -dc 0-9)
  echo "room: the new sets need $need KB more, /data has $free KB"
  [ $free -ge $need ] || { echo "refused: free $(( need - free )) KB on /data, then: the export stages and page"; exit 4; } ;;
walk)
  for R in $RS; do
    cd $W/$R; s=$(date +%s)
    $Q book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --cells 3404,7101 --store store --stored-only \
      --stop-at 4,108 --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" \
      --grid-mo 0:125,250:187,500:0,750:62 --threads 4 --out $O/walk-$R.tsv --quotes $O/quotes-$R.tsv > $O/walk-$R.summary 2> $O/walk-$R.err || { grep -m3 -iE 'error|no tape|exit on|panic' $O/walk-$R.err; exit 1; }
    # the walk's own numbers of the two cells, against the pass's walk (the position and lot numbers and the book's age aside)
    pick() { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; next} $2==3404||$2==7101{print $2, $3, $5, $8, $10, $h["real_px"], $h["own_px"], $h["beyond_after"]}' $1 | sort | md5sum | cut -c1-32; }
    a=$(pick $O/walk-$R.tsv); b=$(pick walk.tsv)
    echo "walk $R: cells 3404 and 7101 $([ $a = $b ] && echo equal || echo DIFFER) to the pass's walk, $(( $(date +%s) - s )) s"
    [ $a = $b ] || exit 1
  done ;;
count)
  shift; s=$(date +%s)
  ranges=; quotes=
  for R in $RS; do ranges="$ranges --range $(span $R) $W/$R 0 0 0"; quotes="$quotes $O/quotes-$R.tsv"; done
  for B in "$@"; do rm -rf $O/$B/sets; done
  $LOOK assembly $ranges --threads 6 --out $O --site "$@" --quotes $quotes > $O/count.log 2>&1 || { tail -5 $O/count.log; exit 1; }
  echo "count $* over $RS: $(( $(date +%s) - s )) s" ;;
export)
  B=${2:?book}; case $B in 3) L=w8;; 4) L=w9;; 2) L=w11;; 1) L=w12;; *) exit 2;; esac
  X=$O/$B/root; BOOK=wk-v$B; mkdir -p $X/dump
  # the dump of the book's cell, which the exporter draws an order's life from: every range, grid 0, under the number its layer knows
  case $B in 1) C=3404;; *) C=7101;; esac
  for f in fills blow-orders; do
    awk -F'\t' -v c=$C 'BEGIN{OFS="\t"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(NR==1) print; next} $h["cell"]==c{$h["cell"]=3404; print}' \
      $(for R in $RS; do echo $W/$R/sn/p0/$f.tsv; done) > $X/dump/$f.tsv
  done
  cp $O/$B/lots.tsv $O/$B/take.tsv $X/
  hash() { (cd $PAGE; md5sum index.html; find data/runs -type f ! -path 'data/runs/wk-v*' -print0 | sort -z | xargs -0 md5sum); }
  hash > $O/before.md5
  # the sets replace the book's live ones: the room they need beyond those
  need=$(( $(du -sk $O/$B/sets | cut -f1) - $(du -sk $PAGE/data/runs/$BOOK/sets 2>/dev/null | cut -f1 || echo 0) + 20480 ))
  [ "$(df --output=avail -k $PAGE | tail -1 | tr -dc 0-9)" -ge $need ] || { echo "refused: /data lacks $need KB for $BOOK"; exit 4; }
  cd $CODE
  PYTHONPATH=$CODE PYTHONDONTWRITEBYTECODE=1 OMP_NUM_THREADS=1 WICK_START=2026-02-01 WICK_END=$END WICK_GZ=1 \
    /data/tk592/venv/bin/python wick_trades_export.py --page $PAGE --layers $L --retune-root $X --stage $X/stage --procs 6 > $X/export.log 2>&1 || { tail -15 $X/export.log; exit 1; }
  grep -E "^$L:|^book:|^WALL|FAIL" $X/export.log | cut -c1-300
  /data/tk592/venv/bin/python macd_site/volumes.py $PAGE/data/runs/$BOOK/trades/index.json $PAGE/data/runs/$BOOK/volumes.json 6
  # the sets are moved, not copied (the disk); the old ones of this book go: the page that reads them goes up right after
  mkdir -p $PAGE/data/runs/$BOOK/sets; rm -f $PAGE/data/runs/$BOOK/sets/*.json $PAGE/data/runs/$BOOK/sets/*.json.gz
  mv $O/$B/sets/*.json.gz $PAGE/data/runs/$BOOK/sets/
  rm -rf $X/stage
  hash > $O/after.md5
  cmp $O/before.md5 $O/after.md5 && echo "byte-equal: $(wc -l < $O/after.md5) files of the other books and index.html"
  du -sh $PAGE/data/runs/$BOOK; df -h $PAGE | tail -1 ;;
page)
  [ -f $PAGE/index.html.pre-final ] || cp $PAGE/index.html $PAGE/index.html.pre-final
  cp $CODE/macd_site/index.html $PAGE/index.html; echo "page up; the way back: $PAGE/index.html.pre-final" ;;
*) exit 2 ;;
esac
