#!/bin/bash
# TK-1116: the final binary - (1) old vs final byte comparison on the 4 gate lists (guard equiv record; `axes.json` compared without its one new key `side`),
# (2) the cells gate (listed cells vs the full pass of the SAME binary) on the same 4 gate windows, (3) the axes gates on many windows, short and long side, under ONE exclusive lock hold.
# Lanes (the speed lever): the windows of (1) + (2) run side by side, one lane per `;`-separated window list, a lane runs its windows one after another.
#   systemd-run --unit=<own> --collect -p MemoryMax=30G -p Nice=10 -E PRIORITY=research bash run_locked.sh bash par_final.sh <old bin> <final bin> <tools dir> <registry dir> <item-1 GATE root, .../out/item1/gate> <out root> "<axes windows or empty>" [cells per set, 24] ["<lanes>", e.g. "wb;y08 n1 fwd"]
set -uo pipefail
OLD=${1:?old}; FIN=${2:?final bin}; T=${3:?tools}; REG=${4:?registry dir}; G1=${5:?item 1 gate root}; OUT=${6:?out root}; WINS=${7-}; NC=${8:-24}; LANES=${9-}
export GATE_THREADS=${GATE_THREADS:-6}
mkdir -p "$OUT"
rc=0
cg_peak() { cat "/sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/memory.peak" 2>/dev/null || echo n/a; }
if [ -n "$LANES" ]; then
  [ -d "$G1/y08/old-listA" ] || { echo "FAIL gate root $G1 has no y08/old-listA (the item-1 gate root is .../out/item1/gate)"; exit 2; }
  lane() { # $1 id, rest: windows
    local id=$1; shift; local ws="$*" lrc=0 s
    s=$(date +%s.%N)
    python3 -I "$T/par_final.py" "$FIN" "$G1" $ws > "$OUT/final-equiv-$id.log" 2>&1 || lrc=1
    echo "wall base compare lane $id [$ws] $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" >> "$OUT/final-equiv-$id.log"
    for w in $ws; do
      s=$(date +%s.%N)
      python3 -I "$T/cells_gate.py" "$FIN" "$w" "$OUT/gate/$w" "$NC" > "$OUT/cells-gate-$w.log" 2>&1 || lrc=1
      echo "wall cells gate $w $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s" >> "$OUT/cells-gate-$w.log"
    done
    return $lrc
  }
  IFS=';' read -ra LS <<< "$LANES"
  pids=(); allw=""
  for i in "${!LS[@]}"; do lane "$i" ${LS[$i]} & pids+=($!); allw="$allw ${LS[$i]}"; done
  for p in "${pids[@]}"; do wait "$p" || rc=1; done
  echo "== final binary vs the base binary on the gate lists (lanes ${#LS[@]}, GATE_THREADS $GATE_THREADS, cgroup memory.peak $(cg_peak) B)"
  cat "$OUT"/final-equiv-*.log > "$OUT/final-equiv.log"
  grep -v '^PAIR' "$OUT/final-equiv.log" | cut -c1-300 | head -40
  for w in $allw; do grep -E '^(cells gate|wall cells gate|DIFF|RUN FAILED|Traceback|.*Error)' "$OUT/cells-gate-$w.log" | cut -c1-1400 | head -8; done
  PAIRS=$(grep '^PAIR' "$OUT/final-equiv.log" | sed 's/^PAIR /--pair /' | tr '\n' ' ')
  if [ -n "$PAIRS" ]; then
    mkdir -p "$OUT/ledger"
    REG_DIR="$OUT/ledger" python3 -I "$REG/guard.py" equiv --new "$FIN" --old "$OLD" --scope grid-cells $PAIRS -- true > "$OUT/equiv-row.json" 2> "$OUT/equiv-guard.err" || rc=1
    python3 -I -c "import json; r=json.load(open('$OUT/equiv-row.json')); print('guard equiv: new', r['new'][:8], 'old', r['old'][:8], len(r['pairs']), 'pairs', r['files'], 'files md5-equal, digest', r['digest'])" || { rc=1; tail -n 3 "$OUT/equiv-guard.err"; }
  fi
fi
for side in short long; do
  [ -n "$WINS" ] || break
  echo "== axes gate, side $side, binary $FIN"
  for w in $WINS; do
    s=$(date +%s.%N)
    python3 -I "$T/axes_gate.py" "$FIN" "$w" "$OUT/axes-$side/$w" "$side" "$NC" > "$OUT/axes-$side-$w.log" 2>&1 || rc=1
    grep -E '^(axes gate|per value|RUN FAILED|TRADES DIFFER|SUMMARY|NO FILE|AXES|records|Traceback|.*Error)' "$OUT/axes-$side-$w.log" | cut -c1-1400
    echo "wall axes $side $w $(awk -v a="$s" -v b="$(date +%s.%N)" 'BEGIN{printf "%.1f", b-a}') s"
  done
done
echo "par_final rc=$rc, cgroup memory.peak $(cg_peak) B"
exit $rc
