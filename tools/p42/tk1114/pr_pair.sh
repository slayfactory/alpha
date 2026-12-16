#!/bin/bash
# TK-1114 part P: the cost of the rule axes in a sweep. A paired run on ONE thread, instructions (perf stat, user mode) and the evaluator's own cpu seconds, TK-1110's R4 sweep (K0N, 13 x 8 x 2 x 3 x 5
# exit configs, the portfolio keys of the spec) on the 16 windows, `--fc`. Arms, alternating in rounds:
#   old   master's binary (part S landed: `e22c7870d`), the spec as it is
#   new   the new binary, the spec as it is            (the plain path: top.csv and the dump are master's, the cost is the code that stayed)
#   r1    the new binary, spec + `ln = 0`              (one value: no extra walk; byte-equal to old)
#   r2    spec + `ln = 0 2`                            (one more value, the kept trade list on)       r2n  the same with P42_XWT_NOKEEP=1 (the book walks again for every value)
#   r3    spec + `ln = 0 2 3`                          (two more)                                    r3n  the same, no kept list
#   rc    spec + `cd = 0 60`                           (the cooldown: one more value)
#   rb    spec + `ln = 0 2` + `cd = 0 60`              (two axes: three more cells per box)
#   VERIFY=<boxes re-walked one by one per box, default 0 = a production sweep; 2 = the proof configuration>
#   systemd-run --unit=tk1114-prpair --collect -p MemoryMax=40G -p Nice=10 bash pr_pair.sh <new bin> <old bin> <src dir> <tables dir> <out dir> [rounds]
set -uo pipefail
NEW=${1:?new binary}; OLD=${2:?old binary}; SRC=${3:?source dir}; TB=${4:?tables dir}; OUT=${5:?out dir}; ROUNDS=${6:-2}; VERIFY=${VERIFY:-0}
GRAPH=${GRAPH:-/data/p42-review/fx300rk-jw33-0221/graph.json}; ENT=${ENT:-/data/tk1108/x_entry.txt}; ENTRY=${ENTRY:-x_e25_cn}
SPEC=${SPEC:-$SRC/kb/task/TK-1110/specs/r4_lot.txt}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
mkdir -p "$OUT"; . $HERE/../tk1054/engine-lock.sh; P42_MODE=exclusive PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
e0=$(grep "^$ENTRY " $ENT | head -1); tabs=""; for w in $(ls $TB); do tabs="$tabs --table $TB/$w/$ENTRY"; done
echo -e "run\tbin\tspec_extra\tenv\trc\tinstructions_user\twall_ms\teval_wall_s\tcpu_s\ttop_md5\tdump_sha256_16" > "$OUT/pair.tsv"
mk() { local tag=$1; shift; cp "$SPEC" "$OUT/spec-$tag.txt"; for l in "$@"; do echo "$l" >> "$OUT/spec-$tag.txt"; done; }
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
mk plain; mk r1 "ln = 0"; mk r2 "ln = 0 2"; mk r3 "ln = 0 2 3"; mk rc "cd = 0 60"; mk rb "ln = 0 2" "cd = 0 60"
for i in $(seq 1 $ROUNDS); do
  one old$i $OLD plain ""
  one new$i $NEW plain ""
  one r1_$i $NEW r1 ""
  one r2_$i $NEW r2 ""
  one r2n$i $NEW r2 "P42_XWT_NOKEEP=1"
  one r3_$i $NEW r3 ""
  one r3n$i $NEW r3 "P42_XWT_NOKEEP=1"
  one rc_$i $NEW rc ""
  one rb_$i $NEW rb ""
done
# the proofs of equality on the dumps of the last round (the id of a box of a run with a last axis of W values is the id of the plain box times W plus the position of the value)
{
  echo "== plain: master vs new"; python3 $HERE/wt_dump.py same "$OUT/old1/dump" "$OUT/new1/dump"
  echo "== ln = 0 (one value): byte-equal to master"; python3 $HERE/wt_dump.py same "$OUT/old1/dump" "$OUT/r1_1/dump"
  echo "== ln = 0 2: position 0 (ln = 0) equals master"; python3 $HERE/wt_dump.py weight "$OUT/old1/dump" "$OUT/r2_1/dump" 2 0
  echo "== ln = 0 2: kept list on vs off, the same dump"; python3 $HERE/wt_dump.py same "$OUT/r2_1/dump" "$OUT/r2n1/dump"
  echo "== ln = 0 2 3: position 0 equals master"; python3 $HERE/wt_dump.py weight "$OUT/old1/dump" "$OUT/r3_1/dump" 3 0
  echo "== ln = 0 2 3: kept list on vs off"; python3 $HERE/wt_dump.py same "$OUT/r3_1/dump" "$OUT/r3n1/dump"
  echo "== cd = 0 60: position 0 equals master"; python3 $HERE/wt_dump.py weight "$OUT/old1/dump" "$OUT/rc_1/dump" 2 0
  echo "== ln = 0 2, cd = 0 60: position 0 of both (id mod 4 = 0) equals master"; python3 $HERE/wt_dump.py weight "$OUT/old1/dump" "$OUT/rb_1/dump" 4 0
} 2>&1 | tee "$OUT/proofs.txt"
