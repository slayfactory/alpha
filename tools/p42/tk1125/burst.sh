#!/bin/sh
# Glue: TK-1125, H-531 (PS-1539) - runs `alpha book burst` over the stored runs of cell 1504 (byte-equal to thin-window/run-db) and the walk
# with the mended exits (the zone pass's, `--beyond-after`). Computes nothing itself. $1 = out dir, the rest = the reader's flags (`--blind`).
# systemd-run --unit=tk1125-burst --collect -p MemoryMax=20G sh /data/tk1125/burst/burst.sh /data/tk1125/burst/blind --blind
set -eu
D=/data/tk1125; P=$D/burst; R=$D/thin-window/run-db; O=$1; shift
s=$(date +%s)
"$P/alpha-wickentry" book burst \
  --run $R/p0 $R/p500 $R/p250 $R/p750 \
  --walk $D/zone/read/walk.tsv \
  --days $D/blow-elsewhere/days.tsv \
  --out "$O" --threads 8 "$@"
echo "wall $(($(date +%s) - s)) s"
