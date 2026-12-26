#!/usr/bin/env bash
# TK-1125, В-378: `read.sh <address>` - one pass: the tables of `collect probe-read` on the machine, and the probe's rows, events and clock log copied
# off (the machine deletes itself after 72 h: run before). The recorder's quotes and trades stay there, only their stamps are read.
set -euo pipefail
IP="${1:?address of the probe machine}"
HERE="$(cd "$(dirname "$0")" && pwd)"
. "$HERE/common.sh"
OUT="$HERE/../../../../kb/task/TK-1125/tokyo-probe"
mkdir -p "$OUT"
ssh -n "${PROBE_SSH[@]}" "probe@$IP" 'cd tk1125 && nice -n 15 lib/ld-linux-x86-64.so.2 --library-path lib ./alpha collect probe-read --probe probe --rec data --clock clock.csv; echo; echo "## Events"; grep -v "\"event\":\"burst\"" probe/probe-events.jsonl | head -60; grep -c "\"event\":\"burst\"" probe/probe-events.jsonl; cat probe/REFUSED disk-guard.log 2>/dev/null; du -sh data; df -h . | tail -1' | tee "$OUT/out.txt"
ssh -n "${PROBE_SSH[@]}" "probe@$IP" 'cd tk1125 && tar -czf - probe clock.csv health.json; [ $? -le 1 ]' > "$OUT/probe-rows.tgz"
ls -l "$OUT"
