#!/usr/bin/env python3
"""TK-845 gate c rerun: 200 FRESH rows of cand_m02 (seed 846; not in picks.csv) whose coin-day and previous day zips are already restored in gatec/zips (no new transfer).
  python3 gatec_fresh.py /data/p42-tk845   -> gatec/picks_fresh.csv"""
import csv, datetime as dt, os, random, sqlite3, sys
R = sys.argv[1]; G = f"{R}/gatec"
old = {int(r["row_id"]) for r in csv.DictReader(open(f"{G}/picks.csv"))}
db = sqlite3.connect(f"{R}/tk845.sqlite")
rows = db.execute("select row_id, sym, level, sig_ms, sig_day from cand_m02 order by row_id").fetchall()
ok = []
for r in rows:
    if r[0] in old: continue
    d = dt.date.fromisoformat(r[4]); p = d - dt.timedelta(days=1)
    if all(os.path.exists(f"{G}/zips/{r[1]}/{r[1]}-aggTrades-{x}.zip") for x in (p, d)): ok.append(r)
random.seed(846)
pick = random.sample(ok, 200)
with open(f"{G}/picks_fresh.csv", "w", newline="") as f:
    w = csv.writer(f); w.writerow(["row_id", "sym", "level", "sig_ms", "sig_day"]); w.writerows(pick)
print("eligible", len(ok), "coins", len({r[1] for r in pick}))
