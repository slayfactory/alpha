#!/bin/sh
# Glue: TK-1125 / H-561 on srv. Computes nothing: `alpha-look stick-turn --stage blind|word` over stored rows, marks, spot tapes and
# prints; the live strategy's orders of one grid are unpacked to memory and removed at the end.
# systemd-run --unit=tk1125-stick-turn --collect -p CPUQuota=400% -p MemoryMax=16G sh /data/tk1125/stick-end/stick-turn.sh blind
set -eu
D=/data/tk1125; O=$D/stick-end; W=/dev/shm/tk1125-stick-turn
rm -rf $W; mkdir -p $W
trap 'rm -rf $W' EXIT
tar xzf $D/one-clock/runs.tgz -C $W x1/p0/blow-orders.tsv
s=$(date +%s)
$O/alpha-look stick-turn --stage "${1:?blind|word}" --orders $W/x1/p0/blow-orders.tsv --out $O --threads 4 > $O/$1.log 2>&1 || { tail -20 $O/$1.log; exit 1; }
echo "wall $(( $(date +%s) - s )) s" >> $O/$1.log
