"""TK-844 (gradient-boosting protocol draft): power before any fit — the smallest effect visible at 80 % power from the noise of R2.

Reads R2 (R0) trades of the TK-842 corridor (ENb = xp 2 main, ED = xp 0 reference; p=3) through tools/p42/tk842/eval.py `load`
(the same day map, periods and $ x3 as the TK-842 tables) — READ-ONLY; no engine, no fit. Runs on srv in seconds:

  python3 power.py   -> /data/p42-tk844/power.sqlite (tables pw_days, pw_skip), stdout = the card tables

Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026, ALL = both, WF = 01.04-24.11.2026 (the walk-forward test months of the protocol,
first 3 months = first training block). Nothing from 01.12.2026 is read.

pw_days (question (a), the model INSTEAD of R2, and R2 against 0): SD of the period sum by circular block bootstrap by days
(block ceil(n^(1/3)), 10 000 draws, seed 844, as TK-842). MDE80 = (z_a + 0.842) x SD x sqrt(2 (1 - r)) for the difference of two
portfolios whose day P&L has the SD of R2 and correlation r (a MODEL number, on the assumption r = 0 / 0.5); z_a = 1.960
(one-sided 0.025 = Holm step of the first of m = 2 primary tests).

pw_skip (question (b), the score ADDED to R2: skip the R2 trades whose score falls in the bottom third): measured on R2's own trades
by a planted score s = rho * z(rank(pnl)) + sqrt(1 - rho^2) * e, e ~ N(0, 1); delta = - (sum of the skipped trades). For each rho:
400 replicates; per replicate the day series of delta, its block-bootstrap SD (400 draws), «seen» = delta > z_a x SD.
Power = share seen; mean delta $ = the expected gain at that rho. The smallest rho with power >= 0.8 is the MDE of question (b).
"""
import math
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk842/code")
import eval as E  # noqa: E402  (TK-842 eval.py: load(), periods, $ x3)

DB = "/data/p42-tk844/power.sqlite"
SEED = 844
ZA, Z80 = 1.960, 0.842
D0, DB_, DWF = pd.Timestamp("2026-01-01").date(), pd.Timestamp("2026-09-25").date(), pd.Timestamp("2026-04-01").date()
RHOS = [0.0, 0.05, 0.10, 0.15, 0.20, 0.25, 0.30, 0.40, 0.50]
Q = 1 / 3


def day_series(t, days):
    s = t.groupby("day").usd.sum()
    return s.reindex(days, fill_value=0.0).values


def boot_sd(v, n_boot, rng):
    v = np.asarray(v, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(n_boot, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    return float(v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1).std())


def periods(t):
    alld = pd.date_range("2026-01-01", "2026-11-24").date
    out = {
        "A": [d for d in alld if d < DB_],
        "B": [d for d in alld if d >= DB_],
        "ALL": list(alld),
        "WF": [d for d in alld if d >= DWF],
    }
    return out


def main():
    rows_d, rows_s = [], []
    for vid, mode in (("r0_x2", "ENb"), ("r0_x0", "ED")):
        t = E.load(vid)
        t = t[(t.day >= D0)].copy()
        for per, days in periods(t).items():
            tp = t[t.day.isin(set(days))].reset_index(drop=True)
            v = day_series(tp, days)
            rng = np.random.default_rng(SEED)
            sd = boot_sd(v, 10000, rng)
            sig = float(tp.usd.std())
            stops = tp[tp.kind == "stop"] if "kind" in tp else tp.iloc[:0]
            rows_d.append({"mode": mode, "period": per, "days": len(days), "trades": len(tp), "sum_usd": float(v.sum()), "sd_sum": sd,
                           "trade_sd": sig, "trade_mean": float(tp.usd.mean()), "stops_n": len(stops), "stops_usd": float(stops.usd.sum()),
                           "mde_vs0": (ZA + Z80) * sd, "mde_instead_r0": (ZA + Z80) * sd * math.sqrt(2.0),
                           "mde_instead_r05": (ZA + Z80) * sd * 1.0})
            if mode != "ENb":
                continue
            pnl = tp.usd.values
            zr = (pd.Series(pnl).rank().values - 0.5) / len(pnl)
            from statistics import NormalDist
            zq = np.array([NormalDist().inv_cdf(x) for x in zr])
            dayidx = pd.Index(days).get_indexer(tp.day)
            for rho in RHOS:
                rng = np.random.default_rng(SEED + int(rho * 1000))
                seen, gains = 0, []
                for _ in range(400):
                    s = rho * zq + math.sqrt(1 - rho * rho) * rng.standard_normal(len(pnl))
                    skip = s <= np.quantile(s, Q)
                    dv = np.zeros(len(days))
                    np.add.at(dv, dayidx[skip], -pnl[skip])
                    g = dv.sum()
                    gains.append(g)
                    if g > ZA * boot_sd(dv, 400, rng):
                        seen += 1
                gains = np.array(gains)
                rows_s.append({"mode": mode, "period": per, "rho": rho, "power": seen / 400, "gain_mean": float(gains.mean()),
                               "gain_p10": float(np.quantile(gains, 0.1)), "gain_p90": float(np.quantile(gains, 0.9)), "r2_sum": float(v.sum())})
    d, s = pd.DataFrame(rows_d), pd.DataFrame(rows_s)
    con = sqlite3.connect(DB)
    d.to_sql("pw_days", con, if_exists="replace", index=False)
    s.to_sql("pw_skip", con, if_exists="replace", index=False)
    con.close()
    pd.set_option("display.width", 250)
    print(d.round(2).to_string(index=False))
    print(s.round(3).to_string(index=False))


if __name__ == "__main__":
    main()
