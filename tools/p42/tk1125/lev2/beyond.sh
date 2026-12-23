#!/bin/sh
# Glue: TK-1125 item 10, after read.sh. (1) the new binary without the flag must write read.sh's f1 / f2 walk.tsv byte for byte; (2) read.sh
# again with `--beyond-after` into out-beyond; (3) per book the lots of the reader that took the book after, their $ and the cell before and
# after. Computes nothing.
# Item 11 with it: BIN=$P/bin/alpha-wickentry-both N=out-both, `--beyond-after` then covers the reader too.
# systemd-run --unit=tk1125-lev2-beyond --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/lev2/beyond.sh
set -eu
P=/data/tk1125/lev2; BIN=${BIN:-$P/bin/alpha-wickentry-beyond}; N=${N:-out-beyond}; S=/dev/shm/tk1125-lev2-off-store
cd $P
rm -rf $S beyond-off $N
cp -as /data/tk1125/book-store $S
printf 'AKEUSDT\t1793897997398\n' > arrival-off.tsv
$BIN book store --list arrival-off.tsv --store $S --threads 2 --streams 1
mkdir -p beyond-off
for l in 1 2; do
  $BIN book walk --fills x$l/p0/fills.tsv x$l/p500/fills.tsv x$l/p250/fills.tsv x$l/p750/fills.tsv --store $S --threads 6 \
    --out beyond-off/f$l.tsv > beyond-off/f$l.summary 2> beyond-off/f$l.err || { tail -5 beyond-off/f$l.err; exit 1; }
  cmp beyond-off/f$l.tsv out/f$l/walk.tsv && echo "f$l flag off: walk.tsv byte-equal"
done
# the reader without the flag gives f1's lots byte for byte
T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; C=/data/tk1125/blow-elsewhere/ctx
$BIN book flight --run x1/p0 x1/p500 x1/p250 x1/p750 --walk out/f1/walk.tsv --base-run $L/run/p0 $L/run/p500 $L/run/p250 $L/run/p750 --base-walk $L/walk.tsv \
  --names $T/names.tsv --store $S --threads 3 --out beyond-off/flight --lots-cell 1504 --lots beyond-off --lots-own --lots-step-under 0.0001 \
  --lots-ticks $C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv > beyond-off/flight.log 2> beyond-off/flight.err || { tail -5 beyond-off/flight.err; exit 1; }
cmp beyond-off/lots.tsv out/f1/lots.tsv && echo "f1 reader flag off: lots.tsv byte-equal"
rm -rf $S
OUT=$N BIN=$BIN WALK=--beyond-after sh $P/read.sh
# a lot: (phase = grid, job, coin, pos, lot, side, fill time)
for b in f1 f2 r1/last r2/last; do
  old=out/$b; new=$N/$b
  awk -F'\t' -v b=$b '
    FNR==1 { delete c; for (i=1;i<=NF;i++) c[$i]=i; file++; next }
    { k=$c["phase"] SUBSEP $c["job"] SUBSEP $c["coin"] SUBSEP $c["pos"] SUBSEP $c["lot"] SUBSEP $c["sd"] SUBSEP $c["t_in_ms"]; g=$c["phase"] }
    file==1 { if ($c["beyond_after"]==1) mark[k]=1; next }
    file==2 { was[k]=$c["usd_real"]; px[k]=$c["p_out"]; next }
    k in mark { n[g]++; after[g]+=$c["usd_real"]; before[g]+=was[k]
      printf "lot %s grid %s %s t_out %s size %.2f usd %.2f -> %.2f p_out %s -> %s\n", b, g, $c["coin"], $c["t_out_ms"], $c["size_usd"], was[k], $c["usd_real"], px[k], $c["p_out"] }
    END { for (g in n) printf "sum %s grid %s marked %d usd %.2f -> %.2f\n", b, g, n[g], before[g], after[g] }' $new/walk.tsv $old/lots.tsv $new/lots.tsv > $N/$(echo $b | cut -d/ -f1).marked
  grep '^sum' $N/$(echo $b | cut -d/ -f1).marked || echo "sum $b marked 0"
  echo "== $b: cell (end_usd) before and after"
  for f in $old/money.tsv $new/money.tsv; do
    awk -F'\t' 'NR==1 { for (i=1;i<=NF;i++) c[$i]=i; next } $c["price"]=="cut_own" { printf "g%s %.2f dd %.2f%% sharpe %.2f; ", $c["grid"], $c["end_usd"], $c["dd_pct"], $c["sharpe"] } END { print "" }' $f
  done
done
grep -h 'wall' $N-r1.log $N-r2.log
echo DONE beyond
