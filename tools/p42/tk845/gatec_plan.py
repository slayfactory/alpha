#!/usr/bin/env python3
"""TK-845 gate c, step 1: 200 random candidate rows (seed 845) of cand_m02, the aggTrades zips each needs (cut day + previous day, own coin + BTCUSDT + ETHUSDT),
resolved through the m02 tree symlinks to the stub files, matched to the TK-694 stub manifests (box path, sha256). Writes gatec/picks.csv, gatec/need.jsonl, prints counts and bytes.
  python3 gatec_plan.py /data/p42-tk845"""
import csv, datetime as dt, glob, json, os, random, sqlite3, sys
root = sys.argv[1]
db = sqlite3.connect(f"{root}/tk845.sqlite")
rows = db.execute("select row_id, sym, level, sig_ms, sig_day from cand_m02 order by row_id").fetchall()
random.seed(845)
pick = random.sample(rows, 200)
os.makedirs(f"{root}/gatec", exist_ok=True)
with open(f"{root}/gatec/picks.csv", "w", newline="") as f:
    w = csv.writer(f); w.writerow(["row_id", "sym", "level", "sig_ms", "sig_day"]); w.writerows(pick)
man = {}
for p in glob.glob("/data/p42-tk695/*/zipstub.manifest.jsonl"):
    for l in open(p):
        r = json.loads(l); man[r["path"]] = r
W = "/data/p42-tk621/m02/aggtrades"
need = {}
for rid, sym, lev, sig, day in pick:
    d = dt.date.fromisoformat(day)
    for s in (sym, "BTCUSDT", "ETHUSDT"):
        for dd in (d - dt.timedelta(days=1), d):
            need[(s, str(dd))] = 1
out, miss, tot, nstub = [], [], 0, 0
for s, d in sorted(need):
    p = f"{W}/{s}/{s}-aggTrades-{d}.zip"
    rp = os.path.realpath(p)
    st = os.stat(rp)
    stub = st.st_size > 0 and st.st_blocks == 0
    r = man.get(rp)
    if not stub:
        out.append({"sym": s, "day": d, "real": rp, "stub": False, "bytes": st.st_size}); continue
    nstub += 1
    if r is None:
        miss.append(rp); continue
    tot += r["bytes"]
    out.append({"sym": s, "day": d, "real": rp, "stub": True, "bytes": r["bytes"], "box": r["box"], "sha256": r["sha256"], "mtime_ns": r["mtime_ns"]})
with open(f"{root}/gatec/need.jsonl", "w") as f:
    for r in out: f.write(json.dumps(r) + "\n")
print("zips", len(need), "stubs", nstub, "stub bytes MB", round(tot / 1e6), "not in any manifest", len(miss), miss[:3])
print("real (not stub):", sum(1 for r in out if not r["stub"]))
