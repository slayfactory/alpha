#!/usr/bin/env bash
# TK-1125 the map of the blow (PS-1476): the walk over stored books only, then `book rings`. Start after the run (64 cells x 4 grids).
# systemd-run --unit=tk1125-map-read --collect -p MemoryMax=16G bash /data/tk1125/map-read/read-map.sh
set -eu
R=/data/tk1125/blow-map; P=/data/tk1125/map-read; B=$P/alpha-wickentry; cd $P
for p in 0 250 500 750; do [ -s $R/run/p$p/run.json ] || { echo "grid $p is not there"; exit 1; }; done
free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 20 ] || { echo "only $free GB free"; exit 1; }
runs="$R/run/p0 $R/run/p250 $R/run/p500 $R/run/p750"
fills=$(for d in $runs; do echo $d/fills.tsv; done)
s=$(date +%s%N)
$B book walk --fills $fills --store /data/tk1125/book-store --stored-only --threads 6 --out walk.tsv > walk.summary 2> walk.err
echo "walk wall=$(( ($(date +%s%N)-s)/1000000 )) ms"
s=$(date +%s%N)
$B book rings --run $runs --names $R/cells-read.tsv --walk walk.tsv --gap 0.17 --gap-slow 0.30 --out out > rings.log 2>&1
echo "rings wall=$(( ($(date +%s%N)-s)/1000000 )) ms"
cat rings.log
md5sum $B walk.tsv out/*.tsv; du -sh $P; df -h / | tail -1
