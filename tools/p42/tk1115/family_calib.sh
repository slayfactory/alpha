#!/bin/bash
# TK-1117 part W, the re-proof of the family null after the per-feature stream fix (the verifier's finding: all features drew the same numbers, the max-T null came out too low).
#   bash family_calib.sh [out dir]      env: FAMILIES (5)  K (57)  SET (u16)  BIN  WORKROOT  FRESH=1 (start over: the ledger and the wall file are removed; default: RESUME, a feature with an `rc=0` line in walls.txt is skipped)
#                                       YIELD (1): the engine lock is shared with other work (owner 16.12: the throughput rehearsal needs it without waits): the script starts only when /data/p42-engine.lock has been free
#                                       (no holder, no ticket) for FREE_S (600) seconds, runs at PRIORITY=research (never ahead of a waiting job) and before every run looks again, so it holds the lock one run at a time
# FAMILIES pure-noise families of K features each (every feature a seeded random value per signal, its own code hash, so its own draw stream), through the lane (`idea.sh`), one engine run at a time under the
# engine lock (the lane takes /data/p42-engine.lock itself); then the planted feature in a family of its own (`calib-p`: the stats assemble it with 56 noise features of `calib-f1` offline).
# One ledger, the family name per group: calib-f1 .. calib-fN. The numbers come from `family_calib_stats.py` (the real values here are real runs of random features: not the null compared with itself).
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export SET=${SET:-u16}; FAMILIES=${FAMILIES:-5}; K=${K:-57}; export PRIORITY=${PRIORITY:-research}
export BIN=${BIN:-/data/tk1117/alpha-x} WORKROOT=${WORKROOT:-/data/tk1117/work}
OUT=${1:-/data/tk1117/calib}; mkdir -p "$OUT/noise" "$OUT/logs"
LED=$OUT/family-ledger.jsonl; [ "${FRESH:-0}" = 1 ] && rm -f "$LED" "$OUT/walls.txt"; touch "$OUT/walls.txt"
for f in $(seq 1 "$FAMILIES"); do for i in $(seq 1 "$K"); do
  n=$(printf 'noise_cf%dn%03d' "$f" "$i")
  cat > "$OUT/noise/$n.py" <<PY
import zlib
import numpy as np
SEED = $((f * 1000 + i))
SCALE = {"$n": 1000000}


def feature(w):
    rng = np.random.default_rng([SEED, zlib.crc32(w.window.encode())])
    return {"$n": rng.random(w.n)}
PY
done; done
LOCKF=/data/p42-engine.lock; QD=/data/p42-engine.queue
busy() { lslocks -n -o PATH 2>/dev/null | grep -q p42-engine.lock || [ -n "$(ls -A "$QD" 2>/dev/null)" ]; }   # a holder or a waiting ticket: not mine between runs
wait_free() {  # block until the engine lock has been free for FREE_S seconds in a row (a busy look restarts the clock)
  local t0; t0=$(date +%s)
  while :; do
    busy && t0=$(date +%s)
    [ $(( $(date +%s) - t0 )) -ge "${FREE_S:-600}" ] && return 0
    sleep 3
  done
}
[ "${YIELD:-1}" = 1 ] && { echo "waiting for the engine lock to be free for ${FREE_S:-600} s"; wait_free; }
run1() {  # <file> <family> <label>
  local t0 t1 rc
  grep -q "^$3 rc=0" "$OUT/walls.txt" && return 0   # done in an earlier part of this proof
  [ "${YIELD:-1}" = 1 ] && busy && wait_free
  t0=$(date +%s.%N)
  FAMILY=$2 FAMILY_LEDGER=$LED bash "$HERE/idea.sh" "$1" > "$OUT/logs/$3.out" 2> "$OUT/logs/$3.err"; rc=$?
  t1=$(date +%s.%N)
  echo "$3 rc=$rc total $(awk -v a=$t0 -v b=$t1 'BEGIN{printf "%.2f", b-a}') s; $(grep -E 'wall save' "$OUT/logs/$3.err" | cut -c1-120); $(grep -E 'family step' "$OUT/logs/$3.err")" >> "$OUT/walls.txt"
  return $rc
}
for f in $(seq 1 "$FAMILIES"); do
  echo "== family $f: $K noise features"
  for i in $(seq 1 "$K"); do n=$(printf 'noise_cf%dn%03d' "$f" "$i"); run1 "$OUT/noise/$n.py" "calib-f$f" "$n" || echo "FAILED $n"; done
done
echo "== planted"
run1 "$HERE/examples/planted_leak.py" calib-p planted
echo "== stats"
python3 "$HERE/family_calib_stats.py" --ledger "$LED" --families "$FAMILIES" --planted-family calib-p ${LEGACY:+--legacy "$LEGACY" --legacy-family "${LEGACY_FAMILY:-w-proof}"} > "$OUT/calib-stats.txt" 2>&1; cat "$OUT/calib-stats.txt"
