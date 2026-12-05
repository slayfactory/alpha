#!/usr/bin/env python3
"""TK-874 part 2: the candidate sets (hot last hour, quiet AND thin $ turnover) — absolute-threshold cells, mechanism, strata, months, coins, overlap with TK-869, equity metrics.

  /data/tk592/venv/bin/python tk874_an2.py <out dir with an/feat436_joined.csv + feat436.csv> <features_all.csv (TK-869)>
Definitions are fixed in the TK-874 card (hot hour = l685_qv or l685_n >= x with x = 1.0 / 1.25 / 1.5, the natural «at or above the day's average hour» cuts; quiet = NATR30 <= 3 %).
"""
from __future__ import annotations

import os
import sys

import numpy as np
import pandas as pd
from scipy.stats import mannwhitneyu

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk874_an as A  # noqa: E402

DAY = A.DAY


def rehigh(x):
    cum = np.cumsum(np.asarray(x, float))
    peak, since, gaps = -1e18, 0, []
    for v in cum:
        if v > peak:
            if since:
                gaps.append(since)
            peak, since = v, 0
        else:
            since += 1
    if since:
        gaps.append(since)
    g = np.array(gaps) if gaps else np.array([0])
    return int(g.max()), float(g.mean()), float(np.percentile(g, 90)), float((cum < np.maximum.accumulate(cum)).mean())


def equity(m, keep):
    s = m[keep]
    d0, d1 = int(m.xday.min()), int(m.xday.max())
    x = s.groupby("xday").usd.sum().reindex(range(d0, d1 + 1), fill_value=0.0).to_numpy()
    sh, dd, longest = A.metrics(x)
    lg, mean_g, p90, under = rehigh(x)
    return dict(n=len(s), sum=float(s.usd.sum()), sharpe=sh, dd=dd, dd_pct=dd / 5.0, rehigh_max=lg, rehigh_mean=mean_g, rehigh_p90=p90, under_water=under)


def main():
    out, f869 = sys.argv[1:3]
    m = pd.read_csv(f"{out}/an/feat436_joined.csv")
    nf = pd.read_csv(f"{out}/feat436.csv")[["i", "ret60", "sell60", "ret15", "sell15", "pos24"]]
    m = m.drop(columns=[c for c in ("ret60", "sell60", "ret15", "sell15", "pos24") if c in m.columns]).merge(nf, on="i", how="left", validate="1:1")
    m["month"] = pd.to_datetime((m.entry_ms + A.GMT4) // 1000, unit="s").dt.strftime("%Y-%m")
    m["ret60_natr"] = m.ret60 / m.natr30
    m["mfe_natr"] = m.mfe / m.natr30
    f = pd.read_csv(f869)
    f = f[f.traded == 1][["trade_i", "h5_any_24"]].rename(columns={"trade_i": "i"})
    m = m.merge(f, on="i", how="left", validate="1:1")
    res = {}
    quiet = m.natr30 <= 3.0
    hot_qv = m.l685_qv >= 1.0
    hot_n = m.l685_n >= 1.0
    cands = {
        "HA-qv>=1.0": hot_qv, "HA-qv>=1.25": m.l685_qv >= 1.25, "HA-qv>=1.5": m.l685_qv >= 1.5,
        "HA-n>=1.0": hot_n, "HA-n>=1.25": m.l685_n >= 1.25, "HA-n>=1.5": m.l685_n >= 1.5,
        "HB-quiet&qv24<50M": quiet & (m.qv24 < 50e6), "HB-quiet&qv24<25M": quiet & (m.qv24 < 25e6),
        "H1-HOT-N-Q": (m.l685_n >= 1.25) & quiet, "H2-HOT-QV-Q": (m.l685_qv >= 1.0) & quiet,
    }
    n1_ = m.nc24.quantile(1 / 3)
    rows = []
    for k, mask in cands.items():
        A.count("abs-cells")
        r = {"cell": k}
        r.update(A.stats(m, mask))
        r.update(A.skip_eval(m, mask))
        rows.append(r)
    ab = pd.DataFrame(rows)
    ab.to_csv(f"{out}/an/abs_cells.csv", index=False)
    # hot hour x coin character (where does the effect live?)
    rows = []
    restr = {"quiet NATR30<=3": quiet, "active NATR30>3": ~quiet, "nc24 T1": m.nc24 <= n1_, "nc24 T2+T3": m.nc24 > n1_}
    for hn, hm in (("qv>=1.0", m.l685_qv >= 1.0), ("qv>=1.25", m.l685_qv >= 1.25), ("n>=1.0", m.l685_n >= 1.0), ("n>=1.25", m.l685_n >= 1.25)):
        for rn, rm in restr.items():
            A.count("hot-x-restriction")
            r = {"cell": f"hot {hn} AND {rn}"}
            r.update(A.stats(m, hm & rm))
            r.update(A.skip_eval(m, hm & rm))
            rows.append(r)
    pd.DataFrame(rows).to_csv(f"{out}/an/hot_restricted.csv", index=False)
    # head-to-head quiet x nc24 vs quiet x qv24 (rank cuts)
    rows = []
    for x in A.CUTS:
        for f_ in ("nc24", "qv24"):
            thr = m[f_].quantile(x / 100)
            mask = quiet & (m[f_] <= thr)
            A.count("h2h")
            r = {"cell": f"quiet AND {f_} lowest {x} %"}
            r.update(A.stats(m, mask))
            r.update(A.skip_eval(m, mask, with_ci=False, with_perm=False))
            rows.append(r)
    pd.DataFrame(rows).to_csv(f"{out}/an/h2h.csv", index=False)
    # mechanism: removed vs kept for the primary hot-hour cell
    mech = []
    for k in ("HA-qv>=1.0", "HA-n>=1.0", "HB-quiet&qv24<50M", "H1-HOT-N-Q", "H2-HOT-QV-Q"):
        mask = cands[k]
        for per in ("all", "A1", "A2"):
            sel = np.ones(len(m), bool) if per == "all" else (m.period == per).to_numpy()
            a, b = m[mask & sel], m[~mask & sel]
            row = {"cell": k, "period": per, "n_skip": len(a), "n_keep": len(b)}
            for nm, fn in (("win_share", lambda d: (d.cls == "win").mean()), ("stop_share", lambda d: (d.cls == "stop").mean()), ("avg_win", lambda d: d[d.cls == "win"].usd.mean()),
                           ("avg_loss", lambda d: d[d.cls == "loss"].usd.mean()), ("avg_stop", lambda d: d[d.cls == "stop"].usd.mean()), ("mean_usd", lambda d: d.usd.mean())):
                row[f"{nm}_skip"], row[f"{nm}_keep"] = float(fn(a)), float(fn(b))
            for fcol in ("brk60", "mfe_natr", "ret60", "ret60_natr", "sell60", "ret15", "sell15", "pos24", "natr30", "qv24", "qv60", "nc24", "mps24"):
                x1, x2 = a[fcol].dropna().to_numpy(), b[fcol].dropna().to_numpy()
                row[f"{fcol}_skip"], row[f"{fcol}_keep"] = (float(np.median(x1)) if len(x1) else np.nan), (float(np.median(x2)) if len(x2) else np.nan)
                row[f"p_{fcol}"] = float(mannwhitneyu(x1, x2).pvalue) if len(x1) > 2 and len(x2) > 2 else np.nan
            mech.append(row)
    pd.DataFrame(mech).to_csv(f"{out}/an/mechanism.csv", index=False)
    # strata, months, coins, winners, stops, equity for each candidate
    strata_rows, month_rows, coin_rows, win_rows, stop_rows, eq_rows = [], [], [], [], [], []
    eq_rows.append(dict(cell="BASE", **equity(m, np.ones(len(m), bool))))
    n1, n2 = m.nc24.quantile([1 / 3, 2 / 3])
    strat = {"NATR30<=3": quiet, "NATR30>3": ~quiet, "nc24 T1": m.nc24 <= n1, "nc24 T2": (m.nc24 > n1) & (m.nc24 <= n2), "nc24 T3": m.nc24 > n2,
             "qv24 T1": m.qv24 <= m.qv24.quantile(1 / 3), "qv24 T2": (m.qv24 > m.qv24.quantile(1 / 3)) & (m.qv24 <= m.qv24.quantile(2 / 3)), "qv24 T3": m.qv24 > m.qv24.quantile(2 / 3),
             "cat quiet": m.cat == "quiet", "cat mid": m.cat == "mid", "cat busy": m.cat == "busy"}
    for k in ("HA-qv>=1.0", "HA-n>=1.0", "HB-quiet&qv24<50M"):
        mask = cands[k]
        for sn, sm in strat.items():
            s = m[mask & sm]
            strata_rows.append(dict(cell=k, stratum=sn, n_skip=len(s), n_stratum=int(sm.sum()), sum_skip=float(s.usd.sum()), delta=float(-s.usd.sum()), n_stop=int((s.cls == "stop").sum())))
        for mo, g in m.groupby("month"):
            s = g[mask.loc[g.index]]
            month_rows.append(dict(cell=k, month=mo, n_month=len(g), n_skip=len(s), sum_skip=float(s.usd.sum()), delta=float(-s.usd.sum()), n_stop=int((s.cls == "stop").sum())))
        s = m[mask]
        cg = s.groupby("sym").usd.agg(["count", "sum"]).sort_values("sum")
        for sym, r in cg.head(6).iterrows():
            coin_rows.append(dict(cell=k, kind="worst", sym=sym, n=int(r["count"]), sum=float(r["sum"])))
        for sym, r in cg.tail(6).iterrows():
            coin_rows.append(dict(cell=k, kind="best", sym=sym, n=int(r["count"]), sum=float(r["sum"])))
        coin_rows.append(dict(cell=k, kind="coins", sym="*", n=int(cg.shape[0]), sum=float(cg["sum"].sum())))
        for _, r in s.sort_values("usd", ascending=False).head(6).iterrows():
            win_rows.append(dict(cell=k, sym=r.sym, date=pd.to_datetime((r.entry_ms + A.GMT4) // 1000, unit="s").strftime("%d.%m %H:%M"), usd=float(r.usd), period=r.period, l685_qv=float(r.l685_qv), l685_n=float(r.l685_n), qv24=float(r.qv24), natr30=float(r.natr30)))
        for _, r in s[s.cls == "stop"].sort_values("usd").iterrows():
            stop_rows.append(dict(cell=k, sym=r.sym, date=pd.to_datetime((r.entry_ms + A.GMT4) // 1000, unit="s").strftime("%d.%m %H:%M"), usd=float(r.usd), period=r.period, l685_qv=float(r.l685_qv), qv24=float(r.qv24), natr30=float(r.natr30)))
        eq_rows.append(dict(cell=f"BASE minus {k}", **equity(m, ~mask)))
    pd.DataFrame(strata_rows).to_csv(f"{out}/an/strata.csv", index=False)
    pd.DataFrame(month_rows).to_csv(f"{out}/an/months.csv", index=False)
    pd.DataFrame(coin_rows).to_csv(f"{out}/an/coins.csv", index=False)
    pd.DataFrame(win_rows).to_csv(f"{out}/an/removed_winners.csv", index=False)
    pd.DataFrame(stop_rows).to_csv(f"{out}/an/removed_stops.csv", index=False)
    # overlap HA / HB / TK-869
    S = {"HA(qv>=1.0)": hot_qv, "HA(n>=1.0)": hot_n, "HB(quiet&qv24<50M)": cands["HB-quiet&qv24<50M"],
         "T869-H1(quiet&holey h5>0.181)": quiet & (m.h5_any_24 > 0.181), "T869-H2(quiet&nc24<=300k)": quiet & (m.nc24 <= 300_000)}
    ov = []
    names = list(S)
    for a in names:
        for b in names:
            ov.append(dict(a=a, b=b, n_a=int(S[a].sum()), n_b=int(S[b].sum()), n_both=int((S[a] & S[b]).sum()), sum_a=float(m[S[a]].usd.sum()), sum_both=float(m[S[a] & S[b]].usd.sum())))
    pd.DataFrame(ov).to_csv(f"{out}/an/overlap.csv", index=False)
    # union / incremental
    inc = []
    for nm, mask in (("HA(qv>=1.0) only", hot_qv), ("HB only", S["HB(quiet&qv24<50M)"]), ("HA OR HB", hot_qv | S["HB(quiet&qv24<50M)"]), ("HB minus HA (incremental)", S["HB(quiet&qv24<50M)"] & ~hot_qv),
                     ("T869-H1", S["T869-H1(quiet&holey h5>0.181)"]), ("T869-H2", S["T869-H2(quiet&nc24<=300k)"]), ("HB minus T869-H2", S["HB(quiet&qv24<50M)"] & ~S["T869-H2(quiet&nc24<=300k)"])):
        r = {"cell": nm}
        r.update(A.stats(m, mask))
        r.update(A.skip_eval(m, mask, with_ci=False, with_perm=False))
        inc.append(r)
        A.count("overlap")
    pd.DataFrame(inc).to_csv(f"{out}/an/incremental.csv", index=False)
    eq_rows.append(dict(cell="BASE minus (HA OR HB)", **equity(m, ~(hot_qv | S["HB(quiet&qv24<50M)"]))))
    pd.DataFrame(eq_rows).to_csv(f"{out}/an/equity.csv", index=False)
    pd.Series(A.TRIALS).to_json(f"{out}/an/trials2.json")
    print(A.TRIALS)


if __name__ == "__main__":
    main()
