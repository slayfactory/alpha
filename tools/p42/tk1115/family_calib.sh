#!/bin/bash
# TK-1117 part W, the re-proof of the family null after the per-feature stream fix (the verifier's finding: all features drew the same numbers, the max-T null came out too low).
#   bash family_calib.sh [out dir]      env: FAMILIES (5)  K (57)  SET (u16)  BIN  WORKROOT  FRESH=1 (start over: the ledger and the wall file are removed; default: RESUME, a feature with an `rc=0` line in walls.txt is skipped)
#                                       YIELD (1): the engine lock is shared with other work (owner 16.12: the throughput rehearsal needs it without waits): the script starts only when /data/p42-engine.lock has been free
#                                       (no holder, no ticket) for FREE_S (600) seconds, runs at PRIORITY=research (never ahead of a waiting job) and before every run looks again, so it holds the lock one run at a time
# FAMILIES pure-noise families of K features each (every feature a seeded random value per signal, its own code hash, so its own draw stream), through the lane (`idea.sh`), one engine run at a time under the
# engine lock (the lane takes /data/p42-engine.lock itself); then the planted feature in a family of its own (`calib-p`: the stats assemble it with 56 noise features of `calib-f1` offline).
# One ledger, the family name per group: calib-f1 .. calib-fN. The numbers come from `family_calib_stats.py` (the real values here are real runs of random features: not the null compared with itself).
# TK-1117 proof v3 (the critic: the noise of v2 is uniform and independent per signal, real features cluster by day and coin; the planted feature is a leak, not a power check):
#   NOISE=cluster  every feature is ONE random value per (coin, day) (constant over the signals of a coin-day): names noise_cc<f>n<i>, families calib-c<f>; the real mask then drops whole coin-days while the
#                  engine's null draws random same-count signals: the false rate of the family null for features that cluster. Default `iid` = the v2 noise (calib-f<f>, noise_cf<f>n<i>)
#   WEAK=1         the planted feature in family calib-w is `examples/planted_weak.py`: the realised net + noise with sd set so that corr(value, net) = 0.05: a power check, not a leak the null must catch at z 9 (default: the strong planted_leak.py, calib-p)
# TK-1117 proof v4 (the critic's next run: the noise that clusters by COIN and by DAY, and planted signals of a chosen strength):
#   NOISE=coin     every feature is ONE random value per coin (constant over all days and windows): names noise_cw<f>n<i>, family calib-cw<f>; the real mask drops whole coins, the null draws random signals
#   NOISE=day      every feature is ONE random value per UTC day (constant over all coins): names noise_cd<f>n<i>, family calib-cd<f>; the real mask drops whole days
#                  NOISE is a comma list (coin,day,cluster,iid): the jobs of all types go into one pool; coin and day take K features each (K=30), seeds 6000 / 8000 + f x 1000 + i (own seed, own code hash, own draw stream)
#   PLANTS="0.10:1 0.20:3 ..."   planted features (`examples/planted_corr.py`: the realised net + noise, corr(value, net) = the first number in the population; the second = the seed), family calib-pl-<name>, column planted_c<corr x 100>s<seed>;
#                  the realised corr of every window goes to $OUT/plant-log/<column>.jsonl (the stats pool it). Runs after the noise
#   V4_STATS=1     the numbers of proof v4 by `family_v4_stats.py` (COMPANION = the v3 ledger, whose 57 coin-day noise features are the family companions of the planted features)
#   WORKERS=N      N features at once inside this one process tree, THREADS/N engine threads each (8 cores): the script takes the engine lock for a chunk of CHUNK (2 x N) runs at a time and the runs go with NO_LOCK=1
#                  (idea.sh keeps its stamp and tables per run, so concurrent runs do not share a file); default 1 = one run at a time, the lock taken per run
#   FAM_FROM=F SEED_SHIFT=S  (proof v4b) the first family index (default 1: families F .. F+FAMILIES-1, names noise_cd<f>n<i>, family calib-cd<f>) and a shift added to the coin / day seeds, so a later batch of the same noise type
#                  has seeds of its own (the v4 seeds 7001-7030 / 9001-9030, the planted ones 10001-20003 stay free); with a shift: S >= 30000, K <= 500 and ONE of coin|day per call; under a shift the coin seeds
#                  sit 500 higher than the day ones (coin 6500 + S, day 8000 + S, + f x 1000 + i): coin family f + 2 would otherwise reuse the seeds of day family f at the same S (critic, v4b); K <= 500 keeps every (type, family) range apart
#   DUMPREF=1      one more job `ref_dump` (family calib-rd): per row the UTC day, the coin, the window and `ref_net` of the signal to $OUT/plant-log/ref_dump.jsonl (the intra-day correlation of the net, `family_v4b_stats.py`)
#   V4B_STATS=1    the numbers of proof v4b by `family_v4b_stats.py` (PRIOR_LEDGER = the v4 ledger whose day-wide family calib-cd1 joins the new ones)
#   DRAWS=N        null draws of both nulls (default 400)    ONLY_PLANTED=1  skip the noise (the planted feature of an existing ledger)    NOISE_ONLY=1  skip the planted feature
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export SET=${SET:-u16}; FAMILIES=${FAMILIES:-5}; K=${K:-57}; export PRIORITY=${PRIORITY:-research}
NOISE=${NOISE:-iid}; WORKERS=${WORKERS:-1}
nz_pfx() { case "$1" in iid) echo "cf calib-f" ;; cluster) echo "cc calib-c" ;; coin) echo "cw calib-cw" ;; day) echo "cd calib-cd" ;; *) echo "NOISE=$1: iid, cluster, coin or day (a comma list)" >&2; return 2 ;; esac; }
for nz in ${NOISE//,/ }; do nz_pfx "$nz" > /dev/null || exit 2; done
FAM_FROM=${FAM_FROM:-1}; SEED_SHIFT=${SEED_SHIFT:-0}; FAM_TO=$(( FAM_FROM + FAMILIES - 1 ))
case ",$NOISE," in *,coin,*|*,day,*)  # the seeds are f x 1000 + i + 6000 (coin) / 8000 (day) + SEED_SHIFT: coin family f + 2 would reuse the seeds of day family f (and i >= 1000 those of the next family), so the ranges are kept apart by refusing more (no shift) or by the 500 offset of the coin seeds (shift, K <= 500)
  if [ "$FAM_FROM" -eq 1 ] && [ "$SEED_SHIFT" -eq 0 ]; then
    { [ "$FAMILIES" -le 2 ] && [ "$K" -lt 1000 ]; } || { echo "NOISE=coin|day: FAMILIES <= 2 and K < 1000 (the seed ranges of coin and day would overlap)" >&2; exit 2; }
  else  # a later batch: its seeds sit above the planted ones (10001-20003); one noise type per call; coin seeds are offset by 500 (below), so with K <= 500 no coin seed equals a day seed at the same SEED_SHIFT
    { [ "$SEED_SHIFT" -ge 30000 ] && [ "$K" -le 500 ] && [ "$NOISE" = "${NOISE%%,*}" ]; } || { echo "NOISE=coin|day with FAM_FROM > 1 or SEED_SHIFT: SEED_SHIFT >= 30000, K <= 500 and ONE noise type per call" >&2; exit 2; }
  fi ;; esac
[ -n "${DRAWS:-}" ] && export NULL_DRAWS=$DRAWS SIGNULL_DRAWS=$DRAWS
[ "$WORKERS" -gt 1 ] && export THREADS=$(( ${THREADS:-8} / WORKERS )) NO_LOCK=1
export CUBE=${CUBE-}   # the noise and planted features read no cube (the TK-1116 cube is off, as in the v2 proof); CUBE=<dir> turns it on
export BIN=${BIN:-/data/tk1117/alpha-x} WORKROOT=${WORKROOT:-/data/tk1117/work}
OUT=${1:-/data/tk1117/calib}; mkdir -p "$OUT/noise" "$OUT/logs"
LED=$OUT/family-ledger.jsonl; [ "${FRESH:-0}" = 1 ] && rm -f "$LED" "$OUT/walls.txt"; touch "$OUT/walls.txt"
[ "${ONLY_PLANTED:-0}" = 1 ] && FAMILIES=0
for nz in ${NOISE//,/ }; do read -r PFX FAMP < <(nz_pfx "$nz"); for f in $(seq "$FAM_FROM" "$FAM_TO"); do for i in $(seq 1 "$K"); do
  n=$(printf 'noise_%s%dn%03d' "$PFX" "$f" "$i")
  if [ "$nz" = cluster ]; then
    cat > "$OUT/noise/$n.py" <<PY
import zlib
import numpy as np
SEED = $((f * 1000 + i + 500))
SCALE = {"$n": 1000000}

def mix(z):  # splitmix64 finaliser, vectorised (uint64 wraps)
    with np.errstate(over="ignore"):
        z = (z ^ (z >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
        z = (z ^ (z >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
        return z ^ (z >> np.uint64(31))


def feature(w):
    """ONE value per (coin, UTC day): constant over the signals of a coin-day, so a mask drops whole coin-days (the way a real feature of the state of a coin on a day does); it reads only the row's own coin and day."""
    day = (w.sig_epoch_ms // 86400000).astype(np.uint64)
    syms = np.array([zlib.crc32(str(s).encode()) for s in w.sym], dtype=np.uint64)
    with np.errstate(over="ignore"):
        h = mix(mix(np.uint64(SEED) * np.uint64(0x9E3779B97F4A7C15)) + mix(syms) * np.uint64(3) + mix(day + np.uint64(0x632BE59BD9B4E019)))
    return {"$n": (h >> np.uint64(11)).astype(np.float64) * (1.0 / 9007199254740992.0)}
PY
  elif [ "$nz" = coin ] || [ "$nz" = day ]; then
    if [ "$nz" = coin ]; then seedoff=6000; [ "$SEED_SHIFT" -gt 0 ] && seedoff=6500; keyline='key = np.array([zlib.crc32(str(s).encode()) for s in w.sym], dtype=np.uint64)'; what='coin (the same value on every day and in every window)'
    else seedoff=8000; keyline='key = (w.sig_epoch_ms // 86400000).astype(np.uint64)'; what='UTC day (the same value for every coin and in every window)'; fi
    cat > "$OUT/noise/$n.py" <<PY
import zlib
import numpy as np
SEED = $((f * 1000 + i + seedoff + SEED_SHIFT))
SCALE = {"$n": 1000000}

def mix(z):  # splitmix64 finaliser, vectorised (uint64 wraps)
    with np.errstate(over="ignore"):
        z = (z ^ (z >> np.uint64(30))) * np.uint64(0xBF58476D1CE4E5B9)
        z = (z ^ (z >> np.uint64(27))) * np.uint64(0x94D049BB133111EB)
        return z ^ (z >> np.uint64(31))


def feature(w):
    """ONE random value per $what: a mask drops whole clusters; it reads only the row's own key."""
    $keyline
    with np.errstate(over="ignore"):
        h = mix(mix(np.uint64(SEED) * np.uint64(0x9E3779B97F4A7C15)) + mix(key + np.uint64(0x632BE59BD9B4E019)))
    return {"$n": (h >> np.uint64(11)).astype(np.float64) * (1.0 / 9007199254740992.0)}
PY
  else
    cat > "$OUT/noise/$n.py" <<PY
import zlib
import numpy as np
SEED = $((f * 1000 + i))
SCALE = {"$n": 1000000}


def feature(w):
    rng = np.random.default_rng([SEED, zlib.crc32(w.window.encode())])
    return {"$n": rng.random(w.n)}
PY
  fi
done; done; done
mkdir -p "$OUT/plant-log"; export PLANT_LOG_DIR="$OUT/plant-log"
for pl in ${PLANTS:-}; do  # planted features of a chosen strength: <corr>:<seed>
  pc=${pl%%:*}; ps=${pl##*:}; cint=$(awk -v c="$pc" 'BEGIN{printf "%03d", c*100+0.5}'); pn="planted_c${cint}s${ps}"
  sed -e "s/__NAME__/$pn/g" -e "s/__CORR__/$pc/g" -e "s/__SEED__/$((10#$cint * 1000 + ps))/g" "$HERE/examples/planted_corr.py" > "$OUT/noise/$pn.py"
done
if [ "${DUMPREF:-0}" = 1 ]; then cp "$HERE/examples/ref_dump.py" "$OUT/noise/ref_dump.py"; fi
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
[ "$WORKERS" -gt 1 ] && YIELD=0   # the lock is taken per chunk of CHUNK runs below (a waiting speed job goes in between)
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
export -f run1; export OUT LED HERE YIELD
JOBS=$OUT/jobs.txt; : > "$JOBS"
if [ "${NOISE_ONLY:-0}" != 1 ] && [ -z "${PLANTS:-}" ] && [ -z "${NO_PLANTED:-}" ]; then  # the planted feature first: a failure of it shows in the first seconds
  if [ -n "${WEAK:-}" ]; then echo "$HERE/examples/planted_weak.py calib-w planted_weak" >> "$JOBS"; else echo "$HERE/examples/planted_leak.py calib-p planted" >> "$JOBS"; fi
fi
[ "${DUMPREF:-0}" = 1 ] && echo "$OUT/noise/ref_dump.py calib-rd ref_dump" >> "$JOBS"   # first: its failure shows in the first seconds
for nz in ${NOISE//,/ }; do read -r PFX FAMP < <(nz_pfx "$nz"); for f in $(seq "$FAM_FROM" "$FAM_TO"); do
  for i in $(seq 1 "$K"); do n=$(printf 'noise_%s%dn%03d' "$PFX" "$f" "$i"); echo "$OUT/noise/$n.py $FAMP$f $n" >> "$JOBS"; done
done; done
for pl in ${PLANTS:-}; do  # the planted runs last (the critic: coin-wide and day-wide noise first)
  pc=${pl%%:*}; ps=${pl##*:}; cint=$(awk -v c="$pc" 'BEGIN{printf "%03d", c*100+0.5}'); pn="planted_c${cint}s${ps}"; echo "$OUT/noise/$pn.py calib-pl-$pn $pn" >> "$JOBS"
done
echo "== $(wc -l < "$JOBS") runs, $WORKERS worker(s) x ${THREADS:-8} threads"
T0=$(date +%s)
if [ "$WORKERS" -gt 1 ]; then  # chunks of CHUNK runs (default 2 x WORKERS): the engine lock is taken for a chunk and given back, so a waiting speed job (its ticket is ahead of mine) waits one chunk, not the batch
  . "${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}"
  rm -f "$OUT"/jobs.chunk.*; split -l "${CHUNK:-$((2 * WORKERS))}" -d -a 3 "$JOBS" "$OUT/jobs.chunk."
  for c in "$OUT"/jobs.chunk.*; do
    p42_lock_acquire || { echo "the engine lock is busy" >&2; exit 1; }
    xargs -a "$c" -P "$WORKERS" -L1 bash -c 'run1 "$@" || echo "FAILED $3"' _
    exec 9>&-; p42_lock_release
  done
else
  while read -r a b c; do run1 "$a" "$b" "$c" || echo "FAILED $c"; done < "$JOBS"
fi
echo "== batch wall $(( $(date +%s) - T0 )) s"
cg=/sys/fs/cgroup$(sed -n 's/^0:://p' /proc/self/cgroup); [ -r "$cg/memory.peak" ] && echo "== unit memory peak $(( $(cat "$cg/memory.peak") / 1048576 )) MiB"
echo "== stats"
if [ -n "${V4_STATS:-}" ]; then   # proof v4: the numbers by `family_v4_stats.py`
  python3 "$HERE/family_v4_stats.py" --ledger "$LED" --out "$OUT/v4-stats.json" --plant-log "$OUT/plant-log" ${COMPANION:+--companion-ledger "$COMPANION"} ${IID_LEDGER:+--iid-ledger "$IID_LEDGER"} > "$OUT/v4-stats.txt" 2>&1; cat "$OUT/v4-stats.txt"
  exit 0
fi
if [ -n "${V4B_STATS:-}" ]; then   # proof v4b: the numbers by `family_v4b_stats.py`
  python3 "$HERE/family_v4b_stats.py" --ledger "$LED" --out "$OUT/v4b-stats.json" --ref-dump "$OUT/plant-log/ref_dump.jsonl" ${PRIOR_LEDGER:+--prior-ledger "$PRIOR_LEDGER"} > "$OUT/v4b-stats.txt" 2>&1; cat "$OUT/v4b-stats.txt"
  exit 0
fi
[ "$NOISE" = cluster ] && CLUSTER_STATS=${CLUSTER_STATS:-1}   # the numbers of proof v3 come from family_cluster_stats.py (IID_LEDGER = the v2 ledger for the contrast)
if [ -n "${CLUSTER_STATS:-}" ]; then
  python3 "$HERE/family_cluster_stats.py" --ledger "$LED" --out "$OUT/cluster-stats.json" ${IID_LEDGER:+--iid-ledger "$IID_LEDGER"} > "$OUT/cluster-stats.txt" 2>&1; cat "$OUT/cluster-stats.txt"
else
  python3 "$HERE/family_calib_stats.py" --ledger "$LED" --families "$FAMILIES" --planted-family calib-p ${LEGACY:+--legacy "$LEGACY" --legacy-family "${LEGACY_FAMILY:-w-proof}"} > "$OUT/calib-stats.txt" 2>&1; cat "$OUT/calib-stats.txt"
fi
