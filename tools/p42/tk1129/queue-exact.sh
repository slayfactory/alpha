#!/bin/bash
# Glue: TK-1129 `kb/task/TK-1129/queue-exact.md`, srv: engine passes with the entry arriving 11 / 16 ms after the send, then the
# stored chain of TK-1125 В-402 (`double-days/{engine,reader}.sh`): post-only judge, exit news, walk, books at the exits, lot
# tables. Computes nothing: engine, judge, walk and reader do. Cells 35FF = version 4, 37FF = its 3 - 5 % sticks (C), FF = flight.
# usage: [M=2026-10] queue-exact.sh <fj|as|oct|dec> <stage>...   stages: prep pass<k> gate<k> judge<k> news walk quotes dump
set -euo pipefail
export LC_ALL=C
R=$1; shift
W=${W:-/root/tk1129-xq2}
CELLS=${CELLS:-"3504 3704 3511 3711 3516 3716"}
JUDGED=${JUDGED:-"3511 3711 3516 3716 3504 3704"}
FLIGHTS=${FLIGHTS:-"3 4 6 8 11 16"}
ENGINE=${ENGINE:-/tmp/tk1125-ss/bin/alpha-wickentry}
NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
CELLSDIR=/data/tk1125/newdays/2026-10-01_2026-12-18-warm/run
BUILD=/dev/shm/tk1125-dec31
GRIDS="0 500 250 750"
SIGNAL="mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42"
GRIDMO=0:125,250:187,500:0,750:62
TICKS=/data/p42-tk599/tick-store; TAPE=; SINCE=0
LOOK=/tmp/tk1125-ss/bin/alpha-look; WALK=$NEW; QWALK=/tmp/tk1125-site/bin/alpha-wickentry
case $R in
  fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31
      CHARGE=/tmp/tk1125-po/fj/new4/sn; STORED=/tmp/tk1125-dset/fj/pass2
      LISTS=/tmp/tk1125-dset/fj-L2.tsv; BOOKS=/tmp/tk1125-dset/fj/books-read ;;
  as) N=/data/tk1125/augsep; FROM=2026-08-01; TO=2026-09-30
      CHARGE=/data/tk1125/augsep/sealed-final/sn; STORED=/tmp/tk1125-dd/f68/as/pass2
      LISTS=/tmp/tk1125-dd/f68/as/L2.tsv; BOOKS=/tmp/tk1125-dd/f68/as/books ;;
  oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18
      CHARGE=/tmp/tk1125-po/oct/new4/sn; STORED=/tmp/tk1125-dset/oct/pass2
      LISTS=/tmp/tk1125-dset/oct-L2.tsv; BOOKS=/tmp/tk1125-dset/oct/books-read ;;
  dec) DAY=/dev/shm/tk1125-day31; N=$DAY/range; FROM=2026-12-19; TO=2026-12-31; SINCE=1797638400000
      TICKS=$DAY/store; TAPE="--tape $DAY/store"; BLOWS="$DAY/rows/dd/dec/pass2/p*/blow-orders.tsv /tmp/tk1125-dd/f68/dec/pass2/p*/blow-orders.tsv"; LOOK=$BUILD/bin/alpha-look; WALK=$BUILD/bin/alpha-wickentry; QWALK=$WALK
      CHARGE=$DAY/pass/new/sn; STORED=$DAY/rows/dd/dec/pass2
      LISTS="$DAY/rows/dd/dec/L2.tsv /tmp/tk1125-dd/f68/dec/L2.tsv"; BOOKS="$DAY/rows/dd/dec/books /tmp/tk1125-dd/f68/dec/books" ;;
  *) echo "range $R"; exit 2 ;;
esac
# one month of the range
if [ -n "${M:-}" ]; then
  FROM=$M-01; end=$(date -u -d "$M-01 +1 month -1 day" +%F); [[ $end > $TO ]] || TO=$end; S=$W/$R-$M
else S=$W/$R; fi
BLOCKS=; a=$FROM
while [[ ! $a > $TO ]]; do
  end=$(date -u -d "${a:0:7}-01 +1 month -1 day" +%F); [[ ! $end > $TO ]] || end=$TO
  BLOCKS=$BLOCKS${BLOCKS:+,}${a:0:7}:$a:$end; a=$(date -u -d "$end +1 day" +%F)
done
BLOWS=${BLOWS:-"$STORED/p*/blow-orders.tsv"}
# the cells the exit news, the walk and the tables read (the engine pass may hold more)
POSTCELLS=${POSTCELLS:-$CELLS}
case $R in dec) SEEN="$DAY/rows/dd/dec/v /tmp/tk1125-dd/f68/dec/v" ;; as) SEEN=/tmp/tk1125-dd/f68/as/v ;; *) SEEN=/tmp/tk1125-dset/$R/v ;; esac
V=$S/v
wall() { echo "wall $R ${M:-all} $1 $(( $(date +%s) - s )) s"; }
column() { head -1 $1 | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'; }
copies_of() { local c f; for c in $POSTCELLS; do f=$((10#${c:2:2})); printf -- '--cell 8%s:%s:%s:%s ' "${c:1}" $c $f $f; done; }
prep() {
  local x
  mkdir -p $S/books
  for x in $BOOKS; do cp -asn $x/. $S/books/ 2>/dev/null || true; done
  cat $LISTS | grep -v '^#' | sort -u > $S/L0.tsv
  echo "$R list 0: $(wc -l < $S/L0.tsv) refused sends, blocks $BLOCKS"
  cut_ctx
}
# the context cut to the windows that hold a blow of the stored run (every blow of a 3 % or 5 % move, filled or not), with a minute's
# margin each side: the cells are the blow entry alone, so the other windows hold no lot; `gate` proves it at 4 ms
cut_ctx() {
  local m d k
  for d in ${BLOCKS//,/ }; do
    k=${d%%:*}; m=$S/ctx-db/$k; mkdir -p $m
    for d in $N/ctx-db/$k/*; do [ ${d##*/} = windows.tsv ] || ln -sfn $d $m/${d##*/}; done
    cat $BLOWS | awk -F'\t' 'BEGIN{OFS="\t"} $4!="coin" && $7+0>0 {print $4, $7}' | sort -u > $S/blows.tsv
    awk -F'\t' 'NR==FNR{b[$1]=b[$1] " " $2; next} FNR==1{print; next} {n=split(b[$2],t," "); for(i=1;i<=n;i++) if(t[i]+0>=$3-60000 && t[i]+0<=$4+60000){print; next}}' $S/blows.tsv $N/ctx-db/$k/windows.tsv > $m/windows.tsv
    echo "ctx $k: $(($(wc -l < $m/windows.tsv) - 1)) of $(($(wc -l < $N/ctx-db/$k/windows.tsv) - 1)) windows"
  done
}
headed() { { local f; for f in $FLIGHTS; do printf '#\t%s\t%s\t%s\n' $FROM $TO $f; done; grep -v '^#' $1 || true; } > $2; }
one_grid() { # <k> <grid>
  local G=${OUT:-$S}/pass$1/p$2 first=
  [ $1 != 1 ] || first=--crossed-first-pass
  mkdir -p $G
  awk -F'\t' -v ids="$CELLS" 'BEGIN{OFS="\t"}
    function cell(id,   b, f, k, q) { $0=row; k=$3; q=$4; b=substr(id,2,1); f=substr(id,3,2)+0
      if (sub(/;bb=2;/, ";bo=-0.05;bb=2;", k)+sub(/;bb=2;/, ";bo=-0.05;bb=2;", q)!=2) exit 1
      if (b==7 && sub(/;be=5;/, ";be=3;", k)+sub(/;be=5;/, ";be=3;", q)!=2) exit 1
      if ((b==6 || b==9) && (sub(/;bb=2;/, ";xf=1;bb=2;", k)+sub(/;bb=2;/, ";xf=1;bb=2;", q)!=2)) exit 1
      if (f!=4) { if (sub(/;bf=4;/, ";bf=" f ";", k)+sub(/;ml=4;/, ";ml=" f ";", k)+sub(/;bf=4;/, ";bf=" f ";", q)+sub(/;ml=4;/, ";ml=" f ";", q)!=4) exit 1 }
      if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
      if (b==8 && (sub(/;br=w;/, ";", k)+sub(/;br=w;/, ";", q)!=2)) exit 1
      $1=id; $3=k; $4=q; $7="xq2-" id; print }
    NR==1{print} $1==1504{row=$0; n=split(ids, c, " "); for(i=1;i<=n;i++) cell(c[i])}' $CELLSDIR/p$2/cells.in > $G/cells.in
  [ $(wc -l < $G/cells.in) = $(($(echo $CELLS | wc -w) + 1)) ] || { echo "cells.in: $(wc -l < $G/cells.in) lines"; return 1; }
  $ENGINE retune run --root $TICKS --stage dump-site --cells $G/cells.in --ctx-root ${CTX:-$S/ctx-db} --blocks $BLOCKS --phases $2 --threads ${THREADS:-4} --d0 10000 --marks --dump-fills --no-overlays --crossed-file $S/L$(($1 - 1)).h.tsv $first --timeout-s 3600 --out $G > $G/stdout.json 2> $G/stderr.log ||
    { tail -5 $G/stderr.log; return 1; }
  find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
  echo "grid $2 lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
}
pass() { # <k>
  local p x pids= s=$(date +%s)
  headed $S/L$(($1 - 1)).tsv $S/L$(($1 - 1)).h.tsv
  for p in $GRIDS; do
    one_grid $1 $p & pids="$pids $!"
    [ $(echo $pids | wc -w) -lt ${PAR:-4} ] || { for x in $pids; do wait $x; done; pids=; }
  done
  for x in $pids; do wait $x; done
  wall pass$1
}
splice2() {
  local p f s=$(date +%s) coins=$S/coins2.txt m k
  cut -f1 $S/add1.tsv | sort -u > $coins
  rm -rf $S/pass2; cp -r $S/pass1 $S/pass2
  if [ -s $coins ]; then
    rm -rf $S/ctx2; cp -r $S/ctx-db $S/ctx2
    for m in $S/ctx2/*; do k=${m##*/}; awk -F'\t' 'NR==FNR{c[$1]=1; next} FNR==1 || ($2 in c)' $coins $S/ctx-db/$k/windows.tsv > $m/windows.tsv; done
    CTX=$S/ctx2 OUT=$S/part2 pass 2
    for p in $GRIDS; do
      for f in fills.tsv blow-orders.tsv fills-parts.tsv rr-lots.tsv macd-shape.tsv; do
        [ -f $S/pass1/p$p/$f ] || continue
        awk -F'\t' 'NR==FNR{c[$1]=1; next} FNR==1{at=0; for(i=1;i<=NF;i++) if($i=="coin") at=i; if(!at){print "no coin column: " FILENAME > "/dev/stderr"; exit 1}; seen++; if(seen==1) print; next} seen==1{if(!($at in c)) print; next} {print}' $coins $S/pass1/p$p/$f $S/part2/pass2/p$p/$f > $S/pass2/p$p/$f
      done
    done
  fi
  echo "splice $R ${M:-all}: $(wc -l < $coins) coins rerun"
  wall splice2
}
# version 4's lots at 4 ms here against the stored run's, every column but the cell's and the episode's numbers
lots() { # <file> <cell>
  awk -F'\t' -v c=$2 -v a=$(date -u -d $FROM +%s)000 -v b=$(date -u -d "$TO +1 day" +%s)000 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("cell" in h) || !("ep" in h) || !("t_in_ms" in h)) exit 1; next}
    $h["cell"]==c && $h["t_in_ms"]+0>=a && $h["t_in_ms"]+0<b{r=""; for(i=1;i<=NF;i++) if(i!=h["cell"] && i!=h["ep"] && i!=h["job"]) r=r $i "\t"; print r $h["coin"] "\t" $h["t_in_ms"]}' $1 | sort
}
gate() { # <k>
  local p c bad=0 gone new
  for c in 3504; do for p in $GRIDS; do
    lots $STORED/p$p/fills.tsv $c > $S/g.a; lots $S/pass$1/p$p/fills.tsv $c > $S/g.b
    gone=$(comm -23 $S/g.a $S/g.b | wc -l); new=$(comm -13 $S/g.a $S/g.b | wc -l)
    echo "gate $R $c pass $1 p$p: stored $(wc -l < $S/g.a), here $(wc -l < $S/g.b), stored only $gone, here only $new"
    [ $gone = 0 ] && [ $new = 0 ] || bad=1
  done; done
  [ $bad = 0 ] && echo "gate $R pass $1: EQUAL" || echo "gate $R pass $1: DIFFER"
}
judge() { # <k>
  local O=$S/c$1 s=$(date +%s) id cells=
  mkdir -p $O
  for id in $JUDGED; do case " $CELLS " in *" $id "*) cells="$cells $id:2:-0.05" ;; esac; done
  look() { $LOOK bounce-grid --stage crossed --dir $N --from $FROM --to $TO --runs $S/pass$1/p0 $S/pass$1/p500 $S/pass$1/p250 $S/pass$1/p750 --cell $cells --tape $TICKS --out $O "${@:2}"; }
  look $1 --books $S/books > $O/look.log 2>&1 || { tail -5 $O/look.log; exit 1; }
  local blind=$(awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="beyond_no_picture") at=i; next} {n+=$at} END{print n+0}' $O/counts.tsv)
  # `3811` (the first print, item 4) has sends in hours no stored book holds: counted and said, not fetched
  local need=$(awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="beyond_no_picture") at=i; next} $1!="3811"{n+=$at} END{print n+0}' $O/counts.tsv)
  [ $blind = 0 ] || echo "judge $R ${M:-all}: sends beyond a print without a picture: $blind, outside 3811: $need"
  if [ $need != 0 ]; then
    echo "judge $R ${M:-all}: $blind sends beyond a print have no picture, warming"
    # the moments of the coin-hours the store lacks alone
    find $S/books -mindepth 2 -name '*.*' -printf '%P\n' | sed 's/\.[a-z]*$//' | sort -u > $O/have.txt
    TZ=UTC awk -F'\t' 'NR==FNR{h[$0]=1; next} FNR==1{print; next} !(($1 "/" strftime("%Y-%m-%d-%H", int($2/1000))) in h)' $O/have.txt $O/moments.tsv > $O/moments.new.tsv
    echo "judge $R ${M:-all}: $(($(wc -l < $O/moments.new.tsv) - 1)) moments in hours the store lacks"
    [ $(wc -l < $O/moments.new.tsv) -le 1 ] || {
    $NEW book warm --list $O/moments.new.tsv --store $S/books --warm-min 90 --threads ${THREADS:-6} > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
    look $1 --books $S/books > $O/look.log 2>&1 || { tail -5 $O/look.log; exit 1; }
    echo "judge $R ${M:-all}: still without a picture: $(awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="beyond_no_picture") at=i; next} $at>0{printf "%s:%d ", $1, $at}' $O/counts.tsv)"
    }
  fi
  comm -23 <(grep -v '^#' $O/crossed.tsv | sort -u) $S/L$(($1 - 1)).tsv > $S/add$1.tsv
  sort -u $S/L$(($1 - 1)).tsv $S/add$1.tsv > $S/L$1.tsv
  echo "LIST $R ${M:-all} pass $1: judged $(grep -vc '^#' $O/crossed.tsv || true) refused, new $(wc -l < $S/add$1.tsv)"
  cp $O/counts.tsv $S/counts$1.tsv
  wall judge$1
}
news() {
  local s=$(date +%s) p x y n at yat K=$(cat $S/last)
  rm -rf "${V:?}"; mkdir -p $V
  (cd $V && $NEW book stop-news --run $S/pass$K/p0 $S/pass$K/p500 $S/pass$K/p250 $S/pass$K/p750 $(copies_of) --ticks $TICKS --out sn --threads ${THREADS:-6} > stop-news.tsv)
  for p in $GRIDS; do
    for x in $V/sn/p$p/*.tsv; do
      at=$(column $x); at=${at:-1}; n=${x##*/}
      awk -F'\t' -v c=$at 'NR==1 || substr($c,1,1)=="8"' $x > $x.part; mv $x.part $x
      y=$CHARGE/p$p/$n
      [ "$(head -1 $x)" = "$(head -1 $y)" ] || { echo "header differs: $x $y"; exit 1; }
      yat=$(column $y); yat=${yat:-1}
      awk -F'\t' -v c=$yat -v since=$SINCE 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; t=("t_in_ms" in h) ? h["t_in_ms"] : ("t_blow_ms" in h) ? h["t_blow_ms"] : 0; next} $c=="1504" && (!t || $t+0>=since)' $y >> $x
    done
  done
  wall news
}
variants() { local c f out=; for c in $POSTCELLS; do f=$((10#${c:2:2})); out="$out 8${c:1}:$f:2"; done; echo $out; }
new_moments() { # <exits|sends> in $V: the lines the stored runs' lists of this range lack (their books are in the store)
  local d old=
  for d in $SEEN; do [ ! -f $d/$1.tsv ] || old="$old $d/$1.tsv"; done
  { head -1 $1.tsv; comm -23 <(tail -n +2 $1.tsv | sort -u) <(cat $old | sort -u); } > $1.new.tsv
  # and of those the ones in a coin-hour the store lacks
  find $S/books -mindepth 2 -name '*.*' -printf '%P\n' | sed 's/\.[a-z]*$//' | sort -u > have.txt
  TZ=UTC awk -F'\t' 'NR==FNR{h[$0]=1; next} FNR==1{print; next} !(($1 "/" strftime("%Y-%m-%d-%H", int($2/1000))) in h)' have.txt $1.new.tsv > $1.hours.tsv
  mv $1.hours.tsv $1.new.tsv
  echo "$1: $(($(wc -l < $1.new.tsv) - 1)) moments in hours the store lacks, of $(($(wc -l < $1.tsv) - 1))"
}
walk() {
  local s=$(date +%s) p x pids=
  cd $V
  ln -sfn $S/books store
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/fills.tsv > exits.tsv
  new_moments exits
  $NEW book warm --list exits.new.tsv --store $S/books --warm-min 90 --threads ${THREADS:-6} > warm.tsv 2> warm.err || { tail -20 warm.err; exit 1; }
  awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' sn/p*/blow-orders.tsv > sends.tsv
  new_moments sends
  $NEW book warm --list sends.new.tsv --store $S/books --warm-min 90 --threads ${THREADS:-6} > warm-sends.tsv 2> warm-sends.err || { tail -20 warm-sends.err; exit 1; }
  wall warm; s=$(date +%s)
  $LOOK assembly --range $N $FROM $TO $V 0 0 0 --variants $(variants) --gaps --no-crossing-ok --tape $TICKS --out $V/gaps > gaps.log 2>&1 || { tail -5 gaps.log; exit 1; }
  wall gaps; s=$(date +%s)
  # the new cells alone are walked; the charge pool's lots (cell 1504, nine tenths of the fills) are the stored walk's rows
  local mine= c stored=
  for c in $POSTCELLS; do mine=$mine${mine:+,}8${c:1}; done
  for c in $SEEN; do [ ! -f $c/walk.tsv ] || { stored=$c/walk.tsv; break; }; done
  for p in $GRIDS; do
    $WALK book walk --beyond-after --fills in/p$p/fills.tsv --cells $mine --store store --stored-only $TAPE \
      --stop-at ${STOPS:-0,4,6,8,11,16,100,104,106,108,111,116} --ticks $TICKS --signal "$SIGNAL" \
      --grid-mo $GRIDMO --threads ${WALK_THREADS:-2} --out walk-p$p.tsv > walk-p$p.summary 2> walk-p$p.err &
    pids="$pids $!"
    # a walk holds 2 GB and more: two grids at a time
    [ $(echo $pids | wc -w) -lt ${WALK_PAR:-2} ] || { for x in $pids; do wait $x || { tail -n 5 walk-p*.err; exit 1; }; done; pids=; }
  done
  for x in $pids; do wait $x || { tail -n 5 walk-p*.err; exit 1; }; done
  head -1 walk-p0.tsv > walk.tsv
  for p in $GRIDS; do
    [ "$(head -1 walk-p$p.tsv)" = "$(head -1 walk.tsv)" ] || { echo "walk headers differ: p$p"; exit 1; }
    tail -n +2 walk-p$p.tsv >> walk.tsv; rm walk-p$p.tsv
  done
  # the stored walk holds more exit delays: its columns are taken by name, in this walk's order
  head -1 walk.tsv > walk.head
  awk -F'\t' 'BEGIN{OFS="\t"} NR==FNR{n=split($0,want,"\t"); next} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; for(i=1;i<=n;i++) if(!(want[i] in h)){print "stored walk lacks " want[i] > "/dev/stderr"; exit 1}; next} $2=="1504"{r=$(h[want[1]]); for(i=2;i<=n;i++) r=r OFS $(h[want[i]]); print r}' walk.head $stored >> walk.tsv
  wc -l walk.tsv; wall walk
}
quotes() {
  local s=$(date +%s) c ids= stops= f
  for c in $POSTCELLS; do
    [ ${c:1:1} = 7 ] && continue
    ids=$ids${ids:+,}8${c:1}
  done
  mkdir -p $S/q; cd $V
  $QWALK book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv \
    --cells $ids --store store --stored-only $TAPE --stop-at ${QSTOPS:-4,8,11,16} --ticks $TICKS --signal "$SIGNAL" --grid-mo $GRIDMO --threads ${WALK_THREADS:-6} \
    --out $S/q/walk.tsv --quotes $S/q/quotes.tsv > $S/q/quotes.summary 2> $S/q/quotes.err || { tail -5 $S/q/quotes.err; exit 1; }
  rm -f $S/q/walk.tsv
  wc -l $S/q/quotes.tsv; wall quotes
}
# <exit clock> <cell of version 4>:<cell of the sticks> <name>
one_dump() {
  local s=$(date +%s)
  rm -rf $S/t/$3; mkdir -p $S/t/$3
  # the reader that knows `double-dump` is the later build; the judge's and the gaps' stay the range's own
  $BUILD/bin/alpha-look assembly --range $N $FROM $TO $V 0 0 0 --second-range $N $FROM $TO $V 0 0 0 --sticks double-dump --stick-cells $1:$2 \
    --quotes $S/q/quotes.tsv --tape $TICKS --threads ${THREADS:-4} --out $S/t/$3 > $S/t/$3.log 2>&1 || { tail -20 $S/t/$3.log; return 1; }
  wall dump-$3
}
dump() {
  local x pids=
  while read -r clock pair name; do
    case " $POSTCELLS " in *" 3${pair:1:1}${pair:2:2} "*) one_dump $clock $pair $name & pids="$pids $!" ;; esac
  done <<<"${DUMPS:-$'4 8504:8704 e4x4\n8 8511:8711 e11x8\n4 8511:8711 e11x4\n8 8504:8704 e4x8\n8 8516:8716 e16x8'}"
  for x in $pids; do wait $x; done
}
# the passes of `queue-exact-year.sh` leave the post stages to `queue-exact-post.sh` (`POSTNOW=1`): the walk needs memory of its own
if [ "${1:-}" = news ] && [ -z "${POSTNOW:-}" ]; then echo "post left to queue-exact-post.sh: $R ${M:-all}"; exit 0; fi
# judge2 only reports what pass 2 left unjudged; the stored rule makes no third pass under a tenth (October: 11 of 305)
if [ "${1:-}" = judge2 ] && [ -z "${JUDGE2:-}" ]; then echo "judge2 skipped $R ${M:-all}"; exit 0; fi
for STAGE in "$@"; do
  case $STAGE in
    pass*) pass ${STAGE#pass}; echo ${STAGE#pass} > $S/last ;;
    gate*) gate ${STAGE#gate} ;;
    judge*) judge ${STAGE#judge} ;;
    *) $STAGE ;;
  esac
done
echo DONE $R ${M:-all} "$@"
