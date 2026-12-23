#!/bin/sh
# Glue: TK-1125 H-528, the walk with the mended exits (`--beyond-after`) over a turn's four grids, then `book hold`. $1 = the turn's run dirs
# (p0 p500 p250 p750), $2 = the out dir, the rest = the reader's own flags (`--cell kind:d:id`, `--gate-run`). WALKBIN and BIN are the
# binaries; a walk.tsv already there is kept. Computes nothing.
# systemd-run --unit=tk1125-hold-read --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env \
#   -E WALKBIN=.. -E BIN=.. sh /data/tk1125/hold/read.sh <runs> <out> ...
set -eu
R=$1; O=$2; shift 2
S=/dev/shm/tk1125-hold-store-$$
mkdir -p $O; cd $O
if [ ! -s walk.tsv ]; then
  rm -rf $S; cp -as /data/tk1125/book-store $S
  printf 'AKEUSDT\t1793897997398\n' > arrival.tsv
  $WALKBIN book store --list arrival.tsv --store $S --threads 2 --streams 1
  s=$(date +%s)
  $WALKBIN book walk --beyond-after --fills $R/p0/fills.tsv $R/p500/fills.tsv $R/p250/fills.tsv $R/p750/fills.tsv --store $S --threads 6 \
    --out walk.part > walk.summary 2> walk.err || { tail -20 walk.err; rm -rf $S; exit 1; }
  mv walk.part walk.tsv
  echo "walk wall $(( $(date +%s) - s )) s lots $(( $(wc -l < walk.tsv) - 1 ))"
  rm -rf $S
fi
s=$(date +%s)
$BIN book hold --run $R/p0 $R/p500 $R/p250 $R/p750 --walk walk.tsv --days /data/tk1125/blow-elsewhere/days.tsv --threads 6 --out tables "$@" \
  > hold.log 2> hold.err || { tail -5 hold.err; exit 1; }
echo "reader wall $(( $(date +%s) - s )) s"
echo DONE
