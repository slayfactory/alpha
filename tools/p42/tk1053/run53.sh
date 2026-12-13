#!/bin/bash
# TK-1053 chain on srv (one engine process at a time; run45.sh of TK-1045 holds /data/p42-engine.lock per call): G0-a / G0-b gates (base, empty-xx, replay of the stored F3n byte for byte on 14 windows)
# -> m02 smoke with --keep-orders (gates G0-e / G0-f / G0-h read it) -> batches a, b, c (35 cells) -> the null batches n3t_0, n3t_1 (400 draws).
#   systemd-run --unit=tk1053-chain --collect -p MemoryMax=40G -p Nice=10 bash /data/tk1053/code/run53.sh
BIN=/data/tk1053/bin/alpha-tk1051.f880d024; O=/data/tk1053/out; R=/data/tk1053/run; C=/data/tk1053/code
export THREADS=8
say() { echo "$(date -u +%FT%TZ) $*" | tee -a $O/chain.log; }
[ "$(md5sum < $BIN | cut -c1-8)" = f880d024 ] || { say "FAIL binary md5"; exit 1; }
grep -E '^(x_e25_cn|g0_empty|g0_f3n) ' $O/cells_a.txt > $O/cells_g0.txt
say "G0 start"
bash $C/run45.sh $BIN $O/cells_g0.txt $R/g0 $O/xe53.csv || { say "FAIL G0-a (gate of run45.sh)"; exit 1; }
n=0; d=0
for w in y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc; do
  n=$((n+1)); cmp -s $R/g0/run/$w/g0_f3n/short-trades.csv /data/tk1045/run/h383/run/$w/f3n/short-trades.csv || { d=$((d+1)); say "G0-b DIFF $w"; }
done
say "G0-b replay of the stored F3n: windows $n, differing $d"
[ $d -eq 0 ] || { say "FAIL G0-b"; exit 1; }
cat $O/cells_a.txt $O/cells_b.txt $O/cells_c.txt | grep -E '^(x_e25_cn|h0_10|s10k6|s20k6|s33k6|k10n30|k20n30|k33n30|p10k6|p10h0|t10n30|c1) ' | sort -u -k1,1 > $O/cells_smoke.txt
say "smoke m02 start ($(grep -c . $O/cells_smoke.txt) cells)"
KEEP=1 WINS=m02 bash $C/run45.sh $BIN $O/cells_smoke.txt $R/smoke $O/xe53.csv || { say "FAIL smoke"; exit 1; }
for b in a b c; do
  say "batch $b start"
  bash $C/run45.sh $BIN $O/cells_$b.txt $R/$b $O/xe53.csv || { say "FAIL batch $b"; exit 1; }
  say "batch $b done"
done
bash $C/run_nulls53.sh n3t_0 n3t_1 && say "nulls done" || { say "FAIL nulls"; exit 1; }
say "chain done"
