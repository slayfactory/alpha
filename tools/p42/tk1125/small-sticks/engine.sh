#!/bin/bash
# Glue: TK-1125 H-633 (`kb/task/TK-1125/small-sticks.md`), the engine passes on srv. Computes nothing: the engine and the judge do.
# Cells: 3504 = version 4's cell at 4 ms (the gate, H-623's), 3704 / 3706 / 3708 = the same with `be=3` at 4, 6, 8 ms (S). The crossed
# list = H-623's last one (with its header lines written again) + the sends of the S cells judged here, up to three passes.
# <bin> = a directory with alpha-wickentry of master and alpha-look (H-623's). usage: engine.sh <bin>  (a systemd-run unit with
# -p EnvironmentFile=/root/.chft.env: `book warm` reads the data key)
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-ss; ES=/tmp/tk1125-es; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store
BIN=${1:?usage: engine.sh <dir with alpha-wickentry and alpha-look>}
ENGINE=$BIN/alpha-wickentry; LOOK=$BIN/alpha-look; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
GRIDS="0 500 250 750"
CELLS="3504 3704 3706 3708"
SCELLS="3704 3706 3708"
mkdir -p $W
range() {
  R=$1
  case $R in
    fj) N=/data/tk1125/newdays/2026-02-01_2026-07-31; FROM=2026-02-01; TO=2026-07-31
      BLOCKS=2026-02:2026-02-01:2026-02-28,2026-03:2026-03-01:2026-03-31,2026-04:2026-04-01:2026-04-30,2026-05:2026-05-01:2026-05-31,2026-06:2026-06-01:2026-06-30,2026-07:2026-07-01:2026-07-31 ;;
    oct) N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm; FROM=2026-10-01; TO=2026-12-18
      BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18 ;;
  esac
  S=$W/$R; mkdir -p $S
}
room() { [ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 4000 ] || { echo "STOP: under 4000 MB on /tmp"; exit 1; }; }
wall() { echo "wall $R $1 $(( $(date +%s) - s )) s"; }
# the list with its header lines: what days and flights it was judged at
headed() { range $1; { printf '#\t%s\t%s\t%s\n' $FROM $TO 4 $FROM $TO 6 $FROM $TO 8; cat $2; } > $3; }
# `pass <range> <k>`: every cell, four grids, into $S/pass<k>, with the list $W/<range>-L<k-1>.tsv
pass() {
  range $1
  local first=; [ $2 != 1 ] || first=--crossed-first-pass
  headed $1 $W/$1-L$(($2 - 1)).tsv $W/$1-L$(($2 - 1)).h.tsv
  for p in $GRIDS; do
    room; G=$S/pass$2/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' -v ids="$CELLS" 'BEGIN{OFS="\t"}
      function cell(id,   b, f, k, q) { $0=row; k=$3; q=$4; b=substr(id,2,1); f=substr(id,3,2)+0
        if (sub(/;bb=2;/, ";bo=-0.05;bb=2;", k)+sub(/;bb=2;/, ";bo=-0.05;bb=2;", q)!=2) exit 1
        if (b==7 && sub(/;be=5;/, ";be=3;", k)+sub(/;be=5;/, ";be=3;", q)!=2) exit 1
        if (f!=4) { if (sub(/;bf=4;/, ";bf=" f ";", k)+sub(/;ml=4;/, ";ml=" f ";", k)+sub(/;bf=4;/, ";bf=" f ";", q)+sub(/;ml=4;/, ";ml=" f ";", q)!=4) exit 1 }
        if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
        $1=id; $3=k; $4=q; $7="ss-" id; print }
      NR==1{print} $1==1504{row=$0; n=split(ids, c, " "); for(i=1;i<=n;i++) cell(c[i])}' $N/run/p$p/cells.in > $G/cells.in
    [ $(wc -l < $G/cells.in) = 5 ] || { echo "cells.in: $(wc -l < $G/cells.in) lines"; exit 1; }
    $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --crossed-file $W/$1-L$(($2 - 1)).h.tsv $first --timeout-s 3600 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall pass$2-p$p
    echo "grid $p lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
  done
}
# `judge <range> <k>`: the crossed sends of the S cells of pass k into $S/c<k>/crossed.tsv
judge() {
  range $1; local O=$S/c$2 B=$S/books s=$(date +%s); mkdir -p $O
  [ -d $B ] || cp -a /dev/shm/tk1125-assembly/$R/store $B
  room
  local cells=; for id in $SCELLS; do cells="$cells $id:2:-0.05"; done
  look() { $LOOK bounce-grid --stage crossed --dir $N --from $FROM --to $TO --runs $S/pass$2/p0 $S/pass$2/p500 $S/pass$2/p250 $S/pass$2/p750 --cell $cells --tape $TICKS --out $O "${@:3}"; }
  look $1 $2 > $O/look1.log
  $NEW book warm --list $O/moments.tsv --store $B --warm-min 90 --threads 6 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
  look $1 $2 --books $B > $O/look2.log
  cat $O/counts.tsv
  wall judge-c$2
}
locked() {
  . $A/engine-lock.sh
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  "$@"
  p42_lock_release; exec 9>&-
  echo "lock released $(date -u +%T)"
}
both() { pass oct $1; pass fj $1; }
for R in oct fj; do sort -u $ES/$R-L2.tsv > $W/$R-L0.tsv; done
third=
for k in 1 2 3; do
  # a pass already made is not made again (a restart after a stopped judge)
  [ -f $W/pass$k.done ] || { locked both $k; touch $W/pass$k.done; }
  for R in oct fj; do
    judge $R $k
    range $R
    comm -23 <(sort $S/c$k/crossed.tsv) <(sort $W/$R-L$((k - 1)).tsv) > $W/$R-add$k.tsv
    sort -u $W/$R-L$((k - 1)).tsv $W/$R-add$k.tsv > $W/$R-L$k.tsv
    new=$(wc -l < $W/$R-add$k.tsv); first=$(wc -l < $S/c1/crossed.tsv)
    echo "LIST $R pass $k: judged $(wc -l < $S/c$k/crossed.tsv) refused, new $new, first list $first"
    [ $k -lt 2 ] || [ $((new * 10)) -le $first ] || third=yes
  done
  [ $k -lt 2 ] || [ -n "$third" ] || break
done
echo "LAST-PASS $k" | tee $W/last
echo CHAIN-DONE
