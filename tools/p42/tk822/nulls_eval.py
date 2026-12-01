#!/usr/bin/env python3
"""TK-822 T6 (PS-1117): evaluation of the nulls N1-N3 (engine runs with --ext-entries) against R2, per period.

N1 / N2: 1 000 draws (seed 822) - every R2 trade gets one of its 6 shifts / one of its (up to 12) other coins; statistic = sum $ of the
draw; rule: R2 sum $ > 95th percentile of the null. N3: lower bound of the 95 % CI of the daily difference (R2 - N3), block bootstrap
by days (block ceil(n^(1/3)), 10 000 draws, seed 822) > 0. A null entry that the engine did not turn into a trade counts as 0 $.
Power next to every «not exceeded»: 95th percentile of the null and the minimum detectable effect (q95 - mean of the null).
Holm over 8 p-values (N1, N2, N3 x 2 periods + «bracket low > 0» x 2 from table `bracket`), alpha = 0.05.
Writes tables nulls (per null x period), nulls_entries (per entry) and holm into /data/p42-tk822/tk822.sqlite.
"""
import math
import os
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(__file__))
import lib822 as L

DB = "/data/p42-tk822/tk822.sqlite"
BASE = "/data/p42-tk822/base"
NUL = "/data/p42-tk822/nulls"
OUT = "/data/p42-tk822/nulls-out"
N_DRAWS = 1000


def load_null_trades():
    fr = []
    for name in sorted(os.listdir(OUT)):
        if not os.path.isdir(f"{OUT}/{name}"):
            continue
        side = "long" if name == "n3" else "short"
        for w in L.WIN:
            p = f"{OUT}/{name}/{w}/r2/{side}-trades.csv"
            if not os.path.exists(p):
                continue
            df = pd.read_csv(p)
            df["win"], df["name"] = w, name
            df["exit_abs"] = df.exit_ms + L.t0_ms(w)
            fr.append(df)
    return pd.concat(fr, ignore_index=True)


def boot(v, n_boot=10000, seed=822):
    v = np.asarray(v, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    k = int(math.ceil(n / b))
    starts = rng.integers(0, n, size=(n_boot, k))
    idx = (starts[:, :, None] + np.arange(b)[None, None, :]) % n
    return v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1)


def main():
    m = pd.read_csv(f"{NUL}/map.csv")
    nt = load_null_trades()
    g = nt.groupby(["win", "level"]).agg(net=("net", "sum"), n=("net", "size"), exit_abs=("exit_abs", "max"), kind=("kind", "first")).reset_index().rename(columns={"level": "id"})
    e = m.merge(g, on=["win", "id"], how="left")
    e["traded"] = e.n.notna().astype(int)
    e["usd"] = e.net.fillna(0.0) * L.MULT
    trades = L.load_trades(BASE)
    order = {w: i for i, w in enumerate(L.WIN)}
    trades["wo"] = trades.win.map(order)
    trades = trades.sort_values(["wo", "sig_ms", "sym"], kind="stable").reset_index(drop=True)
    trades["usd"] = trades.net * L.MULT
    rows, pvals = [], {}
    rng = np.random.default_rng(822)
    for null, k in (("n1", 6), ("n2", 12)):
        x = e[e.null == null]
        mat = np.full((len(trades), k), np.nan)
        mat[x.trade.values, x.slot.values] = x.usd.values
        have = ~np.isnan(mat)
        for p in L.PERIODS:
            ti = np.flatnonzero((trades.period == p).values)
            r2 = float(trades.usd[ti].sum())
            sums = np.zeros(N_DRAWS)
            for t in ti:
                opts = mat[t][have[t]]
                if len(opts):
                    sums += opts[rng.integers(0, len(opts), size=N_DRAWS)]
            q95 = float(np.quantile(sums, 0.95))
            pv = float((1 + (sums >= r2).sum()) / (N_DRAWS + 1))
            xe = x[x.period == p]
            st = xe[(xe.traded == 1) & (xe.kind == "stop")]
            pvals[(null, p)] = pv
            rows.append({"null": null, "period": p, "r2_usd": r2, "null_mean": float(sums.mean()), "null_sd": float(sums.std(ddof=1)), "null_q05": float(np.quantile(sums, 0.05)),
                         "null_q50": float(np.quantile(sums, 0.5)), "null_q95": q95, "exceeds_q95": int(r2 > q95), "p": pv, "mde_usd": q95 - float(sums.mean()),
                         "entries": len(xe), "traded": int(xe.traded.sum()), "trades_with_slots": int(have[ti].any(axis=1).sum()), "r2_trades": len(ti),
                         "entry_usd_mean": float(xe.usd.mean()) if len(xe) else float("nan"), "win_n": int((xe.usd > 0).sum()), "win_avg": float(xe.usd[xe.usd > 0].mean()) if (xe.usd > 0).any() else 0.0,
                         "loss_n": int(((xe.usd <= 0) & (xe.traded == 1)).sum()), "loss_avg": float(xe.usd[(xe.usd <= 0) & (xe.traded == 1)].mean()) if ((xe.usd <= 0) & (xe.traded == 1)).any() else 0.0,
                         "stop_n": len(st), "stop_usd": float(st.usd.sum())})
    # N3: daily difference R2 - N3 by exit day
    x = e[e.null == "n3"]
    for p, (lo, hi) in L.PERIODS.items():
        tr = trades[trades.period == p]
        xe = x[(x.period == p) & (x.traded == 1)]
        d_r2 = L.daily_series(tr.exit_date, tr.usd, lo, hi)
        d_n3 = L.daily_series(pd.to_datetime(xe.exit_abs, unit="ms").dt.date, xe.usd, lo, hi)
        diff = (d_r2 - d_n3).values
        b = boot(diff)
        lo95, hi95 = float(np.quantile(b, 0.025)), float(np.quantile(b, 0.975))
        pv = float((b <= 0).mean())
        pvals[("n3", p)] = pv
        mm = L.metrics(d_n3, xe.usd.values)
        xa = x[x.period == p]
        st = xe[xe.kind == "stop"]
        rows.append({"null": "n3", "period": p, "r2_usd": float(tr.usd.sum()), "null_mean": float(xe.usd.sum()), "null_sd": float("nan"), "null_q05": lo95, "null_q50": float(diff.sum()),
                     "null_q95": hi95, "exceeds_q95": int(lo95 > 0), "p": pv, "mde_usd": float(diff.sum()) - lo95, "entries": len(xa), "traded": len(xe), "trades_with_slots": len(xa), "r2_trades": len(tr),
                     "entry_usd_mean": float(xe.usd.mean()) if len(xe) else float("nan"), "win_n": mm["win_n"], "win_avg": mm["win_avg"], "loss_n": mm["loss_n"], "loss_avg": mm["loss_avg"],
                     "stop_n": len(st), "stop_usd": float(st.usd.sum())})
    df = pd.DataFrame(rows)
    con = sqlite3.connect(DB)
    br = pd.read_sql("select period, p_boot_le0 from bracket where line like 'low%'", con)
    for r in br.itertuples():
        pvals[("bracket_low>0", r.period)] = float(r.p_boot_le0)
    hs = sorted(pvals.items(), key=lambda kv: kv[1])
    holm, alive = [], True
    for i, (k, pv) in enumerate(hs):
        thr = 0.05 / (len(hs) - i)
        alive = alive and pv <= thr
        holm.append({"test": k[0], "period": k[1], "p": pv, "holm_threshold": thr, "passes": int(alive)})
    hd = pd.DataFrame(holm)
    df.to_sql("nulls", con, if_exists="replace", index=False)
    e.to_sql("nulls_entries", con, if_exists="replace", index=False)
    hd.to_sql("holm", con, if_exists="replace", index=False)
    con.commit()
    pd.set_option("display.width", 250)
    pd.set_option("display.max_columns", 40)
    print("n3 columns: null_mean = N3 sum $, null_q05 / null_q95 = 95 % CI of the sum of (R2 - N3), null_q50 = sum of (R2 - N3), exceeds_q95 = CI low > 0")
    print(df.round(3).T.to_string())
    print(hd.round(4).to_string(index=False))
    print("null trades by exit kind:", nt.groupby(["name", "kind"]).size().unstack(fill_value=0).sum().to_dict(), "| rows", len(nt))


if __name__ == "__main__":
    main()
