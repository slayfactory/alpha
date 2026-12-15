#!/bin/bash
# TK-1110: the runs of the pre-registered sweep (protocol P-TK1110-wide-sweep-1, §6 and A3): one `alpha breakout xgrid` call per run on the stored TK-1108 single tables, in the registered order
# R0a R0b R0c R0d R1 R2 R3a R3b R4a R4b R5 R6a R6b; R7 (the 32 entry lines) on the batch tables: `sweep.sh <bin> <src> <out> r7 <batch root>`.
#   systemd-run --unit=tk1110-sweep --collect -p MemoryMax=50G -p CPUQuota=760% bash sweep.sh <bin> <src dir> <out root> [run ids…]      (no ids = R0 .. R6)
# env THREADS (8): the threads of this call = 7.6 minus the load other jobs hold (the caller reads it); TB tables root; the frozen specs are `<src>/kb/task/TK-1110/specs/` (sha256 in SHA256SUMS).
# Per call: --fc (the reader's first come), --dump (the box records for xselect), --verify-boxes 2, --topk 1000; wall and CPU of every call go to <out>/walls.tsv.
set -uo pipefail
BIN=${1:?binary}; SRC=${2:?source dir}; OUT=${3:?out root}; shift 3
IDS=${*:-r0a r0b r0c r0d_k0n r0d_k5n r1 r2 r3a r3b r4a r4b r5 r6a r6b}
SP=$SRC/kb/task/TK-1110/specs; TB=${TB:-/data/tk1108/run5/tables}; GRAPH=${GRAPH:-/data/p42-review/fx300rk-jw33-0221/graph.json}; ENT=${ENT:-/data/tk1108/x_entry.txt}
THREADS=${THREADS:-8}; HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
mkdir -p $OUT; . $HERE/../tk1054/engine-lock.sh; p42_lock_acquire || { echo "FAIL lock busy"; exit 1; }
e0=$(sed -n 1p $ENT); e5=$(sed -n 2p $ENT)
tabs() { local id=$1 w d=""; for w in $(ls $TB); do d="$d --table $TB/$w/$id"; done; echo "$d"; }
cells() { local id=$1 w f n; w=$(ls $TB | head -1); : > $OUT/cells-$id.txt
  for f in $TB/$w/$id/xref-*.csv; do n=$(basename $f .csv); n=${n#xref-}; awk -v n="$n" '$1==n' $SP/r0_ref_cells.txt >> $OUT/cells-$id.txt; done; }
# the engine refuses `fu=1 reentry=2` (fu needs reentry 0): such a line (the OFAT cell o_reentry_2) is left out of an R0 OFAT file, the count goes to dropped.txt (deviation D13)
okl() { awk '!(/reentry=[1-9]/ && /fu=1/)' $1; echo "$(basename $1): $(awk '(/reentry=[1-9]/ && /fu=1/)' $1 | wc -l) line(s) left out: $(awk '(/reentry=[1-9]/ && /fu=1/){print $1}' $1 | tr '\n' ' ')" >> $OUT/dropped.txt; }
one() {  # <run id> <line K0N|K5N> <--spec|--variants> <file>
  local id=$1 ln=$2 kind=$3 file=$4 ds en
  if [ "$ln" = K0N ]; then ds=$(tabs x_e25_cn); en=$e0; else ds=$(tabs k5n_e25); en=$e5; fi
  [ -s $OUT/$id/run.json ] && [ -e $OUT/$id/DONE ] && { echo "$id: done before, skipped"; return 0; }
  rm -rf $OUT/$id; local s=$(date +%s%3N) rl; read -r rl _ < /proc/loadavg
  $BIN breakout xgrid $ds --graph $GRAPH --entry "$en" $kind $file --out $OUT/$id --threads $THREADS --fc --dump --verify-boxes 2 --topk 1000 > $OUT/$id.log 2>&1; local rc=$?
  local w=$(( $(date +%s%3N) - s ))
  echo -e "$id\trc=$rc\twall_ms=$w\tthreads=$THREADS\tload_at_start=$rl\t$(python3 -c "import json;j=json.load(open('$OUT/$id/run.json'));print('variants=%d invalid=%d walks=%d cpu_s=%.1f eval_wall_s=%.2f box_bad=%d unres_variants=%d'%(j['variants'],j['invalid_variants'],j['walks'],j['cpu_s'],j['wall_s'],j['box_cells_different'],j['variants_with_unresolved_lot']))" 2>/dev/null)" >> $OUT/walls.tsv
  [ $rc = 0 ] && touch $OUT/$id/DONE || { echo "FAIL $id rc=$rc (see $OUT/$id.log)"; return 1; }
}
for id in $IDS; do
  case $id in
    r0a) okl $SP/r0_k0n_ofat.txt > $OUT/r0_k0n_ofat.txt; one r0a K0N --variants $OUT/r0_k0n_ofat.txt;; r0b) okl $SP/r0_k5n_ofat.txt > $OUT/r0_k5n_ofat.txt; one r0b K5N --variants $OUT/r0_k5n_ofat.txt;; r0c) one r0c K0N --spec $SP/r0_rule.txt;;
    r0d_k0n) cells x_e25_cn; one r0d_k0n K0N --variants $OUT/cells-x_e25_cn.txt;; r0d_k5n) cells k5n_e25; one r0d_k5n K5N --variants $OUT/cells-k5n_e25.txt;;
    r1) one r1 K0N --spec $SP/r1_lad.txt;; r2) one r2 K5N --spec $SP/r2_lad.txt;; r3a) one r3a K0N --spec $SP/r3_ret.txt;; r3b) one r3b K5N --spec $SP/r3_ret.txt;;
    r4a) one r4a K0N --spec $SP/r4_lot.txt;; r4b) one r4b K5N --spec $SP/r4_lot.txt;; r5) one r5 K0N --spec $SP/r5_rule.txt;;
    r6a) one r6a K0N --spec $SP/r6_port.txt;; r6b) one r6b K5N --spec $SP/r6_port.txt;;
    *) echo "unknown run $id"; exit 2;;
  esac || exit 1
done
