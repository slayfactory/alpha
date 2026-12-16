#!/bin/bash
# TK-1112 part D (round 2): the null-off path of the sweep costs what master costs. A paired run on ONE thread, instructions (perf stat, user mode) and the evaluator's own cpu seconds, alternating
# the master binary (`<old bin>`: the tree before part D) and the new binary with the null off (`--null-draws 0`), then the new binary with the distinct count asked (`--count-distinct`) and with the
# null on (the default). The sweep is TK-1110's R4 (K0N, 13 x 8 x 2 x 3 x 5 exit configs) on the 16 windows; top.csv and the sorted dump are compared by digest.
#   systemd-run --unit=tk1112-gate --collect -p MemoryMax=40G -p Nice=10 bash gate_pair.sh <new bin> <old bin> <src dir> <out dir> [rounds]
set -uo pipefail
NEW=${1:?new binary}; OLD=${2:?old binary}; SRC=${3:?source dir}; OUT=${4:?out dir}; ROUNDS=${5:-3}
R=${R:-/data/tk1110/runs}; TB=${TB:-/data/tk1108/run5/tables}; GRAPH=${GRAPH:-/data/p42-review/fx300rk-jw33-0221/graph.json}; ENT=${ENT:-/data/tk1108/x_entry.txt}
SPEC=${SPEC:-$SRC/kb/task/TK-1110/specs/r4_lot.txt}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
mkdir -p "$OUT"; . $HERE/../tk1054/engine-lock.sh; P42_MODE=exclusive PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
e0=$(sed -n 1p $ENT); tabs=""; for w in $(ls $TB); do tabs="$tabs --table $TB/$w/x_e25_cn"; done
echo -e "run\tbin\tflags\trc\tinstructions_user\twall_ms\teval_wall_s\tcpu_s\ttop_md5\tdump_sha256_16" > "$OUT/gate.tsv"
one() {  # <tag> <bin> [flags]
  local tag=$1 bin=$2; shift 2; rm -rf "$OUT/$tag"
  local s=$(date +%s%3N)
  perf stat -x, -e instructions:u -o "$OUT/$tag.perf" $bin breakout xgrid $tabs --graph $GRAPH --entry "$e0" --spec $SPEC --out "$OUT/$tag" --threads 1 --fc --dump --verify-boxes 2 --topk 1000 "$@" > "$OUT/$tag.log" 2>&1; local rc=$?
  local w=$(( $(date +%s%3N) - s ))
  local ins=$(grep instructions "$OUT/$tag.perf" | cut -d, -f1)
  local top=$(md5sum < "$OUT/$tag/top.csv" | cut -c1-32)
  local dmp=$(cat "$OUT/$tag"/dump/dump-*.bin | python3 -c "
import sys,hashlib
b=sys.stdin.buffer.read(); n=len(b)//112
r=sorted(b[i*112:(i+1)*112] for i in range(n))
print(hashlib.sha256(b''.join(r)).hexdigest()[:16])")
  local js=$(python3 -c "import json;j=json.load(open('$OUT/$tag/run.json'));print('%.3f\t%.3f'%(j['wall_s'],j['cpu_s']))")
  echo -e "$tag\t$(basename $bin)\t$*\t$rc\t$ins\t$w\t$js\t$top\t$dmp" | tee -a "$OUT/gate.tsv"
}
for i in $(seq 1 $ROUNDS); do
  one old$i $OLD
  one off$i $NEW --null-draws 0
done
one cnt1 $NEW --null-draws 0 --count-distinct
one null1 $NEW
