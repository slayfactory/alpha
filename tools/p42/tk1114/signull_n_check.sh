#!/bin/bash
# TK-1114 part N (F1–F3): the critic's null of `breakout xgrid` on the REAL windows of the part B / part D proof (fwd m03 n1 wa y08, `vf` batches) on srv, before (the part D binary) and after the repairs.
#   systemd-run --unit=tk1114-n --collect -p MemoryMax=40G -p Nice=10 bash signull_n_check.sh <new bin> <old bin> <vf dir> <out dir>
# Steps (the engine lock is held, one run engine at a time):
#   rp      rules that change part of the signals (no timers): the null off, then 1 / 8 / 32 best cells with a 50-draw panel; the same with the OLD binary (per-cell keys): p per cell and the best of K
#   ro      all rule kinds (timers included): the labels (a timer judged against itself is degenerate)
#   mask    the filter entries: 8 best cells, new and old
#   ref     the independent implementation (`signull_reference.py`) on the stored panels of the new binary, and its negative control
#   sample  `--signal-null-sample K` (K = 8 32 256) on the sweep over every rule kind and every entry: blind to the score; the best of the sample
#   walls   the null alone at 400 draws: 1 / 8 / 32 cells of the best rows and the sample of 32, 3 repeats
set -uo pipefail
BIN=${1:?new binary}; OLD=${2:?old binary}; VF=${3:?vf dir}; OUT=${4:?out dir}
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); STEPS=${STEPS:-rp ro mask ref sample walls}; THREADS=${THREADS:-8}
. /data/tk1107c/code/windows1107.sh
. ${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
mkdir -p "$OUT"; PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
W=${WINDOWS:-"y08 m03 wa n1 fwd"}; tabs=""; for w in $W; do tabs="$tabs --table $VF/$w/b2/batch"; done
E1=$OUT/entries_all.txt; SP1=$VF/wa/spec1.txt
grep -E '^(a|dyh1|dyh0|dzl1|dzl0) ' $VF/wa/entries1.txt > $E1
grep -E '^a ' $VF/wa/entries1.txt > $OUT/entries_a.txt
{ grep -v '^en' "$SP1"; echo "en = all"; echo "xr = none nobelowL_30s nobelowL_60s nobelowL_300s nofav10_60s stuck_60s stuck_300s timer_ent_120s timer_ent_900s"; } > "$OUT/spec_rule.txt"
{ grep -v '^xr' $OUT/spec_rule.txt; echo "xr = nobelowL_60s nobelowL_300s nofav10_60s stuck_60s stuck_300s"; } > $OUT/spec_rule2.txt
echo -e "run\tbin\trc\twall_ms\tsignal_null_wall_s\tstatus" > "$OUT/walls.tsv"
one() {  # <bin> <name> <spec> <entries> [flags]
  local bin=$1 name=$2 spec=$3 ent=$4; shift 4; rm -rf "$OUT/$name"
  local s=$(date +%s%3N)
  $bin breakout xgrid $tabs --graph $P42_GRAPH --entries $ent --spec $spec --out "$OUT/$name" --threads $THREADS --fc --dump --verify-boxes 2 --topk 1000 "$@" > "$OUT/$name.log" 2>&1; local rc=$?
  local w=$(( $(date +%s%3N) - s ))
  echo -e "$name\t$(basename $bin)\t$rc\t$w\t$(python3 -c "
import json;j=json.load(open('$OUT/$name/run.json'));s=j['signal_null']
print('%s\t%s'%(s.get('wall_s'),str(s.get('status'))[:90]))" 2>&1 | tail -1)" | tee -a "$OUT/walls.tsv"
}
digest() {  # <dir> -> md5 of top.csv, sha256 of the sorted dump records
  echo "$(md5sum < $1/top.csv | cut -c1-32) $(cat $1/dump/dump-*.bin | python3 -c "
import sys,hashlib
b=sys.stdin.buffer.read(); n=len(b)//112
print(hashlib.sha256(b''.join(sorted(b[i*112:(i+1)*112] for i in range(n)))).hexdigest()[:16])")"
}
for st in $STEPS; do
  case $st in
    rp)
      one $BIN rp_off $OUT/spec_rule2.txt $OUT/entries_a.txt --signal-null-draws 0
      for k in 1 8 32; do one $BIN rp_k$k $OUT/spec_rule2.txt $OUT/entries_a.txt --signal-null-draws 400 --signal-null-cells $k --signal-null-panel 50 --signal-null-ident; done
      for k in 1 8 32; do one $OLD old_rp_k$k $OUT/spec_rule2.txt $OUT/entries_a.txt --signal-null-draws 400 --signal-null-cells $k --signal-null-panel 50; done
      echo "rp off : $(digest $OUT/rp_off)"; echo "rp k8  : $(digest $OUT/rp_k8)"; echo "rp k32 : $(digest $OUT/rp_k32)"; echo "old k32: $(digest $OUT/old_rp_k32)" ;;
    ro)
      one $BIN ro_k8 $OUT/spec_rule.txt $OUT/entries_a.txt --signal-null-draws 400 --signal-null-cells 8 --signal-null-panel 50
      one $OLD old_ro_k8 $OUT/spec_rule.txt $OUT/entries_a.txt --signal-null-draws 400 --signal-null-cells 8 --signal-null-panel 50 ;;
    mask)
      one $BIN mask_off $SP1 $E1 --signal-null-draws 0
      one $BIN mask_k8 $SP1 $E1 --signal-null-draws 400 --signal-null-cells 8 --signal-null-panel 50
      one $OLD old_mask_k8 $SP1 $E1 --signal-null-draws 400 --signal-null-cells 8 --signal-null-panel 50
      echo "mask off: $(digest $OUT/mask_off)"; echo "mask k8 : $(digest $OUT/mask_k8)" ;;
    ref)
      for r in rp_k8 rp_k32 ro_k8 mask_k8; do
        [ -f $OUT/$r/signull-panel.json ] || { echo "$r: no panel (the null was not applicable)"; continue; }
        echo "== $r"; python3 $HERE/../tk1112/signull_reference.py $OUT/$r/signull-panel.json | tail -n 3
        python3 $HERE/../tk1112/signull_reference.py $OUT/$r/signull-panel.json --negative | tail -n 2
      done ;;
    sample)
      one $BIN sm_off $OUT/spec_rule.txt $E1 --signal-null-draws 0
      for k in 8 32 256; do one $BIN sm_k$k $OUT/spec_rule.txt $E1 --signal-null-draws 400 --signal-null-sample $k --signal-null-panel 20; done
      one $BIN sm_k32_seed2 $OUT/spec_rule.txt $E1 --signal-null-draws 400 --signal-null-sample 32 --signal-null-seed 7
      echo "sample off: $(digest $OUT/sm_off)"; echo "sample k32: $(digest $OUT/sm_k32)" ;;
    walls)
      for rep in 1 2 3; do
        for k in 1 8 32; do one $BIN w_k${k}_$rep $OUT/spec_rule2.txt $OUT/entries_a.txt --signal-null-draws 400 --signal-null-cells $k; done
        one $BIN w_s32_$rep $OUT/spec_rule.txt $E1 --signal-null-draws 400 --signal-null-sample 32
      done ;;
    *) echo "unknown step $st"; exit 2 ;;
  esac
done
for r in rp_k8 ro_k8 mask_k8 sm_k32; do [ -f $OUT/$r/signal_null.txt ] && { echo "== $r"; cut -c1-420 $OUT/$r/signal_null.txt; }; done
