#!/bin/bash
# Glue: TK-1125 H-623 (`kb/task/TK-1125/earlier-send.md`), the engine passes on srv. Computes nothing: the engine and the reader do.
# <bin> = a directory with alpha-wickentry and alpha-look of the engine with the H-621 guard (master, H-621 @ dc98a94cd or later);
# H-623's own lots were made by the build before the guard. All outputs on tmpfs (/data is full). A cell 3<b><ff>: bounce b (1..5 = 0.5 0.75 1 1.5 2 %), flight ff ms,
# one limit 0.05 % short, post-only by the crossed list (bx=4). usage: engine.sh <bin>   (runs the chain; a systemd-run unit;
# needs /tmp/tk1125-po of H-621 with its lists, and the book store /dev/shm/tk1125-assembly/<range>/store)
set -euo pipefail
export LC_ALL=C
W=/tmp/tk1125-es; H=/tmp/tk1125-po; A=/data/tk1125/all-coins; TICKS=/data/p42-tk599/tick-store
BIN=${1:?usage: engine.sh <dir with alpha-wickentry and alpha-look>}
ENGINE=$BIN/alpha-wickentry; LOOK=$BIN/alpha-look; NEW=/data/tk1125/newdays/alpha-wickentry.b48be59a
GRIDS="0 500 250 750"
CELLS="3104 3108 3204 3208 3304 3306 3308 3404 3408 3502 3503 3504 3506 3508"
GATE="3504 3508"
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
# `pass <range> <k> <list>`: every cell, four grids, into $S/pass<k>. Pass 1 has H-621's lists, judged at 4 and 8 ms, and cells
# that fly 2, 3 and 6: the engine takes that only as a first pass.
pass() {
  range $1
  local first=; [ $2 != 1 ] || first=--crossed-first-pass
  for p in $GRIDS; do
    room; G=$S/pass$2/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' -v ids="$CELLS" 'BEGIN{OFS="\t"; split("0.5 0.75 1 1.5 2", bb, " ")}
      function cell(id,   b, f, k, q) { $0=row; k=$3; q=$4; b=substr(id,2,1); f=substr(id,3,2)+0
        if (sub(/;bb=2;/, ";bo=-0.05;bb=" bb[b] ";", k)+sub(/;bb=2;/, ";bo=-0.05;bb=" bb[b] ";", q)!=2) exit 1
        if (f!=4) { if (sub(/;bf=4;/, ";bf=" f ";", k)+sub(/;ml=4;/, ";ml=" f ";", k)+sub(/;bf=4;/, ";bf=" f ";", q)+sub(/;ml=4;/, ";ml=" f ";", q)!=4) exit 1 }
        if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
        $1=id; $3=k; $4=q; $7="es-" id; print }
      NR==1{print} $1==1504{row=$0; n=split(ids, c, " "); for(i=1;i<=n;i++) cell(c[i])}' $N/run/p$p/cells.in > $G/cells.in
    [ $(wc -l < $G/cells.in) = 15 ] || { echo "cells.in: $(wc -l < $G/cells.in) lines"; exit 1; }
    $ENGINE retune run --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --crossed-file $3 $first --timeout-s 3600 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall pass$2-p$p
    echo "grid $p lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
  done
}
# `judge <range> <k> <out> <cells>`: the crossed sends of these cells of pass k
judge() {
  range $1; local O=$S/$3 B=$S/books s=$(date +%s); mkdir -p $O
  [ -d $B ] || cp -a /dev/shm/tk1125-assembly/$R/store $B
  local cells=; for id in $4; do case ${id:1:1} in 1) b=0.5 ;; 2) b=0.75 ;; 3) b=1 ;; 4) b=1.5 ;; 5) b=2 ;; esac; cells="$cells $id:$b:-0.05"; done
  look() { $LOOK bounce-grid --stage crossed --dir $N --from $FROM --to $TO --runs $S/pass$2/p0 $S/pass$2/p500 $S/pass$2/p250 $S/pass$2/p750 --cell $cells --tape $TICKS --out $O "${@:3}"; }
  look $1 $2 > $O/look1.log
  $NEW book warm --list $O/moments.tsv --store $B --warm-min 90 --threads 6 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
  look $1 $2 --books $B > $O/look2.log
  cat $O/counts.tsv
  wall judge-$3
}
locked() {
  . $A/engine-lock.sh
  PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
  echo "lock taken $(date -u +%T)"
  "$@"
  p42_lock_release; exec 9>&-
  echo "lock released $(date -u +%T)"
}
# list 0 = H-621's final lists (the last pass each range and flight was run with), the copies with the `#` header lines
P=$H
sort -u $P/oct/list1-4.h.tsv $P/oct/list1-8.h.tsv > $W/oct-L0.tsv
sort -u $P/fj/list3-4.h.tsv $P/fj/list1-8.h.tsv > $W/fj-L0.tsv
both() { pass oct $1 $W/oct-L$2.tsv; pass fj $1 $W/fj-L$2.tsv; }
locked both 1 0
for R in oct fj; do
  judge $R 1 c1 "$CELLS"; judge $R 1 g1 "$GATE"
  comm -23 <(sort $W/$R/c1/crossed.tsv) <(sort $W/$R/g1/crossed.tsv) > $W/$R-add1.tsv
  sort -u $W/$R-L0.tsv $W/$R-add1.tsv > $W/$R-L1.tsv
  echo "LIST $R: L0 $(wc -l < $W/$R-L0.tsv), added $(wc -l < $W/$R-add1.tsv), L1 $(wc -l < $W/$R-L1.tsv)"
done
locked both 2 1
third=
for R in oct fj; do
  judge $R 2 c2 "$CELLS"; judge $R 2 g2 "$GATE"
  comm -23 <(sort $W/$R/c2/crossed.tsv) <(sort -u $W/$R-L1.tsv $W/$R/g2/crossed.tsv) > $W/$R-add2.tsv
  n=$(wc -l < $W/$R/c1/crossed.tsv); new=$(wc -l < $W/$R-add2.tsv)
  echo "NEW-SENDS $R: first list $n, second pass new $new"
  sort -u $W/$R-L1.tsv $W/$R-add2.tsv > $W/$R-L2.tsv
  [ $((new * 10)) -gt $n ] && third=yes
done
if [ -n "$third" ]; then
  locked both 3 2
  for R in oct fj; do
    judge $R 3 c3 "$CELLS"; judge $R 3 g3 "$GATE"
    echo "NEW-SENDS $R: third pass new $(comm -23 <(sort $W/$R/c3/crossed.tsv) <(sort -u $W/$R-L2.tsv $W/$R/g3/crossed.tsv) | wc -l)"
  done
fi
echo "LAST-PASS $([ -n "$third" ] && echo 3 || echo 2)" | tee $W/last
echo CHAIN-DONE
