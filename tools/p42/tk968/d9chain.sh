#!/bin/bash
# TK-968 amendments 5–6 (PS-1279 item 6, PS-1281): the D9 chain — the 116 k > 1 setups (+ EVAA i 71) recomputed from the patched TK-955 windows
# (/data/tk968/d9), merged into a new feature dir full2 (full/ untouched), the models refit, cells regenerated (lot 2 on x2m=2), the Q3 engine
# batch re-run (eng2), adverse at equal counts, then the В-267 null rows (b267b) and the null batch (skip / exit / cut), then the read.
#   systemd-run --unit=tk968-chain --collect -p MemoryMax=40G -p Nice=10 bash /data/tk968/code/tk968/d9chain.sh
set -uo pipefail
C=/data/tk968/code/tk968
PY=/data/tk943/venv/bin/python
F1=/data/tk968/full
F2=/data/tk968/full2
D9=/data/tk968/d9
LOG=/data/tk968/chain.log
say() { echo "$(date -u +%FT%TZ) $*" >> "$LOG"; }
fail() { say "FAIL $*"; exit 1; }
step() { [ -e "$F2/.done-$1" ]; }
mark() { touch "$F2/.done-$1"; say "$1 done"; }
export PYTHONPATH=/data/tk968/code/tk955
cd $C || fail "no $C"
while systemctl is-active -q tk968-d9; do sleep 30; done
grep -q D9-DONE $D9/feat.log || fail "d9 not done"
mkdir -p $F2
if ! step evaa; then
  $PY $C/feat.py /data/tk955/win /data/tk943/out/natr.csv /data/tk931/liq $D9 1 --only 71 >> $D9/feat.log 2>&1
  mark evaa
fi
if ! step merge; then
  rm -rf $F2/f && mkdir -p $F2/f && cp -l $F1/f/*.npz $F2/f/ || fail "link f"
  cp --remove-destination $D9/f/*.npz $F2/f/ || fail "copy d9 f"  # Fable FIX 18: cp -f wrote through the hard link into full/f (09.12 run)
  cp $F1/features.tsv $F2/
  $PY - <<'EOF' || exit 1
import json
new = {r["i"]: r for r in map(json.loads, open("/data/tk968/d9/info.jsonl"))}
with open("/data/tk968/full2/info.jsonl", "w") as fo:
    n = 0
    for l in open("/data/tk968/full/info.jsonl"):
        r = json.loads(l)
        if r["i"] in new:
            l = json.dumps(new[r["i"]], default=float) + "\n"
            n += 1
        fo.write(l)
print("replaced", n, "of", len(new))
EOF
  mark merge
fi
mkdir -p $F2/q
# Fable 968-B (critic fable-all-adjudication): window format (exact) + warm-up age at the signal into info.jsonl
step annot || { $PY annot.py /data/tk955/win/meta.jsonl $F2/info.jsonl > $F2/annot.log 2>&1 || fail annot; mark annot; }
# Re-validation critic R1 (revalidate-a, = Fable FIX 24 row 1): q1 in two passes — the FIRES pass (Q1c signal fits N / A, Q1d fits T / N / A, no CIs) writes
# q1-fires.pkl and gates the engine; the DESCRIPTIVE pass (all sets, CIs, single, shapes, wu-diff CI) runs as its own unit beside and asserts equal N / A fires.
step q1 || { TK968_Q1_PASS=fires $PY q1.py $F2 $F2/q > $F2/q1.log 2>&1 || fail q1; mark q1; }
systemctl is-active -q tk968-q1desc || [ -e $F2/.done-q1desc ] || systemd-run --unit=tk968-q1desc --collect -p MemoryMax=20G -p CPUQuota=200% -p Nice=12   /bin/bash -c "cd $C && PYTHONPATH=$PYTHONPATH TK968_Q1_PASS=desc $PY q1.py $F2 $F2/q > $F2/q1desc.log 2>&1 && touch $F2/.done-q1desc" >> "$LOG" 2>&1
# R2: cells batch A (q1-only: skip, exit / cut, adverse) → eng2 now; the eat / SR / stall batch B (q2 / q2b) runs in d9chainB.sh. Amendment 12 PASS @ 592b654ff.
step cells || { TK968_CELLS=A $PY cells.py $F2 $F2/q /data/tk968/eng2/x > $F2/cells.log 2>&1 || fail cells; mark cells; }
step eng || { TK968_ROOT=/data/tk968/eng2 bash $C/run.sh || fail eng2; mark eng; }
step adv || { $PY adv_eq.py $F2 $F2/q $F2/q/adv_eq.md > $F2/adv.log 2>&1 || fail adv; mark adv; }
# R2: the hold moves to before the null rows — part-2 U4 (slot-wise draw, delay gate) needs the critic's PASS on amendment 13 (touch $F2/.go-rows)
step rows || { say "waiting for the critic's PASS on amendment 13 (touch $F2/.go-rows)"; while [ ! -e $F2/.go-rows ]; do sleep 60; done; }
step rows || { TK968_INFO=$F2/info.jsonl $PY q3b.py rows /data/tk968/eng2 /data/tk968/b267b > $F2/rows.log 2>&1 || fail rows; mark rows; }
last() { tail -1 /data/tk968/b267b/$1/x/cells.txt | cut -d' ' -f1; }  # Fable FIX 19: each null batch its own last variant
step n25 || { TK968_ROOT=/data/tk968/b267b/n25 TK968_SET=25 TK968_LAST=$(last n25) bash $C/run.sh || fail n25; mark n25; }
step n26 || { TK968_ROOT=/data/tk968/b267b/n26 TK968_SET=26 TK968_LAST=$(last n26) bash $C/run.sh || fail n26; mark n26; }
step q1d || { TK968_Q1D_ONLY=rows TK968_CHILD_ROWS=1 $PY q1.py $F2 $F2/q > $F2/q1d-rows.log 2>&1 || fail q1d; mark q1d; }
say "waiting for the critic's check of amendment 7 + Fable 968-B/C (touch $F2/.critic-ok)"
while [ ! -e $F2/.critic-ok ]; do sleep 60; done
step read || { TK968_INFO=$F2/info.jsonl $PY q3b.py read /data/tk968/eng2 /data/tk968/b267b > $F2/read.log 2>&1 || fail read; mark read; }
say CHAIN-DONE
