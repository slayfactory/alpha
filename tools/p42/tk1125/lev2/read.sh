#!/bin/sh
# Glue: TK-1125 leverage 2 and reinvestment, the walk and the stored reader `book flight --lots` over the passes of run.sh, as site-step:
# the price steps under 0.01 % only, our own side's exit price. Four books: f1 / f2 = the engine's sizes on a 500 $ deposit with 500 / 1 000 $
# of buying power; r1 / r2 = the sizes follow the deposit (`--reinvest-lev`), walked again until no size moves by more than 1 $. `gate` =
# `--reinvest-frozen` at leverage 1, which must give the engine's sizes back. Computes nothing.
# systemd-run --unit=tk1125-lev2-read --collect -p MemoryMax=24G -p CPUQuota=300% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/lev2/read.sh
set -eu
P=/data/tk1125/lev2; T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; BIN=$P/bin/alpha-wickentry; S=/dev/shm/tk1125-lev2-store
cd $P
rm -rf $S out
cp -as /data/tk1125/book-store $S
printf 'AKEUSDT\t1793897997398\n' > arrival.tsv
$BIN book store --list arrival.tsv --store $S --threads 2 --streams 1
ticks="$P/../thin-window/ctx-db/2026-10/ticks.tsv $T/ctx-db/2026-11/ticks.tsv $T/ctx-db/2026-12/ticks.tsv"
base=""
for p in 0 500 250 750; do base="$base $L/run/p$p"; done
# one walk and one reading: $1 = out dir, $2 = the four run dirs, rest = the reader's own flags
read_() {
  D=$1; runs=$2; shift 2
  mkdir -p $D
  fills=""
  for r in $runs; do fills="$fills $r/fills.tsv"; done
  $BIN book walk --fills $fills --store $S --threads 3 --out $D/walk.tsv > $D/walk.summary 2> $D/walk.err || { tail -20 $D/walk.err; exit 1; }
  $BIN book flight --run $runs --walk $D/walk.tsv --base-run $base --base-walk $L/walk.tsv --names $T/names.tsv --store $S --threads 3 --out $D/flight \
    --lots-cell 1504 --lots $D --lots-own --lots-step-under 0.0001 --lots-ticks $ticks "$@" > $D/flight.log 2> $D/flight.err || { tail -5 $D/flight.err; exit 1; }
}
runs_of() { echo "$P/x$1/p0 $P/x$1/p500 $P/x$1/p250 $P/x$1/p750"; }
for name in f1 f2; do
  lev=${name#f}; s=$(date +%s)
  read_ out/$name "$(runs_of $lev)" --buying-power $((500 * lev))
  echo "$name wall $(( $(date +%s) - s )) s"
done
read_ out/gate "$(runs_of 1)" --reinvest-lev 1 --reinvest-frozen
echo "gate $(grep -h 'largest move' out/gate/flight.log)"
for name in r1 r2; do
  lev=${name#r}; runs=$(runs_of $lev); k=0; s=$(date +%s)
  while :; do
    D=out/$name/k$k
    read_ $D "$runs" --reinvest-lev $lev
    moved=$(grep -h 'largest move' $D/flight.log | awk '{print $(NF-1)}')
    echo "$name round $k largest move $moved \$"
    if awk -v m="$moved" 'BEGIN{exit !(m<=1)}'; then break; fi
    [ $k -lt 15 ] || { echo "$name does not settle"; exit 1; }
    next=""; n=0
    for r in $runs; do
      for f in blow-orders.tsv rr-lots.tsv fills-cap.tsv; do ln -sfn $(readlink -f $r/$f) $D/next/$n/$f; done
      next="$next $P/$D/next/$n"; n=$((n + 1))
    done
    runs=$next; k=$((k + 1))
  done
  rm -rf out/$name/last; cp -r out/$name/k$k out/$name/last
  echo "$name rounds $((k + 1)) wall $(( $(date +%s) - s )) s"
done
rm -rf $S
du -sh $P; df -h / | tail -1
echo DONE
