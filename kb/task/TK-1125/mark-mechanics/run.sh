#!/bin/sh
# Glue: TK-1125 mark study, block M, on srv. $1 = draw | fetch | read | liq. Computes nothing: the draw and the tables are `alpha-look mark-mech`, the mark rows come by `alpha-wickentry new-highs wall-fetch`.
# systemd-run --unit=tk1125-mmk-<mode> --collect -p MemoryMax=24G -p EnvironmentFile=/root/.chft.env sh /data/tk1125/mark-mech/run.sh <mode>
set -eu
W=/data/tk1125/mark-mech; B=$W/alpha-look; F=/data/tk1125/beforewall/alpha-wickentry-h1; R=/dev/shm/tk1125-mark-rnd
cd $W; s=$(date +%s)
case $1 in
  draw)  $B mark-mech --mode draw --out $W/draw > draw.log 2> draw.err || { tail -20 draw.err; exit 1; }; cat draw.log ;;
  fetch)
    free=$(df --output=avail -BG /dev/shm | tail -1 | tr -dc 0-9); [ "$free" -ge 6 ] || { echo "only $free GB free in /dev/shm"; exit 1; }
    $F new-highs wall-fetch --list $W/draw/need-random.tsv --out $R > fetch.log 2> fetch.err || { tail -5 fetch.err; exit 1; }
    cat fetch.log; du -sm $R ;;
  read)  $B mark-mech --mode read --set stored=/dev/shm/tk1125-mark random=$R --out $W/tables > read.log 2> read.err || { tail -20 read.err; exit 1; }; cat read.err ;;
  liq)   $B mark-mech --mode liq --out $W/tables > liq.log 2> liq.err || { tail -20 liq.err; exit 1; } ;;
esac
echo "DONE $1 $(( $(date +%s) - s )) s"
