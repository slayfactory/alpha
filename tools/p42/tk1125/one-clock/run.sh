#!/bin/bash
# Glue: TK-1125, the site on one clock for both replies (H-536 = PS-1546, cell 3404): the books `../lev2/read.sh` reads. 1x = the stored 4 / 4
# cell of the H-536 turn (`reject/runs.tgz`, `book stop-news` over cell 1504); 2x = one engine turn of cell 1504 at `rd=1000` (four grids, the
# same binary) and the same `book stop-news` pass. Gates: grid 0 at leverage 1 re-run = `thin-window/run-db` byte for byte, and `stop-news`
# over it = the stored 3404 rows. Everything is written under /dev/shm; computes nothing.
# systemd-run --unit=tk1125-one-clock --collect -p MemoryMax=40G bash /data/tk1125/one-clock/run.sh
# then: systemd-run --unit=tk1125-one-clock-read --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env \
#   -E P=/dev/shm/tk1125-one-clock -E CELL=3404 -E NAMES=/dev/shm/tk1125-one-clock/names.tsv -E S=/dev/shm/tk1125-one-clock-store \
#   -E BIN=/data/tk1125/lev2/bin/alpha-wickentry-site -E WALK=--beyond-after -E OUT=out sh /data/tk1125/one-clock/read.sh   # `../lev2/read.sh`
set -eu
T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; J=/data/tk1125/reject; BIN=$J/alpha-wickentry-nr; W=/dev/shm/tk1125-one-clock
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
rm -rf $W; mkdir -p $W/stored; cd $W
tar xzf $J/runs.tgz -C $W/stored
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
# $1 = out dir, $2 = grid, $3 = leverage
engine() {
  mkdir -p $1; s=$(date +%s)
  if [ $3 = 1 ]; then cp $T/run-db/p$2/cells.in $1/cells.in
  else awk -F'\t' 'BEGIN{OFS="\t"} NR>1{$3=$3";rd=1000"; $4=$4";rd=1000"} {print}' $T/run-db/p$2/cells.in > $1/cells.in; fi
  $BIN retune run --stage dump-site --cells $1/cells.in --ctx-root $T/ctx-db --blocks $BLOCKS --phases $2 --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $1 > $1/stdout.json 2> $1/stderr.log || { tail -5 $1/stderr.log; exit 1; }
  find $1 -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name fills-cap.tsv ! -name macd-shape.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
  echo "x$3 grid $2 wall $(( $(date +%s) - s )) s lots $(( $(wc -l < $1/fills.tsv) - 1 ))"
}
engine $W/gate/p0 0 1
cmp $W/gate/p0/fills.tsv $T/run-db/p0/fills.tsv && echo "gate x1 grid 0: fills.tsv byte-equal to the stored run"
for p in 0 500 250 750; do engine $W/e2/p$p $p 2; done
p42_lock_release
news() { $BIN book stop-news --run "$@" --cell 3404:1504:4:4 --ticks /data/p42-tk599/tick-store --threads 6; }
news $W/gate/p0 --out $W/gate/sn
cmp <(awk -F'\t' 'NR==1 || $1==3404' $W/gate/sn/p0/fills.tsv) <(awk -F'\t' 'NR==1 || $1==3404' $W/stored/tk1125-reject-sn/p0/fills.tsv) && echo "gate x1 grid 0: stop-news rows of 3404 byte-equal to the stored ones"
news $W/e2/p0 $W/e2/p500 $W/e2/p250 $W/e2/p750 --out $W/sn2
# one dir a grid with cell 3404 alone: $1 = the stop-news dir, $2 = the engine run of cell 1504 (its cap and shape rows, renamed), $3 = out
only() {
  mkdir -p $3
  for f in fills.tsv blow-orders.tsv cells.tsv; do awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") c=i; print; next} $c==3404' $1/$f > $3/$f; done
  # this binary's stop-news writes no rr-lots.tsv; the reader takes the lot's way out from it, the source cell's rows renamed (as its later code does)
  for f in rr-lots.tsv fills-cap.tsv macd-shape.tsv; do awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print; next} $1==1504{$1=3404; print}' $2/$f > $3/$f; done
  cp $1/fills-parts.tsv $3/
  echo "$3: fills $(( $(wc -l < $3/fills.tsv) - 1 )) rr $(( $(wc -l < $3/rr-lots.tsv) - 1 )) cap $(( $(wc -l < $3/fills-cap.tsv) - 1 )) shape $(( $(wc -l < $3/macd-shape.tsv) - 1 ))"
}
for p in 0 500 250 750; do
  only $W/stored/tk1125-reject-sn/p$p $W/stored/tk1125-reject-run/p$p $W/x1/p$p
  only $W/sn2/p$p $W/e2/p$p $W/x2/p$p
done
# the reader names its cells: 3404 is named as 1504 is
awk -F'\t' 'BEGIN{OFS="\t"} {print} $1==1504{$1=3404; print}' $T/names.tsv > $W/names.tsv
cp /data/tk1125/lev2/lib.sh $W/   # `read.sh` sources it from its P
du -sh $W; df -h / | tail -1
echo DONE
