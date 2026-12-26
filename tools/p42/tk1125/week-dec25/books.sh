#!/bin/bash
# Glue: TK-1125 week 19 - 25.12, «Мелкий шаг»: the chain of the stored book (blow list and short windows, `thin-window/ctx_db.py` = the
# step of the day before, cell 1504 on four grids at 1x and at `rd=1000`, `book stop-news`, cell 3404 alone) with December to the 25th.
# Then the gate: every lot of 1.10 - 18.12 equal to the stored one. Computes nothing.
# systemd-run --unit=tk1125-week-books --collect -p MemoryMax=40G bash books.sh
set -eu
W=/data/tk1125/week1225; A=/data/tk1125/all-coins; T=/data/tk1125/thin-window; J=/data/tk1125/reject; U=/data/p42-tk621/universe
OCTX=/data/tk1125/retune-v3/ctx/one; TICKS=/data/p42-tk599/tick-store
ENGINE=$T/alpha-wickentry.1ac79503; BIN=$J/alpha-wickentry-nr
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-25
GRIDS="0 500 250 750"
cd $W
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"
s=$(date +%s); rm -rf list ctx-db e1 e2 sn1 sn2 x1 x2; mkdir -p list stored
$ENGINE blow-list --root $TICKS --symbols $U/symbols-crypto.txt --blocks $BLOCKS --ids-ctx $OCTX --contracts $U/contracts.csv --out $W/list --threads 8 > list.log
python3 -I $T/ctx_db.py $W/list/ctx $W/ctx-db > ctx-db.log
echo "list + ctx-db $(( $(date +%s) - s )) s"
keep() { find $1 -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name fills-cap.tsv ! -name macd-shape.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete; }
for lev in 1 2; do
  for p in $GRIDS; do
    O=$W/e$lev/p$p; mkdir -p $O; s=$(date +%s)
    if [ $lev = 1 ]; then awk -F'\t' 'NR==1||$1==1504' $A/run/p$p/cells.in > $O/cells.in
    else awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print;next} $1==1504{$3=$3";rd=1000"; $4=$4";rd=1000"; print}' $A/run/p$p/cells.in > $O/cells.in; fi
    [ "$(wc -l < $O/cells.in)" -eq 2 ]
    $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $W/ctx-db --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
    keep $O; echo "x$lev grid $p wall $(( $(date +%s) - s )) s"
  done
done
p42_lock_release
news() { $BIN book stop-news --run "$@" --cell 3404:1504:4:4 --ticks $TICKS --threads 6; }
runs() { for p in $GRIDS; do printf '%s ' "$1/p$p"; done; }
news $(runs $W/e1) --out $W/sn1 > sn1.log
news $(runs $W/e2) --out $W/sn2 > sn2.log
only() {
  mkdir -p $3
  for f in fills.tsv blow-orders.tsv cells.tsv; do awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") c=i; print; next} $c==3404' $1/$f > $3/$f; done
  for f in rr-lots.tsv fills-cap.tsv macd-shape.tsv; do awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print; next} $1==1504{$1=3404; print}' $2/$f > $3/$f; done
  cp $1/fills-parts.tsv $3/
}
for lev in 1 2; do for p in $GRIDS; do only $W/sn$lev/p$p $W/e$lev/p$p $W/x$lev/p$p; done; done
awk -F'\t' 'BEGIN{OFS="\t"} {print} $1==1504{$1=3404; print}' $T/names.tsv > names-step.tsv
echo "books done $(date -u +%T)"
bash $W/gate.sh step
