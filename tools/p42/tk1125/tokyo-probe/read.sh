#!/usr/bin/env bash
# TK-1125, В-378: `read.sh <address>` - one pass: the tables of `collect probe-read` on the machine, and the probe's rows, stamps, events and clock log
# copied off, into a new directory data/tk1125/tokyo-probe/<time> (DEST changes the parent). It gets that name only when whole: an earlier pass is never
# written over. Once a day and at hour 66: the machine deletes itself at hour 72. The recorder's files stay there; only their stamps are read.
set -euo pipefail
IP="${1:?address of the probe machine}"
HERE="$(cd "$(dirname "$0")" && pwd)"
. "$HERE/common.sh"
OUT="${DEST:-$HERE/../../../../data/tk1125/tokyo-probe}/$(date +%Y-%m-%dT%H%M%S)"
PART="$OUT.part"
trap 'rc=$?; [ $rc -eq 0 ] || echo "READ FAILED (exit $rc): no new pass, earlier passes are untouched; the unfinished files are in $PART" >&2' EXIT
mkdir -p "$(dirname "$OUT")"
mkdir "$PART"
ssh -n "${PROBE_SSH[@]}" "probe@$IP" 'cd tk1125 && nice -n 15 lib/ld-linux-x86-64.so.2 --library-path lib ./alpha collect probe-read --probe probe --rec data --clock clock.csv && { echo; echo "## Events"; grep -v "\"event\":\"burst\"" probe/probe-events.jsonl | head -60; grep -c "\"event\":\"burst\"" probe/probe-events.jsonl; cat probe/REFUSED disk-guard.log stop.log 2>/dev/null; du -sh data; df -h . | tail -1; }' > "$PART/out.txt"
ssh -n "${PROBE_SSH[@]}" "probe@$IP" 'cd tk1125 && tar -czf - probe clock.csv health.json; [ $? -le 1 ]' > "$PART/probe-rows.tgz"
grep -q "^## The reading rule" "$PART/out.txt"
gzip -t "$PART/probe-rows.tgz"
mv "$PART" "$OUT"
cat "$OUT/out.txt"
ls -l "$OUT"
