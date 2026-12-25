#!/bin/sh
# Glue: TK-1125 H-543 T5 / H-551, `alpha-look next-wall` on srv (2 threads, MemoryMax 8G); no computing here.
#   sh /data/tk1125/nextwall/next_wall.sh   (coins.tsv = kb/task/TK-1125/mark-mechanics/stored/coins.tsv beside it)
D=/data/tk1125; P=$D/nextwall
systemd-run --unit=tk1125-nw-read --wait --collect -p MemoryMax=8G -p CPUQuota=200% \
  $P/alpha-look next-wall --ends $D/who-blow/marks25.tsv --beyond $D/wall/tables/wall-beyond.tsv \
  --exinfo $D/exinfo-20261222.json --marks /dev/shm/tk1125-mark /dev/shm/tk1125-mev-mark \
  --weights $P/coins.tsv --spot-work $D/mark-spot --spot-tape /dev/shm/tk1125-spot-tape --threads 2 --out $P/tables >$P/read.log 2>$P/read.err
