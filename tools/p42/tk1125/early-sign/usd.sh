#!/bin/bash
# Glue, on srv: TK-1125 H-617, the $ of the passing signs (`early-sign.md`). usage: usd.sh feb|seen <out> (stored lots, tape, books; 3 threads). Run with -p EnvironmentFile=/root/.chft.env (the book reader builds its vendor client)
set -euo pipefail
which=$1; out=$2
D=/data/tk1125/early-sign; TICKS=/data/p42-tk599/tick-store; mkdir -p "$out"; s=$(date +%s)
if [ "$which" = feb ]; then
  # the lots and prices of the critic's gate 2 141 / 68; the store: `warm.sh` over a first run's `early-moments.tsv`
  N=/data/tk1125/newdays/2026-02-01_2026-07-31
  args=(--runs "$N/sn/p0" "$N/sn/p500" "$N/sn/p250" "$N/sn/p750" --walk "$N/walk-news.tsv" --from 2026-02-01 --to 2026-07-31 --opened /data/tk1125/newdays/open.ok
    --store "${STORE:-/dev/shm/tk1125-early/store-feb}"
    # an exit without a book is charged from the walked lots of cell 1504, as the critic's reading charges it
    --pool-walk "$N/walk-news.tsv" --pool-run "$N/sn/p0" --pool-run "$N/sn/p500" --pool-run "$N/sn/p250" --pool-run "$N/sn/p750" --pool-cell 1504)
else
  N=/data/tk1125/newdays/2026-10-01_2026-12-18-warm
  args=(--runs "$N/sn/p0" "$N/sn/p500" "$N/sn/p250" "$N/sn/p750" --walk "$N/walk-news.tsv" --from 2026-10-01 --to 2026-12-18 --store /data/tk1125/exit-split/store-seen
    --pool-walk "$N/walk-news.tsv" --pool-run "$N/sn/p0" --pool-run "$N/sn/p500" --pool-run "$N/sn/p250" --pool-run "$N/sn/p750" --pool-cell 1504)
fi
signs=()
for series in "100ms sec" "100ms bars" "50ms sec" "50ms bars" "25ms sec" "25ms bars"; do signs+=(--sign "turn $series"); done
for series in "50ms bars" "25ms bars"; do signs+=(--sign "zero $series"); done
for n in 5 20 80; do signs+=(--sign "turn $n prints" --sign "zero $n prints"); done
for g in "a third after +1 %" "a third after +1.5 %" "a half after +1 %" "a half after +1.5 %"; do signs+=(--sign "give back $g"); done
signs+=(--sign "at once (control)")
"$D/alpha-look" risk-set --stage early --base-cell 3404 "${args[@]}" "${signs[@]}" --days "$N/list/days.tsv" --ticks "$N"/list/ctx/*/ticks.tsv --tape "$TICKS" --threads 3 --out "$out"
echo "wall_s $(($(date +%s) - s))"
