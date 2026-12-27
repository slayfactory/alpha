#!/bin/bash
# Glue: TK-1125, the walks again with the binary of `t3/tk1125-tape-day` (the last tape day 25.12, an exit without its print stops the
# walk). No engine pass. usage (after `srv.sh chain A` and `chain B`): rewalk.sh a | list | b | v1
#   a     the walk of 1.10 - 25.12 again; gate: every row to 18.12 byte-equal, every week row with its print; then the tables
#   list  version 4's lots of 19 - 25.12, one by one, from that walk
#   b     the sealed August - September walked again and compared: equal / differ and row counts, nothing else is printed
#   v1    the site's version 1 («Мелкий шаг») walked again in /tmp; gates on the rows of 1.10 - 18.12. Nothing is uploaded
set -euo pipefail
export LC_ALL=C
E=/tmp/tk1125-exam; W=/tmp/tk1125-walk; NEW=$W/tgt/release/alpha-wickentry; TICKS=/data/p42-tk599/tick-store
WEEK=/data/tk1125/week1225; L=/data/tk1125/augsep/logs; CUT=1797638400000
GRIDS="0 500 250 750"
FILLS="in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv"
SIGNAL="mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42"
mo() { echo "--grid-mo 0:125,250:187,500:0,750:62"; }
walk() { # <out> <stop-at> [extra flags]: H-621's call on the lots of in/
  local out=$1 at=$2; shift 2
  $NEW book walk --beyond-after --fills $FILLS --store store --stored-only --stop-at $at --ticks $TICKS --signal "$SIGNAL" $(mo) --threads 4 --out $out "$@" > $out.summary 2> $out.err ||
    { grep -m3 -iE 'error|no tape|exit on|panic' $out.err; exit 1; }
}
seen() { awk -F'\t' -v cut=$CUT 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["t_in_ms"]<cut' $1; }
prints() { # <walk> <from ms>: rows entered from it, with and without a tape print
  awk -F'\t' -v from=$2 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("tape_px" in h)) exit 1; next} $h["t_in_ms"]>=from{n++; if($h["tape_px"]!="" && $h["tape_px"]!="NaN") w++} END{printf "rows %d, with tape_px %d", n, w}' $1
}

case ${1:?a|list|b|v1} in
a)
  cd $E/A/all; s=$(date +%s)
  [ -f walk.old.tsv ] || cp walk.tsv walk.old.tsv
  walk walk.fix.tsv 0,4,8,16,108,116,132
  a=$(seen walk.old.tsv | sha256sum | cut -c1-64); b=$(seen walk.fix.tsv | sha256sum | cut -c1-64)
  echo "rows to 18.12: $(( $(seen walk.old.tsv | wc -l) - 1 )) old, $(( $(seen walk.fix.tsv | wc -l) - 1 )) new, $([ $a = $b ] && echo byte-equal || echo DIFFER)"
  echo "19 - 25.12 old: $(prints walk.old.tsv $CUT)"; echo "19 - 25.12 new: $(prints walk.fix.tsv $CUT)"
  [ $a = $b ]
  cp walk.fix.tsv walk.tsv
  echo "walk $(( $(date +%s) - s )) s"
  bash $E/srv-table.sh table A ;;
list)
  D=$W/list; rm -rf $D; mkdir -p $D/w; cd $D/w
  ln -s $E/A/week/sn sn; ln -s $E/A/all/store store
  $E/bin/alpha-look assembly --range $WEEK 2026-12-19 2026-12-25 $PWD 0 0 0 --gaps --tape $TICKS --out $D/gaps > $D/gaps.log 2>&1
  # the reader takes the week's rows of the whole walk; the quotes walk (live's two cells) gives what prices an exit at any size
  awk -F'\t' -v cut=$CUT 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; print; next} $h["t_in_ms"]>=cut' $E/A/all/walk.tsv > walk.tsv
  walk $D/walk.tsv 4,108 --cells 3404,7101 --quotes $D/quotes.tsv
  /data/tk1125/assembly/alpha-look-site assembly --range $WEEK 2026-12-19 2026-12-25 $PWD 0 0 0 --threads 6 --out $D/out --site 4 --quotes $D/quotes.tsv > $D/site.log 2>&1 || { tail -5 $D/site.log; exit 1; }
  wc -l $D/out/4/lots.tsv ;;
b)
  cd $E/B/new; s=$(date +%s)
  walk walk.fix.tsv 0,4,8,16,108,116,132
  echo "August - September: $(cmp -s walk.fix.tsv /data/tk1125/augsep/sealed/walk.tsv && echo 'the walk is byte-equal to the sealed one' || echo 'the walk DIFFERS from the sealed one')"
  echo "August - September: $(prints walk.fix.tsv 0)"
  echo "walk $(( $(date +%s) - s )) s" ;;
v1)
  V=$W/v1; mkdir -p $V/line-wait; cd $V; s=$(date +%s)
  for x in x1 x2 lib.sh; do ln -sfn $WEEK/$x $x; done
  ln -sfn $WEEK/line-wait/run line-wait/run
  [ -d store ] || cp -a $WEEK/bstore store
  # `book walk` by the fixed binary; every other call by the binary the stored books were read with
  printf '#!/bin/sh\nif [ "$1 $2" = "book walk" ]; then exec %s "$@"; fi\nexec /data/tk1125/lev2/bin/alpha-wickentry-site "$@"\n' $NEW > bin; chmod +x bin
  # the week's rows of the base walk (`week1225/read.sh`), again
  all=""; for p in 0 250 500 750; do all="$all $WEEK/new/p$p.tsv"; done
  $NEW book walk --fills $all --store store --stored-only --threads 3 --out walk-new.tsv > walk-new.summary 2> walk-new.err || { grep -m3 -iE 'error|no tape|exit on|panic' walk-new.err; exit 1; }
  { cat /data/tk1125/line-wait/walk.tsv; tail -n +2 walk-new.tsv; } > line-wait/walk.tsv
  P=$V CELL=3404 NAMES=$WEEK/names-step.tsv S=$V/store KEEP_S=1 L=$V/line-wait C=$WEEK/list/ctx BIN=$V/bin WALK=--beyond-after OUT=out sh $WEEK/lev2-read.sh > read.out 2>&1 ||
    { tail -8 read.out; exit 1; }
  for k in f1 f2 r1/last r2/last; do
    for f in walk lots; do
      a=$(seen $WEEK/out/$k/$f.tsv | sha256sum | cut -c1-64); b=$(seen out/$k/$f.tsv | sha256sum | cut -c1-64)
      echo "gate v1 $k $f.tsv to 18.12: $(( $(seen out/$k/$f.tsv | wc -l) - 1 )) rows, $([ $a = $b ] && echo byte-equal || echo DIFFER)"
    done
    echo "v1 $k walk 19 - 25.12 old: $(prints $WEEK/out/$k/walk.tsv $CUT); new: $(prints out/$k/walk.tsv $CUT)"
  done
  echo "v1 $(( $(date +%s) - s )) s" ;;
*) exit 2 ;;
esac
