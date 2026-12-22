#!/usr/bin/env bash
# Glue: TK-1125 the blow entry on every contract, selector off: 6 cells x 4 grids on the short windows. Start only after the registration.
# usage: run-elsewhere.sh <binary of t3/tk1125-blow-elsewhere>; cells = rows of blow-map with topn=0 in the column the engine parses (ids kept)
# systemd-run --unit=tk1125-elserun --collect -p MemoryMax=40G flock /data/p42-engine.lock bash /data/tk1125/blow-elsewhere/run-elsewhere.sh <binary>
set -eu
BIN=$1; P=/data/tk1125/blow-elsewhere; MAP=/data/tk1125/blow-map; CTX=$P/ctx
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
IDS=$(awk -F'\t' '$2~/^(q-be4-w1000|a-be4-w1000|q-be3-w1000-bb2|q-be4-w250|q-be4-w2000|q-be5-w1000-bb2)$/{print $1}' $MAP/cells-read.tsv | paste -sd' ')
md5sum "$BIN" $CTX/*/windows.tsv $CTX/*/ticks.tsv
for p in ${GRIDS:-0 500 250 750}; do
  O=$P/run/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' -v ids=" $IDS " 'BEGIN{OFS="\t"} NR==1{print;next} index(ids," "$1" "){ if (sub(/;topn=25;/,";topn=0;",$3)!=1) exit 3; print}' $MAP/cells-p$p.tsv > $P/run/cells-p$p.tsv
  [ "$(wc -l < $P/run/cells-p$p.tsv)" -eq 7 ]
  "$BIN" retune run --stage dump-site --cells $P/run/cells-p$p.tsv --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --out $O > $O/stdout.json 2> $O/stderr.log
  echo "p$p rc=$? wall=$(( $(date +%s)-s ))s fills $(( $(wc -l < $O/fills.tsv)-1 )) $(du -sh $O | cut -f1)"
done
echo "LYNUSDT fills in grid 0: $(cut -f5 $P/run/p0/fills.tsv | grep -c -x LYNUSDT || true)"
