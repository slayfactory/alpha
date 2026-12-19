#!/bin/bash
# TK-1125 «flat with spikes»: EK2 (chunked = continuous) and EK4 (the stored centre is the base's) on real coins of part A (SPEC § 6, A5; decision В-346).
# Glue only: the computing code is Rust (`alpha-wickfit ek`, src/wickfit/regimeek.rs; В-339). Run on srv under `flock /data/p42-engine.lock systemd-run --unit=tk1125-fsek ...` (one engine at a time, no pkill).
# 1. the position coins = the coins of the lots FS1-w15-q50 flags in A (registered verdicts); 2. `alpha-wickfit ek` on them and 10 controls (seed 7); 3. the registered gate rerun on the stored files (determinism),
# on the continuous rebuild (EK2) and on the base-window rebuild (EK4); 4. the per-fill verdicts compared (the flags that change).
set -u
R=/data/tk1125/flat-spikes
EK=${EK:-$R/ek}
BF=${BF:-$EK/bin/alpha-wickfit}
K42=/data/bars/k42
FA=/data/tk1125/wickwalk/in/fills-r3-ph0.tsv
SF=/data/tk1125/trend-filter-v6/source/source-fail.txt
REG=$R/run/gate-main-A/A-r3-ph0
MA=2026-10-14:2026-11-13
MB=2026-09-14:2026-10-13
G=$EK/flat_spikes_ek_glue.py
OUT=$EK/out
mkdir -p $OUT $EK/logs
RT=$EK/run.txt
w() { awk -v a=$1 -v b=$(date +%s.%N) 'BEGIN{printf "%.1f", b-a}'; }
{
  echo "# TK-1125 flat-spikes EK2 / EK4 $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "binary: $(md5sum $BF)"
  echo "base fills A: $(sha256sum $FA | cut -d' ' -f1)  $FA"
  echo "g42 listing md5 (name, size, mtime): $(ls -l --time-style=+%s $K42/*.g42 | awk '{print $5,$6,$7}' | md5sum | cut -d' ' -f1)"
} | tee $RT
T0=$(date +%s.%N)
POS=$(python3 -I $G coins $FA $REG fs1-w15-q50-s1 | paste -sd, -)
echo "position coins (K of FS1-w15-q50 in A): $POS" | tee -a $RT
s=$(date +%s.%N)
$BF ek --fills $FA --stored $K42 --month $MA --month $MB --syms $POS --controls 10 --seed 7 --out $OUT --threads 4 > $EK/logs/ek.out 2> $EK/logs/ek.err
rc=$?; echo "WALL ek rc=$rc $(w $s) s" | tee -a $RT
cat $EK/logs/ek.out | tee -a $RT
[ $rc -eq 0 ] || exit $rc
CHK=$(cut -f1 $OUT/coins.txt | grep -v '^#' | tr '\n' ' ')
mk_alt() { # name, k42 dir of the rebuilt coins or "", g42 dir of the rebuilt coins (empty: the canary, the g42 of the first position coin is left out)
  d=$EK/alt-$1; rm -rf $d; mkdir -p $d
  for f in $K42/*; do ln -s $f $d/$(basename $f); done
  [ -z "$3" ] && { rm $d/${POS%%,*}.g42; return; }
  for c in $CHK; do
    [ -n "$2" ] && ln -sf $2/$c.k42 $d/$c.k42
    ln -sf $3/$c.g42 $d/$c.g42
  done
}
mk_alt cont $OUT/store-cont $OUT/store-cont
mk_alt base "" $OUT/store-base
mk_alt canary "" ""
rc_all=0
for V in reg cont base canary; do
  D=$K42; [ $V != reg ] && D=$EK/alt-$V
  s=$(date +%s.%N)
  $BF regime --grid fs --part A-r3-ph0=$FA --k42 $D --g42 $D --month $MA --price-unknown-syms $SF --out $EK/gate-$V --threads 8 > $EK/logs/gate-$V.json 2> $EK/logs/gate-$V.err
  rc=$?; rc_all=$((rc_all+rc)); echo "WALL gate $V rc=$rc $(w $s) s" | tee -a $RT
done
# determinism: the rerun on the stored files must equal the registered verdicts
python3 -I $G flags $FA $REG $EK/gate-reg/A-r3-ph0 $OUT/flags-registered-vs-rerun.md | tail -3 | tee -a $RT
for V in cont base canary; do
  echo "== $V (rerun on the stored files vs rerun on the rebuilt coins; canary = no g42 for ${POS%%,*}, changes expected on its fills only) ==" | tee -a $RT
  python3 -I $G flags $FA $EK/gate-reg/A-r3-ph0 $EK/gate-$V/A-r3-ph0 $OUT/flags-$V.md | head -30 | tee -a $RT
done
echo "canary: changed rows of other coins than ${POS%%,*}: $(grep -E '^\| [a-z0-9-]+ \| [A-Z0-9]+USDT' $OUT/flags-canary.md | grep -vc "| ${POS%%,*} |")" | tee -a $RT
echo "WALL total $(w $T0) s; rc_sum=$rc_all" | tee -a $RT
exit $rc_all
