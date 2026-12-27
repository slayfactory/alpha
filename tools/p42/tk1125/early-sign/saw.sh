#!/bin/bash
# Glue, on srv: TK-1125 H-617, the set's lots beside the list - the saw critic's own reader (its binary and command, `saw-critic/run.sh`)
# into this task's directory: each lot's wait, size scale and the limit at the stop's late sale. usage: saw.sh <out in /dev/shm>
set -euo pipefail
B=/data/tk1125/saw-critic/alpha-look; T=/data/p42-tk599/tick-store; S=$1; mkdir -p "$S/seen" "$S/new"
SAW_DUMP=dump.tsv "$B" fast-turn --dir /data/tk1125/newdays/2026-10-01_2026-12-18-warm --from 2026-10-01 --to 2026-12-18 --store /data/tk1125/fast-turn/seen-store --gate 954.20 406.25 52.408 --tape $T --threads 2 --slip /data/tk1125/stop-slip/seen/walk.tsv --out "$S/seen" > "$S/seen.log" 2>&1
SAW_DUMP=dump.tsv "$B" fast-turn --dir /data/tk1125/newdays/2026-02-01_2026-07-31 --from 2026-02-01 --to 2026-07-31 --store /data/tk1125/risk-row/2026-02-01_2026-07-31/warm-store --gate 2141.191 1119.75 68.059 --tape $T --threads 2 --slip /data/tk1125/stop-slip/new/walk.tsv --out "$S/new" > "$S/new.log" 2>&1
ls -la "$S"/*/dump.tsv
