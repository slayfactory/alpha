#!/bin/bash
# TK-1125 engine speed-up 3 gate for one binary under ONE hold of the engine lock (no pkill, nothing killed; flock waits).
#   usage on srv: bash speed_chain_final.sh <label> <binary> [full]
# 1. 300 cells (every axis level + cells 0 / 1 / 4, s300.tsv), 8 threads, against run K's stored outputs (3 sum columns 1e-9 / 1e-12 relative, the rest byte-equal).
# 2. the deterministic probe: 12 coins x 300 cells, the run K binary at 1 thread vs <binary> at 1 and 8 threads, ONE stage label for all three so the book headers are byte-equal;
#    the pair directories hold book / cells / coin3 only (run.json, stdout.json and time.txt carry paths and wall times); guard.py equiv records the byte-for-byte comparison.
# 3. with `full`: the full 2 991-cell pass (stage edge = run K header), perf on, compared with run K's stored book.
set -u
LABEL=${1:?label}; BIN=${2:?binary}; FULL=${3:-}
W=/data/tk1125/engine-speed; K=/data/tk1125/retune-k/edge
cd $W
exec 9>>/data/p42-engine.lock
flock 9
echo "lock taken $(date +%T)"
ONLY=$(cat /data/tk1125/retune-v3/ctx/one/2026-1*/windows.tsv | cut -f2 | grep USDT | sort -u | awk "NR%12==1" | paste -sd,)
echo "only: $ONLY"
STAGE=edge PERF=1 bash speed_nl.sh ${LABEL}_300 $BIN s300.tsv
python3 speed_cmpcols.py $W/${LABEL}_300/book.tsv $K/book.tsv
for f in cells coin3; do cmp <(grep -v '^#' $W/${LABEL}_300/$f.tsv) <(grep -v '^#' $K/$f.tsv) >/dev/null 2>&1 && echo "$f.tsv: equal to run K" || echo "$f.tsv: differs from run K (rows: $(grep -vc '^#' $W/${LABEL}_300/$f.tsv) vs $(grep -vc '^#' $K/$f.tsv))"; done
export STAGE=probe
if [ ! -d $W/probe_k_1t ] || [ ! -s $W/probe_k_1t/book.tsv ]; then THREADS=1 ONLY=$ONLY bash speed_nl.sh probe_k_1t /data/tk1125/engine-speed/bin-k s300.tsv; fi
THREADS=1 ONLY=$ONLY bash speed_nl.sh probe_${LABEL}_1t $BIN s300.tsv
THREADS=8 ONLY=$ONLY bash speed_nl.sh probe_${LABEL}_8t $BIN s300.tsv
unset STAGE
P=$W/probe-pairs-$LABEL; rm -rf $P; mkdir -p $P/old $P/new1 $P/new8
for f in book cells coin3; do
  cp $W/probe_k_1t/$f.tsv $P/old/; cp $W/probe_${LABEL}_1t/$f.tsv $P/new1/; cp $W/probe_${LABEL}_8t/$f.tsv $P/new8/
done
md5sum $P/*/*.tsv
python3 /data/tk1125/engine-speed/guard/guard.py equiv --new $BIN --old /data/tk1125/engine-speed/bin-k --scope wickentry --pair $P/old $P/new1 --pair $P/old $P/new8
if [ "$FULL" = full ]; then
  STAGE=edge PERF=1 bash speed_nl.sh ${LABEL}_full $BIN /data/tk1125/retune-k/cells-k.tsv
  python3 speed_cmpcols.py $W/${LABEL}_full/book.tsv $K/book.tsv
  for f in cells coin3; do cmp <(grep -v '^#' $W/${LABEL}_full/$f.tsv) <(grep -v '^#' $K/$f.tsv) >/dev/null 2>&1 && echo "$f.tsv: equal to run K" || echo "$f.tsv: differs from run K"; done
fi
echo "chain ${LABEL} done $(date +%T)"
