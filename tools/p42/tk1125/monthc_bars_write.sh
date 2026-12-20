#!/bin/bash
# TK-1125 month C minute bars, the write step (glue; srv; run as `flock /data/p42-engine.lock systemd-run --unit=tk1125-monthc-bars --wait --pipe bash monthc_bars_write.sh`):
# copy the store to m42.next, `alpha breakout bars-add` the 19 days of 25.11 - 13.12.2026 into the copy (the existing days must be equal, the files are replaced atomically one by one),
# check old vs new (monthc_bars_check.py: 0 old-chunk diffs, 0 funding diffs), and only then swap the changed files into /data/bars/m42 (hard-linked backup m42.pre-monthc, the old inodes stay).
set -euo pipefail
W=/data/tk1125/monthc-bars
cd "$W"
ms() { date +%s%N; }
t0=$(ms)
if [ "${SWAP_ONLY:-0}" = 1 ]; then   # the swap of an m42.next that the check above already passed (files-changed.txt from that run)
  rm -rf /data/bars/m42.pre-monthc
  cp -al /data/bars/m42 /data/bars/m42.pre-monthc
  while read -r f; do mv -f "/data/bars/m42.next/$f" "/data/bars/m42/$f"; done < "$W/files-changed.txt"
  echo "swap wall $(( ($(ms) - t0) / 1000000 )) ms, files $(wc -l < "$W/files-changed.txt")"
  exit 0
fi
rm -rf /data/bars/m42.next
cp -rp /data/bars/m42 /data/bars/m42.next
t1=$(ms); echo "copy wall $(( (t1 - t0) / 1000000 )) ms"
P42_T0=2026-11-25 ./bin/alpha breakout bars-add --src zips --store /data/bars/m42.next --threads 6
t2=$(ms); echo "bars-add wall $(( (t2 - t1) / 1000000 )) ms"
python3 "$W/monthc_bars_check.py" /data/bars/m42 /data/bars/m42.next 2026-11-25 19 "$W/files-changed.txt"
t3=$(ms); echo "check wall $(( (t3 - t2) / 1000000 )) ms"
echo "total wall $(( ($(ms) - t0) / 1000000 )) ms"
