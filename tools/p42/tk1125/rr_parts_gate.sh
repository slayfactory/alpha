#!/usr/bin/env bash
# TK-1125: the gate call with bin/parts against the output of bin/new (596e1be7) in out-gate. On srv, behind the engine lock:
# systemd-run --unit=tk1125-rr-parts-gate --collect -p MemoryMax=40G flock /data/p42-engine.lock bash /data/tk1125/risk-reward/parts-gate.sh
set -u
P=/data/tk1125/risk-reward; CTX=/data/tk1125/retune-v3/ctx/one
exec > $P/parts-gate.log 2>&1
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
ONLY=$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
O=$P/out-parts-gate; rm -rf $O; mkdir -p $O; s=$(date +%s)
$P/bin/parts retune run --stage dump-site --cells $P/cells-gate.tsv --ctx-root $CTX --blocks $BLOCKS --only $ONLY --phases 0 --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --out $O > $O/stdout.json 2> $O/stderr.log
echo "gate rc=$? wall=$(( $(date +%s)-s ))s"
for f in fills.tsv fills-cap.tsv positions-all.tsv positions.tsv macd-shape.tsv rr-lots.tsv rr-positions.tsv rr-cells.tsv cells.tsv blow-orders.tsv; do
  cmp -s $P/out-gate/$f $O/$f && echo "equal $f $(md5sum < $O/$f | cut -c1-32)" || echo "DIFFERS $f"
done
python3 $P/rr_parts_check.py $O
echo "parts rows=$(($(wc -l < $O/fills-parts.tsv)-1))"
md5sum $P/bin/parts
