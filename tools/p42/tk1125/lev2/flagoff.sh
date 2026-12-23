#!/bin/sh
# Glue: TK-1125, the f1 / f2 reader without new flags by two binaries on one fresh store (BINS = names under bin/), into /dev/shm; compares nothing.
# systemd-run --unit=tk1125-lev2-flagoff --collect -p MemoryMax=24G -p CPUQuota=300% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/lev2/flagoff.sh
set -eu
P=/data/tk1125/lev2; S=/dev/shm/tk1125-lev2-off-store; O=/dev/shm/tk1125-lev2-off
T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; C=/data/tk1125/blow-elsewhere/ctx
cd $P
rm -rf $S $O
cp -as /data/tk1125/book-store $S
printf 'AKEUSDT\t1793897997398\n' > arrival-off.tsv
$P/bin/alpha-wickentry book store --list arrival-off.tsv --store $S --threads 2 --streams 1
for b in ${BINS:-alpha-wickentry alpha-wickentry-site}; do
  for l in 1 2; do
    D=$O/$b/f$l; mkdir -p $D
    $P/bin/$b book flight --run x$l/p0 x$l/p500 x$l/p250 x$l/p750 --walk out/f$l/walk.tsv --base-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 \
      --base-walk $L/walk.tsv --names $T/names.tsv --store $S --threads 3 --out $D/flight --lots-cell 1504 --lots $D --lots-own \
      --lots-step-under 0.0001 --lots-ticks $C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv --buying-power $((500 * l)) \
      > $D/flight.log 2> $D/flight.err || { tail -5 $D/flight.err; exit 1; }
  done
done
echo DONE flagoff
