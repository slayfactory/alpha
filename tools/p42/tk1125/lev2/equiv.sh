#!/bin/sh
# Glue: TK-1125, the flag-off pair of the Equiv line: the stored f1 / f2 walk.tsv and f1 lots.tsv (the binary before the branch) against the same made by BIN with no new flag, on a fresh copy of
# the book store; then `guard.py equiv`, scope wickentry-book. Stops at the first difference. Computes nothing.
# systemd-run --unit=tk1125-lev2-equiv --collect -p MemoryMax=24G -p CPUQuota=300% -p EnvironmentFile=/root/.chft.env -p Environment=BIN=<new> -p Environment=GUARD=<guard.py> sh <this>
set -eu
P=/data/tk1125/lev2; OLD=$P/bin/alpha-wickentry; : "${BIN:?}" "${GUARD:?}"; S=/dev/shm/tk1125-lev2-eq-store; O=/dev/shm/tk1125-lev2-eq
T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; C=/data/tk1125/blow-elsewhere/ctx
cd $P
rm -rf $S $O
cp -as /data/tk1125/book-store $S
mkdir -p $O/f1 $O/f2
printf 'AKEUSDT\t1793897997398\n' > $O/arrival.tsv
$BIN book store --list $O/arrival.tsv --store $S --threads 2 --streams 1
for l in 1 2; do
  $BIN book walk --fills x$l/p0/fills.tsv x$l/p500/fills.tsv x$l/p250/fills.tsv x$l/p750/fills.tsv --store $S --threads 3 --out $O/f$l/walk.tsv > $O/f$l/walk.summary 2> $O/f$l/walk.err || { tail -20 $O/f$l/walk.err; exit 1; }
  cmp $O/f$l/walk.tsv out/f$l/walk.tsv
  echo "f$l flag off: walk.tsv byte-equal"
done
$BIN book flight --run x1/p0 x1/p500 x1/p250 x1/p750 --walk out/f1/walk.tsv --base-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 \
  --base-walk $L/walk.tsv --names $T/names.tsv --store $S --threads 3 --out $O/f1/flight --lots-cell 1504 --lots $O/f1 --lots-own \
  --lots-step-under 0.0001 --lots-ticks $C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv --buying-power 500 > $O/f1/flight.log 2> $O/f1/flight.err || { tail -5 $O/f1/flight.err; exit 1; }
cmp $O/f1/lots.tsv out/f1/lots.tsv
echo "f1 flag off: lots.tsv byte-equal"
md5sum $OLD $BIN
python3 $GUARD equiv --scope wickentry-book --old $OLD --new $BIN --pair out/f1/walk.tsv $O/f1/walk.tsv --pair out/f2/walk.tsv $O/f2/walk.tsv --pair out/f1/lots.tsv $O/f1/lots.tsv
rm -rf $S $O
echo DONE equiv
