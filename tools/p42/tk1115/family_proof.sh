#!/bin/bash
# TK-1117 part W: the proof of the family null on srv, through the lane (`idea.sh`), one engine run at a time under the engine lock (the lane takes /data/p42-engine.lock itself).
#   bash family_proof.sh [out dir]      env: SET (u16)  N (56 noise features)  RERUN (6 noise features run a second time into another ledger)  BIN  FAMILY  THREADS
#  1 noise     N features whose value is a seeded random number per signal (a different code, so a different feature, each): p per feature must be flat, the family-adjusted p high (it controls ANY of them
#              looking good), the calibration (each draw taken as the real vector) near 5 % at alpha 0.05
#  2 planted   one feature that leaks the realised net of the base exit config (examples/planted_leak.py): it must survive the family of N + 1
#  3 rerun     RERUN of the noise features again, same seed, into a second ledger: the records equal bit for bit (`family_proof_stats.py same`)
#  4 promote   `idea.sh --promote` of the planted feature (reveal of the held-back windows, the ledger line), and of a feature never screened (refused)
#  5 wall      the family step of each answer (stderr «family step X s») and the save -> answer wall
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export SET=${SET:-u16}; N=${N:-56}; RERUN=${RERUN:-6}
export BIN=${BIN:-/data/tk1117/alpha-w} WORKROOT=${WORKROOT:-/data/tk1117/work}
OUT=${1:-/data/tk1117/proof}; mkdir -p "$OUT/noise" "$OUT/logs"
FAM=${FAMILY:-w-proof}; LED=$OUT/family-ledger.jsonl; LED2=$OUT/family-ledger-rerun.jsonl
export FAMILY=$FAM
rm -f "$LED" "$LED2" "$OUT/walls.txt"
for i in $(seq 1 "$N"); do
  n=$(printf 'noise_%03d' "$i")
  cat > "$OUT/noise/$n.py" <<PY
import zlib
import numpy as np
SEED = $((1000 + i))
SCALE = {"$n": 1000000}


def feature(w):
    rng = np.random.default_rng([SEED, zlib.crc32(w.window.encode())])
    return {"$n": rng.random(w.n)}
PY
done
run1() {  # <file> <ledger> <label>
  local f=$1 led=$2 lab=$3 t0 t1
  t0=$(date +%s.%N)
  FAMILY_LEDGER=$led bash "$HERE/idea.sh" "$f" > "$OUT/logs/$lab.out" 2> "$OUT/logs/$lab.err"; local rc=$?
  t1=$(date +%s.%N)
  echo "$lab rc=$rc total $(awk -v a=$t0 -v b=$t1 'BEGIN{printf "%.2f", b-a}') s; $(grep -E 'wall save' "$OUT/logs/$lab.err" | cut -c1-120); $(grep -E 'family step' "$OUT/logs/$lab.err")" | tee -a "$OUT/walls.txt"
  return $rc
}
echo "== 1 noise: $N features"
for i in $(seq 1 "$N"); do run1 "$OUT/noise/$(printf 'noise_%03d' "$i").py" "$LED" "$(printf 'noise_%03d' "$i")"; done
echo "== 2 planted"
run1 "$HERE/examples/planted_leak.py" "$LED" planted
echo "== 3 rerun of $RERUN noise features into a second ledger"
for i in $(seq 1 "$RERUN"); do run1 "$OUT/noise/$(printf 'noise_%03d' "$i").py" "$LED2" "rerun_$(printf 'noise_%03d' "$i")"; done
echo "== stats"
python3 "$HERE/family_proof_stats.py" stats --ledger "$LED" --family "$FAM" > "$OUT/stats.txt" 2>&1; cat "$OUT/stats.txt"
python3 "$HERE/family_proof_stats.py" same --a "$LED" --b "$LED2" --family "$FAM" | tee "$OUT/same.txt"; echo "same rc=${PIPESTATUS[0]}"
echo "== 4 promote"
FAMILY_LEDGER=$LED bash "$HERE/idea.sh" --promote "$HERE/examples/planted_leak.py" > "$OUT/logs/promote.out" 2> "$OUT/logs/promote.err"; echo "promote planted rc=$?"; tail -n 12 "$OUT/logs/promote.out" | cut -c1-200; tail -n 2 "$OUT/logs/promote.err"
sed 's/noise_001/noise_never/; s/1001/4242/' "$OUT/noise/noise_001.py" > "$OUT/noise/never_screened.py"
FAMILY_LEDGER=$LED bash "$HERE/idea.sh" --promote "$OUT/noise/never_screened.py" > /dev/null 2> "$OUT/logs/promote_unscreened.err"; echo "promote of a never-screened feature rc=$? ($(tail -n 1 "$OUT/logs/promote_unscreened.err" | cut -c1-160))"
echo "== 5 wall"
awk '/family step/ {for(i=1;i<=NF;i++) if($i=="step") {s+=$(i+1); n++; if($(i+1)>m) m=$(i+1)}} END{ if(n) printf "family step: %d answers, mean %.3f s, max %.3f s\n", n, s/n, m }' "$OUT/walls.txt"
awk '/wall save/ {for(i=1;i<=NF;i++) if($i=="->") {v=$(i+2); s+=v; n++; if(v>m) m=v}} END{ if(n) printf "save -> answer: %d runs, mean %.2f s, max %.2f s\n", n, s/n, m }' "$OUT/walls.txt"
echo "== 6 side check: the engine's sign-flip null with re-selection (null.best_row.p_best_row of run.json) on the same noise runs"
python3 - "$WORKROOT/$SET/runs" <<'PY'
import glob, json, sys
ps = []
for p in sorted(glob.glob(sys.argv[1] + "/noise_[0-9][0-9][0-9]_*/xgrid/run.json")):
    try:
        ps.append(json.load(open(p))["null"]["best_row"]["p_best_row"])
    except Exception:
        pass
n = len(ps)
h = [sum(1 for x in ps if lo <= x < hi) for lo, hi in ((0, .2), (.2, .4), (.4, .6), (.6, .8), (.8, 1.01))]
print(f"sign-flip null p of the best row, {n} noise runs: histogram over 5 bins {h}, share <= 0.05: {sum(1 for x in ps if x <= 0.05)}/{n}, mean {sum(ps) / max(n, 1):.3f}")
PY
