"""TK-893 part B (c), refinement of a5_lot2stop_k5n.py: the stop fill modelled as the engine does (first buyer-aggressor trade not earlier than trigger + 4 ms, +1 bp slip) instead of the exact stop price.
  /data/tk592/venv/bin/python a5b_lot2stop_walk.py
Check first: the base rule (each lot stops at its own entry x 1.025) through the same model against the two actual K5N two-lot stops (SIREN -76.2, AKE -64.3); then the lot-2-only rule at X."""
import csv
import datetime as dt
import pickle
import sys

import numpy as np

sys.path.insert(0, "/data/tk888/code")
from tape import load_range  # noqa: E402

W = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09", "m04": "2026-03-12", "m05": "2026-04-11", "m06": "2026-05-12", "wa": "2026-06-17", "wb": "2026-07-25", "wc": "2026-09-01", "n1": "2026-10-25"}
XS = (1.5, 1.75, 2.0, 2.25, 2.5)
LAT, SLIP = 4, 1e-4
rows = list(csv.DictReader(open("/data/tk888/line.csv")))
ls = pickle.load(open("/data/tk888/lotstate.pkl", "rb"))
orders = {}
for w in W:
    for r in csv.DictReader(open(f"/data/tk861/b25/hist/{w}/b25/short-orders.csv")):
        if r["role"] in ("e1", "e2") and r["event"] == "fill":
            orders[(w, r["sym"], int(r["sig_ms"]), r["role"])] = (int(r["ms"]), int(r["px_e8"]) / 1e8)


def fill(t, p, s, i_trig):
    """first buyer-aggressor trade (s False) with t >= trigger + LAT; None if none before the end of the window."""
    k = np.where((t >= t[i_trig] + LAT) & (~s))[0]
    return (p[k[0]] * (1 + SLIP), int(t[k[0]])) if len(k) else (None, None)


res = []
for r in rows:
    st = ls.get((r["w"], r["sym"], int(r["sig_ms"])))
    if st is None or not st.startswith(("both", "lot2")):
        continue
    t0 = int(dt.datetime.fromisoformat(W[r["w"]]).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
    e1, e2 = orders[(r["w"], r["sym"], int(r["sig_ms"]), "e1")], orders[(r["w"], r["sym"], int(r["sig_ms"]), "e2")]
    tt = load_range(r["sym"], t0 + e2[0], int(r["ext_ms"]) + 60_000)
    if tt is None:
        continue
    t, p, q, s = tt
    out = {}
    for X in XS:
        lim = min(e1[1], e2[1]) * (1 + X / 100)
        # tick range limited to before the actual exit
        k = np.where((p >= lim) & (t <= int(r["ext_ms"])))[0]
        if not len(k):
            out[X] = None
            continue
        f, tf = fill(t, p, s, k[0])
        out[X] = (int(t[k[0]]), f, tf, lim)
    res.append((r, e1[1], e2[1], out))
print("two-lot trades", len(res))
print("model check, base rule (both lots at X = 2.5 % of the lower entry through the walk model) vs the actual stop P&L:")
for x in res:
    if x[0]["kind"] == "stop":
        o = x[3][2.5]
        if o and o[1]:
            new = -1250 * (o[1] - x[1]) / x[1] - 1250 * (o[1] - x[2]) / x[2] - 3.2
            print(f"  {x[0]['sym']} {x[0]['day']} actual {float(x[0]['net_x5']):+.1f} model {new:+.1f} trigger {o[0]} fill {o[1]:.6f} at {o[2]} (lim {o[3]:.6f}, entries {x[1]:.6f} {x[2]:.6f})")
print("X % | half | touched non-stop n Σ actual | touched stops n Σ actual | model new P&L | change (ΔΣ $), exact-price estimate in brackets")
for X in XS[:-1]:
    for h in ("A1", "A2", "ALL"):
        sel = [x for x in res if (h == "ALL" or x[0]["half"] == h) and x[3][X] is not None and x[3][X][1] is not None]
        ns = [x for x in sel if x[0]["kind"] != "stop"]
        sp = [x for x in sel if x[0]["kind"] == "stop"]
        new = sum(-1250 * (x[3][X][1] - x[1]) / x[1] - 1250 * (x[3][X][1] - x[2]) / x[2] - 3.2 for x in sel)
        act = sum(float(x[0]["net_x5"]) for x in sel)
        ex = sum(-1250 * (x[3][X][3] - x[1]) / x[1] - 1250 * (x[3][X][3] - x[2]) / x[2] - 3.2 for x in sel)
        print(f"{X:4.2f} | {h:3s} | non-stop {len(ns):2d} Σ {sum(float(x[0]['net_x5']) for x in ns):+7.1f} | stops {len(sp):2d} Σ {sum(float(x[0]['net_x5']) for x in sp):+7.1f} | new {new:+8.1f} | change {new - act:+7.1f} [{ex - act:+7.1f}]")
