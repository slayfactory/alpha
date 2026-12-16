#!/bin/bash
# TK-1114 part N: the wall of the signal null at 400 draws, 32 cells of the best rows (`spec_rule2`, five real windows of the part B proof): the part D binary against the new ones, alternating, so a loaded server hits all alike.
#   one thread: instructions (perf stat, user mode) of the whole run with the null on minus the run with the null off = the null's own instructions (deterministic); eight threads: the null's wall.
#   systemd-run --unit=tk1114-wp --collect -p MemoryMax=40G -p Nice=10 bash walls_pair.sh <out dir> <rounds> <bin label=path>...
set -uo pipefail
OUT=${1:?out dir}; ROUNDS=${2:?rounds}; shift 2
VF=${VF:-/data/tk1112/vf}; . /data/tk1107c/code/windows1107.sh; . ${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}
mkdir -p "$OUT"; P42_MODE=exclusive PRIORITY=speed p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
W=${WINDOWS:-"y08 m03 wa n1 fwd"}; tabs=""; for w in $W; do tabs="$tabs --table $VF/$w/b2/batch"; done
grep -E '^a ' $VF/wa/entries1.txt > $OUT/entries_a.txt
{ grep -v '^en' $VF/wa/spec1.txt; echo "en = all"; echo "xr = nobelowL_60s nobelowL_300s nofav10_60s stuck_60s stuck_300s"; } > $OUT/spec_rule2.txt
echo -e "round\tbin\tthreads\tk\tinstructions_user\twall_ms\tnull_wall_s\tsplit" > "$OUT/pair.tsv"
one() {  # <round> <label> <bin> <threads> <k>   (k = 0: the null off)
  local rd=$1 lab=$2 bin=$3 th=$4 k=$5 tag=$1_$2_$4_$5
  rm -rf "$OUT/$tag"
  local s=$(date +%s%3N) flags="--signal-null-draws 400 --signal-null-cells $k"; [ "$k" = 0 ] && flags="--signal-null-draws 0"
  perf stat -x, -e instructions:u -o "$OUT/$tag.perf" $bin breakout xgrid $tabs --graph $P42_GRAPH --entries $OUT/entries_a.txt --spec $OUT/spec_rule2.txt --out "$OUT/$tag" --threads $th --fc --topk 1000 $flags > "$OUT/$tag.log" 2>&1
  local w=$(( $(date +%s%3N) - s )) ins=$(grep instructions "$OUT/$tag.perf" | cut -d, -f1)
  local js=$(python3 -c "
import json;j=json.load(open('$OUT/$tag/run.json'))['signal_null']
sp=j.get('wall_split_s')
print('%s\t%s'%(j.get('wall_s'), ' '.join('%s=%.3f'%(a,b) for a,b in sp.items()) if sp else '-'))" 2>/dev/null || echo "-\t-")
  echo -e "$rd\t$lab\t$th\t$k\t$ins\t$w\t$js" | tee -a "$OUT/pair.tsv"
}
for rd in $(seq 1 $ROUNDS); do
  for spec in "$@"; do lab=${spec%%=*}; bin=${spec#*=}
    one $rd $lab $bin 1 0; one $rd $lab $bin 1 32
    one $rd $lab $bin 8 32
  done
done
