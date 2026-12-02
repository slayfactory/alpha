#!/usr/bin/env python3
"""TK-830 (PS-1122 amend., prereg): R2 trades split by 8 practitioner looks. Runs on srv (numpy/pandas/numba).
  python3 tk830.py features   -> features + cut points of period A, NO P&L read (tables feat, cuts in /data/p42-tk830/tk830.sqlite)
  python3 tk830.py count      -> groups, metrics, Holm tests (needs the cuts; run after the prereg record is filed)
Trades: /data/p42-tk822/base (position 1 500 $) and /data/p42-tk822/h8 (p=1). Days from 01.12.2026 are never read (loader window ends 24.11)."""
import json
import math
import os
import sqlite3
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = ["/data/p42-tk822/code", "/data/p42-tk830/code", os.path.join(HERE, "..", "tk822"), os.path.join(HERE, "..")]
import lib822 as L  # noqa: E402
import tk668_feat as ft  # noqa: E402
import tk697_cols as c7  # noqa: E402

DB = "/data/p42-tk830/tk830.sqlite"
ROOTS = {"base": "/data/p42-tk822/base", "p1": "/data/p42-tk822/h8"}
KEY = ["win", "sym", "level", "sig_ms"]
LOOKS = ["turn24", "day24", "btc1h", "btc24h", "age", "ap5", "ap15", "sw15"]
SEED, NBOOT, ALPHA = 830, 10000, 0.05
CACHE = "/data/p42-tk621/%s/cache/%s.b42"
_c = {}


def bars(win, sym):
    k = (win, sym)
    if k not in _c:
        try:
            a = ft.load_b42_full(CACHE % (win, sym))
        except FileNotFoundError:
            a = None
        _c[k] = a
    return _c[k]


def age_of(root, win):
    s = pd.read_csv(f"{root}/{win}/r2/short-setup.csv", keep_default_na=False, dtype=str)
    s = s[s.role == "age"].copy()
    s["age_min"] = s.reason.str.extract(r"setup_age_min=(\d+)")[0].astype(float)
    s["win"] = win
    s["level"] = s.level.astype(int)
    s["sig_ms"] = s.sig_ms.astype(np.int64)
    return s.drop_duplicates(KEY)[KEY + ["age_min"]]


def keys_of(root):
    t = L.load_trades(root)
    t = t[t.period.notna()]
    ag = pd.concat([age_of(root, w) for w in L.WIN])
    return t.merge(ag, on=KEY, how="left")


def features():
    rows = {}
    for root in ROOTS.values():
        t = keys_of(root)
        for r in t[KEY + ["age_min"]].itertuples(index=False):
            rows[(r.win, r.sym, r.level, r.sig_ms)] = r.age_min
    out = []
    for (win, sym, level, sig), age in rows.items():
        b = sig // 60000 - 1
        a, bt = bars(win, sym), bars(win, "BTCUSDT")
        f = dict(win=win, sym=sym, level=level, sig_ms=sig, age=age)
        for k in ("turn24", "day24", "btc1h", "btc24h", "ap5", "ap15", "sw15"):
            f[k] = np.nan
        if a is not None and b >= 1440:
            cf = ft.ffill_close(a["o"], a["c"])
            f["turn24"] = a["qv"][b - 1439:b + 1].sum() / 1e5 / 1e6
            f["day24"] = abs(cf[b] / cf[b - 1440] - 1) if cf[b - 1440] > 0 else np.nan
            for h in (5, 15):
                f[f"ap{h}"] = cf[b] / cf[b - h] - 1 if cf[b - h] > 0 else np.nan
            lw, cfs, _ = c7.frames(a, -1.0)
            nat = c7.natr_kernel(a["o"], a["h"], a["l"], a["c"], c7.NATR_P)
            d, ag = np.empty(1), np.empty(1)
            c7.sweep_kernel(lw, cfs, nat, np.array([b], dtype=np.int64), 15, d, ag)
            f["sw15"] = d[0]
        if bt is not None and b >= 1440:
            cb = ft.ffill_close(bt["o"], bt["c"])
            f["btc1h"] = cb[b] / cb[b - 60] - 1
            f["btc24h"] = cb[b] / cb[b - 1440] - 1
        out.append(f)
    F = pd.DataFrame(out)
    # period only to pick period A for the cut points (no P&L column used)
    base = keys_of(ROOTS["base"])[KEY + ["period"]]
    F = F.merge(base, on=KEY, how="left")
    cuts = {}
    A = F[F.period == "A"]
    for lk in LOOKS:
        if lk in ("turn24", "sw15"):
            continue
        v = A[lk].dropna().to_numpy()
        cuts[lk] = [float(np.quantile(v, 1 / 3)), float(np.quantile(v, 2 / 3)), int(len(v))]
    cuts["turn24"] = [60.0, 200.0, int(A.turn24.notna().sum())]
    cuts["sw15"] = [0.0, 0.0, int(A.sw15.notna().sum())]
    con = sqlite3.connect(DB)
    F.drop(columns="period").to_sql("feat", con, if_exists="replace", index=False)
    pd.DataFrame([dict(look=k, c1=v[0], c2=v[1], n_A=v[2]) for k, v in cuts.items()]).to_sql("cuts", con, if_exists="replace", index=False)
    con.close()
    print(len(F), "feature rows; NaN per look:", F[LOOKS].isna().sum().to_dict())
    print(json.dumps(cuts, indent=1))
    print(F[["age", "sw15", "turn24"]].describe().to_string())
    print("sw15 zero/pos/neg/nan:", int((F.sw15 == 0).sum()), int((F.sw15 > 0).sum()), int((F.sw15 < 0).sum()), int(F.sw15.isna().sum()))


def group_of(look, v, cuts):
    if np.isnan(v):
        return "nan"
    c1, c2 = cuts[look]
    if look == "sw15":
        return "zero" if v == 0 else ("pos" if v > 0 else "neg")
    if look == "turn24":
        return "<60" if v < 60 else (">200" if v > 200 else "60-200")
    return "low" if v <= c1 else ("high" if v > c2 else "mid")


TOP = {"turn24": ">200", "sw15": "pos"}
BOT = {"turn24": "<60", "sw15": "zero"}


def boot_p(d):
    v = np.asarray(d, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(SEED)
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(NBOOT, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    s = v[idx.reshape(NBOOT, -1)[:, :n]].sum(axis=1)
    p = 2 * min((np.sum(s <= 0) + 1) / (NBOOT + 1), (np.sum(s >= 0) + 1) / (NBOOT + 1))
    return float(min(p, 1.0)), float(v.sum())


def prep_trades(root, F, cuts):
    t = L.load_trades(root)
    t = t[t.period.notna()].copy()
    t = t.merge(F, on=KEY, how="left")
    miss = t.exit_date.isna() | t.exit_ms_ep.isna()
    em = t.exit_ms_ep.where(~miss, t.exit_min * 60000 + t.win.map(L.t0_ms))
    t["exit_date"] = pd.to_datetime(em, unit="ms").dt.date
    t["usd"] = t.net * L.MULT
    for lk in LOOKS:
        t["g_" + lk] = [group_of(lk, v, cuts) for v in t[lk]]
    return t, int(miss.sum())


def per_group(t, lk, g, per):
    lo, hi = L.PERIODS[per]
    s = t[(t.period == per) & (t["g_" + lk] == g)]
    d = L.daily_series(s.exit_date, s.usd, lo, hi)
    m = L.metrics(d, s.usd.to_numpy())
    st = s[s.kind == "stop"]
    m.update(stop_n=int(len(st)), stop_usd=float(st.usd.sum()))
    return m, d


def count():
    con = sqlite3.connect(DB)
    F = pd.read_sql("select * from feat", con)
    cdf = pd.read_sql("select * from cuts", con)
    cuts = {r.look: (r.c1, r.c2) for r in cdf.itertuples()}
    tb, mb = prep_trades(ROOTS["base"], F, cuts)
    t1, m1 = prep_trades(ROOTS["p1"], F, cuts)
    print("trades base", len(tb), "p1", len(t1), "exit_ms missing base/p1", mb, m1)
    print("sum base by period", (tb.groupby("period").usd.sum()).round(2).to_dict(), "p1", (t1.groupby("period").usd.sum()).round(2).to_dict())
    rows, tests, causes = [], [], []
    for lk in LOOKS:
        groups = sorted(set(tb["g_" + lk]) | set(t1["g_" + lk]))
        ds = {}
        for per in ("A", "B"):
            for g in groups:
                m, d = per_group(tb, lk, g, per)
                mp, _ = per_group(t1, lk, g, per)
                ds[(per, g)] = d
                rows.append(dict(look=lk, grp=g, per=per, **m, p1_sum=mp["sum_usd"], p1_n=mp["n_trades"]))
        top, bot = TOP.get(lk, "high"), BOT.get(lk, "low")
        res = {}
        for per in ("A", "B"):
            res[per] = boot_p((ds[(per, top)] - ds[(per, bot)]).values)
        for g in (top, bot):
            s = tb[(tb.period == "A") & (tb["g_" + lk] == g)]
            for kd, x in s.groupby("kind"):
                causes.append(dict(look=lk, grp=g, kind=kd, n=int(len(x)), usd=float(x.usd.sum())))
            xs = s.usd.sort_values()
            causes.append(dict(look=lk, grp=g, kind="_ex_top3_win", n=max(len(s) - 3, 0), usd=float(s.usd.sum() - xs.iloc[-3:].sum())))
            causes.append(dict(look=lk, grp=g, kind="_ex_top3_loss", n=max(len(s) - 3, 0), usd=float(s.usd.sum() - xs.iloc[:3].sum())))
        tests.append(dict(look=lk, top=top, bot=bot, diff_A=res["A"][1], p_A=res["A"][0], diff_B=res["B"][1], p_B=res["B"][0]))
    T = pd.DataFrame(tests).sort_values("p_A").reset_index(drop=True)
    m = len(T)
    ok, thr_l, ok_l = True, [], []
    for i, r in T.iterrows():
        thr = ALPHA / (m - i)
        ok = ok and r.p_A <= thr
        thr_l.append(thr)
        ok_l.append(ok)
    T["holm_thr"] = thr_l
    T["holm_pass_A"] = ok_l
    T["same_sign_B"] = (np.sign(T.diff_A) == np.sign(T.diff_B)) & (T.diff_B != 0)
    T["outcome"] = np.where(T.holm_pass_A & T.same_sign_B, "кандидат", "не увидели")
    R = pd.DataFrame(rows)
    R.to_sql("groups", con, if_exists="replace", index=False)
    T.to_sql("tests", con, if_exists="replace", index=False)
    pd.DataFrame(causes).to_sql("causes", con, if_exists="replace", index=False)
    con.close()
    pd.set_option("display.width", 250)
    pd.set_option("display.max_rows", 500)
    print(T.to_string())
    print(R[["look", "grp", "per", "n_trades", "sum_usd", "win_n", "win_avg", "loss_n", "loss_avg", "stop_n", "stop_usd", "sharpe_day",
             "mdd_usd", "mdd_pct_margin", "rehigh_longest_d", "rehigh_mean_d", "rehigh_p90_d", "rehigh_tail_d", "p1_sum", "p1_n"]].round(2).to_string())


if __name__ == "__main__":
    {"features": features, "count": count}[sys.argv[1]]()
