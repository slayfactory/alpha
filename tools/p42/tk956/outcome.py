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
engine skip rows (cells 11 / 12 / 13 / 21 / 22 / 23, mapped to 611 … 623 by build_x.py k0).
Amendment 3 (critic FIX, PS-1269 review 2): q_lev = 1 − n(K5N) / n(K0z short) over the train months (counts only) — the K0z skip at the
levers' own cut rate (cells 13 / 23; C5 is read at q_lev, q 10 / 20 % beside); null percentiles for Σ AND the cost lines (stops n, small
n, stops $, small $); fired stops / small / wins per year per line («мало стопов» < 5); a 2025 Oct–Dec column; the levers' reference
(K5N vs a same-count random K0z skip); beside, no decision: ×1,5 on the bottom q of P(stop) and the label «small» (small vs win).
Amendment 4 (PS-1272, critic review 4): `outcome.py <rows> <out> [<cand.csv>]` — the same monthly models and θ also flag EVERY K0z candidate
(cell «cand» of outcome_rows.py TK956_CAND, the c0z signal-mode run) → <out>/xk0all.csv (engine batch x0all), <out>/scorescand.csv; beside:
K5N lines with a K5N-calibrated θ (`k5cal-…`, own generator 958) and a same-count random ×1,5 null for the boost lines (own generator 957;
Σ, Sharpe, cost lines). The generator of the filed nulls (956) is used in the same order as before → the filed lines are unchanged.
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
LABELS = ("stop", "minus")  # decision labels (engine xk cells)
LABELS_ALL = LABELS + ("small",)  # «small» = small minus vs win (non-stop rows), beside, offline only
DAY = 86_400_000
NULL = 1000
XK_CELL = {("stop", 0.10): 11, ("stop", 0.20): 12, ("stop", "lev"): 13, ("minus", 0.10): 21, ("minus", 0.20): 22, ("minus", "lev"): 23}
YEARS = {"2025": ("2025-09-01", "2026-01-01"), "2025oct": ("2025-10-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-01")}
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
                wins_usd=float(W.sum()), stops_p100=100 * len(S) / n if n else 0.0, small_p100=100 * len(M) / n if n else 0.0, rr=float(W.mean() / abs(L.mean())) if len(W) and len(L) and L.mean() != 0 else np.nan)


def table(tr):
    out = {}
    for yr, (l, h) in YEARS.items():
        lo, hi = int(np.datetime64(l, "ms").astype(np.int64)), int(np.datetime64(h, "ms").astype(np.int64))
        out[yr] = metrics([x for x in tr if lo <= x[0] < hi], lo, hi)
        if yr == "2025oct":
            continue
        for mo in months(str(np.datetime64(lo, "ms").astype("datetime64[M]")), str(np.datetime64(hi - 1, "ms").astype("datetime64[M]"))):
            a = int(np.datetime64(mo, "M").astype("datetime64[ms]").astype(np.int64))
            b = int((np.datetime64(mo, "M") + 1).astype("datetime64[ms]").astype(np.int64))
            out[mo] = metrics([x for x in tr if a <= x[0] < b], a, b)
    return out


def qname(q):
    return "qlev" if q == "lev" else f"q{int(q * 100)}"


def ymasks(rows):
    ent = np.array([r["ent"] for r in rows], np.int64)
    return {yr: (ent >= int(np.datetime64(l, "ms").astype(np.int64))) & (ent < int(np.datetime64(h, "ms").astype(np.int64))) for yr, (l, h) in YEARS.items()}


def stats(pnl, lab, keep, mult, ym, ent=None):
    """Σ and the cost lines of one line (keep = traded rows, mult = size) per year; costs as positive magnitudes (lower = better);
    with ent: also the Sharpe of metrics() (daily P&L of the year, ddof 1, √365)."""
    out = {}
    for yr, m in ym.items():
        k = keep & m
        p = pnl * mult
        n = int(k.sum())
        st, sm = k & (lab == "stop"), k & (lab == "minus")
        out[yr] = dict(sum=float(p[k].sum()), stops_n=int(st.sum()), small_n=int(sm.sum()), stops_cost=float(-p[st].sum()), small_cost=float(-p[sm].sum()),
                       stops_p100=100 * st.sum() / n if n else 0.0, small_p100=100 * sm.sum() / n if n else 0.0)
        if ent is not None:
            lo, hi = (int(np.datetime64(x, "ms").astype(np.int64)) for x in YEARS[yr])
            nd = max(1, round((hi - lo) / DAY))
            dp = np.bincount(np.clip((ent[k] - lo) // DAY, 0, nd - 1), weights=p[k], minlength=nd)
            sd = dp.std(ddof=1) if nd > 1 else 0.0
            out[yr]["sh"] = float(dp.mean() / sd * np.sqrt(365)) if sd > 0 else 0.0
    return out


def null_cmp(model, draws):
    """percentiles of the model line in the null: Σ — % of draws below the model; every cost — % of draws above the model (model better)."""
    out = {}
    for yr, mv in model.items():
        o = {}
        for key, v in mv.items():
            arr = np.array([d[yr][key] for d in draws])
            o[key] = dict(model=v, null_mean=float(arr.mean()), pct_better=float(np.mean(arr < v) * 100 if key in ("sum", "sh") else np.mean(arr > v) * 100))
        out[yr] = o
    return out


def draw_counts(mrows, counts, rng):
    rf = np.zeros(len(mrows), bool)
    for mo, c in sorted(counts.items()):  # amendment 4: sorted — the filed runs iterated a set (hash-randomised order → nulls not reproducible)
        idx = np.flatnonzero(mrows == mo)
        c = min(int(c), len(idx))
        if c > 0:
            rf[rng.choice(idx, c, replace=False)] = True
    return rf


def uses(rep, pre, rows, mrows, score, theta, flags, rng, qkeys, theta_low, rng2=None):
    """skip / ×0,5 lines of one test set (c5n, or c0z short with pre = «k0z-»), fired counts, the random null on Σ and the cost lines,
    the engine skip rows (decision labels only), and beside: ×1,5 on the bottom q of P(stop) (theta_low None = no boost lines) with a
    same-count random ×1,5 null drawn from rng2 (amendment 4)."""
    pnl = np.array([r["pnl"] for r in rows])
    lab = np.array([r["label"] for r in rows])
    ym = ymasks(rows)
    xk = []
    for lb in LABELS_ALL:
        for q in qkeys:
            fl = np.array([np.isfinite(score[lb][i]) and (rows[i]["month"], lb, q) in theta and score[lb][i] >= theta[(rows[i]["month"], lb, q)]
                           for i in range(len(rows))], bool)
            flags[(lb, q)] = fl
            counts = {mo: int(fl[mrows == mo].sum()) for mo in set(mrows)}
            for use, k in (("skip", 0.0), ("half", 0.5)):
                name = f"{pre}{use}-{lb}-{qname(q)}"
                mult = np.where(fl, k, 1.0)
                keep = mult > 0
                rep["lines"][name] = table([(r["ent"], r["pnl"] * mult[i], r["label"]) for i, r in enumerate(rows) if keep[i]])
                rep["fired"][name] = {yr: dict(n=int((fl & m).sum()), stops=int((fl & m & (lab == "stop")).sum()), small=int((fl & m & (lab == "minus")).sum()),
                                               wins=int((fl & m & (lab == "win")).sum()), few_stops=bool((fl & m & (lab == "stop")).sum() < 5)) for yr, m in ym.items()}
                draws = []
                for _ in range(NULL):
                    rf = draw_counts(mrows, counts, rng)
                    mu = np.where(rf, k, 1.0)
                    draws.append(stats(pnl, lab, mu > 0, mu, ym))
                rep["null"][name] = null_cmp(stats(pnl, lab, keep, mult, ym), draws)
            if lb in LABELS and (lb, q) in XK_CELL:
                for i, r in enumerate(rows):
                    if fl[i]:
                        xk.append((XK_CELL[(lb, q)], r["sym"], r["sig_abs"], r["sig_abs"]))
    # beside, no decision: ×1,5 on the bottom q of P(stop) (θ_low = the q quantile of the last train month's scores)
    ent = np.array([r["ent"] for r in rows], np.int64)
    for q in ((0.10, 0.20) if theta_low is not None else ()):
        fl = np.array([np.isfinite(score["stop"][i]) and (rows[i]["month"], q) in theta_low and score["stop"][i] <= theta_low[(rows[i]["month"], q)]
                       for i in range(len(rows))], bool)
        name = f"{pre}boost-stop-{qname(q)}"
        mult = np.where(fl, 1.5, 1.0)
        rep["lines"][name] = table([(r["ent"], r["pnl"] * mult[i], r["label"]) for i, r in enumerate(rows)])
        rep["fired"][name] = {yr: dict(n=int((fl & m).sum()), stops=int((fl & m & (lab == "stop")).sum()), small=int((fl & m & (lab == "minus")).sum()),
                                       wins=int((fl & m & (lab == "win")).sum())) for yr, m in ym.items()}
        if rng2 is not None:  # amendment 4: same-count random ×1,5 per month
            counts = {mo: int(fl[mrows == mo].sum()) for mo in set(mrows)}
            draws = []
            for _ in range(NULL):
                rf = draw_counts(mrows, counts, rng2)
                draws.append(stats(pnl, lab, np.ones(len(rows), bool), np.where(rf, 1.5, 1.0), ym, ent))
            rep["null"][name] = null_cmp(stats(pnl, lab, np.ones(len(rows), bool), mult, ym, ent), draws)
    return xk


def lever_ref(rep, te_rows, k0_rows, mte, mk0, rng):
    """the levers themselves: K5N vs a random skip of the same count per month on K0z short (count = n K0z − n K5N of the month)."""
    pnl = np.array([r["pnl"] for r in k0_rows])
    lab = np.array([r["label"] for r in k0_rows])
    ym = ymasks(k0_rows)
    counts = {mo: max(0, int((mk0 == mo).sum()) - int((mte == mo).sum())) for mo in set(mk0)}
    draws = []
    for _ in range(NULL):
        rf = draw_counts(mk0, counts, rng)
        draws.append(stats(pnl, lab, ~rf, np.ones(len(pnl)), ym))
    tp = np.array([r["pnl"] for r in te_rows])
    tl = np.array([r["label"] for r in te_rows])
    rep["levers_vs_random"] = null_cmp(stats(tp, tl, np.ones(len(tp), bool), np.ones(len(tp)), ymasks(te_rows)), draws)


def c5_verdict(rep):
    """PS amendment 3 (C5): per year, K0z + model skip at q_lev vs K5N — Sharpe ≥, перехай ≤, stops / 100 trades ≤, small / 100 ≤, and Σ ≥
    p95 of the same-count random K0z skip; both years «работает», one «не ясно», none «не работает». Mechanical; read only after PASS."""
    out = {}
    for lb in LABELS:
        name = f"k0z-skip-{lb}-qlev"
        if name not in rep["lines"]:
            continue
        per = {}
        for yr in ("2025", "2026"):
            m, b = rep["lines"][name][yr], rep["base"][yr]
            ok = dict(sharpe=m["sh"] >= b["sh"], gap=m["gap"] <= b["gap"], stops_p100=m["stops_p100"] <= b["stops_p100"],
                      small_p100=m["small_p100"] <= b["small_p100"], null95=rep["null"][name][yr]["sum"]["pct_better"] >= 95,
                      few_stops=rep["fired"][name][yr]["few_stops"])
            ok["pass"] = all(v for k, v in ok.items() if k != "few_stops")
            per[yr] = ok
        n = sum(per[yr]["pass"] for yr in per)
        out[name] = dict(years=per, verdict="работает" if n == 2 else ("не ясно" if n == 1 else "не работает"))
    return out

def main(paths, out, cand=None):
    import lightgbm as lgb
    os.makedirs(out, exist_ok=True)
    rows = load(paths)
    c_rows = load(cand) if cand else []  # amendment 4: every K0z candidate (cell «cand»), scored, never trained on
    Xc = mat(c_rows) if c_rows else np.zeros((0, len(FEATS)))
    mc = np.array([r["month"] for r in c_rows])
    scorec = {lb: np.full(len(c_rows), np.nan) for lb in LABELS}
    tr_rows = [r for r in rows if r["cell"] == "c0z"]
    te_rows = [r for r in rows if r["cell"] == "c5n"]
    k0_rows = [r for r in tr_rows if r["side"] == "short"]  # C5: the K0z trading line (short, as K5N)
    Xtr, Xte, Xk0 = mat(tr_rows), mat(te_rows), mat(k0_rows)
    dtr = np.array([r["ent"] // DAY for r in tr_rows])
    mte = np.array([r["month"] for r in te_rows])
    mk0 = np.array([r["month"] for r in k0_rows])
    score = {lb: np.full(len(te_rows), np.nan) for lb in LABELS_ALL}
    score0 = {lb: np.full(len(k0_rows), np.nan) for lb in LABELS_ALL}
    theta, theta_low, qlev, theta_k5 = {}, {}, {}, {}
    dte = np.array([r["ent"] // DAY for r in te_rows])
    dk0 = np.array([r["ent"] // DAY for r in k0_rows])
    for mo in months(T0, "2026-11"):
        a = int(np.datetime64(mo, "D").astype(np.int64))
        prev = int((np.datetime64(mo, "M") - 1).astype("datetime64[D]").astype(np.int64))
        trm = dtr < a - 1
        last = trm & (dtr >= prev - 1)
        tem = mte == mo
        tk0 = mk0 == mo
        tc = mc == mo if len(c_rows) else np.zeros(0, bool)
        if not tem.any() and not tk0.any() and not tc.any():
            continue
        n5, n0 = int((dte < a - 1).sum()), int((dk0 < a - 1).sum())  # counts only (causal): the levers' cut rate on the train months
        qlev[mo] = dict(n_k5n=n5, n_k0z=n0, q=1 - n5 / n0 if n0 else float("nan"))
        for lb in LABELS_ALL:
            if lb == "small":  # small minus vs win, on the non-stop rows
                y = np.array([r["label"] == "minus" for r in tr_rows], float)
                sub = trm & np.array([r["label"] != "stop" for r in tr_rows])
            else:
                y = np.array([(r["label"] == "stop") if lb == "stop" else (r["label"] != "win") for r in tr_rows], float)
                sub = trm
            m = lgb.train(PARAMS, lgb.Dataset(Xtr[sub], y[sub]), NTREES)
            if tem.any():
                score[lb][tem] = m.predict(Xte[tem])
            if tk0.any():
                score0[lb][tk0] = m.predict(Xk0[tk0])
            if lb in LABELS and tc.any():
                scorec[lb][tc] = m.predict(Xc[tc])
            k5 = dte < a - 1  # amendment 4: the K5N trades of the train months, scored by this month's model (causal)
            if k5.any():
                s5 = m.predict(Xte[k5])
                for q in QS:
                    theta_k5[(mo, lb, q)] = float(np.quantile(s5, 1 - q))
            sl = m.predict(Xtr[last]) if last.any() else m.predict(Xtr[trm])
            for q in QS:
                theta[(mo, lb, q)] = float(np.quantile(sl, 1 - q))
                if lb == "stop":
                    theta_low[(mo, q)] = float(np.quantile(sl, q))
            if np.isfinite(qlev[mo]["q"]) and 0 < qlev[mo]["q"] < 1:
                theta[(mo, lb, "lev")] = float(np.quantile(sl, 1 - qlev[mo]["q"]))
    base = [(r["ent"], r["pnl"], r["label"]) for r in te_rows]
    rep = dict(base=table(base), lines={}, null={}, fired={}, feats=FEATS, params=PARAMS, ntrees=NTREES, qlev=qlev)
    rep["lines"]["k0z-base"] = table([(r["ent"], r["pnl"], r["label"]) for r in k0_rows])
    rng = np.random.default_rng(956)
    flags, flags0 = {}, {}
    rng2 = np.random.default_rng(957)
    xk = uses(rep, "", te_rows, mte, score, theta, flags, rng, QS, theta_low, rng2)
    xk0 = uses(rep, "k0z-", k0_rows, mk0, score0, theta, flags0, rng, QS + ("lev",), theta_low, rng2)
    lever_ref(rep, te_rows, k0_rows, mte, mk0, rng)
    # amendment 4: boost nulls (above, rng2 = 957) and the K5N-calibrated θ lines (rng 958) — after every draw of the filed generator
    rep["theta_k5"] = {f"{k[0]}|{k[1]}|{k[2]}": v for k, v in theta_k5.items()}
    uses(rep, "k5cal-", te_rows, mte, score, theta_k5, {}, np.random.default_rng(958), QS, None)
    xkc, flagsc = [], {}
    for lb in LABELS:
        for q in QS + ("lev",):
            fl = np.array([np.isfinite(scorec[lb][i]) and (r["month"], lb, q) in theta and scorec[lb][i] >= theta[(r["month"], lb, q)] for i, r in enumerate(c_rows)], bool)
            flagsc[(lb, q)] = fl
            xkc += [(XK_CELL[(lb, q)], r["sym"], r["sig_abs"], r["sig_abs"]) for i, r in enumerate(c_rows) if fl[i]]
    if c_rows:
        rep["cand"] = {f"{lb}|{qname(q)}": {yr: dict(n=int(m.sum()), flagged=int((fl & m).sum())) for yr, m in ymasks(c_rows).items()} for (lb, q), fl in flagsc.items()}
    with open(f"{out}/scores.csv", "w", newline="") as fo:
        w = csv.writer(fo)
        w.writerow(["sym", "sig_abs", "ent", "month", "label", "pnl"] + [f"s_{lb}" for lb in LABELS_ALL] + [f"f_{lb}_{qname(q)}" for lb, q in flags])
        for i, r in enumerate(te_rows):
            w.writerow([r["sym"], r["sig_abs"], r["ent"], r["month"], r["label"], f"{r['pnl']:.4f}"] + [f"{score[lb][i]:.5f}" for lb in LABELS_ALL]
                       + [int(v[i]) for v in flags.values()])
    for fn, rr in (("xk.csv", xk), ("xk0.csv", xk0)) + ((("xk0all.csv", sorted(set(xkc))),) if c_rows else ()):
        with open(f"{out}/{fn}", "w", newline="") as fo:
            fo.write("cell,sym,sig_ms,t_ms\n")
            for c, s, sg, t in rr:
                fo.write(f"{c},{s},{sg},{t}\n")
    with open(f"{out}/scores0.csv", "w", newline="") as fo:
        w = csv.writer(fo)
        w.writerow(["sym", "sig_abs", "ent", "month", "label", "pnl"] + [f"s_{lb}" for lb in LABELS_ALL] + [f"f_{lb}_{qname(q)}" for lb, q in flags0])
        for i, r in enumerate(k0_rows):
            w.writerow([r["sym"], r["sig_abs"], r["ent"], r["month"], r["label"], f"{r['pnl']:.4f}"] + [f"{score0[lb][i]:.5f}" for lb in LABELS_ALL]
                       + [int(v[i]) for v in flags0.values()])
    if c_rows:
        with open(f"{out}/scorescand.csv", "w", newline="") as fo:
            w = csv.writer(fo)
            w.writerow(["w", "sym", "sig_abs", "ent", "month", "label", "pnl"] + [f"s_{lb}" for lb in LABELS] + [f"f_{lb}_{qname(q)}" for lb, q in flagsc])
            for i, r in enumerate(c_rows):
                w.writerow([r["w"], r["sym"], r["sig_abs"], r["ent"], r["month"], r["label"], f"{r['pnl']:.4f}"] + [f"{scorec[lb][i]:.5f}" for lb in LABELS]
                           + [int(v[i]) for v in flagsc.values()])
    rep["theta"] = {f"{k[0]}|{k[1]}|{k[2]}": v for k, v in theta.items()}
    rep["c5"] = c5_verdict(rep)
    json.dump(rep, open(f"{out}/report.json", "w"), indent=1, default=float)
    print("done", len(tr_rows), "train rows", len(te_rows), "c5n rows", len(k0_rows), "c0z short rows", len(xk), "xk rows", len(xk0), "xk0 rows",
          len(c_rows), "cand rows", len(set(xkc)), "xk0all rows")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
