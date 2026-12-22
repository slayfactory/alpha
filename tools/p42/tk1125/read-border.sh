#!/bin/sh
# Glue: the tables of the border by the size of the blow at the MODEL price (TK-1125, PS-1487), after `run-border.sh`.
# No `--walk`: the real price waits for a walk that does not sell at bids the crash has already removed.
set -eu
P=/data/tk1125/border; M=/data/tk1125/line-flight/run; cd $P
R=""; BR=""
for p in 0 250 500 750; do R="$R run/p$p"; BR="$BR $M/p$p"; done
./alpha-wickentry book flight --border --run $R --base-run $BR --names names.tsv --out out
md5sum alpha-wickentry out/*.tsv
