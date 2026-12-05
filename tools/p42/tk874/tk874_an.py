#!/usr/bin/env python3
"""TK-874 analysis: buckets of the causal features on the 436 base trades, static skip deltas, plateau sweeps, permutation nulls.

  /data/tk592/venv/bin/python tk874_an.py <feat436.csv> <features_all.csv (TK-869)> <daily.csv (L-682)> <out dir>

Everything below is fixed BEFORE reading P&L by bucket:
  buckets = tertiles of the feature over the 436 trades (cuts printed); skip direction per feature fixed by the mechanism (low turnover = bad, hot last hour = bad, wide gap = bad);
  sweep = skip the worst-direction x % of trades by the feature rank, x = 10, 15 … 50;  quiet = NATR30 (TK-863) <= 3 %;  coin category (L-682) by b30 = median daily aggTrades of the 30 days before the entry day:
  quiet < 30 k, mid 30–215 k, busy > 215 k;  A1 = entry 01.01–30.06, A2 = 01.07–24.11, F = 25.11+ (14 trades, observation only);  money = page $ (lev 5, 500 $ margin).
  Delta of a skip = - sum of the removed trades (static: freed slots are not refilled);  'w/o worst' = Delta + the worst removed trade (the removed set keeps its worst trade);
  CI = moving-block bootstrap by entry day (block ceil(n^(1/3)), 2000 draws);  permutation p = share of random subsets of the same size (A1 / A2 separately: same counts inside each half) with Delta >= observed.
"""
from __future__ import annotations

import math
import os
import sys

import numpy as np
import pandas as pd
from scipy.stats import mannwhitneyu, spearmanr

LEV = 5.0
GMT4 = 4 * 3_600_000
DAY = 86_400_000
NBOOT = 2000
NPERM = 5000
rng = np.random.default_rng(874)
TRIALS = {}


def count(fam, k=1):
    TRIALS[fam] = TRIALS.get(fam, 0) + k


def day_idx(ms):
    return (np.asarray(ms) + GMT4) // DAY


def block_boot(dv, nb=NBOOT):
    n = len(dv)
    b = max(1, math.ceil(n ** (1 / 3)))
    nblk = math.ceil(n / b)
    cs = np.concatenate([[0.0], np.cumsum(dv)])
    starts = rng.integers(0, n - b + 1, size=(nb, nblk))
    sums = (cs[starts + b] - cs[starts]).sum(axis=1)
    return float(np.percentile(sums, 2.5)), float(np.percentile(sums, 97.5))


def metrics(x):
    x = np.asarray(x, float)
    sd = x.std(ddof=1)
    sh = float(x.mean() / sd * math.sqrt(365)) if sd > 0 else 0.0
    cum = np.cumsum(x)
    eq = np.concatenate([[0.0], cum])
    dd = float(np.max(np.maximum.accumulate(eq) - eq))
    peak, since, longest = -1e18, 0, 0
    for v in cum:
        if v > peak:
            peak, since = v, 0
        else:
            since += 1
        longest = max(longest, since)
    return sh, dd, longest


def load(feat, f869, daily):
    m = pd.read_csv(feat)
    f = pd.read_csv(f869)
    f = f[f.traded == 1][["trade_i", "t_tk", "t_nat"]].rename(columns={"trade_i": "i"})
    m = m.merge(f, on="i", how="left", validate="1:1")
    m["brk60"] = (m["t_tk"] <= 60).astype(float)
    m["cls"] = np.where(m["kind3"] == "stop", "stop", np.where(m["usd"] > 0, "win", "loss"))
    m["day"] = day_idx(m["entry_ms"])
    m["xday"] = day_idx(m["exit_ms"])
    d = pd.read_csv(daily)
    d["dd"] = pd.to_datetime(d["day"]).astype("int64") // (86_400 * 10**9)
    b30 = []
    g = {s: x.sort_values("dd") for s, x in d.groupby("sym")}
    for _, r in m.iterrows():
        D = int(r["entry_ms"] // DAY)
        x = g.get(r["sym"])
        v = x[(x.dd >= D - 30) & (x.dd < D)]["n"] if x is not None else []
        b30.append(float(np.median(v)) if len(v) >= 10 else np.nan)
    m["b30"] = b30
    m["cat"] = np.where(m["b30"].isna(), "na", np.where(m["b30"] < 30_000, "quiet", np.where(m["b30"] <= 215_000, "mid", "busy")))
    assert len(m) == 436 and abs(m.usd.sum() - 763.1) < 0.2, (len(m), m.usd.sum())
    return m


DAYS = None


def stats(m, mask):
    s = m[mask]
    r = {"n": int(len(s)), "sum": float(s.usd.sum())}
    for c in ("win", "loss", "stop"):
        x = s[s.cls == c]
        r[f"n_{c}"] = int(len(x))
        r[f"sum_{c}"] = float(x.usd.sum())
        r[f"avg_{c}"] = float(x.usd.mean()) if len(x) else float("nan")
    for p in ("A1", "A2", "F"):
        x = s[s.period == p]
        r[f"n_{p}"] = int(len(x))
        r[f"sum_{p}"] = float(x.usd.sum())
    r["sum_wo_best"] = float(s.usd.sum() - s.usd.max()) if len(s) else float("nan")
    r["worst"] = float(s.usd.min()) if len(s) else float("nan")
    r["brk60"] = float(s.brk60.mean()) if len(s) else float("nan")
    return r


def skip_eval(m, mask, with_ci=True, with_perm=True):
    """static Delta of skipping `mask`."""
    s = m[mask]
    r = {"n_skip": int(len(s)), "delta": float(-s.usd.sum())}
    for p in ("A1", "A2", "F"):
        r[f"d_{p}"] = float(-s[s.period == p].usd.sum())
    r["d_wo_worst"] = float(r["delta"] + (s.usd.min() if len(s) else 0.0))
    r["n_stop_skip"] = int((s.cls == "stop").sum())
    r["d_stop_part"] = float(-s[s.cls == "stop"].usd.sum())
    r["n_win_skip"] = int((s.cls == "win").sum())
    r["d_win_part"] = float(-s[s.cls == "win"].usd.sum())
    r["both"] = int(r["d_A1"] > 0 and r["d_A2"] > 0)
    if with_ci and len(s):
        dv = np.zeros(int(m.day.max() - m.day.min() + 1))
        np.add.at(dv, (s.day - m.day.min()).astype(int).to_numpy(), -s.usd.to_numpy())
        lo, hi = block_boot(dv)
        r["ci_lo"], r["ci_hi"] = lo, hi
    if with_perm and len(s):
        usd = m.usd.to_numpy()
        n = len(s)
        obs = r["delta"]
        null = np.array([-rng.choice(usd, n, replace=False).sum() for _ in range(NPERM)])
        r["p_perm"] = float((null >= obs).mean())
        for p in ("A1", "A2"):
            pu = m[m.period == p].usd.to_numpy()
            k = int((s.period == p).sum())
            if k == 0 or k == len(pu):
                r[f"p_{p}"] = float("nan")
                continue
            nl = np.array([-rng.choice(pu, k, replace=False).sum() for _ in range(NPERM)])
            r[f"p_{p}"] = float((nl >= r[f"d_{p}"]).mean())
    return r


def fmt(v, nd=1):
    return "-" if v is None or (isinstance(v, float) and math.isnan(v)) else f"{v:.{nd}f}"


def cell(fam, name, m, mask, **kw):
    count(fam)
    r = {"family": fam, "cell": name}
    r.update(stats(m, mask))
    r.update(skip_eval(m, mask, **kw))
    return r


FEATS = {  # name: skip direction ("low" = skip the lowest, "high" = skip the highest)
    "qv24": "low", "qv60": "low", "mps24": "low", "nc24": "low",
    "act_n": "high", "act_qv": "high", "rng_ratio": "high", "rng15_ratio": "high", "l685_n": "high", "l685_qv": "high",
    "gap_pct": "high", "gap_natr": "high",
}
EXTRA_TERT = ["natr30", "mps_ratio", "span_natr"]   # tertile tables only (no skip sweep)
CUTS = [10, 15, 20, 25, 30, 35, 40, 45, 50]


def main():
    feat, f869, daily, out = sys.argv[1:5]
    os.makedirs(out, exist_ok=True)
    m = load(feat, f869, daily)
    m.to_csv(f"{out}/feat436_joined.csv", index=False)
    base_sh, base_dd, base_hi = metrics(m.groupby("xday").usd.sum().reindex(range(int(m.xday.min()), int(m.xday.max()) + 1), fill_value=0.0).to_numpy())
    meta = {"base_sum": float(m.usd.sum()), "base_sharpe": base_sh, "base_dd": base_dd, "base_rehigh_d": base_hi, "n": len(m),
            "cats": m.cat.value_counts().to_dict(), "src": m.src.value_counts().to_dict()}
    # ---- feature cuts
    cuts = []
    for f in list(FEATS) + EXTRA_TERT:
        q = m[f].quantile([1 / 3, 2 / 3]).to_numpy()
        cuts.append(dict(feature=f, min=m[f].min(), q33=q[0], q67=q[1], max=m[f].max(), median=m[f].median()))
    pd.DataFrame(cuts).to_csv(f"{out}/cuts.csv", index=False)
    # ---- correlations
    cols = list(FEATS) + EXTRA_TERT
    sp = m[cols].corr(method="spearman")
    sp.to_csv(f"{out}/feat_spearman.csv")
    # ---- rank tests per feature: Spearman with usd and AUC stop vs rest
    rt = []
    for f in cols:
        for per in ("all", "A1", "A2"):
            s = m if per == "all" else m[m.period == per]
            rho, p = spearmanr(s[f], s.usd)
            st, rest = s[s.cls == "stop"][f].to_numpy(), s[s.cls != "stop"][f].to_numpy()
            u, pu = mannwhitneyu(st, rest, alternative="two-sided")
            wn, ls = s[s.cls == "win"][f].to_numpy(), s[s.cls == "loss"][f].to_numpy()
            u2, pu2 = mannwhitneyu(wn, ls, alternative="two-sided")
            rt.append(dict(feature=f, period=per, n=len(s), rho_usd=rho, p_rho=p, auc_stop_vs_rest=u / (len(st) * len(rest)), p_stop=pu, auc_win_vs_loss=u2 / (len(wn) * len(ls)), p_wl=pu2))
    pd.DataFrame(rt).to_csv(f"{out}/rank_tests.csv", index=False)
    count("rank-tests", len(cols) * 3)
    # ---- tertile buckets
    rows = []
    for f in cols:
        q1, q2 = m[f].quantile([1 / 3, 2 / 3])
        for nm, mask in ((f"{f} T1 (<= {q1:.4g})", m[f] <= q1), (f"{f} T2", (m[f] > q1) & (m[f] <= q2)), (f"{f} T3 (> {q2:.4g})", m[f] > q2)):
            rows.append(cell("tertile", nm, m, mask, with_ci=False, with_perm=False))
    pd.DataFrame(rows).to_csv(f"{out}/tertiles.csv", index=False)
    # ---- sweeps in the skip direction
    rows = []
    for f, dr in FEATS.items():
        for x in CUTS:
            if dr == "low":
                thr = m[f].quantile(x / 100)
                mask = m[f] <= thr
            else:
                thr = m[f].quantile(1 - x / 100)
                mask = m[f] >= thr
            r = cell("sweep", f"skip {dr} {x} % of {f}", m, mask, with_ci=(x in (20, 25, 30, 35, 40, 50)), with_perm=(x in (20, 25, 30, 35, 40, 50)))
            r.update(feature=f, direction=dr, pct=x, thr=float(thr))
            rows.append(r)
    sw = pd.DataFrame(rows)
    sw.to_csv(f"{out}/sweeps.csv", index=False)
    # ---- H5: NATR30 x $ turnover
    q1, q2 = m.qv24.quantile([1 / 3, 2 / 3])
    n1, n2 = m.natr30.quantile([1 / 3, 2 / 3])
    qvt = np.where(m.qv24 <= q1, "T1", np.where(m.qv24 <= q2, "T2", "T3"))
    nt = np.where(m.natr30 <= n1, "N1", np.where(m.natr30 <= n2, "N2", "N3"))
    quiet = m.natr30 <= 3.0
    rows = []
    for a in ("N1", "N2", "N3"):
        for b in ("T1", "T2", "T3"):
            rows.append(cell("H5-2d", f"NATR30 {a} (cuts {n1:.2f}/{n2:.2f}) x qv24 {b}", m, (nt == a) & (qvt == b)))
    for qn, qmask in (("quiet NATR30 <= 3 %", quiet), ("active NATR30 > 3 %", ~quiet)):
        for b in ("T1", "T2", "T3"):
            rows.append(cell("H5-2d", f"{qn} x qv24 {b}", m, qmask & (qvt == b)))
    for lim in (25e6, 50e6, 100e6, 200e6):
        rows.append(cell("H5-abs", f"quiet AND qv24 < {lim/1e6:.0f} M$", m, quiet & (m.qv24 < lim)))
    q60 = m.qv60.quantile(1 / 3)
    rows.append(cell("H5-2d", f"quiet AND qv60 T1 (<= {q60/1e6:.2f} M$)", m, quiet & (m.qv60 <= q60)))
    rows.append(cell("H5-ref", "quiet AND nc24 <= 300 000 (TK-869 H2)", m, quiet & (m.nc24 <= 300_000)))
    for x in CUTS:
        thr = m.qv24.quantile(x / 100)
        rows.append(cell("H5-sweep", f"quiet AND qv24 in the lowest {x} % of all", m, quiet & (m.qv24 <= thr)))
    for x in (20, 33, 50):
        thr = m.mps24.quantile(x / 100)
        rows.append(cell("H5-sweep", f"quiet AND mps24 in the lowest {x} % of all", m, quiet & (m.mps24 <= thr)))
    h5 = pd.DataFrame(rows)
    h5.to_csv(f"{out}/h5_cells.csv", index=False)
    # ---- H12 by L-682 category
    rows = []
    for c in ("quiet", "mid", "busy", "na"):
        rows.append(cell("H12-cat", f"category {c}", m, m.cat == c, with_ci=False, with_perm=False))
        for b in ("T1", "T2", "T3"):
            rows.append(cell("H12-cat", f"category {c} x qv24 {b}", m, (m.cat == c) & (qvt == b), with_ci=False, with_perm=False))
    for lim in (225_000, 260_000):
        rows.append(cell("H12-cat", f"mid AND nc24 < {lim} (L-682 tighten)", m, (m.cat == "mid") & (m.nc24 < lim)))
    pd.DataFrame(rows).to_csv(f"{out}/h12_cat.csv", index=False)
    # ---- H9 cascade
    rows = [cell("H9", "n_mem >= 3 (cascade of 3+ lows)", m, m.n_mem >= 3), cell("H9", "n_mem = 2", m, m.n_mem == 2, with_ci=False, with_perm=False)]
    for x in (33, 50):
        pass
    pd.DataFrame(rows).to_csv(f"{out}/h9_cells.csv", index=False)
    # ---- plateau flags
    pl = []
    for f, dr in FEATS.items():
        s = sw[sw.feature == f]
        mid = s[s.pct.isin([20, 25, 30, 35, 40])]
        pl.append(dict(feature=f, direction=dr, cuts_both=int(s.both.sum()), of=len(s), mid_both=int(mid.both.sum()), mid_of=len(mid),
                       tert_cut=int(s[s.pct == 35].both.sum()),
                       best_delta=float(s.delta.max()), best_pct=int(s.loc[s.delta.idxmax(), "pct"]), delta_A1_at_best=float(s.loc[s.delta.idxmax(), "d_A1"]), delta_A2_at_best=float(s.loc[s.delta.idxmax(), "d_A2"]),
                       mean_delta=float(s.delta.mean())))
    pd.DataFrame(pl).to_csv(f"{out}/plateau.csv", index=False)
    meta["trials"] = TRIALS
    meta["trials_total"] = int(sum(TRIALS.values()))
    pd.Series(meta).to_json(f"{out}/meta.json")
    print(meta, flush=True)


if __name__ == "__main__":
    main()
