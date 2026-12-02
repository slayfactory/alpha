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


if __name__ == "__main__" and len(sys.argv) == 1:
    main()


# ---------------------------------------------------------------------------------------------------------------------------
# v2 (coordinator's return F1-F4, 02.12.2026):  python3 power.py v2  -> tables pw_ctl, pw_rule, pw_stop in the same sqlite
#   pw_ctl  (F1): the planted control on the WF days, rho 0.40-0.60, 2 000 replicates -> the smallest rho with power >= 0.99
#   pw_rule (F2): the WHOLE outcome rule on the WF days, by the same planted draws: «significant» alone, and «significant AND
#                 delta > 0 in the A-part AND in B» (the sign gate of the v1 draft) - shows what the sign gate costs
#   pw_stop (F4): a stop-detector plant: stops' score ~ N(mu, 1), others ~ N(0, 1), AUC = Phi(mu / sqrt 2) (uninformative among
#                 non-stops), x skip share q (bottom q of the scores) -> power, mean gain, stops skipped n / $, others skipped n / $
def sim(pnl, dayidx, ndays, score_fn, q, reps, rng, bpart=None):
    seen = joint = 0
    g_all, st_n, st_u, ot_n, ot_u = [], [], [], [], []
    for _ in range(reps):
        s = score_fn(rng)
        skip = s <= np.quantile(s, q)
        dv = np.zeros(ndays)
        np.add.at(dv, dayidx[skip], -pnl[skip])
        g = dv.sum()
        ok = g > ZA * boot_sd(dv, 400, rng)
        seen += ok
        if bpart is not None and ok and dv[~bpart].sum() > 0 and dv[bpart].sum() > 0:
            joint += 1
        g_all.append(g)
        st = skip & STOPMASK[0]
        st_n.append(st.sum()); st_u.append(pnl[st].sum())
        ot = skip & ~STOPMASK[0]
        ot_n.append(ot.sum()); ot_u.append(pnl[ot].sum())
    return {"power": seen / reps, "power_with_sign_gate": (joint / reps) if bpart is not None else float("nan"),
            "gain_mean": float(np.mean(g_all)), "stops_skipped_n": float(np.mean(st_n)), "stops_skipped_usd": float(np.mean(st_u)),
            "others_skipped_n": float(np.mean(ot_n)), "others_skipped_usd": float(np.mean(ot_u))}


STOPMASK = [None]


def main_v2():
    from statistics import NormalDist
    nd = NormalDist()
    t = E.load("r0_x2")
    t = t[(t.day >= D0)].copy()
    ctl, rule, stp = [], [], []
    for per, days in periods(t).items():
        tp = t[t.day.isin(set(days))].reset_index(drop=True)
        pnl = tp.usd.values
        n = len(pnl)
        STOPMASK[0] = (tp.kind == "stop").values
        dayidx = pd.Index(days).get_indexer(tp.day)
        bpart = np.array([d >= DB_ for d in days]) if per == "WF" else None
        zq = np.array([nd.inv_cdf(x) for x in (pd.Series(pnl).rank().values - 0.5) / n])
        if per == "WF":
            for rho in (0.30, 0.40, 0.45, 0.50, 0.55, 0.60):
                rng = np.random.default_rng(SEED + 7 + int(rho * 1000))
                f = (lambda r, rho=rho: rho * zq + math.sqrt(1 - rho * rho) * r.standard_normal(n))
                r = sim(pnl, dayidx, len(days), f, Q, 2000 if rho >= 0.40 else 400, rng, bpart)
                ctl.append({"period": per, "rho": rho, "q": Q, **r})
            for rho in (0.10, 0.20, 0.25, 0.30, 0.40):
                rng = np.random.default_rng(SEED + 11 + int(rho * 1000))
                f = (lambda r, rho=rho: rho * zq + math.sqrt(1 - rho * rho) * r.standard_normal(n))
                rule.append({"period": per, "plant": f"rho {rho}", "q": Q, **sim(pnl, dayidx, len(days), f, Q, 400, rng, bpart)})
        if per == "B":
            continue  # B has no stops: a stop plant is void there
        for auc in (0.60, 0.70, 0.80, 0.90):
            mu = math.sqrt(2) * nd.inv_cdf(auc)
            for q in (0.05, 0.10, 0.20, 1 / 3):
                rng = np.random.default_rng(SEED + 13 + int(auc * 100) + int(q * 1000))
                sm = STOPMASK[0]
                f = (lambda r, mu=mu: r.standard_normal(n) - mu * sm)  # low score = skip; stops shifted down by mu
                row = {"period": per, "auc": auc, "q": round(q, 3), "trades": n, "stops": int(sm.sum()), "stops_usd": float(pnl[sm].sum()),
                       **sim(pnl, dayidx, len(days), f, q, 400, rng, bpart)}
                stp.append(row)
                if per == "WF":
                    rule.append({"period": per, "plant": f"stop auc {auc}", "q": round(q, 3), **{k: row[k] for k in row if k in
                                 ("power", "power_with_sign_gate", "gain_mean", "stops_skipped_n", "stops_skipped_usd", "others_skipped_n", "others_skipped_usd")}})
    c, r, s = pd.DataFrame(ctl), pd.DataFrame(rule), pd.DataFrame(stp)
    con = sqlite3.connect(DB)
    c.to_sql("pw_ctl", con, if_exists="replace", index=False)
    r.to_sql("pw_rule", con, if_exists="replace", index=False)
    s.to_sql("pw_stop", con, if_exists="replace", index=False)
    con.close()
    pd.set_option("display.width", 250)
    for x in (c, r, s):
        print(x.round(3).to_string(index=False))


if __name__ == "__main__" and len(sys.argv) > 1 and sys.argv[1] == "v2":
    main_v2()


# ---------------------------------------------------------------------------------------------------------------------------
# v3 (coordinator's rulings B2, B8 on the critic-2 return, 02.12.2026):  python3 power.py v3  -> tables pw_size, pw_perm
#   Test of (b) = permutation p: random skip sets of the same size per test month among that month's R2 trades (WF days);
#   p = share of random sets with delta >= observed. 2 000 random sets per run (MC SE of p at 0.05 ~ 0.005).
#   pw_size: null scores clustered by day, s = sqrt(c) u_day + sqrt(1 - c) e, c = 0 / 0.5 / 1.0, skip = pooled 10 % quantile,
#            2 000 runs -> size at one-sided 0.025 (Holm first step) and 0.05.
#   pw_perm: power by the permutation test vs the day rule (p = share of block-bootstrap sums of the delta day series <= 0,
#            2 000 draws) for the stop plant AUC 0.7 / 0.8 / 0.9 and for the pipeline plant in $ (B8): group G = a random 10 % of
#            R2 trades (stands for a pre-signal group independent of y), y := y - 30 $ on G (mean R2 stop -32.43 $), the score
#            detects G with AUC 0.9 / 1.0. 600 runs per row. Every number assumes a skipped trade vanishes (no re-entry).
def perm_p(dv_obs, skip, pnl, month, rng, draws=2000):
    obs = -pnl[skip].sum()
    null = np.zeros(draws)
    for m in np.unique(month):
        idx = np.where(month == m)[0]
        k = int(skip[idx].sum())
        if k == 0:
            continue
        r = rng.random((draws, len(idx))).argsort(axis=1)[:, :k]
        null += -pnl[idx][r].sum(axis=1)
    return float((null >= obs).mean())


def day_p(dv, rng, draws=2000):
    v = np.asarray(dv, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(draws, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    return float((v[idx.reshape(draws, -1)[:, :n]].sum(axis=1) <= 0).mean())


def main_v3():
    from statistics import NormalDist
    nd = NormalDist()
    t = E.load("r0_x2")
    days = periods(t)["WF"]
    tp = t[t.day.isin(set(days))].reset_index(drop=True)
    pnl = tp.usd.values
    n = len(pnl)
    month = np.array([d.month for d in tp.day])
    dayidx = pd.Index(days).get_indexer(tp.day)
    uday, dcode = np.unique(dayidx, return_inverse=True)
    stop = (tp.kind == "stop").values
    rows_size, rows_pow = [], []
    for c in (0.0, 0.5, 1.0):
        rng = np.random.default_rng(SEED + 31 + int(c * 10))
        ps = []
        for _ in range(2000):
            s = math.sqrt(c) * rng.standard_normal(len(uday))[dcode] + math.sqrt(1 - c) * rng.standard_normal(n)
            skip = s <= np.quantile(s, 0.10)
            ps.append(perm_p(None, skip, pnl, month, rng))
        ps = np.array(ps)
        rows_size.append({"intra_day_corr": c, "runs": 2000, "size_0025": float((ps < 0.025).mean()), "size_005": float((ps < 0.05).mean())})
        print(rows_size[-1], flush=True)
    plants = [("stop auc 0.7", 0.7, None), ("stop auc 0.8", 0.8, None), ("stop auc 0.9", 0.9, None),
              ("G -30$ auc 0.9", 0.9, 30.0), ("G -30$ auc 1.0", 0.999, 30.0)]
    for name, auc, x in plants:
        rng = np.random.default_rng(SEED + 41 + int(auc * 100) + (0 if x is None else 7))
        mu = math.sqrt(2) * nd.inv_cdf(auc)
        pp = pd_ = 0
        gains = []
        for _ in range(600):
            if x is None:
                y, grp = pnl, stop
            else:
                grp = rng.random(n) < 0.10
                y = pnl - x * grp
            s = rng.standard_normal(n) - mu * grp
            skip = s <= np.quantile(s, 0.10)
            dv = np.zeros(len(days))
            np.add.at(dv, dayidx[skip], -y[skip])
            g = dv.sum()
            gains.append(g)
            pp += (g > 0) and perm_p(None, skip, y, month, rng) < 0.025
            pd_ += (g > 0) and day_p(dv, rng) < 0.025
        rows_pow.append({"plant": name, "runs": 600, "gain_mean": float(np.mean(gains)), "power_perm": pp / 600, "power_day": pd_ / 600})
        print(rows_pow[-1], flush=True)
    con = sqlite3.connect(DB)
    pd.DataFrame(rows_size).to_sql("pw_size", con, if_exists="replace", index=False)
    pd.DataFrame(rows_pow).to_sql("pw_perm", con, if_exists="replace", index=False)
    con.close()


if __name__ == "__main__" and len(sys.argv) > 1 and sys.argv[1] == "v3":
    main_v3()
