#!/bin/sh
# Glue: TK-1125 PS-1510 C, the walk of the new base and the stored reader `book flight --all-days` beside the list's run, as all-coins/dep.sh:
# every contract and the price step of the day before (`--all-resting` = ctx-db ticks). `stored` = the same reader on the stored base, which
# must give the stored 1 360 $ and 1 001 $. Computes nothing. The overlay of the book store in /dev/shm is removed at the end.
# systemd-run --unit=tk1125-thin-read --collect -p MemoryMax=24G -p CPUQuota=300% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/thin-window/read.sh
set -eu
P=/data/tk1125/thin-window; A=/data/tk1125/all-coins; L=/data/tk1125/line-wait; E=/data/tk1125/blow-elsewhere; S=/dev/shm/tk1125-thinwindow-store; BIN=${BIN:-$P/alpha-wickentry-loud}
cd $P
[ -d $S ] || cp -as /data/tk1125/book-store $S
base=
for p in 0 500 250 750; do base="$base $L/run/p$p"; done
for set in run run-db; do
  fills=
  for p in 0 500 250 750; do fills="$fills $set/p$p/fills.tsv"; done
  s=$(date +%s)
  $BIN book walk --fills $fills --store $S --threads 3 --out walk-$set.tsv > walk-$set.summary 2> walk-$set.err || { tail -20 walk-$set.err; exit 1; }
  echo "walk $set wall $(( $(date +%s) - s )) s rows $(wc -l < walk-$set.tsv)"
done
# the one arrival-book hour of an order that neither the store nor the walk holds (the reader's stop names it)
printf 'AKEUSDT\t1793897997398\n' > arrival.tsv
$BIN book store --list arrival.tsv --store $S --threads 2 --streams 1
printf 'cell\tname\tlabel\tbase\n504\tq-be5-w1000-bb2\tlist-be5-4ms-bx2\t0\n1504\tq-be5-w1000-bb2\tall-be5-4ms-bx2\t504\n' > names.tsv
ticks="ctx-db/2026-10/ticks.tsv ctx-db/2026-11/ticks.tsv ctx-db/2026-12/ticks.tsv"
for set in stored run run-db; do
  root=$set; walk=walk-$set.tsv
  [ $set != stored ] || { root=$A/run; walk=$A/walk.tsv; }
  s=$(date +%s)
  $BIN book flight --run $root/p0 $root/p500 $root/p250 $root/p750 --walk $walk --base-run $base --base-walk $L/walk.tsv --names names.tsv --store $S --threads 3 --out flight-$set \
    --all-days $E/days.tsv --all-rank /data/tk1125/win/watch-c18 --all-events /data/tk1125/win/in-c18/events.tsv --all-resting $ticks > flight-$set.log 2> flight-$set.err || { tail -5 flight-$set.err; exit 1; }
  echo "flight $set wall $(( $(date +%s) - s )) s"
done
rm -rf $S
du -sh $P; df -h / | tail -1
echo DONE
