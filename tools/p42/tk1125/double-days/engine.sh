#!/bin/bash
# Glue: TK-1125 В-402 (`kb/task/TK-1125/double-days.md`), the engine passes on srv. Computes nothing: the engine and the judge do.
# Blocks: dec = 19 - 29 December (context and tick store of the 29.12 day run), as = August - September (`/data/tk1125/augsep`).
# Cells: 3503 / 3504 = version 4 at 3 / 4 ms (3504 the gate), 3703 / 3704 = the same with `be=3` (S). Each block starts from the
# crossed list of its stored run; the other cells' own sends are judged here, up to three passes. After pass 1 and after the last
# pass version 4's 4 ms lots are compared with the stored ones lot by lot; a difference stops the run.
# The 6 / 8 ms tables (`fast-rows.md`) take a second pass of their own: cells 3506 / 3508 / 3706 / 3708 beside 3504 for the gate,
# the list starting from the 3 / 4 ms pass's last one:
#   W=/tmp/tk1125-dd/f68 CELLS="3504 3506 3508 3706 3708" JUDGED="3506 3508 3706 3708" FLIGHTS="4 6 8" FROM_LIST=/tmp/tk1125-dd
# usage: engine.sh <dec|as>...   (a systemd-run unit with -p EnvironmentFile=/root/.chft.env: `book warm` reads the data key)
set -euo pipefail
export LC_ALL=C
W=${W:-/tmp/tk1125-dd}; A=/data/tk1125/all-coins; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
ENGINE=/tmp/tk1125-ss/bin/alpha-wickentry
. "$(dirname "$0")/../new-day/days.sh"
CELLSDIR=/data/tk1125/newdays/2026-10-01_2026-12-18-warm/run; DAY=${DAY:-/dev/shm/tk1125-day29}; AS=/data/tk1125/augsep
# the `dec` block ends on LAST (a later day run: its DAY and the programs of BUILD)
LAST=${LAST:-2026-12-29}; BUILD=${BUILD:-/dev/shm/tk1125-dec29}
EXAM=/tmp/tk1125-exam2
GRIDS="0 500 250 750"
CELLS=${CELLS:-"3503 3504 3703 3704"}
JUDGED=${JUDGED:-"3503 3703 3704"}
FLIGHTS=${FLIGHTS:-"3 4"}
NEED_GB=${NEED_GB:-8}
mkdir -p $W
block() {
  R=$1
  case $R in
    dec) N=$DAY/range; TICKS=$DAY/store; FROM=${DD_FROM:-2026-12-19}; TO=$LAST; BLOCKS=$(month_blocks $FROM $LAST)
      LOOK=$BUILD/bin/alpha-look; QUOTES=$DAY/pass/all/store; LIST=$DAY/pass/list1.tsv
      STORED=$DAY/pass/$(cat $DAY/pass/last); SINCE=${DD_SINCE:-1797638400000} ;;
    as) N=$AS; TICKS=/data/p42-tk599/tick-store; FROM=2026-08-01; TO=2026-09-30
      BLOCKS=2026-08:2026-08-01:2026-08-31,2026-09:2026-09-01:2026-09-30
      LOOK=$EXAM/bin/alpha-look; QUOTES=$EXAM/B/new/store; LIST=$EXAM/B/list3.tsv
      STORED=$AS/sealed-final/run3; SINCE=0 ;;
    *) echo "block dec|as"; exit 2 ;;
  esac
  S=$W/$R; mkdir -p $S
}
wall() { echo "wall $R $1 $(( $(date +%s) - s )) s"; }
ram() {
  local n=0
  while [ "$(free -g | awk '/^Mem/{print $7}')" -lt $NEED_GB ]; do [ $((n % 10)) != 0 ] || echo "waiting for $NEED_GB GB of RAM $(date -u +%T)"; n=$((n + 1)); sleep 30; done
}
room() { [ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 3000 ] || { echo "STOP: under 3000 MB on /tmp"; exit 1; }; }
# the list with its header lines: what days and flights it was judged at
headed() { { local f; for f in $FLIGHTS; do printf '#\t%s\t%s\t%s\n' $FROM $TO $f; done; grep -v '^#' $1 || true; } > $2; }
pass() { # <k>
  local first=; [ $1 != 1 ] || first=--crossed-first-pass
  headed $S/L$(($1 - 1)).tsv $S/L$(($1 - 1)).h.tsv
  local p G s
  for p in $GRIDS; do
    ram; room; G=$S/pass$1/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' -v ids="$CELLS" 'BEGIN{OFS="\t"}
      function cell(id,   b, f, k, q) { $0=row; k=$3; q=$4; b=substr(id,2,1); f=substr(id,3,2)+0
        if (sub(/;bb=2;/, ";bo=-0.05;bb=2;", k)+sub(/;bb=2;/, ";bo=-0.05;bb=2;", q)!=2) exit 1
        if (b==7 && sub(/;be=5;/, ";be=3;", k)+sub(/;be=5;/, ";be=3;", q)!=2) exit 1
        if (f!=4) { if (sub(/;bf=4;/, ";bf=" f ";", k)+sub(/;ml=4;/, ";ml=" f ";", k)+sub(/;bf=4;/, ";bf=" f ";", q)+sub(/;ml=4;/, ";ml=" f ";", q)!=4) exit 1 }
        if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
        $1=id; $3=k; $4=q; $7="dd-" id; print }
      NR==1{print} $1==1504{row=$0; n=split(ids, c, " "); for(i=1;i<=n;i++) cell(c[i])}' $CELLSDIR/p$p/cells.in > $G/cells.in
    [ $(wc -l < $G/cells.in) = $(($(echo $CELLS | wc -w) + 1)) ] || { echo "cells.in: $(wc -l < $G/cells.in) lines"; exit 1; }
    $ENGINE retune run --root $TICKS --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads ${THREADS:-8} --d0 10000 --marks --dump-fills --no-overlays --crossed-file $S/L$(($1 - 1)).h.tsv $first --timeout-s 3600 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall pass$1-p$p
    echo "grid $p lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
  done
}
# version 4's lots at 4 ms: cell 3504 here = cell 9101 of the stored run, by every column but the cell's and the episode's numbers
lots() { # <file> <cell> <since>
  awk -F'\t' -v c=$2 -v since=$3 'NR==1{for(i=1;i<=NF;i++) h[$i]=i; if(!("cell" in h) || !("ep" in h) || !("t_in_ms" in h)) exit 1; next}
    $h["cell"]==c && $h["t_in_ms"]+0>=since{r=""; for(i=1;i<=NF;i++) if(i!=h["cell"] && i!=h["ep"] && i!=h["job"]) r=r $i "\t"; print r $h["coin"] "\t" $h["t_in_ms"]}' $1 | sort
}
gate() { # <k>
  local p bad=0 gone new
  for p in $GRIDS; do
    lots $STORED/p$p/fills.tsv 9101 $SINCE > $S/g.a; lots $S/pass$1/p$p/fills.tsv 3504 $SINCE > $S/g.b
    gone=$(comm -23 $S/g.a $S/g.b | wc -l); new=$(comm -13 $S/g.a $S/g.b | wc -l)
    echo "gate $R pass $1 p$p: stored $(wc -l < $S/g.a), here $(wc -l < $S/g.b), stored only $gone, here only $new"
    [ $gone = 0 ] && [ $new = 0 ] || { bad=1; comm -3 $S/g.a $S/g.b | awk -F'\t' '{print ($1=="" ? "here only" : "stored only"), $(NF-1), $NF}' | head -20; }
  done
  [ $bad = 0 ] || { echo "STOP: gate $R DIFFER"; exit 3; }
  echo "gate $R pass $1: EQUAL"
}
judge() { # <k>
  local O=$S/c$1 B=$S/books s=$(date +%s); mkdir -p $O
  [ -d $B ] || cp -as $QUOTES $B
  room
  local cells=; for id in $JUDGED; do cells="$cells $id:2:-0.05"; done
  look() { $LOOK bounce-grid --stage crossed --dir $N --from $FROM --to $TO --runs $S/pass$1/p0 $S/pass$1/p500 $S/pass$1/p250 $S/pass$1/p750 --cell $cells --tape $TICKS --out $O "${@:2}"; }
  look $1 > $O/look1.log 2>&1 || { tail -5 $O/look1.log; exit 1; }
  ram; $NEW book warm --list $O/moments.tsv --store $B --warm-min 90 --threads ${THREADS:-6} > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
  look $1 --books $B > $O/look2.log 2>&1 || { tail -5 $O/look2.log; exit 1; }
  cat $O/counts.tsv
  wall judge-c$1
}
locked() {
  . $A/engine-lock.sh
  PRIORITY=research LOCK_WAIT=28800 P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  "$@"
  p42_lock_release; exec 9>&-
  echo "lock released $(date -u +%T)"
}
for R in "$@"; do
  block $R
  [ -z "${FROM_LIST:-}" ] || LIST=$FROM_LIST/$R/L2.tsv
  grep -v '^#' $LIST | sort -u > $S/L0.tsv
  echo "$R list 0: $(wc -l < $S/L0.tsv) refused sends from $LIST"
  third=
  for k in 1 2 3; do
    # a pass already made is not made again (a restart after a stopped judge)
    [ -f $S/pass$k.done ] || { locked pass $k; touch $S/pass$k.done; }
    [ $k != 1 ] || gate 1
    judge $k
    comm -23 <(grep -v '^#' $S/c$k/crossed.tsv | sort -u) $S/L$((k - 1)).tsv > $S/add$k.tsv
    sort -u $S/L$((k - 1)).tsv $S/add$k.tsv > $S/L$k.tsv
    new=$(wc -l < $S/add$k.tsv); n=$(grep -vc '^#' $S/c1/crossed.tsv || true)
    echo "LIST $R pass $k: judged $(grep -vc '^#' $S/c$k/crossed.tsv || true) refused, new $new, first list $n"
    [ $k -lt 2 ] || [ $((new * 10)) -le $n ] || third=yes
    [ $k -lt 2 ] || [ -n "$third" ] || break
    [ $k != 3 ] || break
  done
  gate $k
  echo $k > $S/last; echo "ENGINE-DONE $R"
done
