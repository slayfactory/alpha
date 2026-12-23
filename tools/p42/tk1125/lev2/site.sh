#!/bin/sh
# Glue: TK-1125, the four countings of the site under the rule "a volume band with fewer than 30 walked lots takes the charge of all lots".
# (1) the binary without the flag writes read.sh's stored f1 / f2 flight tables and lots byte for byte; (2) read.sh with `--beyond-after` on walk
# and reader into out-site, no ceiling. Computes nothing.
# systemd-run --unit=tk1125-lev2-site --collect -p MemoryMax=24G -p CPUQuota=300% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/lev2/site.sh
set -eu
P=/data/tk1125/lev2; BIN=${BIN:-$P/bin/alpha-wickentry-site}; S=/dev/shm/tk1125-lev2-off-store; O=/dev/shm/tk1125-lev2-off
T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; C=/data/tk1125/blow-elsewhere/ctx
cd $P
rm -rf $S $O
cp -as /data/tk1125/book-store $S
printf 'AKEUSDT\t1793897997398\n' > arrival-off.tsv
$BIN book store --list arrival-off.tsv --store $S --threads 2 --streams 1
for l in 1 2; do
  mkdir -p $O/f$l
  $BIN book flight --run x$l/p0 x$l/p500 x$l/p250 x$l/p750 --walk out/f$l/walk.tsv --base-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 \
    --base-walk $L/walk.tsv --names $T/names.tsv --store $S --threads 3 --out $O/f$l/flight --lots-cell 1504 --lots $O/f$l --lots-own \
    --lots-step-under 0.0001 --lots-ticks $C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv --buying-power $((500 * l)) \
    > $O/f$l/flight.log 2> $O/f$l/flight.err || { tail -5 $O/f$l/flight.err; exit 1; }
  cmp $O/f$l/lots.tsv out/f$l/lots.tsv
  n=0
  for f in out/f$l/flight/*.tsv; do cmp $f $O/f$l/flight/${f##*/}; n=$((n + 1)); done
  echo "f$l flag off: lots.tsv and $n flight tables byte-equal"
done
rm -rf $S $O
OUT=out-site BIN=$BIN WALK=--beyond-after sh $P/read.sh
for b in f1 f2 r1/last r2/last; do
  awk -F'\t' -v b=$b 'NR==1 { for (i=1;i<=NF;i++) c[$i]=i; next }
    $c["price"]=="cut_own" { e=$c["end_usd"]; printf "%s g%s %.2f dd %.2f%% sharpe %.2f\n", b, $c["grid"], e, $c["dd_pct"], $c["sharpe"]; s+=e; n++ }
    END { printf "%s mean of %d grids %.2f\n", b, n, s/n }' out-site/$b/money.tsv
done
echo DONE site
