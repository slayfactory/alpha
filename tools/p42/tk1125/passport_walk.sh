#!/bin/sh
# Glue: TK-1125, PS-1529 R step - the walk of cell 1504 (1700 in the stored run) with the mended exits (`book walk --beyond-after`, the
# binary of leverage 2). Gate first: without the flag the same binary must give the stored walk's rows of the cell byte for byte.
# Computes nothing itself. The vendor's key comes from the unit's environment file.
# systemd-run --unit=tk1125-passport-walk --collect -p MemoryMax=12G -p CPUQuota=300% -p Nice=10 -p EnvironmentFile=/root/.chft.env \
#   sh /data/tk1125/passport/walk.sh
set -eu
D=/data/tk1125; P=$D/passport; R=$D/recheck; S=/dev/shm/tk1125-passport-store; BIN=$D/lev2/bin/alpha-wickentry-beyond
s=$(date +%s)
rm -rf $S
cp -as $D/book-store $S
cd $R
fills=
for p in 0 500 250 750; do fills="$fills run/p$p/fills.tsv"; done
$BIN book walk --fills $fills --cells 1700 --store $S --threads 3 --out $P/walk-off.tsv > $P/walk-off.summary 2> $P/walk-off.err || { tail -5 $P/walk-off.err; exit 1; }
awk -F'\t' 'NR==1 || $2==1700' walk.tsv | cmp - $P/walk-off.tsv && echo "gate: flag off equals the stored walk of the cell"
$BIN book walk --beyond-after --fills $fills --cells 1700 --store $S --threads 3 --out $P/walk-beyond.tsv > $P/walk-beyond.summary 2> $P/walk-beyond.err || { tail -5 $P/walk-beyond.err; exit 1; }
rm -rf $S
cat $P/walk-beyond.summary
echo "wall $(($(date +%s) - s)) s"
