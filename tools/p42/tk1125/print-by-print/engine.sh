#!/bin/bash
# Glue: TK-1125 print by print, the engine passes of one mode on srv. Computes nothing: the engine and the judge do.
# Cells: 3504 = version 4's entry cell at 4 ms, 3704 = the sticks' (`be=3`); in mode `p` both without `br=w`, every other key
# as present. Each range starts from the present run's final crossed list; the cells' own sends are judged, and the pass is run
# again while the judge finds refusals the list does not hold (three passes at most).
# usage: MODE=twin|p engine.sh <fj|oct|as|dec>...   (a systemd-run unit with -p EnvironmentFile=/root/.chft.env)
set -euo pipefail
. "$(dirname "$0")/env.sh"
CELLS="3504 3704"; PHASES=${PHASES:-$GRIDS}; PASSES=${PASSES:-3}
# the list with its header lines: what days and flight it was judged at
headed() { { printf '#\t%s\t%s\t4\n' $FROM $TO; grep -v '^#' $1 || true; } > $2; }
pass() { # <k>
  local p G s
  headed $S/L$(($1 - 1)).tsv $S/L$(($1 - 1)).h.tsv
  for p in $PHASES; do
    ram; room; G=$S/pass$1/p$p; mkdir -p $G; s=$(date +%s)
    awk -F'\t' -v ids="$CELLS" -v mode=$MODE 'BEGIN{OFS="\t"}
      function cell(id,   b, k, q) { $0=row; k=$3; q=$4; b=substr(id,2,1)
        if (sub(/;bb=2;/, ";bo=-0.05;bb=2;", k)+sub(/;bb=2;/, ";bo=-0.05;bb=2;", q)!=2) exit 1
        if (b==7 && sub(/;be=5;/, ";be=3;", k)+sub(/;be=5;/, ";be=3;", q)!=2) exit 1
        if (sub(/;bx=2;/, ";bx=4;", k)+sub(/;bx=2;/, ";bx=4;", q)!=2) exit 1
        if (mode=="p" && sub(/;br=w;/, ";", k)+sub(/;br=w;/, ";", q)!=2) exit 1
        $1=id; $3=k; $4=q; $7="pbp-" id; print }
      NR==1{print} $1==1504{row=$0; n=split(ids, c, " "); for(i=1;i<=n;i++) cell(c[i])}' $CELLSDIR/p$p/cells.in > $G/cells.in
    [ $(wc -l < $G/cells.in) = 3 ] || { echo "cells.in: $(wc -l < $G/cells.in) lines"; exit 1; }
    $ENGINE retune run --root $TICKS --stage dump-site --cells $G/cells.in --ctx-root $N/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --crossed-file $S/L$(($1 - 1)).h.tsv --timeout-s 3600 --out $G > $G/stdout.json 2> $G/stderr.log ||
      { tail -5 $G/stderr.log; exit 1; }
    find $G -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    wall pass$1-p$p
    echo "grid $p lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $G/fills.tsv)"
  done
}
judge() { # <k>
  local O=$S/c$1 B=$S/books s=$(date +%s); mkdir -p $O
  [ -d $B ] || cp -as $BOOKS $B
  room
  local cells="3504:2:-0.05 3704:2:-0.05"
  look() { $LOOK bounce-grid --stage crossed --dir $N --from $FROM --to $TO --runs $S/pass$1/p0 $S/pass$1/p500 $S/pass$1/p250 $S/pass$1/p750 --cell $cells --tape $TICKS --out $O "${@:2}"; }
  look $1 > $O/look1.log 2>&1 || { tail -5 $O/look1.log; exit 1; }
  ram; $NEW book warm --list $O/moments.tsv --store $B --warm-min 90 --threads 6 > $O/warm.tsv 2> $O/warm.err || { tail -20 $O/warm.err; exit 1; }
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
  grep -v '^#' $LIST | sort -u > $S/L0.tsv
  echo "$R list 0: $(wc -l < $S/L0.tsv) refused sends from $LIST"
  for k in 1 2 3; do
    [ -f $S/pass$k.done ] || { locked pass $k; touch $S/pass$k.done; }
    [ "$PHASES" = "$GRIDS" ] || break
    judge $k
    comm -23 <(grep -v '^#' $S/c$k/crossed.tsv | sort -u) $S/L$((k - 1)).tsv > $S/add$k.tsv
    sort -u $S/L$((k - 1)).tsv $S/add$k.tsv > $S/L$k.tsv
    new=$(wc -l < $S/add$k.tsv)
    echo "LIST $R pass $k: judged $(grep -vc '^#' $S/c$k/crossed.tsv || true) refused, new $new"
    echo $k > $S/last
    [ $new != 0 ] && [ $k -lt $PASSES ] || break
  done
  echo "ENGINE-DONE $MODE $R"
done
