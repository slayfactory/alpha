#!/bin/sh
# Glue: TK-1125 PS-1512 A (the gate), `book stophole` on the stored thin-window walk of cell 1504; computes nothing. The book store is an
# overlay of the shared one in /dev/shm (kept until the coordinator says so), the hours it lacks are fetched into it.
# systemd-run --unit=tk1125-stop-hole --collect -p MemoryMax=40G -p CPUQuota=400% -p EnvironmentFile=/root/.chft.env sh /data/tk1125/stop-hole/run.sh
set -eu
P=/data/tk1125/stop-hole; W=/data/tk1125/thin-window; S=/dev/shm/tk1125-stop-hole-store; BIN=$P/alpha-wickentry
cd $P
f=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$f" -ge 16 ] || { echo "only $f GB free"; exit 1; }
[ -d $S ] || cp -as /data/tk1125/book-store $S
keys=$(awk -F'\t' '$1==1504{print $3}' $W/run/p0/cells.in | cut -d';' -f2-)
steps="$W/ctx-db/2026-10/ticks.tsv $W/ctx-db/2026-11/ticks.tsv $W/ctx-db/2026-12/ticks.tsv"
s=$(date +%s)
$BIN book stophole --run $W/run/p0 $W/run/p500 $W/run/p250 $W/run/p750 --walk $W/walk-run.tsv --store $S --steps $steps \
  --keys "$keys" --skip LYNUSDT --threads 4 --out $P/out > stophole.log 2> stophole.err || { tail -20 stophole.err; exit 1; }
echo "wall $(( $(date +%s) - s )) s; overlay $(du -sh $S | cut -f1)"
cat stophole.log
md5sum $BIN
df -h / | tail -1
echo DONE
