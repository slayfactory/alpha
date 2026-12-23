#!/bin/sh
# Glue: TK-1125 item 9, the reinvested books with a ceiling of one order in $ (`--order-ceil`), after read.sh. A round's walk starts from
# read.sh's first walk of the engine's sizes and walks only the lots that moved; `none` is read.sh's last round read once more. Three at a
# time, two threads each. Computes nothing.
# systemd-run --unit=tk1125-lev2-ceil --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/lev2/ceil.sh
set -eu
P=/data/tk1125/lev2; T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; BIN=$P/bin/alpha-wickentry-ceil; S=/dev/shm/tk1125-lev2-ceil-store
cd $P
rm -rf $S ceil
cp -as /data/tk1125/book-store $S
printf 'AKEUSDT\t1793897997398\n' > arrival-ceil.tsv
$BIN book store --list arrival-ceil.tsv --store $S --threads 2 --streams 1
. $P/lib.sh
C=/data/tk1125/blow-elsewhere/ctx
ticks="$C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv"
base=""
for p in 0 500 250 750; do base="$base $L/run/p$p"; done
# $1 = out dir (its walk.tsv is there), $2 = the four run dirs, rest = the reader's flags
flight() {
  D=$1; runs=$2; shift 2
  $BIN book flight --run $runs --walk $D/walk.tsv --base-run $base --base-walk $L/walk.tsv --names $T/names.tsv --store $S --threads 2 --out $D/flight \
    --lots-cell 1504 --lots $D --lots-own --lots-step-under 0.0001 --lots-ticks $ticks "$@" > $D/flight.log 2> $D/flight.err || { tail -5 $D/flight.err; exit 1; }
}
# $1 = leverage, $2 = the ceiling: walk -> sizes until no size moves by more than 1 $
one() (
  lev=$1; top=$2; N=ceil/x$lev-c$top; k=0; s=$(date +%s)
  runs="$P/x$lev/p0 $P/x$lev/p500 $P/x$lev/p250 $P/x$lev/p750"
  mkdir -p $N/k0; cp out/r$lev/k0/walk.tsv $N/k0/walk.tsv
  while :; do
    D=$N/k$k
    flight $D "$runs" --reinvest-lev $lev --order-ceil $top
    moved=$(grep -h 'largest move' $D/flight.log | awk '{print $(NF-1)}')
    echo "x$lev c$top round $k largest move $moved \$"
    if awk -v m="$moved" 'BEGIN{exit !(m<=1)}'; then break; fi
    [ $k -lt 15 ] || { echo "x$lev c$top does not settle"; exit 1; }
    next=""; n=0
    for r in $runs; do
      for f in blow-orders.tsv rr-lots.tsv fills-cap.tsv; do ln -sfn $(readlink -f $r/$f) $D/next/$n/$f; done
      next="$next $P/$D/next/$n"; n=$((n + 1))
    done
    runs=$next; k=$((k + 1)); mkdir -p $N/k$k
    PREV=$D/walk.tsv; again $N/k$k $(for r in $runs; do echo $r/fills.tsv; done)
  done
  rm -rf $N/last; cp -r $N/k$k $N/last
  echo "x$lev c$top rounds $((k + 1)) wall $(( $(date +%s) - s )) s"
)
# no ceiling: the last round of read.sh, read once more for the new columns
none() (
  lev=$1; N=ceil/x$lev-cnone; mkdir -p $N/last
  k=0; while [ -d out/r$lev/k$((k + 1)) ]; do k=$((k + 1)); done
  cp out/r$lev/k$k/walk.tsv $N/last/walk.tsv
  runs=""
  for n in 0 1 2 3; do
    d=out/r$lev/k$((k - 1))/next/$n
    runs="$runs $P/$d"
  done
  flight $N/last "$runs" --reinvest-lev $lev --order-ceil 1e12
  echo "x$lev none $(grep -h 'largest move' $N/last/flight.log)"
)
s=$(date +%s)
printf '%s\n' "1 1000" "1 2000" "2 1000" "2 2000" "2 3000" "2 5000" "2 8000" "1 none" "2 none" > ceil.jobs
mkdir -p ceil
running=""
while read lev top; do
  if [ $top = none ]; then none $lev > ceil/x$lev-c$top.log 2>&1 & else one $lev $top > ceil/x$lev-c$top.log 2>&1 & fi
  running="$running $!"
  set -- $running
  if [ $# -ge 3 ]; then wait $1 || { cat ceil/*.log; exit 1; }; shift; running="$*"; fi
done < ceil.jobs
for j in $running; do wait $j || { cat ceil/*.log; exit 1; }; done
cat ceil/*.log
echo "ceil wall $(( $(date +%s) - s )) s"
rm -rf $S
du -sh $P; df -h / | tail -1
echo DONE
