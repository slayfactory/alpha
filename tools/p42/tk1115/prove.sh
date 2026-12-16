#!/bin/bash
# TK-1115 part L: the proof of the idea lane on a table set (srv). Not an engine build; the sweeps take the engine lock.
#   bash prove.sh [out dir]       env: SET (vf5), BIN, WORKROOT, NO_NULL
#  1 identity   the two native columns known at the signal go through the lane (a Python function that hands them back) and the imported column is compared BYTE for byte with the engine producer's own column
#               on every window; a negative control (one value + 1) must be found different
#  2 market     the market-state example (distinct coins and flow of the signals of the last hour: a column no producer family can compute) against a brute-force reference written without numpy
#  3 rust       the `.rs` snippet and the `.py` function of the hour of the day give one column, equal to the brute force
#  4 csv        the same values as a `values.csv` (with `asof_ms`) give the same numbers as the Python route
#  5 refusals   the prefix probe stops a look-ahead feature (exit 2); the importer (the engine) stops an `asof_ms` after the signal; a `values.csv` without `asof_ms` and `PROBE=warn` are refused unless ALLOW_UNCHECKED=1, which marks the answer and the ledger
#  6 stake wt   PLAN=wt: constant and split weights (examples/wt_checks.py) give the engine's arithmetic exactly (ones = `one`, half = 0.5 x, zero = 0, even + odd = `one`); a weight above 1 or below 0 is refused before the sweep
#  1b           the sweep over the lane's column equals the sweep over the producer's own column with the nulls OFF and with the nulls ON (null.txt, signal_null.txt, the null blocks of run.json)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SET=${SET:-vf5}; . "$HERE/sets/$SET.sh"
WORKROOT=${WORKROOT:-/data/tk1115/work}; SETDIR=$WORKROOT/$SET; IN=$SETDIR/in
OUT=${1:-$SETDIR/proof}; mkdir -p "$OUT"
export SET WORKROOT; rc=0
export HOLD=off FAMILY_LEDGER=   # the byte proofs read every window of the set, and a proof run is no trial of a family (TK-1117)
WL=${SET_WINDOWS// /,}
idea() { local tag=$1 f=$2; shift 2; env "$@" TAG="$tag" bash "$HERE/idea.sh" "$f" > "$OUT/$tag.out" 2> "$OUT/$tag.err"; local r=$?; grep -E "wall save" "$OUT/$tag.err" | sed "s/^/  [$tag] /"; return $r; }
runsuper() { echo "$SETDIR/runs/$1/tables/$2/batch/super"; }
srcsuper() { echo "$(echo "$SET_BATCH" | sed "s#{w}#$1#")/super"; }

echo "== 1 identity: native columns through the lane = the producer's own bytes"
idea proof_native "$HERE/examples/native_copy.py" ALLOW_NATIVE=1 NO_NULL=1 || { echo "FAIL the lane run"; rc=1; }
tot_eq=0; tot_ne=0
for w in $SET_WINDOWS; do
  o=$(python3 "$HERE/prove_cols.py" equal "$(srcsuper $w)" "$(runsuper proof_native $w)" xcols.proof_native pre_flow15_kusd,pre_atr1m_bps) || rc=1
  echo "$o" | grep -v "^total"; e=$(echo "$o" | sed -n 's/^total byte-equal \([0-9]*\), different \([0-9]*\)/\1 \2/p'); tot_eq=$((tot_eq + ${e% *})); tot_ne=$((tot_ne + ${e#* }))
done
echo "identity total over the windows: byte-equal $tot_eq, different $tot_ne"; [ "$tot_ne" = 0 ] && [ "$tot_eq" -gt 0 ] || rc=1
echo "-- the sweep of the lane against the same sweep over the producer's own columns (same entries, same spec): the boxes of the dump must be the same records"
RUNN=$SETDIR/runs/proof_native; TABS=""; for w in $SET_WINDOWS; do TABS="$TABS --table $(echo "$SET_BATCH" | sed "s#{w}#$w#")"; done
rm -rf "$OUT/native_sweep"
( . "${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}" && PRIORITY=speed p42_lock_acquire && P42_XLEDGER="$OUT/native_sweep.ledger" "${BIN:-/data/tk1115/alpha-l-plain}" breakout xgrid $TABS --graph "$SET_GRAPH" --entries "$RUNN/entries.txt" --spec "$RUNN/spec.txt" --out "$OUT/native_sweep" --threads "${THREADS:-8}" --dump --topk 100 --null-draws 0 --signal-null-draws 0 > "$OUT/native_sweep.log" 2>&1 ) || { echo "FAIL the sweep over the native columns"; rc=1; }
python3 "$HERE/prove_cols.py" sweep "$RUNN/xgrid" "$OUT/native_sweep" 0 || rc=1
echo "-- the same with the NULLS ON (sign-flip null with re-selection 400 draws, signal-level null 400 draws x 8 cells): the dump records, top.csv (ties on the top-k cut aside), null.txt, signal_null.txt and the null blocks of run.json must be equal (the run's own paths and wall times aside)"
idea proof_native_null "$HERE/examples/native_copy.py" ALLOW_NATIVE=1 || { echo "FAIL the lane run with the nulls"; rc=1; }
RUNQ=$SETDIR/runs/proof_native_null; rm -rf "$OUT/native_sweep_null"
( . "${ENGINE_LOCK_SH:-/data/tk1107c/code/tk1054/engine-lock.sh}" && PRIORITY=speed p42_lock_acquire && P42_XLEDGER="$OUT/native_sweep_null.ledger" "${BIN:-/data/tk1115/alpha-l-plain}" breakout xgrid $TABS --graph "$SET_GRAPH" --entries "$RUNQ/entries.txt" --spec "$RUNQ/spec.txt" --out "$OUT/native_sweep_null" --threads "${THREADS:-8}" --dump --topk 100 --null-draws 400 --signal-null-draws 400 --signal-null-cells 8 > "$OUT/native_sweep_null.log" 2>&1 ) || { echo "FAIL the sweep over the native columns with the nulls"; rc=1; }
python3 "$HERE/prove_cols.py" sweep "$RUNQ/xgrid" "$OUT/native_sweep_null" 1 || rc=1
echo "-- negative control: one value + 1 in the first window must be found"
cat > "$OUT/native_bad.py" <<'PY'
import numpy as np
SCALE = {"pre_flow15_kusd": 1, "pre_atr1m_bps": 1000}
FIRST = {}
def feature(w):
    f = w.cols["pre_flow15_kusd"].copy()
    if not FIRST:
        FIRST[0] = w.window
    if w.window == FIRST[0]:
        f[np.where(np.isfinite(f))[0][0]] += 1.0
    return {"pre_flow15_kusd": f, "pre_atr1m_bps": w.cols["pre_atr1m_bps"]}
PY
idea proof_native_bad "$OUT/native_bad.py" ALLOW_NATIVE=1 NO_NULL=1 PROBE=off ALLOW_UNCHECKED=1 || echo "  (lane run failed)"
bad=0; for w in $SET_WINDOWS; do o=$(python3 "$HERE/prove_cols.py" equal "$(srcsuper $w)" "$(runsuper proof_native_bad $w)" xcols.proof_native_bad pre_flow15_kusd,pre_atr1m_bps); bad=$((bad + $(echo "$o" | sed -n 's/^total byte-equal [0-9]*, different \([0-9]*\)/\1/p'))); done
echo "negative control: $bad row(s) found different (must be >= 1)"; [ "$bad" -ge 1 ] || rc=1

echo "== 2 market state: the example against the brute force"
idea proof_mkt "$HERE/examples/mkt_state.py" NO_NULL=1 || { echo "FAIL"; rc=1; }
python3 "$HERE/prove_cols.py" ref mkt "$IN" "$SETDIR/runs/proof_mkt/tables" xcols.proof_mkt "$WL" || rc=1

echo "== 3 rust snippet against the python function (hour of the day)"
idea proof_hour_py "$HERE/examples/hour_utc.py" NO_NULL=1 || rc=1
idea proof_hour_rs "$HERE/examples/hour_utc.rs" NO_NULL=1 || rc=1
python3 "$HERE/prove_cols.py" ref hour "$IN" "$SETDIR/runs/proof_hour_py/tables" xcols.proof_hour_py "$WL" || rc=1
python3 "$HERE/prove_cols.py" ref hour "$IN" "$SETDIR/runs/proof_hour_rs/tables" xcols.proof_hour_rs "$WL" || rc=1
tot=0; for w in $SET_WINDOWS; do python3 "$HERE/prove_cols.py" other "$(runsuper proof_hour_py $w)" xcols.proof_hour_py "$(runsuper proof_hour_rs $w)" xcols.proof_hour_rs hour_utc > "$OUT/other-$w.txt" || { rc=1; tot=1; }; done
[ "$tot" = 0 ] && echo "rs vs py: equal on every window" || echo "rs vs py: DIFFERENT"

echo "== 4 values.csv: the same numbers as the python route"
python3 - "$SETDIR/runs/proof_native/ftab" "$OUT/values.csv" "$WL" <<'PY'
import csv, sys
d, out, wl = sys.argv[1], sys.argv[2], sys.argv[3].split(",")
with open(out, "w", newline="") as o:
    wr = csv.writer(o); wr.writerow(["window", "sym", "sig_ms", "csv_flow", "asof_ms"])
    for w in wl:
        rd = csv.reader(open(f"{d}/ftab-{w}.csv", newline=""))
        h = next(rd); i = h.index("pre_flow15_kusd")
        for r in rd:
            wr.writerow([w, r[0], r[1], r[i], r[1]])
PY
idea proof_csv "$OUT/values.csv" NO_NULL=1 || rc=1
tot=0
for w in $SET_WINDOWS; do
python3 - "$(runsuper proof_native $w)" "$(runsuper proof_csv $w)" <<'PY' || { rc=1; tot=1; }
import json, sys
def col(d, stem, name):
    m = json.load(open(f"{d}/{stem}.json")); b = open(f"{d}/{stem}.bin", "rb").read(); off = 0
    for c in m["cols"]:
        w = 4 if c["kind"] == "i32" else 8
        if c["name"] == name:
            return [None if v == -2**31 else v / c["scale"] for v in (int.from_bytes(b[r * m["row_bytes"] + off: r * m["row_bytes"] + off + w], "little", signed=True) for r in range(m["rows"]))]
        off += w
a = col(sys.argv[1], "xcols.proof_native", "pre_flow15_kusd"); c = col(sys.argv[2], "xcols.proof_csv", "csv_flow")
sys.exit(0 if a == c and a else 1)
PY
done
[ "$tot" = 0 ] && echo "csv vs python route: equal on every window" || echo "csv vs python route: DIFFERENT"

echo "== 5 refusals"
idea proof_peek "$HERE/examples/peek_next.py" NO_NULL=1; r=$?
if [ "$r" = 2 ] && grep -q "reads a later row" "$OUT/proof_peek.err"; then echo "look-ahead feature refused by the prefix probe (exit 2): $(grep -m1 'reads a later row' "$OUT/proof_peek.err" | cut -c1-200)"; else echo "FAIL: the look-ahead feature was not refused (exit $r)"; rc=1; fi
python3 - "$OUT/proof_asof.csv" "$SETDIR/runs/proof_native/ftab" "${SET_WINDOWS%% *}" "$WL" <<'PY'
import csv, sys
out, d, first, wl = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4].split(",")
with open(out, "w", newline="") as o:
    wr = csv.writer(o); wr.writerow(["window", "sym", "sig_ms", "af_flow", "asof_ms"])
    for w in wl:
        rd = csv.reader(open(f"{d}/ftab-{w}.csv", newline="")); h = next(rd); i = h.index("pre_flow15_kusd")
        for n, r in enumerate(rd):
            wr.writerow([w, r[0], r[1], r[i], int(r[1]) + (5 if (w == first and n == 0) else -1)])
PY
idea proof_asof "$OUT/proof_asof.csv" NO_NULL=1; r=$?
if [ "$r" != 0 ] && grep -q "look-ahead, refused" "$OUT/proof_asof.err"; then echo "asof_ms after the signal refused by the engine's importer (exit $r): $(grep -m1 -o 'import FAILED.*' "$OUT/proof_asof.err" | cut -c1-220)"; else echo "FAIL: asof after the signal was not refused (exit $r)"; rc=1; fi
echo "== 6 stake weight (PLAN=wt): constant and split weights, whose money the engine's arithmetic fixes, read through the lane"
idea proof_wt "$HERE/examples/wt_checks.py" PLAN=wt WT_CTRL=0 NO_NULL=1 || { echo "FAIL the wt run"; rc=1; }
python3 "$HERE/prove_cols.py" wt "$SETDIR/runs/proof_wt/xgrid" "$SETDIR/runs/proof_wt/spec.txt" "$SETDIR/runs/proof_wt/answer.json" || rc=1
python3 - "$SETDIR/runs/proof_native/answer.json" "$SETDIR/runs/proof_wt/answer.json" <<'PY' || rc=1
import json, sys
a = json.load(open(sys.argv[1]))["rows"][0]; b = json.load(open(sys.argv[2]))["rows"][0]
ok = a["best_net"] == b["best_net"] and a["months_lt0"] == b["months_lt0"] and a["trades"] == b["trades"]
print(f"the `one` row of the weight run = the base `a` row of the mask run: best row net {b['best_net']:.6f} vs {a['best_net']:.6f}, trades {b['trades']} vs {a['trades']}: {'equal' if ok else 'DIFFERENT'}")
sys.exit(0 if ok else 1)
PY
cat > "$OUT/wt_over.py" <<'PY'
import numpy as np
def feature(w):
    return {"wt_over": 1.5 + 0.0 * np.nan_to_num(w.cols["pre_atr1m_bps"])}
PY
cat > "$OUT/wt_neg.py" <<'PY'
import numpy as np
def feature(w):
    return {"wt_neg": -0.1 + 0.0 * np.nan_to_num(w.cols["pre_atr1m_bps"])}
PY
idea proof_wt_over "$OUT/wt_over.py" PLAN=wt WT_CTRL=0 NO_NULL=1; r=$?
if [ "$r" = 2 ] && grep -q "above 1" "$OUT/proof_wt_over.err"; then echo "a weight above 1 refused before the sweep (exit 2): $(grep -m1 'above 1' "$OUT/proof_wt_over.err" | cut -c1-200)"; else echo "FAIL: a weight above 1 was not refused (exit $r)"; rc=1; fi
idea proof_wt_neg "$OUT/wt_neg.py" PLAN=wt WT_CTRL=0 NO_NULL=1; r=$?
if [ "$r" = 2 ] && grep -q "negative" "$OUT/proof_wt_neg.err"; then echo "a negative weight refused before the sweep (exit 2)"; else echo "FAIL: a negative weight was not refused (exit $r)"; rc=1; fi
echo "-- the default weight run (nulls on, 19 shuffled controls per column): the example runs end to end and the controls are printed"
idea proof_wt_calm "$HERE/examples/wt_calm.py" PLAN=wt || { echo "FAIL the default weight run"; rc=1; }
grep -q "^controls of wt_calm" "$OUT/proof_wt_calm.out" && echo "$(grep -m1 '^controls of wt_calm' "$OUT/proof_wt_calm.out" | cut -c1-330)" || { echo "FAIL: no controls line"; rc=1; }
python3 - "$OUT/values.csv" "$OUT/proof_noasof.csv" <<'PY'
import csv, sys
rd = csv.reader(open(sys.argv[1], newline="")); rows = [r[:4] for r in rd]
csv.writer(open(sys.argv[2], "w", newline="")).writerows(rows)
PY
idea proof_noasof "$OUT/proof_noasof.csv" NO_NULL=1; r=$?
if [ "$r" = 2 ] && grep -q "no asof_ms column" "$OUT/proof_noasof.err"; then echo "values.csv without asof_ms refused by default (exit 2): $(grep -m1 'no asof_ms column' "$OUT/proof_noasof.err" | cut -c1-160)"; else echo "FAIL: a values.csv without asof_ms was not refused (exit $r)"; rc=1; fi
idea proof_noasof_ok "$OUT/proof_noasof.csv" NO_NULL=1 ALLOW_UNCHECKED=1; r=$?
if [ "$r" = 0 ] && grep -q "^!! UNCHECKED known_at" "$OUT/proof_noasof_ok.out" && grep '"tag": "proof_noasof_ok"' "$SETDIR/idea-ledger.jsonl" | tail -n 1 | grep -q '"unchecked_known_at": \["'; then echo "with ALLOW_UNCHECKED=1 the run goes on and the answer header says: $(grep -m1 '^!! UNCHECKED known_at' "$OUT/proof_noasof_ok.out" | cut -c1-120)"; else echo "FAIL: the override run was not marked (exit $r)"; rc=1; fi
idea proof_probe_warn "$HERE/examples/peek_next.py" NO_NULL=1 PROBE=warn; r=$?
if [ "$r" = 2 ] && grep -q "PROBE=warn" "$OUT/proof_probe_warn.err"; then echo "PROBE=warn without the override refused (exit 2)"; else echo "FAIL: PROBE=warn was not refused (exit $r)"; rc=1; fi
echo "PROVE rc=$rc"
exit $rc
