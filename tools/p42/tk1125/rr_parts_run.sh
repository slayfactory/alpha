#!/usr/bin/env bash
# TK-1125 risk-reward, the SECOND pass (parts): the 165 cells whose lot can leave in pieces (t, m, h, s with rp=0.5) x grids 0 / 250 / 500 / 750, the call of run-rr.sh with bin/parts.
# systemd-run --unit=tk1125-rr-parts --collect -p MemoryMax=40G flock /data/p42-engine.lock bash /data/tk1125/risk-reward/run-parts.sh
set -eu
P=/data/tk1125/risk-reward; CTX=/data/tk1125/retune-v3/ctx/one
cd $P
md5sum -c parts.md5
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
ONLY=$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
for p in ${GRIDS:-0 500 250 750}; do
  O=$P/run-parts/p$p; mkdir -p $O; s=$(date +%s)
  bin/parts retune run --stage dump-site --cells $P/cells-parts-p$p.tsv --ctx-root $CTX --blocks $BLOCKS --only $ONLY --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --out $O > $O/stdout.json 2> $O/stderr.log
  echo "p$p rc=$? wall=$(( $(date +%s)-s ))s $(du -sh $O | cut -f1)"
  # these cells' rows of the registered run, byte for byte
  if awk -F'\t' 'NR==FNR { if (FNR>1) want[$1]=1; next } FNR==1 || ($1 in want)' cells-parts-p$p.tsv run/p$p/fills.tsv | cmp -s - $O/fills.tsv
  then echo "p$p fills.tsv = the registered run's rows"; else echo "p$p fills.tsv DIFFERS from the registered run"; exit 1; fi
  python3 rr_parts_check.py $O
done
