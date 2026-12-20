#!/usr/bin/env bash
# TK-1125 month C gate part 2: the cache the NEW binary builds gives the stored one-position walk of A r3-ph0 (the bytes of the cache file depend on the thread order, the walk does not)
set -u
BW=${BW:?}; G=/data/tk1125/month-c/gate
$BW walk --fills /data/tk1125/wickwalk/in/fills-r3-ph0.tsv --cache $G/cacheA-r3-ph0.bin --cells /data/tk1125/one-position/cells2.tsv --out $G/walkA2-r3-ph0 --threads 8 --exit-msgs > $G/walkA2.json 2> $G/walkA2.err; echo rc=$?
n=0; d=0
for f in $G/walkA2-r3-ph0/*; do b=$(basename $f); n=$((n+1)); if [ $b = size-coin.tsv ]; then cmp -s <(sort $f) <(sort /data/tk1125/one-position/walk/A-r3-ph0/$b) || { d=$((d+1)); echo DIFF $b; }; else cmp -s $f /data/tk1125/one-position/walk/A-r3-ph0/$b || { d=$((d+1)); echo DIFF $b; }; fi; done
echo "A walk on the new cache: $n files, $d differ (size-coin.tsv compared sorted: its rows are in thread order)"
