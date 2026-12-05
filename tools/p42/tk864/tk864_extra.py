#!/usr/bin/env python3
"""TK-864 part 2 (descriptive + static hypotheses): reads the CSV output of tk864_btc_eth.py (no recomputation of prices).

E1 day buckets by BTC/ETH day return; E2 stops vs other exits stratified by duration; E3 signal-time feature profiles;
E4 concentration by trades per day / entry clusters; E5 hypotheses H1–H5 (static Δ$ on the 436 trades, split halves, per-month signs, drawdown, re-high).
"""
from __future__ import annotations

import json
import os

import numpy as np
import pandas as pd
from scipy import stats

import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk864_btc_eth as M1  # noqa: E402  (kline loader only)

OUT = os.environ.get("TK864_OUT", "/data/tk864/out")
RNG = np.random.default_rng(8642)
TRIALS: list[str] = []


def T(s: str) -> None:
    TRIALS.append(s)


def ss(d: pd.DataFrame) -> dict:
    w, ls, st = d[d.usd > 0], d[(d.usd <= 0) & (d.kind != "stop")], d[d.kind == "stop"]
    return dict(n=len(d), sum=round(float(d.usd.sum()), 2), mean=round(float(d.usd.mean()), 3) if len(d) else np.nan,
                win=f"{len(w)}·{w.usd.mean():+.2f}" if len(w) else "0", loss=f"{len(ls)}·{ls.usd.mean():+.2f}" if len(ls) else "0",
                stops=f"{len(st)}·{st.usd.sum():+.1f}", wo_best=round(float(d.usd.sum() - d.usd.max()), 2) if len(d) else 0.0)


def eqstats(usd: np.ndarray, day: np.ndarray, d0: int, d1: int) -> dict:
    """Daily P&L over every calendar day d0..d1 (entry-day attribution): Σ, Sharpe (×√365, calendar days), max DD $ and % of margin 500+peak, days between new highs."""
    days = np.arange(d0, d1 + 1)
    p = np.bincount(day - d0, weights=usd, minlength=len(days))
    cum = np.cumsum(p)
    eq = 500.0 + cum
    peak = np.maximum.accumulate(np.maximum(eq, 500.0))
    dd = (eq - peak)
    ddp = dd / peak * 100
    hi_days = np.flatnonzero(eq >= peak - 1e-9)
    gaps = np.diff(np.r_[0, hi_days + 1, len(days)]) if len(hi_days) else np.array([len(days)])
    sh = float(p.mean() / p.std() * np.sqrt(365)) if p.std() > 0 else np.nan
    return dict(sum=round(float(p.sum()), 1), sharpe=round(sh, 2), maxdd=round(float(dd.min()), 1), maxdd_pct=round(float(ddp.min()), 1),
                rehigh_longest=int(gaps.max()), rehigh_mean=round(float(gaps.mean()), 1))


def main():
    tr = pd.read_csv(f"{OUT}/trades_features.csv")
    DD = pd.read_csv(f"{OUT}/days.csv")
    months = sorted(tr.month.unique())
    d0, d1 = int(DD.k.min()), int(DD.k.max())
    pd.set_option("display.width", 250, "display.max_columns", 40, "display.max_rows", 300, "display.float_format", lambda v: f"{v:.3f}")
    res = {}

    # ---------------- E1: day buckets (all calendar days with ≥ 1 trade on entry day, and with zero)
    print("=== E1 day buckets by day return (UTC) — days, Σ$ of our trades entered that day, positive days ===")
    bins = [-np.inf, -5, -3, 0, 3, 5, np.inf]
    labs = ["<=-5", "-5..-3", "-3..0", "0..+3", "+3..+5", ">=+5"]
    e1 = []
    for a in ("BTC", "ETH"):
        DD[f"{a}_b"] = pd.cut(DD[f"{a}_ret"], bins, labels=labs, right=True)
        for lb in labs:
            g = DD[DD[f"{a}_b"] == lb]
            gt = g[g.n > 0]
            T(f"E1 {a} {lb}")
            e1.append(dict(asset=a, bucket=lb, cal_days=len(g), trade_days=len(gt), trades=int(g.n.sum()), sum=round(float(g.usd.sum()), 1), stops=int(g.stops.sum()),
                           mean_per_trade_day=round(float(gt.usd.mean()), 2) if len(gt) else np.nan, pos_days=int((gt.usd > 0).sum()), neg_days=int((gt.usd < 0).sum())))
    E1 = pd.DataFrame(e1)
    print(E1.to_string())
    E1.to_csv(f"{OUT}/e1_day_buckets.csv", index=False)

    # ---------------- E2: stops vs others, stratified by duration (permutation within strata)
    print("\n=== E2 stops vs other exits, BTC/ETH move during the trade, stratified by duration ===")
    sb = [0, 30, 120, 600, 1800, np.inf]
    tr["dbin"] = pd.cut(tr.dur_s, sb, right=False, labels=["<30s", "30-120s", "2-10m", "10-30m", ">=30m"])
    print(tr.groupby(["dbin", "kind"], observed=True).size().unstack(fill_value=0))
    e2 = []
    for var in ("BTC_tr", "BTC_tr_up", "ETH_tr", "ETH_tr_up", "BTC_x5", "ETH_x5", "BTC_xs300", "ETH_xs300"):
        T(f"E2 {var}")
        stat_obs, wsum = 0.0, 0.0
        strata = []
        for b, g in tr.groupby("dbin", observed=True):
            s = g[g.kind == "stop"][var].to_numpy()
            o = g[g.kind != "stop"][var].to_numpy()
            if len(s) and len(o):
                strata.append((b, g, len(s)))
        def stat(labels_per):
            tot = 0.0
            w = 0.0
            for (b, g, ns), lab in zip(strata, labels_per):
                v = g[var].to_numpy()
                tot += ns * (v[lab].mean() - v[~lab].mean())
                w += ns
            return tot / w
        base_lab = [(g.kind == "stop").to_numpy() for b, g, ns in strata]
        obs = stat(base_lab)
        perm = []
        for _ in range(5000):
            perm.append(stat([RNG.permutation(l) for l in base_lab]))
        perm = np.array(perm)
        p = float((perm >= obs).mean()) if var.endswith(("_tr", "_x5", "xs300")) or "up" in var else np.nan
        e2.append(dict(var=var, strata=",".join(str(b) for b, _, _ in strata), n_stops_used=sum(ns for _, _, ns in strata), delta_stop_minus_other=round(obs, 4), p_one_sided=round(p, 4), perm_sd=round(float(perm.std()), 4)))
    E2 = pd.DataFrame(e2)
    print(E2.to_string())
    print("share of stops with BTC_tr>0 vs others, by duration bin:")
    for b, g in tr.groupby("dbin", observed=True):
        s, o = g[g.kind == "stop"], g[g.kind != "stop"]
        print(f"  {b}: stops {len(s)} BTC up {(s.BTC_tr > 0).sum()}  (mean {s.BTC_tr.mean() if len(s) else np.nan:+.3f}) | others {len(o)} BTC up {(o.BTC_tr > 0).sum()} (mean {o.BTC_tr.mean() if len(o) else np.nan:+.3f})")
    E2.to_csv(f"{OUT}/e2_stops_duration_strata.csv", index=False)
    # correlation $ vs BTC_tr within duration bins
    print("corr $ ~ BTC_tr within duration bins:")
    for b, g in tr.groupby("dbin", observed=True):
        T(f"E2 corr bin {b}")
        if len(g) > 5:
            r, p = stats.pearsonr(g.BTC_tr, g.usd)
            print(f"  {b}: n={len(g)} P={r:+.3f} p={p:.3g}  stops {int((g.kind == 'stop').sum())}")

    # ---------------- E3: signal-time profiles
    print("\n=== E3 signal-time feature profiles (quintiles of the feature over the 436 trades) ===")
    feats = ["BTC_pre15", "BTC_pre60", "BTC_pre240", "BTC_dd24", "BTC_dd7", "ETH_pre15", "ETH_pre60", "ETH_pre240", "ETH_dd24", "ETH_dd7"]
    e3 = []
    for f in feats:
        q = pd.qcut(tr[f], 5, duplicates="drop")
        for k, g in tr.groupby(q, observed=True):
            T(f"E3 {f} {k}")
            s = ss(g)
            e3.append(dict(feat=f, bin=str(k), **s, win_rate=round(float((g.usd > 0).mean() * 100), 0)))
    E3 = pd.DataFrame(e3)
    print(E3.to_string())
    E3.to_csv(f"{OUT}/e3_signal_profiles.csv", index=False)
    print("stops vs non-stops, signal-time features (Mann-Whitney two-sided):")
    for f in feats:
        T(f"E3 stops {f}")
        a, b = tr[tr.kind == "stop"][f], tr[tr.kind != "stop"][f]
        print(f"  {f}: stops mean {a.mean():+.3f} median {a.median():+.3f} | others mean {b.mean():+.3f} median {b.median():+.3f} | p={stats.mannwhitneyu(a, b).pvalue:.3f}")

    # ---------------- E4: concentration
    print("\n=== E4 concentration ===")
    print("simultaneous open (at entry):", tr.conc.value_counts().sort_index().to_dict())
    e4 = []
    tpd = tr.groupby("day").agg(n=("usd", "size"), usd=("usd", "sum"), stops=("kind", lambda s: int((s == "stop").sum()))).reset_index().merge(DD[["k", "BTC_ret", "ETH_ret", "BTC_dd", "BTC_ru"]], left_on="day", right_on="k")
    for nmin in (1, 2, 3, 4, 5):
        g = tpd[tpd.n == nmin] if nmin < 5 else tpd[tpd.n >= 5]
        T(f"E4 trades/day {nmin}")
        up, dn = g[g.BTC_ret > 0], g[g.BTC_ret <= 0]
        e4.append(dict(trades_per_day=f"{nmin}{'+' if nmin == 5 else ''}", days=len(g), trades=int(g.n.sum()), sum=round(float(g.usd.sum()), 1), mean_day=round(float(g.usd.mean()), 2) if len(g) else np.nan,
                       stops=int(g.stops.sum()), days_BTCup=len(up), sum_BTCup=round(float(up.usd.sum()), 1), days_BTCdn=len(dn), sum_BTCdn=round(float(dn.usd.sum()), 1)))
    E4 = pd.DataFrame(e4)
    print(E4.to_string())
    # entry clusters: ≥ 3 entries within W minutes
    tr = tr.sort_values("entry_ms").reset_index(drop=True)
    e4c = []
    for W in (60, 240):
        t = tr.entry_ms.to_numpy()
        cid = np.zeros(len(t), int)
        c = 0
        for i in range(len(t)):
            if i == 0 or t[i] - t[i - 1] > W * 60_000:
                c += 1
            cid[i] = c
        tr[f"cl{W}"] = cid
        sz = tr.groupby(f"cl{W}").size()
        for nmin in (2, 3, 4):
            ids = sz[sz >= nmin].index
            g = tr[tr[f"cl{W}"].isin(ids)]
            T(f"E4 cluster W{W} >= {nmin}")
            gc = g.groupby(f"cl{W}").agg(usd=("usd", "sum"), a=("entry_ms", "min"), b=("exit_ms", "max"))
            # BTC/ETH move over cluster: use first-entry..last-exit minute closes via per-trade BTC_tr is not additive; use the cluster's mean BTC_tr (descriptive)
            e4c.append(dict(W_min=W, min_entries=nmin, clusters=len(ids), trades=len(g), sum=round(float(g.usd.sum()), 1), stops=f"{int((g.kind == 'stop').sum())}·{g[g.kind == 'stop'].usd.sum():+.1f}",
                            mean_cluster=round(float(gc.usd.mean()), 2), worst_cluster=round(float(gc.usd.min()), 1), best_cluster=round(float(gc.usd.max()), 1)))
    E4c = pd.DataFrame(e4c)
    print(E4c.to_string())
    E4.to_csv(f"{OUT}/e4_trades_per_day.csv", index=False)
    E4c.to_csv(f"{OUT}/e4_entry_clusters.csv", index=False)
    # the largest clusters list
    big = tr.groupby("cl240").filter(lambda g: len(g) >= 4)
    print("clusters W240 >= 4 entries:")
    print(big.groupby("cl240").agg(n=("usd", "size"), usd=("usd", "sum"), stops=("kind", lambda s: int((s == "stop").sum())), t0=("entry_ms", lambda s: pd.to_datetime(s.min(), unit="ms")), BTC_tr_mean=("BTC_tr", "mean")))

    # E4b: chained entry clusters (gap <= 240 min between consecutive entries) with >= 3 entries: P&L and the BTC / ETH move over the cluster
    mk = {a: M1.Mkt(sym) for a, sym in (("BTC", "BTCUSDT"), ("ETH", "ETHUSDT"))}
    rows = []
    for cid, g in tr.groupby("cl240"):
        if len(g) < 3:
            continue
        a, b = int(g.entry_ms.min()), int(g.exit_ms.max())
        r = dict(t0=pd.to_datetime(a, unit="ms").strftime("%m-%d %H:%M"), span_h=round((b - a) / 3.6e6, 1), n=len(g), usd=round(float(g.usd.sum()), 1), stops=int((g.kind == "stop").sum()))
        for k, m in mk.items():
            pa, pb, hi, lo, _ = m.path(a, b)
            r[f"{k}_ret"], r[f"{k}_up"] = round((pb / pa - 1) * 100, 2), round((hi / pa - 1) * 100, 2)
        rows.append(r)
    CLX = pd.DataFrame(rows)
    T("E4b clusters")
    print("chained clusters (>=3 entries, gap<=240 min): first entry -> last exit, BTC/ETH move over the cluster")
    print(CLX.to_string())
    for lbl, sel in (("BTC up over cluster (>0)", CLX.BTC_ret > 0), ("BTC down over cluster (<=0)", CLX.BTC_ret <= 0), ("BTC up >= +0.5 %", CLX.BTC_ret >= 0.5)):
        g = CLX[sel]
        print(f"  {lbl}: clusters {len(g)} trades {int(g.n.sum())} Σ {g.usd.sum():+.1f} stops {int(g.stops.sum())}")
        T(f"E4b {lbl}")
    CLX.to_csv(f"{OUT}/e4b_clusters.csv", index=False)

    # ---------------- E5: hypotheses
    print("\n=== E5 hypotheses (signal-time only; static Δ$ on the 436 trades; found on these data) ===")
    base = eqstats(tr.usd.to_numpy(), tr.day.to_numpy(), d0, d1)
    print("BASE", base)
    half = (tr.month <= "2026-06").to_numpy()   # selection half Jan–Jun, check half Jul–Dec

    def hyp(name, mask, kind, k=0.0):
        mask = np.asarray(mask, bool)
        T(f"H {name}")
        w = np.where(mask, k, 1.0)            # k = 0 skip, 0.5 half size, 1.5 bigger
        newusd = tr.usd.to_numpy() * w
        eq = eqstats(newusd, tr.day.to_numpy(), d0, d1)
        cut = tr[mask]
        d = dict(name=name, rule=kind, affected=int(mask.sum()), affected_days=int(cut.day.nunique()), affected_sum=round(float(cut.usd.sum()), 1),
                 delta_usd=round(float(newusd.sum() - tr.usd.sum()), 1),
                 winners_cut=f"{int((cut.usd > 0).sum())}·{cut[cut.usd > 0].usd.sum():+.1f}", losses_cut=f"{int(((cut.usd <= 0) & (cut.kind != 'stop')).sum())}·{cut[(cut.usd <= 0) & (cut.kind != 'stop')].usd.sum():+.1f}",
                 stops_cut=f"{int((cut.kind == 'stop').sum())}·{cut[cut.kind == 'stop'].usd.sum():+.1f}",
                 delta_JanJun=round(float((newusd - tr.usd.to_numpy())[half].sum()), 1), delta_JulDec=round(float((newusd - tr.usd.to_numpy())[~half].sum()), 1),
                 months_helped=int(((pd.Series(newusd - tr.usd.to_numpy()).groupby(tr.month.values).sum()) > 0).sum()),
                 months_hurt=int(((pd.Series(newusd - tr.usd.to_numpy()).groupby(tr.month.values).sum()) < 0).sum()),
                 delta_wo_best_skipped=round(float(-(cut.usd.sum() - cut.usd.min())) if k == 0 and len(cut) else np.nan, 1),
                 **{f"new_{kk}": vv for kk, vv in eq.items()})
        return d

    H = []
    H.append(hyp("H1 skip if ETH 60-min return before entry <= -1 %", tr.ETH_pre60 <= -1, "skip"))
    H.append(hyp("H1b same, BTC 60-min <= -1 %", tr.BTC_pre60 <= -1, "skip"))
    H.append(hyp("H2 skip if BTC or ETH 60-min return <= -1 %", (tr.ETH_pre60 <= -1) | (tr.BTC_pre60 <= -1), "skip"))
    H.append(hyp("H3 half size if ETH 60-min return <= -1 % (same cut as H1)", tr.ETH_pre60 <= -1, "size x0.5", 0.5))
    H.append(hyp("H5 size x1.5 if ETH 60-min return >= +1 %", tr.ETH_pre60 >= 1, "size x1.5", 1.5))
    # sensitivities of H1 (neighbours) — plateau check
    for thr in (0.5, 0.75, 1.25, 1.5, 2.0):
        H.append(hyp(f"[nbr] ETH 60-min <= -{thr} %", tr.ETH_pre60 <= -thr, "skip"))
    for thr in (0.5, 0.75, 1.25, 1.5, 2.0):
        H.append(hyp(f"[nbr] BTC 60-min <= -{thr} %", tr.BTC_pre60 <= -thr, "skip"))
    for thr in (3, 4, 7, 10):
        H.append(hyp(f"[nbr] BTC dd24 >= {thr} %", tr.BTC_dd24 <= -thr, "skip"))
    for thr in (0.5, 0.75, 1.5):
        H.append(hyp(f"[nbr] ETH 60-min >= +{thr} % (x1.5)", tr.ETH_pre60 >= thr, "size x1.5", 1.5))
    def cap_skip(W, cap):
        t = tr.entry_ms.to_numpy()
        sk = np.zeros(len(t), bool)
        taken: list[int] = []
        for i in range(len(t)):
            if sum(1 for x in taken if t[i] - x < W * 60_000) >= cap:
                sk[i] = True
            else:
                taken.append(int(t[i]))
        return sk

    H.append(hyp("H4 cap: skip entry if >= 2 entries were taken in the previous 240 min", cap_skip(240, 2), "skip (cap 2 per 240 min)"))
    for W, cap in ((120, 2), (480, 2), (240, 3), (480, 3), (240, 1), (60, 2)):
        H.append(hyp(f"[nbr] cap {cap} entries per {W} min", cap_skip(W, cap), "skip"))
    H.append(hyp("[rejected] skip if BTC 24h drawdown from high >= 5 %", tr.BTC_dd24 <= -5, "skip"))
    HD = pd.DataFrame(H)
    print(HD.drop(columns=[c for c in HD.columns if c.startswith("new_") and c not in ("new_sum", "new_sharpe", "new_maxdd", "new_maxdd_pct", "new_rehigh_longest", "new_rehigh_mean")]).to_string())
    HD.to_csv(f"{OUT}/e5_hypotheses.csv", index=False)

    # H1 mechanism: what is different about the cut trades
    print("\n=== H1 mechanism: cut trades (ETH pre60 <= -1 %) vs rest ===")
    m = (tr.ETH_pre60 <= -1).to_numpy()
    for lbl, g in (("cut", tr[m]), ("rest", tr[~m])):
        w = g[g.usd > 0]
        print(lbl, ss(g), "win rate %.0f%%" % ((g.usd > 0).mean() * 100), "kinds", g.kind.value_counts().to_dict(), "median dur s %.0f" % g.dur_s.median(), "coin_ret mean %.3f" % g.coin_ret.mean(), "mfe mean %.2f mae mean %.2f" % (g.mfe.mean(), g.mae.mean()))
    print("cut by month:", tr[m].groupby("month").usd.agg(["size", "sum"]).round(1).T.to_dict())
    print("\nBASE eq stats:", base)
    # full trial count
    base_trials = json.load(open(f"{OUT}/trials.json"))["trials"]
    json.dump({"trials_extra": len(TRIALS), "trials_part1": base_trials, "labels": TRIALS}, open(f"{OUT}/trials_extra.json", "w"), indent=1)
    print(f"\nTRIALS part1 {base_trials} + part2 {len(TRIALS)} = {base_trials + len(TRIALS)}")


if __name__ == "__main__":
    main()
