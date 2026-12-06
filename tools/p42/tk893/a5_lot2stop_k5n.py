"""TK-893 part B (c): tick screen of «stop both lots at X % of their own entries once lot 2 is filled» on the K5N two-lot trades (model of tools/p42/tk888/a5_lot2stop.py).
  /data/tk592/venv/bin/python a5_lot2stop_k5n.py            (srv; inputs: /data/tk888/line.csv = K5N rows with net_x5, /data/tk888/lotstate.pkl, K0 orders /data/tk861/b25, tick store via /data/tk888/code/tape.py)
For each two-lot trade (lot-state 'lot2 later' or 'both at once'): ticks from the lot-2 fill to the actual exit; the first tick >= min(entry1, entry2) x (1 + X) (the tighter lot stop) closes both lots at that price (no slippage, optimistic):
loss_i = 1250 $ x (lim - e_i) / e_i per lot (500 $ margin x lev 5, 50/50), fees 3.2 $; the change vs the actual K5N P&L of the trade, summed over the trades touched, per half."""
import csv
import datetime as dt
import pickle
import sys

import numpy as np

sys.path.insert(0, "/data/tk888/code")
from tape import load_range  # noqa: E402

W = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25"}
XS = (1.5, 1.75, 2.0, 2.25)
rows = list(csv.DictReader(open("/data/tk888/line.csv")))
ls = pickle.load(open("/data/tk888/lotstate.pkl", "rb"))
orders = {}
for w in W:
    for r in csv.DictReader(open(f"/data/tk861/b25/hist/{w}/b25/short-orders.csv")):
        if r["role"] in ("e1", "e2") and r["event"] == "fill":
            orders[(w, r["sym"], int(r["sig_ms"]), r["role"])] = (int(r["ms"]), int(r["px_e8"]) / 1e8)
res = []
for r in rows:
    st = ls.get((r["w"], r["sym"], int(r["sig_ms"])))
    if st is None or not st.startswith(("both", "lot2")):
        continue
    t0 = int(dt.datetime.fromisoformat(W[r["w"]]).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
    e1, e2 = orders[(r["w"], r["sym"], int(r["sig_ms"]), "e1")], orders[(r["w"], r["sym"], int(r["sig_ms"]), "e2")]
    tt = load_range(r["sym"], t0 + e2[0], int(r["ext_ms"]))
    if tt is None:
        continue
    t, p, q, s = tt
    out = {}
    for X in XS:
        lim = min(e1[1], e2[1]) * (1 + X / 100)
        k = np.where(p >= lim)[0]
        out[X] = (int(t[k[0]]) if len(k) else None, lim)
    res.append((r, e1[1], e2[1], out))
print("two-lot trades screened", len(res), "of", sum(1 for r in rows if ls.get((r["w"], r["sym"], int(r["sig_ms"])), "").startswith(("both", "lot2"))))
print("X % | half | touched non-stop n, Σ actual | touched stops n, Σ actual | est. new P&L of the touched | change vs actual (ΔΣ $)")
for X in XS:
    for h in ("A1", "A2", "F", "ALL"):
        sel = [x for x in res if (h == "ALL" or x[0]["half"] == h) and x[3][X][0] is not None]
        ns = [x for x in sel if x[0]["kind"] != "stop"]
        sp = [x for x in sel if x[0]["kind"] == "stop"]
        new = sum(-1250 * (x[3][X][1] - x[1]) / x[1] - 1250 * (x[3][X][1] - x[2]) / x[2] - 3.2 for x in sel)
        act = sum(float(x[0]["net_x5"]) for x in sel)
        print(f"{X:4.2f} | {h:3s} | non-stop {len(ns):3d} Σ {sum(float(x[0]['net_x5']) for x in ns):+8.1f} | stops {len(sp):2d} Σ {sum(float(x[0]['net_x5']) for x in sp):+7.1f} | new {new:+8.1f} | change {new - act:+8.1f}")
print("non-stop trades touched at 2.0 %:", [(x[0]["sym"], x[0]["day"], x[0]["kind"], round(float(x[0]["net_x5"]), 1)) for x in res if x[3][2.0][0] is not None and x[0]["kind"] != "stop"])
print("stops touched at 2.0 %:", [(x[0]["sym"], x[0]["day"], round(float(x[0]["net_x5"]), 1)) for x in res if x[3][2.0][0] is not None and x[0]["kind"] == "stop"])
