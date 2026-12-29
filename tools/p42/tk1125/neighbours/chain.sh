#!/bin/bash
# Glue: TK-1125 H-638 / H-636 (`kb/task/TK-1125/neighbours.md`), on srv: H-621's chain (`post-only/{srv,final}.sh`, the way
# `delay-tail/srv7.sh` runs it) on named cells: engine pass, crossed list, second pass, news, gaps, warm, walk, the reader
# `assembly --brake --brake-cell`. The stored pass's binaries and book stores are read and copied only. Computes nothing.
# usage: chain.sh <feb|d23|tops> <range>...   range: feb (set feb) | oct | fj
#   systemd-run --unit=tk1125-tops-<x> --collect -p MemoryMax=14G -p Nice=10 -p EnvironmentFile=/root/.chft.env -p Restart=on-failure
#     -p RestartSec=180 -p StartLimitIntervalSec=7200 -p StartLimitBurst=15 bash -c 'bash chain.sh ... >> log 2>&1'
set -euo pipefail
export LC_ALL=C
SET=$1; shift
PO=/tmp/tk1125-po; T=${T:-/dev/shm/tk1125-tops}; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store; ND=/data/tk1125/newdays
# the stored pass's two binaries, read where they are; the reader is this branch's build, copied to $T/bin
ENGINE=$PO/bin/alpha-wickentry; LOOK=$PO/bin/alpha-look; NEW=$ND/alpha-wickentry.b48be59a; READER=$T/bin/alpha-look
GRIDS="0 500 250 750"; OUT=$T/$SET; P=$OUT/log; mkdir -p $P; rm -f $P/waiting
# cell ids: 25xx = version 1's order (the live twin), 91xx = version 4's (near limit); 71xx = 91xx with the news (the reader's)
case $SET in
  feb) CELLS="2504 9101"; FLIGHTS="4" ;;
  d23) CELLS="2502 9102 2503 9103"; FLIGHTS="2 3" ;;
  tops) CELLS="2504 9101 9115 9135 9181 9182 9130 9140"; FLIGHTS="4" ;;
  *) echo "set: feb | d23 | tops"; exit 2 ;;
esac
flight_of() { case $1 in 2502|9102) echo 2 ;; 2503|9103) echo 3 ;; *) echo 4 ;; esac; }
# the key a variant changes: from>to
edit_of() {
  case $1 in
    9115) echo ';rs=0.25;>;rs=0.15;' ;; 9135) echo ';rs=0.25;>;rs=0.35;' ;;
    9181) echo ';mf=12;ms=104;mg=42;>;mf=8;ms=70;mg=28;' ;; 9182) echo ';mf=12;ms=104;mg=42;>;mf=18;ms=156;mg=63;' ;;
    9130) echo ';be=5;>;be=5;bw=300;' ;; 9140) echo ';be=5;>;be=5;bw=3000;' ;;
    *) echo '' ;;
  esac
}
range() {
  case $1 in
    feb) N=$ND/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-02-28; SRC=fj; BLOCKS=2026-02:2026-02-01:2026-02-28 ;;
    fj) N=$ND/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31; SRC=fj
      BLOCKS=2026-02:2026-02-01:2026-02-28,2026-03:2026-03-01:2026-03-31,2026-04:2026-04-01:2026-04-30,2026-05:2026-05-01:2026-05-31,2026-06:2026-06-01:2026-06-30,2026-07:2026-07-01:2026-07-31 ;;
    oct) N=$ND/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18; SRC=oct
      BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 ;;
    *) echo "range: feb | fj | oct"; exit 2 ;;
  esac
  S=$OUT/$1; mkdir -p $S
}
wall() { echo "wall $SET $R $1 $(( $(date +%s) - s )) s" | tee -a $P/wall.tsv; }
room() {
  [ "$(df --output=avail -BM /dev/shm | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /dev/shm"; exit 1; }
  # a heavy step starts with 11 GB available (others build beside us); it waits for that, it does not crowd them
  local w=0
  touch $P/waiting
  while [ "$(awk '/MemAvailable/{print int($2/1024)}' /proc/meminfo)" -lt 11000 ]; do
    [ $w = 0 ] && echo "waits for RAM $(date -u +%T)"; w=1; sleep 20
  done
  rm -f $P/waiting
}
UNIT=$(basename "$(cut -d: -f3 /proc/$$/cgroup)"); case $UNIT in tk1125-tops-*.service) ;; *) echo "run it as a unit tk1125-tops-*, not $UNIT"; exit 2 ;; esac
# available RAM is watched while the chain runs: under 6 GB the chain stops itself
( while sleep 5; do
    a=$(awk '/MemAvailable/{print int($2/1024)}' /proc/meminfo); echo "$(date -u +%T) $a" >> $P/ram.tsv
    # killed, not stopped: the unit is started again after RestartSec and resumes at what is not done
    [ $a -ge 6000 ] || [ -f $P/waiting ] || { echo "STOP: available RAM $a MB"; systemctl kill -s SIGKILL "$UNIT"; exit; }
  done ) & WATCH=$!
trap 'kill $WATCH 2>/dev/null || true' EXIT

engine() { # [crossed file]
  local crossed=${1:-} p G a b
  . $A/engine-lock.sh
  s0=$(date +%s); PRIORITY=research P42_LOCKPY=$A/engine_lock.py LOCK_WAIT=36000 p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T) after $(( $(date +%s) - s0 )) s"
  for p in $GRIDS; do
    G=$S/run${crossed:+b}/p$p; mkdir -p $G
    local mark=$G/done-first; [ -z "$crossed" ] || mark=$G/done-${crossed##*/}
    [ -f $mark ] && continue
    rm -f $G/done-*; room; s=$(date +%s)
    local spec=; for c in $CELLS; do spec="$spec$c|$(flight_of $c)|$(edit_of $c) "; done
    awk -F'\t' -v spec="$spec" -v gate="${crossed:+no}" 'BEGIN{OFS="\t"}
      function swap(x, from, to,   i) { i=index(x, from); if (!i) exit 3; return substr(x,1,i-1) to substr(x,i+length(from)) }
      function cell(id, f, edit,   k, q, e) { $0=row; k=$3; q=$4
        if (substr(id,1,1)=="9") { k=swap(k,";bb=2;",";bo=-0.05;bb=2;"); q=swap(q,";bb=2;",";bo=-0.05;bb=2;") }
        if (f!=4) { k=swap(swap(k,";bf=4;",";bf=" f ";"),";ml=4;",";ml=" f ";"); q=swap(swap(q,";bf=4;",";bf=" f ";"),";ml=4;",";ml=" f ";") }
        k=swap(k,";bx=2;",";bx=4;"); q=swap(q,";bx=2;",";bx=4;")
        if (edit!="") { split(edit,e,">"); k=swap(k,e[1],e[2]); q=swap(q,e[1],e[2]) }
        $1=id; $3=k; $4=q; $7="nb-" id; print }
      NR==1{print} $1==1504{row=$0; if (gate=="") print row; n=split(spec, c, " "); for(i=1;i<=n;i++){split(c[i],w,"|"); cell(w[1], w[2], w[3])}}' $N/run/p$p/cells.in > $G/cells.in
    local want=$(( $(echo $CELLS | wc -w) + 1 )); [ -z "$crossed" ] && want=$(( want + 1 ))
    [ $(wc -l < $G/cells.in) = $want ] || { echo "cells.in: $(wc -l < $G/cells.in) lines, not $want"; exit 1; }
    $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays $([ -n "$crossed" ] && echo "--crossed-file $crossed" ) --timeout-s 3600 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall engine${crossed:+b}-p$p
    if [ -z "$crossed" ]; then
      # the range's own stored 1504; February alone has no stored run of its own: its lots are compared after the walk
      if [ $R != feb ]; then
        a=$(awk -F'\t' 'NR==1||$1==1504' $G/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' 'NR==1||$1==1504' $N/run/p$p/fills.tsv | md5sum | cut -c1-32)
        echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER)"
        [ $a = $b ] || exit 1
      fi
    fi
    echo "grid $p lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
    touch $mark
  done
  p42_lock_release; exec 9>&-
}
list() { # [b]
  local cells= c n O=$S/crossed B=$T/books-$R RUNDIR=$S/run${1:-}
  # a cell that differs in the exit alone is left out when every send of its pass is a send of 9101 (checked on each pass)
  sends() { awk -F'\t' -v c=$1 'FNR>1 && $1==c && $9>0 {print $4"\t"$9"\t"$5"\t"$12}' $RUNDIR/p*/blow-orders.tsv | sort -u; }
  for c in $CELLS; do
    case $c in
      9115|9135|9181|9182)
        n=$(comm -23 <(sends $c) <(sends 9101) | wc -l); echo "sends of $c beyond 9101's: $n of $(sends $c | wc -l)"
        [ $n != 0 ] || continue ;;
    esac
    case $c in 9*) cells="$cells $c:2:-0.05" ;; *) cells="$cells $c:2:0" ;; esac
  done
  mkdir -p $O; room; s=$(date +%s)
  [ -d $B ] || cp -a $PO/$SRC/books $B
  look() { $LOOK bounce-grid --stage crossed --dir $N --from $FROM --to $TO --runs $RUNDIR/p0 $RUNDIR/p500 $RUNDIR/p250 $RUNDIR/p750 --cell $cells --tape $TICKS --out $O "$@"; }
  look > $O/look1.log
  $NEW book warm --list $O/moments.tsv --store $B --warm-min 90 --threads 6 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
  cat $O/warm.tsv
  look --books $B
  wc -l $O/crossed.tsv
  wall crossed${1:-}
}
split_run() { # <from dir> <to dir> <cell:as ...>: the rows of these cells, renamed, of every tsv of a run
  local from=$1 to=$2 p f at; shift 2
  for p in $GRIDS; do
    mkdir -p $to/p$p
    for f in $from/p$p/*.tsv; do
      at=$(head -1 $f | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
      awk -F'\t' -v c=$at -v k="$*" 'BEGIN{OFS="\t"; n=split(k,x," "); for(i=1;i<=n;i++){split(x[i],y,":"); as[y[1]]=(y[2]==""?y[1]:y[2])}}
        NR==1{print; next} ($c in as){if(as[$c]!=$c) $c=as[$c]; print}' $f > $to/p$p/${f##*/}
    done
  done
}
# one work directory a delay: cell 1504 (the live cell of the repaired rule at 4 ms, it charges an exit without a book) and the
# delay's near cells with the news
news() {
  local f c p x src copies kept D
  s=$(date +%s)
  for f in $FLIGHTS; do
    D=$S/ms$f; mkdir -p $D; room
    src=; copies=; kept=1504
    for c in $CELLS; do
      [ $(flight_of $c) = $f ] || continue
      case $c in 9*) x=71${c:2}; src="$src $c"; copies="$copies --cell $x:$c:$f:$f"; kept="$kept $x" ;; esac
    done
    if [ $SET = d23 ]; then split_run $S/runb $D/run $src; else split_run $S/runb $D/run 2504:1504 $src; fi
    ( cd $D && $NEW book stop-news --run run/p0 run/p500 run/p250 run/p750 $copies --ticks $TICKS --out sn --threads 6 > stop-news.tsv )
    for p in $GRIDS; do
      for x in $D/sn/p$p/*.tsv; do
        at=$(head -1 $x | awk -F'\t' '{for(i=1;i<=NF;i++) if($i=="cell"){print i; exit}}'); at=${at:-1}
        awk -F'\t' -v c=$at -v k="$kept" 'BEGIN{n=split(k,y," "); for(i=1;i<=n;i++) keep[y[i]]=1} NR==1 || ($c in keep)' $x > $x.part; mv $x.part $x
        if [ $SET = d23 ]; then
          # the stored 4 ms live cell of the same rule, as `post-only/charge8.sh` adds it to the 8 ms cell
          src=$PO/$SRC/new4/sn/p$p/${x##*/}
          [ "$(head -1 $x)" = "$(head -1 $src)" ] || { echo "header differs $R p$p ${x##*/}"; exit 1; }
          awk -F'\t' -v c=$at 'NR>1 && $c==1504' $src >> $x
        fi
      done
    done
  done
  wall news
}
walk() {
  local f c v D B=$T/store-$R pids= stops
  [ -d $B ] || { room; cp -a $PO/$SRC/new4/store $B; }
  s=$(date +%s)
  for f in $FLIGHTS; do
    D=$S/ms$f; ln -sfn $B $D/store
    v="1504:4:2"; for c in $CELLS; do [ $(flight_of $c) = $f ] && case $c in 9*) v="$v 71${c:2}:$f:2" ;; esac; done
    $READER assembly --range $N $FROM $TO $D 0 0 0 --gaps --no-crossing-ok --variants $v --tape $TICKS --out $D/gaps > $D/gaps.log 2>&1 || { tail -5 $D/gaps.log; exit 1; }
    # a stopped lot without a crossing print gets a gap of 0 (its later-sale columns count from its exit): named and counted
    grep -E "^no_crossing|no_crossing [1-9]" $D/gaps.log || true
    awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("coin" in h) || !("t_out_ms" in h)) exit 1; next} {k=$h["coin"] OFS $h["t_out_ms"]; if(!(k in seen)){seen[k]=1; print k}}' $D/sn/p*/fills.tsv > $D/exits.tsv
    $NEW book warm --list $D/exits.tsv --store $B --warm-min 90 --threads 6 > $D/warm.tsv 2> $D/warm.err || { tail -20 $D/warm.err; exit 1; }
    awk -F'\t' 'BEGIN{OFS="\t"; print "coin\tms"} FNR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("t_order_ms" in h) || !("gone" in h)) exit 1; next} $h["gone"]=="filled"{k=$h["coin"] OFS $h["t_order_ms"]; if(!(k in seen)){seen[k]=1; print k}}' $D/sn/p*/blow-orders.tsv > $D/sends.tsv
    $NEW book warm --list $D/sends.tsv --store $B --warm-min 90 --threads 6 > $D/warm-sends.tsv 2> $D/warm-sends.err || { tail -20 $D/warm-sends.err; exit 1; }
    cat $D/warm.tsv $D/warm-sends.tsv
  done
  wall warm; room; s=$(date +%s)
  local threads=6; [ $(echo $FLIGHTS | wc -w) = 1 ] || threads=4
  # the delays' walks side by side
  for f in $FLIGHTS; do
    D=$S/ms$f
    case $f in 4) stops=0,4,8,16,108,116,132 ;; 2) stops=0,2,4,104,108 ;; 3) stops=0,3,6,106,112 ;; esac
    ( cd $D && $NEW book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store store --stored-only \
      --stop-at $stops --ticks $TICKS --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=$f;mt=2;mf=12;ms=104;mg=42" \
      --grid-mo 0:125,250:187,500:0,750:62 --threads $threads --out walk.tsv > walk.summary 2> walk.err || { tail -20 walk.err; exit 1; } ) &
    pids="$pids $!"
  done
  for v in $pids; do wait $v; done
  wall walk
}
reads() {
  local f c D
  s=$(date +%s); room
  for f in $FLIGHTS; do
    D=$S/ms$f
    for c in $CELLS; do
      [ $(flight_of $c) = $f ] || continue
      case $c in 9*) c=71${c:2} ;; *) continue ;; esac
      [ -f $D/read-$c/cell-rows.tsv ] && continue
      mkdir -p $D/read-$c
      $READER assembly --brake --brake-cell $f:$c --range $N $FROM $TO $D 0 0 0 --slow-range $N $FROM $TO $D 0 0 0 --tape $TICKS --threads 4 --out $D/read-$c > $D/read-$c/run.log 2>&1 ||
        { tail -20 $D/read-$c/run.log; exit 1; }
    done
  done
  wall read
}

t0=$(date +%s)
for R in "$@"; do
  range $R
  # a stage done is not run again (a stopped chain resumed)
  if [ ! -f $S/list1.tsv ]; then engine; list; cp $S/crossed/counts.tsv $P/counts1-$R.tsv; cp $S/crossed/crossed.tsv $S/list1.tsv; fi
  if [ ! -f $S/passes.done ]; then
    engine $S/list1.tsv; list b; cp $S/crossed/counts.tsv $P/counts2-$R.tsv; cp $S/crossed/crossed.tsv $S/list2.tsv
    n=$(grep -vc '^#' $S/list1.tsv); new=$(comm -13 <(sort $S/list1.tsv) <(sort $S/list2.tsv) | wc -l)
    echo "NEW-SENDS $R: list $n, second pass new $new"
    if [ $((new * 10)) -gt $n ]; then
      sort -u $S/list1.tsv $S/list2.tsv > $S/list3.tsv
      engine $S/list3.tsv; list b; cp $S/crossed/counts.tsv $P/counts3-$R.tsv
      echo "NEW-SENDS $R: third pass new $(comm -13 <(sort $S/list3.tsv) <(sort $S/crossed/crossed.tsv) | wc -l)"
    fi
    touch $S/passes.done
  fi
  [ -f $S/news.done ] || { news; touch $S/news.done; }
  [ -f $S/walk.done ] || { walk; touch $S/walk.done; }
  reads
  echo "RANGE-DONE $R"
done
echo "wall $SET all chain $(( $(date +%s) - t0 )) s" | tee -a $P/wall.tsv
echo CHAIN-DONE
