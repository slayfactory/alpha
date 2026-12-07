#!/usr/bin/env python3
"""TK-949 (critic of TK-943 B): the TK-943 B2 meta-label filter (loss label, 371 features, same LightGBM settings) under an
expanding-window walk-forward — each test month predicted by a model trained only on trades that closed before that month minus a
1-day embargo (the TK-943 «pooled purged CV» trains on past AND future months). Threshold for «skip the top k %» = the (1 − k)
quantile of all earlier walk-forward predictions (warm-up: the first test month uses its model's in-sample train predictions).
Prints per year and per month: stops / small minuses / wins skipped n ($), Σ base → filtered, new highs, longest days w/o high.

  python3 walkfwd.py <measures.csv> <join.csv> <tk930 rundir> <tk936 root> <tk943 code dir> <first test month> <trees> <k %>
"""
import csv, json, os, sys
import numpy as np

meas, join, rundir, root, code, first, NT, K = sys.argv[1:9]
NT, K = int(NT), float(K)
sys.path.insert(0, code)
sys.path.insert(0, os.path.join(code, "tools", "p42", "tk938"))
import lightgbm as lgb  # noqa: E402
import metalabel as ML  # noqa: E402
import metrics as M  # noqa: E402
import combos as C  # noqa: E402

J = {(r["sym"], int(r["t"])): r for r in csv.DictReader(open(join))}
evs = {(e["sym"], e["t"]): e for e in C.load(meas) if e["ev"] == "trade"}
raw = {(r["sym"], int(r["t"])): r for r in csv.DictReader(open(meas, encoding="utf-8")) if r["ev"] == "trade"}
NP = ML.natr_proxy(root)
rows = []
for k, j in J.items():
    if k not in evs:
        continue
    f = ML.features(raw[k], evs[k], NP.get(k), ML.normsum(rundir, k[0], k[1]))
    rows.append(dict(sym=k[0], t=k[1], out=j["out"], pnl=float(j["b_net"]), year=j["day"][:4], month=j["day"][:7], f=f))
rows.sort(key=lambda r: r["t"])
names = sorted({n for r in rows for n in r["f"]})
X = np.array([[r["f"].get(n) if r["f"].get(n) is not None else np.nan for n in names] for r in rows], dtype=float)
y = np.array([r["out"] != "win" for r in rows], dtype=float)
days = np.array([M.DAY * (r["t"] // M.DAY) for r in rows])
months = np.array([r["month"] for r in rows])
p = np.full(len(rows), np.nan)
th_m = {}
for m in sorted(set(months)):
    if m < first:
        continue
    te = months == m
    lo = days[te].min()
    tr = days < lo - M.DAY
    b = lgb.train(ML.PARAMS, lgb.Dataset(X[tr], y[tr]), num_boost_round=NT)
    p[te] = b.predict(X[te])
    past = p[~np.isnan(p) & ~te]
    ref = past if len(past) >= 60 else b.predict(X[tr])
    th_m[m] = float(np.quantile(ref, 1 - K / 100))
skip = np.array([not np.isnan(p[i]) and p[i] >= th_m[months[i]] for i in range(len(rows))])
out = dict(first=first, trees=NT, k=K, features=len(names), rows=len(rows))
print(json.dumps(out))
for yr in ("2025", "2026"):
    idx = [i for i in range(len(rows)) if rows[i]["year"] == yr and rows[i]["month"] >= first]
    base = [rows[i] for i in idx]
    kept = [rows[i] for i in idx if not skip[i]]
    sk = [rows[i] for i in idx if skip[i]]
    s = M.lines(sk)
    print(f"### {yr} (test months ≥ {first}): skipped {len(sk)} — stops {s['stop'][0]} ({s['stop'][1]:+.0f}) · small {s['small'][0]} ({s['small'][1]:+.0f}) · wins {s['win'][0]} ({s['win'][1]:+.0f}) · V {-s['sum']:+.0f} $")
    print("\n".join(M.table(base, kept)))
    print()
with open(os.environ.get("OUT", "walkfwd-preds.csv"), "w", newline="") as fo:
    w = csv.writer(fo)
    w.writerow(["sym", "t", "month", "out", "pnl", "p", "th", "skip"])
    for i, r in enumerate(rows):
        w.writerow([r["sym"], r["t"], r["month"], r["out"], r["pnl"], p[i], th_m.get(r["month"]), int(skip[i])])
