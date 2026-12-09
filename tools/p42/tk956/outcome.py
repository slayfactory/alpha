#!/usr/bin/env python3
"""TK-956 step 3 (prereg PS-1240): the trade-outcome model on K0z (no cutting levers, both sides) applied to the K5N base.

  python3 outcome.py <rows.csv>[,<rows2.csv>…] <out dir>

Train rows = cell c0z (short + long), test rows = cell c5n (the trading line). Walk-forward by month (test 2025-09 … 2026-11 — amendment 09.12, В-266: rows from 28.06.2025 only; train = c0z rows
with entry day < month start − 1 day). Labels: stop (main), minus = stop or small minus. Uses: skip / ×0,5 of the c5n trades whose score
≥ θ_q = the (1 − q) quantile of the scores of the last train month's c0z rows, q ∈ {10 %, 20 %}. Null: random skip / ×0,5 of the same
number of c5n trades per month, 1 000 draws. Out: <out>/scores.csv (every c5n trade: month, score per label, flags), <out>/xk.csv (engine
skip rows, P42_XE format, one cell per label × q), <out>/report.json (key metrics per line × year / month, null percentiles).
Amendment 09.12 (critic C5, «снять рычаги»): the same monthly models also score the c0z SHORT trades of the test month (K0z = the
levers removed); lines k0z-base, k0z-skip / k0z-half per label × q (+ the same random null) vs the K5N base; <out>/xk0.csv = their
engine skip rows (cells 11 / 12 / 21 / 22, mapped to 611 … 622 by build_x.py k0).
"""
import csv
import json
import os
import sys

import numpy as np

FEATS = ["n60", "nc24", "l685_n", "qv60", "qv24", "natr30", "coin240", "m3", "age_d", "btc24", "btc_hot", "hour4", "dist_bps", "side_long"]
PARAMS = dict(objective="binary", num_leaves=7, max_depth=3, min_data_in_leaf=50, learning_rate=0.05, seed=1, verbose=-1, num_threads=2)
NTREES = 200
QS = (0.10, 0.20)
LABELS = ("stop", "minus")
DAY = 86_400_000
NULL = 1000
XK_CELL = {("stop", 0.10): 11, ("stop", 0.20): 12, ("minus", 0.10): 21, ("minus", 0.20): 22}
T0 = "2025-09"  # first test month (amendment 09.12)


def f(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return np.nan


def load(paths):
    rows = []
    for p in paths.split(","):
        for r in csv.DictReader(open(p)):
            r["side_long"] = 1.0 if r["side"] == "long" else 0.0
            r["ent"], r["sig_abs"], r["pnl"] = int(r["ent"]), int(r["sig_abs"]), float(r["pnl"])
            r["month"] = r["day"][:7]
            rows.append(r)
    return rows


def mat(rows):
    return np.array([[f(r[c]) for c in FEATS] for r in rows], np.float64)


def months(a, b):
    out, m = [], np.datetime64(a, "M")
    while m <= np.datetime64(b, "M"):
        out.append(str(m))
        m += 1
    return out


def metrics(tr, lo, hi):
    """tr: [(ent ms, pnl $, label)] in [lo, hi): the owner's key metrics (08.12) + the cost lines."""
    tr = sorted(tr)
    n = len(tr)
    pn = np.array([p for _, p, _ in tr]) if n else np.zeros(0)
    lab = [c for _, _, c in tr]
    # перехай: the longest stretch between new highs of the closed-trade curve (the open tail to hi counts)
    eq, hi_v, last_hi, gap = 0.0, 0.0, lo, 0.0
    for t, p, _ in tr:
        eq += p
        if eq > hi_v + 1e-9:
            gap = max(gap, (t - last_hi) / DAY)
            hi_v, last_hi = eq, t
    gap = max(gap, (hi - last_hi) / DAY)
    nd = max(1, round((hi - lo) / DAY))
    dp = np.zeros(nd)
    for t, p, _ in tr:
        dp[min(nd - 1, max(0, (t - lo) // DAY))] += p
    sh = float(dp.mean() / dp.std(ddof=1) * np.sqrt(365)) if nd > 1 and dp.std(ddof=1) > 0 else 0.0
    ss = sm = cs = cm = 0
    for c in lab:
        cs = cs + 1 if c == "stop" else 0
        cm = cm + 1 if c != "win" else 0
        ss, sm = max(ss, cs), max(sm, cm)
    W = pn[[c == "win" for c in lab]] if n else pn
    S = pn[[c == "stop" for c in lab]] if n else pn
    M = pn[[c == "minus" for c in lab]] if n else pn
    L = pn[[c != "win" for c in lab]] if n else pn
    return dict(n=n, sum=float(pn.sum()), gap=round(gap, 1), wr=100 * len(W) / n if n else 0.0, sh=round(sh, 2), stops_row=ss, minus_row=sm,
                minus_n=len(L), stops_n=len(S), stops_usd=float(S.sum()), small_n=len(M), small_usd=float(M.sum()), wins_n=len(W),
                wins_usd=float(W.sum()), rr=float(W.mean() / abs(L.mean())) if len(W) and len(L) and L.mean() != 0 else np.nan)


def table(tr):
    out = {}
    for yr in ("2025", "2026"):
        lo, hi = int(np.datetime64(f"{T0}-01" if yr == "2025" else f"{yr}-01-01", "ms").astype(np.int64)), int(
            np.datetime64(f"{int(yr) + 1}-01-01" if yr == "2025" else "2026-12-01", "ms").astype(np.int64))
        out[yr] = metrics([x for x in tr if lo <= x[0] < hi], lo, hi)
        for mo in months(str(np.datetime64(lo, "ms").astype("datetime64[M]")), str(np.datetime64(hi - 1, "ms").astype("datetime64[M]"))):
            a = int(np.datetime64(mo, "M").astype("datetime64[ms]").astype(np.int64))
            b = int((np.datetime64(mo, "M") + 1).astype("datetime64[ms]").astype(np.int64))
            out[mo] = metrics([x for x in tr if a <= x[0] < b], a, b)
    return out


def uses(rep, pre, te_rows, mte, score, theta, flags, rng):
    """skip / ×0,5 lines of one test set (c5n, or c0z short with pre = «k0z-»), the random null, the engine skip rows."""
    xk = []
    for lb in LABELS:
        for q in QS:
            fl = np.array([np.isfinite(score[lb][i]) and score[lb][i] >= theta[(te_rows[i]["month"], lb, q)] for i in range(len(te_rows))])
            flags[(lb, q)] = fl
            for use, k in (("skip", 0.0), ("half", 0.5)):
                line = [(r["ent"], r["pnl"] * (k if fl[i] else 1.0), r["label"]) for i, r in enumerate(te_rows) if not (fl[i] and k == 0.0)]
                name = f"{pre}{use}-{lb}-q{int(q * 100)}"
                rep["lines"][name] = table(line)
                # null: the same count per month, random trades
                nul = {"2025": [], "2026": []}
                for _ in range(NULL):
                    rf = np.zeros(len(te_rows), bool)
                    for mo in set(mte):
                        idx = np.flatnonzero(mte == mo)
                        c = int(fl[idx].sum())
                        if c:
                            rf[rng.choice(idx, c, replace=False)] = True
                    for yr in nul:
                        nul[yr].append(sum(r["pnl"] * (k if rf[i] else 1.0) for i, r in enumerate(te_rows)
                                           if r["day"][:4] == yr and r["month"] >= T0 and not (rf[i] and k == 0.0)))
                rep["null"][name] = {yr: dict(model=rep["lines"][name][yr]["sum"], pct=float(np.mean(np.array(v) < rep["lines"][name][yr]["sum"]) * 100),
                                              null_mean=float(np.mean(v))) for yr, v in nul.items()}
            for i, r in enumerate(te_rows):
                if fl[i]:
                    xk.append((XK_CELL[(lb, q)], r["sym"], r["sig_abs"], r["sig_abs"]))
    return xk


def main(paths, out):
    import lightgbm as lgb
    os.makedirs(out, exist_ok=True)
    rows = load(paths)
    tr_rows = [r for r in rows if r["cell"] == "c0z"]
    te_rows = [r for r in rows if r["cell"] == "c5n"]
    k0_rows = [r for r in tr_rows if r["side"] == "short"]  # C5: the K0z trading line (short, as K5N)
    Xtr, Xte, Xk0 = mat(tr_rows), mat(te_rows), mat(k0_rows)
    dtr = np.array([r["ent"] // DAY for r in tr_rows])
    mte = np.array([r["month"] for r in te_rows])
    mk0 = np.array([r["month"] for r in k0_rows])
    score = {lb: np.full(len(te_rows), np.nan) for lb in LABELS}
    score0 = {lb: np.full(len(k0_rows), np.nan) for lb in LABELS}
    theta = {}
    for mo in months(T0, "2026-11"):
        a = int(np.datetime64(mo, "D").astype(np.int64))
        prev = int((np.datetime64(mo, "M") - 1).astype("datetime64[D]").astype(np.int64))
        trm = dtr < a - 1
        last = trm & (dtr >= prev - 1)
        tem = mte == mo
        tk0 = mk0 == mo
        if not tem.any() and not tk0.any():
            continue
        for lb in LABELS:
            y = np.array([(r["label"] == "stop") if lb == "stop" else (r["label"] != "win") for r in tr_rows], float)
            m = lgb.train(PARAMS, lgb.Dataset(Xtr[trm], y[trm]), NTREES)
            if tem.any():
                score[lb][tem] = m.predict(Xte[tem])
            if tk0.any():
                score0[lb][tk0] = m.predict(Xk0[tk0])
            sl = m.predict(Xtr[last]) if last.any() else m.predict(Xtr[trm])
            for q in QS:
                theta[(mo, lb, q)] = float(np.quantile(sl, 1 - q))
    base = [(r["ent"], r["pnl"], r["label"]) for r in te_rows]
    rep = dict(base=table(base), lines={}, null={}, feats=FEATS, params=PARAMS, ntrees=NTREES)
    rep["lines"]["k0z-base"] = table([(r["ent"], r["pnl"], r["label"]) for r in k0_rows])
    rng = np.random.default_rng(956)
    flags, flags0 = {}, {}
    xk = uses(rep, "", te_rows, mte, score, theta, flags, rng)
    xk0 = uses(rep, "k0z-", k0_rows, mk0, score0, theta, flags0, rng)
    with open(f"{out}/scores.csv", "w", newline="") as fo:
        w = csv.writer(fo)
        w.writerow(["sym", "sig_abs", "ent", "month", "label", "pnl"] + [f"s_{lb}" for lb in LABELS] + [f"f_{lb}_q{int(q * 100)}" for lb in LABELS for q in QS])
        for i, r in enumerate(te_rows):
            w.writerow([r["sym"], r["sig_abs"], r["ent"], r["month"], r["label"], f"{r['pnl']:.4f}"] + [f"{score[lb][i]:.5f}" for lb in LABELS]
                       + [int(flags[(lb, q)][i]) for lb in LABELS for q in QS])
    for fn, rr in (("xk.csv", xk), ("xk0.csv", xk0)):
        with open(f"{out}/{fn}", "w", newline="") as fo:
            fo.write("cell,sym,sig_ms,t_ms\n")
            for c, s, sg, t in rr:
                fo.write(f"{c},{s},{sg},{t}\n")
    with open(f"{out}/scores0.csv", "w", newline="") as fo:
        w = csv.writer(fo)
        w.writerow(["sym", "sig_abs", "ent", "month", "label", "pnl"] + [f"s_{lb}" for lb in LABELS] + [f"f_{lb}_q{int(q * 100)}" for lb in LABELS for q in QS])
        for i, r in enumerate(k0_rows):
            w.writerow([r["sym"], r["sig_abs"], r["ent"], r["month"], r["label"], f"{r['pnl']:.4f}"] + [f"{score0[lb][i]:.5f}" for lb in LABELS]
                       + [int(flags0[(lb, q)][i]) for lb in LABELS for q in QS])
    rep["theta"] = {f"{k[0]}|{k[1]}|{k[2]}": v for k, v in theta.items()}
    json.dump(rep, open(f"{out}/report.json", "w"), indent=1, default=float)
    print("done", len(tr_rows), "train rows", len(te_rows), "c5n rows", len(k0_rows), "c0z short rows", len(xk), "xk rows", len(xk0), "xk0 rows")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
