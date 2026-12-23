#!/bin/sh
# Glue: TK-1125 item 9, the reinvested books with a ceiling of one order in $ (`--order-ceil`), after read.sh. A round's walk starts from
# read.sh's first walk of the engine's sizes and walks only the lots that moved; `none` is read.sh's last round read once more. Three at a
# time, two threads each. Computes nothing.
# systemd-run --unit=tk1125-lev2-ceil --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/lev2/ceil.sh
set -eu
P=/data/tk1125/lev2; T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; BIN=$P/bin/alpha-wickentry-ceil; S=/dev/shm/tk1125-lev2-ceil-store
cd $P
rm -rf $S ceil ceil-warm.tsv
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
# $1 = leverage, $2 = the ceiling, $3 = threads of a walk, $4 = `walk` (walk the engine's sizes first) or `copy` (take that walk as is):
# walk -> sizes until no size moves by more than 1 $
one() (
  lev=$1; top=$2; th=$3; N=ceil/x$lev-c$top; k=0; s=$(date +%s)
  runs="$P/x$lev/p0 $P/x$lev/p500 $P/x$lev/p250 $P/x$lev/p750"
  mkdir -p $N/k0
  if [ $4 = copy ]; then cp ceil/x$lev-cnone/k0/walk.tsv $N/k0/walk.tsv
  else $BIN book walk --fills $(for r in $runs; do echo $r/fills.tsv; done) --store $S --threads $th --out $N/k0/walk.tsv > $N/k0/walk.summary 2> $N/k0/walk.err || { tail -20 $N/k0/walk.err; exit 1; }
  fi
  cap=$top; [ $top != none ] || cap=1000000000000
  while :; do
    D=$N/k$k
    flight $D "$runs" --reinvest-lev $lev --order-ceil $cap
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
# the books of the moments, fetched once before anything is timed
$BIN book walk --fills $P/x1/p0/fills.tsv $P/x1/p500/fills.tsv $P/x1/p250/fills.tsv $P/x1/p750/fills.tsv --store $S --threads 6 --out ceil-warm.tsv > ceil-warm.summary 2> ceil-warm.err
mkdir -p ceil
# no ceiling first, the two leverages side by side (3 threads each): the gate and the wall of the walk of moved lots
s=$(date +%s)
one 1 none 3 walk > ceil/x1-cnone.log 2>&1 & p1=$!
one 2 none 3 walk > ceil/x2-cnone.log 2>&1 & p2=$!
wait $p1 || { cat ceil/x1-cnone.log; exit 1; }
wait $p2 || { cat ceil/x2-cnone.log; exit 1; }
echo "none: both leverages wall $(( $(date +%s) - s )) s"
s=$(date +%s); running=""
for job in 1:1000 1:2000 2:1000 2:2000 2:3000 2:5000 2:8000; do
  lev=${job%:*}; top=${job#*:}
  one $lev $top 2 copy > ceil/x$lev-c$top.log 2>&1 &
  running="$running $!"
  set -- $running
  if [ $# -ge 3 ]; then wait $1 || { cat ceil/*.log; exit 1; }; shift; running="$*"; fi
done
for j in $running; do wait $j || { cat ceil/*.log; exit 1; }; done
cat ceil/*.log
echo "ceil wall $(( $(date +%s) - s )) s"
rm -rf $S
du -sh $P; df -h / | tail -1
echo DONE
