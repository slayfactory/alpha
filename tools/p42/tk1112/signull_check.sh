#!/bin/bash
# TK-1112 part D (round 2): the critic's null on the mask and rule axes on the REAL windows of the part B proof (fwd m03 n1 wa y08, batches with the unfiltered config, four engine-built filtered twins and the
# `from=` lines of the same filters, columns of `breakout xcols` beside the superset) on srv.
#   systemd-run --unit=tk1112-signull --collect -p MemoryMax=40G -p Nice=10 bash signull_check.sh <bin> <vf dir> <src dir> <out dir>
# Steps (the engine lock is held, one run engine at a time):
#   mask   the sweep over the entries (`en = all`, 5184 exit configs) with the null off and on (400 draws, the 8 best filter rows, 50 draws stored as a panel): top.csv and the sorted dump equal; the walls
#   rule   the same entries with a rule axis `xr`, null off and on: the same checks; the best rows with a rule are judged against the timer column of their age
#   ref    the independent reference implementation (`signull_reference.py`) on the two stored panels, and its negative control (a different seed must be found)
#   walls  the null alone at 400 draws for 1, 8 and 32 cells (the sweep is the same, only `--signal-null-cells` changes)
set -uo pipefail
BIN=${1:?binary}; VF=${2:?vf dir}; SRC=${3:?source dir}; OUT=${4:?out dir}
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); STEPS=${STEPS:-mask rule ruleonly ruleonly2 ref walls}; THREADS=${THREADS:-8}
. /data/tk1107c/code/windows1107.sh
. ${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
mkdir -p "$OUT"; PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
W=${WINDOWS:-"y08 m03 wa n1 fwd"}; tabs=""; for w in $W; do tabs="$tabs --table $VF/$w/b2/batch"; done
# the batches hold the unfiltered config `a` (and, per window, engine-built twins with that window's own thresholds): one entries file for all windows takes `a` and the `from=` lines (the thresholds of wa)
E1=$OUT/entries_all.txt; SP1=$VF/wa/spec1.txt
grep -E '^(a|dyh1|dyh0|dzl1|dzl0) ' $VF/wa/entries1.txt > $E1
{ cat "$SP1" | grep -v '^en'; echo "en = all"; echo "xr = none nobelowL_30s nobelowL_60s nobelowL_300s nofav10_60s stuck_60s stuck_300s timer_ent_120s timer_ent_900s"; } > "$OUT/spec_rule.txt"
echo -e "run\trc\twall_ms\teval_wall_s\tcpu_s\tsignal_null_wall_s\tstatus" > "$OUT/walls.tsv"
one() {  # <name> <spec> <entries> [flags]
  local name=$1 spec=$2 ent=$3; shift 3; rm -rf "$OUT/$name"
  local s=$(date +%s%3N)
  $BIN breakout xgrid $tabs --graph $P42_GRAPH --entries $ent --spec $spec --out "$OUT/$name" --threads $THREADS --fc --dump --verify-boxes 2 --topk 1000 "$@" > "$OUT/$name.log" 2>&1; local rc=$?
  local w=$(( $(date +%s%3N) - s ))
  echo -e "$name\t$rc\t$w\t$(python3 -c "
import json;j=json.load(open('$OUT/$name/run.json'));s=j['signal_null']
print('%.3f\t%.2f\t%s\t%s'%(j['wall_s'],j['cpu_s'],s.get('wall_s'),str(s.get('status'))[:70]))")" | tee -a "$OUT/walls.tsv"
}
digest() {  # <dir> -> md5 of top.csv, sha256 of the sorted dump records
  echo "$(md5sum < $1/top.csv | cut -c1-32) $(cat $1/dump/dump-*.bin | python3 -c "
import sys,hashlib
b=sys.stdin.buffer.read(); n=len(b)//112
print(hashlib.sha256(b''.join(sorted(b[i*112:(i+1)*112] for i in range(n)))).hexdigest()[:16])")"
}
for st in $STEPS; do
  case $st in
    mask)
      one mask_off $SP1 $E1 --signal-null-draws 0
      one mask_on $SP1 $E1 --signal-null-draws 400 --signal-null-cells 8 --signal-null-panel 50
      echo "mask  off: $(digest $OUT/mask_off)"; echo "mask  on : $(digest $OUT/mask_on)" ;;
    rule)
      one rule_off $OUT/spec_rule.txt $E1 --signal-null-draws 0
      one rule_on $OUT/spec_rule.txt $E1 --signal-null-draws 400 --signal-null-cells 8 --signal-null-panel 50
      echo "rule  off: $(digest $OUT/rule_off)"; echo "rule  on : $(digest $OUT/rule_on)" ;;
    ruleonly)
      # no filter entry in the run (the config `a` alone): the best rows with an action are the rule exits
      grep -E '^a ' $VF/wa/entries1.txt > $OUT/entries_a.txt
      one ro_off $OUT/spec_rule.txt $OUT/entries_a.txt --signal-null-draws 0
      for k in 1 8 32; do one ro_k$k $OUT/spec_rule.txt $OUT/entries_a.txt --signal-null-draws 400 --signal-null-cells $k --signal-null-panel 50; done
      echo "ruleonly off : $(digest $OUT/ro_off)"; echo "ruleonly k8  : $(digest $OUT/ro_k8)"; echo "ruleonly k32 : $(digest $OUT/ro_k32)" ;;
    ruleonly2)
      # only rules that fire on a part of the signals (no timers, no `none`): every best row is a rule exit and the draws are not the whole pool
      { grep -v '^xr' $OUT/spec_rule.txt; echo "xr = nobelowL_60s nobelowL_300s nofav10_60s stuck_60s stuck_300s"; } > $OUT/spec_rule2.txt
      grep -E '^a ' $VF/wa/entries1.txt > $OUT/entries_a.txt
      one rp_off $OUT/spec_rule2.txt $OUT/entries_a.txt --signal-null-draws 0
      for k in 1 8 32; do one rp_k$k $OUT/spec_rule2.txt $OUT/entries_a.txt --signal-null-draws 400 --signal-null-cells $k --signal-null-panel 50; done
      echo "rule-part off : $(digest $OUT/rp_off)"; echo "rule-part k8  : $(digest $OUT/rp_k8)"; echo "rule-part k32 : $(digest $OUT/rp_k32)" ;;
    ref)
      for r in mask_on rule_on ro_k8 rp_k8 rp_k32; do
        [ -f $OUT/$r/signull-panel.json ] || { echo "$r: no panel (the null was not applicable)"; continue; }
        python3 $HERE/signull_reference.py $OUT/$r/signull-panel.json | tail -n 3
        python3 $HERE/signull_reference.py $OUT/$r/signull-panel.json --negative | tail -n 2
      done ;;
    walls)
      for k in 1 8 32; do one rule_k$k $OUT/spec_rule.txt $E1 --signal-null-draws 400 --signal-null-cells $k; done
      for k in 1 8 32; do one mask_k$k $SP1 $E1 --signal-null-draws 400 --signal-null-cells $k; done ;;
    *) echo "unknown step $st"; exit 2 ;;
  esac
done
for r in mask_on rule_on ro_k8 rp_k8; do [ -f $OUT/$r/signal_null.txt ] && { echo "== $r"; cat $OUT/$r/signal_null.txt | cut -c1-400; }; done
