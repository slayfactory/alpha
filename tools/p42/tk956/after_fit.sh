#!/bin/bash
# TK-956 after the step-1 fit (handoff 6): wait for the forward (tk956-pipe) + backward (tk956-fitm) fits to meet → stop the pipe (NOT
# restarted: coord-ext2-resume starts ext2 once fitm and pipe are inactive) → model.py merge → fit.json; then in parallel:
#   step 2 (unit tk956-s2): wait ext2 → apply.py sig → build_sig.py → run_x.sh /data/tk956/xs  (no read)
#   step 1: read_s1.py refit950 → read_s1.py read                                               (output read by the executor)
#   systemd-run --unit tk956-afit -p MemoryMax=24G -p CPUQuota=200% -p Nice=15 bash /data/tk956/code/tk956/after_fit.sh
set -uo pipefail
R=/data/tk956
P=/data/tk943/venv/bin/python
C=$R/code/tk956
LOG=$R/afit.log
say() { echo "$(date -u +%FT%TZ) $*" >> $LOG; }
say "start"
met() {  # 0 when every test month without a backward result has all 3 forward label rows in pipe.log
  cd $C && $P - <<'EOF'
import json, os, sys
from model import TEST_MONTHS, LABELS
R = "/data/tk956"
got = set()
for ln in open(f"{R}/pipe.log"):
    if ln.startswith('{"month"'):
        r = json.loads(ln); got.add((r["month"], r["label"]))
need = [m for m in TEST_MONTHS if m != "2026-12" and not os.path.exists(f"{R}/model/months/{m}.json")]
sys.exit(0 if all((m, l) in got for m in need for l in LABELS) else 1)
EOF
}
until grep -q "step 1 models done\|FAIL" $R/pipe.log || { ! systemctl is-active -q tk956-fitm && met; }; do sleep 60; done
grep -q "FAIL" $R/pipe.log && { say "FAIL in pipe.log"; exit 1; }
say "fits met: fitm $(systemctl is-active tk956-fitm), $(tail -1 $R/fitm.log | cut -c1-60)"
systemctl stop tk956-pipe
say "pipe stopped (not restarted)"
if grep -q "step 1 models done" $R/pipe.log; then
  say "forward fit complete: fit.json from the pipe"
else
  (cd $C && $P model.py merge $R/model $R/pipe.log) >> $LOG 2>&1 || { say "FAIL merge"; exit 1; }
  say "merge done: fit.json"
fi
systemd-run --unit tk956-s2 -p MemoryMax=20G -p CPUQuota=300% -p Nice=15 bash $C/s2chain.sh
mkdir -p $R/s1
# order (Fable 3rd pass / critic review 17): the read first without the tk950 refit, the refit after, then the read again with s950
say "waiting for the critic PASS flag $R/s1/GO1 (amendment: frame-level clean)"
until [ -e $R/s1/GO1 ]; do sleep 60; done
(cd $C && $P read_s1.py read $R/model $R/s1/eps_t0.npz $R/store/meta.jsonl $R/s1/read.json) > $R/s1/read.md 2>> $LOG || { say "FAIL read_s1"; exit 1; }
say "step-1 read written: $R/s1/read.md"
(cd $C && $P read_s1.py refit950 $R/model $R/s1/s950 2) >> $R/s1/refit950.log 2>&1 || { say "FAIL refit950"; exit 1; }
say "refit950 done"
mkdir -p $R/s1/r950
(cd $C && $P read_s1.py read $R/model $R/s1/eps_t0.npz $R/store/meta.jsonl $R/s1/r950/read.json $R/s1/s950) > $R/s1/r950/read.md 2>> $LOG || { say "FAIL read_s1 950"; exit 1; }
say "step-1 read with tk950 written: $R/s1/r950/read.md"
