#!/bin/bash
# TK-956 step 2 chain (amendments 9 / 9b PS-1286 / PS-1288; started by after_fit.sh once fit.json exists): wait for the setup coin-day
# extraction (tk956-ext2, started by coord-ext2-resume) → apply.py sig → build_sig.py → run_x.sh /data/tk956/xs. No read (read_sig.py is
# run by the executor).
set -uo pipefail
R=/data/tk956
P=/data/tk943/venv/bin/python
C=$R/code/tk956
LOG=$R/s2.log
say() { echo "$(date -u +%FT%TZ) $*" >> $LOG; }
say "start"
[ -s $R/model/fit.json ] || { say "FAIL no fit.json"; exit 1; }
while systemctl is-active -q coord-ext2-resume; do sleep 60; done
sleep 30
while systemctl is-active -q tk956-ext2; do sleep 60; done
systemctl is-failed -q tk956-ext2 && { say "FAIL ext2 failed: $(tail -2 $R/ext2.log | tr '\n' ' ')"; exit 1; }
say "ext2 done: $(wc -l < $R/setstore/meta.jsonl) coin-days in meta; $(tail -1 $R/ext2.log)"
# completeness gate (Fable 3rd pass T1 / critic review 17): every job of set/jobs.csv has a final meta status; transient failures
# (download, non-missing-source errors) or a job without a line → FAIL; data absence (nobook / empty / missing source file) is listed.
$P - >> $LOG 2>&1 <<'EOF2' || { say "FAIL completeness gate"; exit 1; }
import collections, csv, json, sys
last = {}
for l in open("/data/tk956/setstore/meta.jsonl"):
    m = json.loads(l)
    last[(m["sym"], m["day"])] = m
jobs = [(r["sym"], r["day"]) for r in csv.DictReader(open("/data/tk956/set/jobs.csv"))]
st = collections.Counter()
bad = []
for j in jobs:
    m = last.get(j)
    s = "missing" if m is None else m.get("status", "ok")
    if s == "error" and "FileNotFoundError" in m.get("why", ""):
        s = "error: source missing"
    st[s] += 1
    if s in ("missing", "download", "error"):
        bad.append((j, s))
print("gate: jobs", len(jobs), dict(st))
if bad:
    print("gate FAIL:", bad[:20])
    sys.exit(1)
EOF2
say "completeness gate passed"
$P $C/apply.py sig $R/sig/cands.csv $R/setstore $R/model $R/sig 4 >> $LOG 2>&1 || { say "FAIL apply sig"; exit 1; }
say "apply sig: $(( $(wc -l < $R/sig/sigscores.csv) - 1 )) candidates; status $(cut -d, -f4 $R/sig/sigscores.csv | sort | uniq -c | tr '\n' ' ')"
say "waiting for the critic PASS flag $R/sig/GO2 (amendment: model-scale θ, rule-tie drop)"
until [ -e $R/sig/GO2 ]; do sleep 60; done
$P $C/build_sig.py $R/sig/cands.csv $R/sig/sigscores.csv $R/xs 400 $R/model >> $LOG 2>&1 || { say "FAIL build_sig"; exit 1; }
say "build_sig: $(wc -l < $R/xs/cells.txt) cells"
bash $C/run_x.sh $R/xs >> $LOG 2>&1 || { say "FAIL run_x"; exit 1; }
say "step 2 batch done"
