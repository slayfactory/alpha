#!/bin/bash
# TK-1114 part S: the cost of the stake weight axis in a sweep. A paired run on ONE thread, instructions (perf stat, user mode) and the evaluator's own cpu seconds, TK-1110's R4 sweep (K0N,
# 13 x 8 x 2 x 3 x 5 exit configs, the portfolio keys of the spec) on the 16 windows, the weights `wt_ia` / `wt_hs` imported beside the tables (`wt_check.sh`). Arms, alternating in rounds:
#   old   the master binary, the spec as it is
#   new   the new binary, the spec as it is           (the plain path: top.csv and the dump are master's, the cost is the code that stayed)
#   w1    the new binary, spec + `wt = one`           (one weight value: no extra walk; byte-equal to old)
#   w2    spec + `wt = one wt_ia`                     (one more value, the kept trade list on)         w2n  the same with P42_XWT_NOKEEP=1 (the book walks again for every value)
#   w3    spec + `wt = one wt_ia wt_hs`               (two more)                                       w3n  the same, no kept list
#   wx    spec + `wt = one two`                       (the control: every money field of position 1 twice position 0's)
#   VERIFY=<boxes re-walked one by one per box, default 2 = the proof configuration; 0 = a production sweep>
#   systemd-run --unit=tk1114-pair --collect -p MemoryMax=40G -p Nice=10 bash wt_pair.sh <new bin> <old bin> <src dir> <tables dir (linked, with the weights)> <out dir> [rounds]
set -uo pipefail
NEW=${1:?new binary}; OLD=${2:?old binary}; SRC=${3:?source dir}; TB=${4:?tables dir}; OUT=${5:?out dir}; ROUNDS=${6:-2}; VERIFY=${VERIFY:-2}
GRAPH=${GRAPH:-/data/p42-review/fx300rk-jw33-0221/graph.json}; ENT=${ENT:-/data/tk1108/x_entry.txt}; ENTRY=${ENTRY:-x_e25_cn}
SPEC=${SPEC:-$SRC/kb/task/TK-1110/specs/r4_lot.txt}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
mkdir -p "$OUT"; . $HERE/../tk1054/engine-lock.sh; P42_MODE=exclusive PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
e0=$(grep "^$ENTRY " $ENT | head -1); tabs=""; for w in $(ls $TB); do tabs="$tabs --table $TB/$w/$ENTRY"; done
echo -e "run\tbin\tspec_extra\tenv\trc\tinstructions_user\twall_ms\teval_wall_s\tcpu_s\ttop_md5\tdump_sha256_16" > "$OUT/pair.tsv"
mkspec() { cp "$SPEC" "$OUT/spec-$1.txt"; [ -n "$2" ] && echo "wt = $2" >> "$OUT/spec-$1.txt"; }
one() {  # <tag> <bin> <spec tag> <env> [flags]
  local tag=$1 bin=$2 sp=$3 env=$4; shift 4; rm -rf "$OUT/$tag"
  local s=$(date +%s%3N)
  env $env perf stat -x, -e instructions:u -o "$OUT/$tag.perf" $bin breakout xgrid $tabs --graph $GRAPH --entry "$e0" --spec "$OUT/spec-$sp.txt" --out "$OUT/$tag" --threads 1 --fc --dump --verify-boxes $VERIFY --topk 1000 --null-draws 0 "$@" > "$OUT/$tag.log" 2>&1; local rc=$?
  local w=$(( $(date +%s%3N) - s ))
  local ins=$(grep instructions "$OUT/$tag.perf" | cut -d, -f1)
  local top=$(md5sum < "$OUT/$tag/top.csv" | cut -c1-32)
  local dmp=$(python3 $HERE/wt_dump.py same "$OUT/$tag/dump" "$OUT/$tag/dump" | sed 's/.*digest \([0-9a-f]*\) vs.*/\1/')
  local js=$(python3 -c "import json;j=json.load(open('$OUT/$tag/run.json'));print('%.3f\t%.3f'%(j['wall_s'],j['cpu_s']))")
  echo -e "$tag\t$(basename $bin)\t$sp\t$env\t$rc\t$ins\t$w\t$js\t$top\t$dmp" | tee -a "$OUT/pair.tsv"
}
mkspec plain ""; mkspec w1 "one"; mkspec w2 "one wt_ia"; mkspec w3 "one wt_ia wt_hs"; mkspec wx "one two"
for i in $(seq 1 $ROUNDS); do
  one old$i $OLD plain ""
  one new$i $NEW plain ""
  one w1_$i $NEW w1 ""
  one w2_$i $NEW w2 ""
  one w2n$i $NEW w2 "P42_XWT_NOKEEP=1"
  one w3_$i $NEW w3 ""
  one w3n$i $NEW w3 "P42_XWT_NOKEEP=1"
done
one wx1 $NEW wx ""
# the proofs of equality on the dumps of the last round
{
  echo "== plain: master vs new"; python3 $HERE/wt_dump.py same "$OUT/old1/dump" "$OUT/new1/dump"
  echo "== wt = one (one value): byte-equal to master"; python3 $HERE/wt_dump.py same "$OUT/old1/dump" "$OUT/w1_1/dump"
  echo "== wt = one wt_ia: position 0 (one) equals master"; python3 $HERE/wt_dump.py weight "$OUT/old1/dump" "$OUT/w2_1/dump" 2 0
  echo "== wt = one wt_ia: kept list on vs off, the same dump"; python3 $HERE/wt_dump.py same "$OUT/w2_1/dump" "$OUT/w2n1/dump"
  echo "== wt = one wt_ia wt_hs: kept list on vs off"; python3 $HERE/wt_dump.py same "$OUT/w3_1/dump" "$OUT/w3n1/dump"
  echo "== wt = one two: position 0 equals master"; python3 $HERE/wt_dump.py weight "$OUT/old1/dump" "$OUT/wx1/dump" 2 0
  echo "== wt = one two: position 1 is twice the money, the counts equal"; python3 $HERE/wt_dump.py double "$OUT/old1/dump" "$OUT/wx1/dump" 2 1
} 2>&1 | tee "$OUT/proofs.txt"
