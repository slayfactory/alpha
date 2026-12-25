#!/bin/bash
# Glue: TK-1125 H-571 (`kb/task/TK-1125/mark-in-live.md`), the engine turn: cell 1504 and its copies with `ma=a` (3601), `ma=b` (3602),
# `ma=c` (3603), four grids, context thin-window/ctx-db; then `book stop-news` 4 / 4 (3404 live, 3611 A, 3612 B, 3613 C). Gates: 1504 =
# thin-window/run-db and the rows of 3404 = the stored ones, byte for byte. Everything is written under /dev/shm. Computes nothing.
# systemd-run --unit=tk1125-mark-in-live --collect -p MemoryMax=40G bash /data/tk1125/mark-in-live/run.sh
set -eu
P=/data/tk1125/mark-in-live; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; J=/data/tk1125/reject; BIN=$P/alpha-wickentry
W=/dev/shm/tk1125-mark-in-live; M="/dev/shm/tk1125-mark /dev/shm/tk1125-mev-mark"
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
rm -rf $W; mkdir -p $W/stored; cd $W
tar xzf $J/runs.tgz -C $W/stored
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
for p in 0 500 250 750; do
  O=$W/run/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; split("3601:a 3602:b 3603:c", c, " ");
    for(i=1;i<=3;i++){split(c[i],x,":"); $0=row; $1=x[1]; $3=$3 ";ma=" x[2]; $4=$4 ";ma=" x[2]; $7="mark-" x[2]; print}}' $T/run-db/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 5 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $T/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --mark-rows $M --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
  find $O -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name fills-cap.tsv ! -name macd-shape.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
  echo "grid $p wall $(( $(date +%s) - s )) s lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
  grep "mark rows" $O/stderr.log || true
  a=$(awk -F'\t' 'NR==1||$1==1504' $O/fills.tsv | md5sum | cut -c1-32); b=$(md5sum < $T/run-db/p$p/fills.tsv | cut -c1-32)
  echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER)"
done
p42_lock_release
$BIN book stop-news --run $W/run/p0 $W/run/p500 $W/run/p250 $W/run/p750 --cell 3404:1504:4:4 --cell 3611:3601:4:4 --cell 3612:3602:4:4 \
  --cell 3613:3603:4:4 --ticks /data/p42-tk599/tick-store --out $W/sn --threads 6 > $W/stop-news.tsv
cat $W/stop-news.tsv
for p in 0 500 250 750; do
  cmp <(awk -F'\t' 'NR==1 || $1==3404' $W/sn/p$p/fills.tsv) <(awk -F'\t' 'NR==1 || $1==3404' $W/stored/tk1125-reject-sn/p$p/fills.tsv) \
    && echo "grid $p gate3404: rows byte-equal to the stored ones"
done
du -sh $W; df -h /data /dev/shm | tail -2
echo DONE
