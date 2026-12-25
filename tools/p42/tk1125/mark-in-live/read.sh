#!/bin/sh
# Glue: TK-1125 H-571, the read of run.sh's passes: (1) the walk with the mended exits and `book hold` (hold/read.sh), the headline reader;
# (2) `book mark-gate`; (3) the site's reader for the fixed and the reinvested deposit, one cell at a time on its own dirs (`book flight
# --lots`, our own side's exit price), fine step and every contract. Computes nothing.
# systemd-run --unit=tk1125-mark-in-live-read --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/mark-in-live/read.sh
set -eu
P=/data/tk1125/mark-in-live; BIN=$P/alpha-wickentry; W=/dev/shm/tk1125-mark-in-live; L=/data/tk1125/line-wait; T=/data/tk1125/thin-window
M="/dev/shm/tk1125-mark /dev/shm/tk1125-mev-mark"
R="$W/sn/p0 $W/sn/p500 $W/sn/p250 $W/sn/p750"
WALKBIN=$BIN BIN=$BIN sh /data/tk1125/hold/read.sh $W/sn $W/read \
  --cell hold:0:1504 --cell live:4:3404 --cell a:1:3611 --cell b:2:3612 --cell c:3:3613 \
  --pair 3611:3404 --pair 3612:3404 --pair 3613:3404
$BIN book mark-gate --run $R --walk $W/read/walk.tsv --days /data/tk1125/blow-elsewhere/days.tsv --mark-rows $M \
  --cell live:3404 --cell a:3611 --cell b:3612 --cell c:3613 --out $W/read/gate
# the site's reader, one cell alone: a dir a grid with the cell's rows (the cap and shape rows of its source, renamed)
S=$W/site-store; rm -rf $S; cp -as /data/tk1125/book-store $S
printf 'AKEUSDT\t1793897997398\n' > $W/arrival.tsv
$BIN book store --list $W/arrival.tsv --store $S --threads 2 --streams 1
C=/data/tk1125/blow-elsewhere/ctx; ticks="$C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv"
base=""; for p in 0 500 250 750; do base="$base $L/run/p$p"; done
# the reader names its cells: every one of them is named as 1504 is
awk -F'\t' 'BEGIN{OFS="\t"} {print} $1==1504{$1=3404; print; $1=3611; print; $1=3612; print; $1=3613; print}' $T/names.tsv > $W/names.tsv
only() { # $1 = cell, $2 = its source cell, $3 = grid
  D=$W/one/$1/p$3; mkdir -p $D
  for f in fills.tsv blow-orders.tsv cells.tsv rr-lots.tsv; do awk -F'\t' -v c=$1 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") k=i; print; next} $k==c' $W/sn/p$3/$f > $D/$f; done
  for f in fills-cap.tsv macd-shape.tsv; do awk -F'\t' -v a=$2 -v c=$1 'BEGIN{OFS="\t"} NR==1{print; next} $1==a{$1=c; print}' $W/run/p$3/$f > $D/$f; done
  cp $W/sn/p$3/fills-parts.tsv $D/
}
for x in 3404:1504 3611:3601 3612:3602 3613:3603; do for p in 0 500 250 750; do only ${x%:*} ${x#*:} $p; done; done
. /data/tk1125/lev2/lib.sh
site() ( # $1 = cell, $2 = fine | all
  c=$1; set_=$2
  step=""; [ $set_ = fine ] && step="--lots-step-under 0.0001 --lots-ticks $ticks"
  runs="$W/one/$c/p0 $W/one/$c/p500 $W/one/$c/p250 $W/one/$c/p750"
  fills=""; for r in $runs; do fills="$fills $r/fills.tsv"; done
  read_() {
    D=$1; rr=$2; shift 2; mkdir -p $D
    f=""; for r in $rr; do f="$f $r/fills.tsv"; done
    if [ -z "${PREV:-}" ]; then
      $BIN book walk --beyond-after --fills $f --store $S --threads 2 --out $D/walk.tsv > $D/walk.summary 2> $D/walk.err || { tail -20 $D/walk.err; exit 1; }
    else
      WALK=--beyond-after again "$D" $f
    fi
    $BIN book flight --run $rr --walk $D/walk.tsv --base-run $base --base-walk $L/walk.tsv --names $W/names.tsv --store $S --threads 2 --out $D/flight \
      --lots-cell $c --lots $D --beyond-after --lots-own $step "$@" > $D/flight.log 2> $D/flight.err || { tail -5 $D/flight.err; exit 1; }
  }
  O=$W/site/$set_/$c
  read_ $O/f1 "$runs" --buying-power 500
  k=0; cur=$runs; PREV=""
  while :; do
    D=$O/r1/k$k
    read_ $D "$cur" --reinvest-lev 1
    PREV=$D/walk.tsv
    moved=$(grep -h 'largest move' $D/flight.log | awk '{print $(NF-1)}')
    if awk -v m="$moved" 'BEGIN{exit !(m<=1)}'; then break; fi
    [ $k -lt 15 ] || { echo "$c $set_ r1 does not settle"; exit 1; }
    next=""; n=0
    for r in $cur; do
      for f in blow-orders.tsv rr-lots.tsv fills-cap.tsv; do ln -sfn $(readlink -f $r/$f) $D/next/$n/$f; done
      next="$next $D/next/$n"; n=$((n + 1))
    done
    cur=$next; k=$((k + 1))
  done
  rm -rf $O/r1/last; cp -r $O/r1/k$k $O/r1/last
  echo "$c $set_ settled in $((k + 1)) rounds"
)
for set_ in fine all; do
  s=$(date +%s); pids=""
  for c in 3404 3611 3612 3613; do site $c $set_ > $W/site-$set_-$c.log 2>&1 & pids="$pids $!"; done
  for i in $pids; do wait $i || { tail -5 $W/site-$set_-*.log; exit 1; }; done
  cat $W/site-$set_-*.log | grep settled
  echo "site $set_ wall $(( $(date +%s) - s )) s"
done
rm -rf $S
du -sh $W; df -h /data /dev/shm | tail -2
echo DONE
