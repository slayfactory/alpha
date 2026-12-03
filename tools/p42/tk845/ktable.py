#!/usr/bin/env python3
"""TK-845 step 4b (PS-1142 items 5, 10): on the labels of the training block 12.12.2025-31.03.2026 ONLY (windows m01, m02, m03; nothing of 01.04.2026+ is read):
  (1) table «candidate rows / base_pass rows / stops among each», by month, and the 200-stop floor of the (b) head (pass / blind);
  (2) label horizon (exit - signal) and the embargo = max(24 h, 99,9th percentile) of PS-1142 item 5;
  (3) the K table of item 10: K in {5, 10, 30, 100} picks per labelled day (days with candidate rows inside 12.12.2025-31.03.2026), planted rho in {0,02; 0,05; 0,10; 0,20}, 400 replicates per cell, 2 000 bootstrap draws per replicate, seed 844.
      Plant: s = rho * z(rank of y within the day) + sqrt(1 - rho^2) * e, e ~ N(0, 1) per row (z = normal score of the average rank, so no_fill rows with y = 0 tie).
      theta_K = the pooled quantile of s that gives K picks per day over the block; picks = rows with s >= theta_K (a no_fill row counts as a pick and earns 0).
      Cap simulation = the replica of the engine rules (gates.py sim_engine_rules: one per coin, consumed level, cool-down, coin and common pause, 3 slots), signal order.
      Random picks at the same rate: Bernoulli rows with p = K * days / rows through the same replica, 1 000 portfolios per K; their per-day mean is the baseline day series.
      Test of (a'): paired day series dv = model day sums - baseline day sums; dSigma = sum(dv); «seen» = dSigma > z * SD, SD = circular block bootstrap by days (block ceil(n^(1/3)),
      2 000 draws), z = 1,959964 (one-sided 0,025, the level of every power table, Holm m = 2 first step). Power = share of replicates seen.
      K rule: the smallest rho at which any K reaches power 0,8; K = the highest power there, a tie -> the smaller K; none at rho 0,20 -> (a') blind, m = 1.
      X of (a') = mean dSigma at the chosen (K, rho) scaled to 238 days (test months April ... 24.11).
  python3 ktable.py [root=/data/p42-tk845] [workers=6]    -> root/ktable.json, tables kt_months, kt_power in tk845.sqlite"""
import json, math, multiprocessing as mp, sqlite3, sys, time
import numpy as np, pandas as pd
from scipy.stats import norm, rankdata

sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
from gates import sim_engine_rules  # noqa: E402  (the replica; module level only defines constants)

ROOT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk845"
NW = int(sys.argv[2]) if len(sys.argv) > 2 else 6
T0 = {"m01": "2025-12-12", "m02": "2026-01-12", "m03": "2026-02-09"}
BLOCK_LO, BLOCK_HI = pd.Timestamp("2025-12-12").date(), pd.Timestamp("2026-03-31").date()
KS, RHOS, SEED, ZA, TEST_DAYS = [5, 10, 30, 100], [0.02, 0.05, 0.10, 0.20], 844, 1.959964, 238
# pre-registered sizes; KT_* overrides exist ONLY for test_ktable.py (small synthetic run)
REPS, DRAWS, NRAND = (int(__import__("os").environ.get(k, v)) for k, v in (("KT_REPS", 400), ("KT_DRAWS", 2000), ("KT_NRAND", 1000)))

db = sqlite3.connect(f"{ROOT}/tk845.sqlite")
parts = []
for w, t0 in T0.items():
    d = pd.read_sql(f"select win, sym, level, sig_ms, sig_day, owned, warm, dist_e8, base_pass, no_fill, y_usd, y_stop, y_exit_ms, y_usd_xp0, exit_ms_xp0 from c_{w}", db)
    off = int(pd.Timestamp(t0).value // 10**6)
    d["sig_abs"] = d.sig_ms + off
    d["exit_abs"] = d.y_exit_ms + off
    d["exit_abs0"] = d.exit_ms_xp0 + off
    parts.append(d)
D = pd.concat(parts, ignore_index=True)
D["day"] = pd.to_datetime(D.sig_day).dt.date
D = D[(D.day >= BLOCK_LO) & (D.day <= BLOCK_HI)].sort_values(["sig_abs", "dist_e8", "sym", "level"], kind="stable").reset_index(drop=True)
days = pd.date_range(D.day.min(), BLOCK_HI).date  # labelled days only: m01 starts labelling at its first test day (01.01), the warm-up days 12.12-31.12 carry no candidate
NDAYS = len(days)
DAYIDX = np.searchsorted(np.array(days, dtype="datetime64[D]"), D.day.values.astype("datetime64[D]"))
N = len(D)
Y = D.y_usd.values
Z = np.empty(N)
for di in np.unique(DAYIDX):  # normal score of the average rank of y within the day
    m = DAYIDX == di
    r = rankdata(Y[m], method="average")
    Z[m] = norm.ppf((r - 0.5) / m.sum())
SIM = pd.DataFrame({"sig_ms": D.sig_abs.values, "dist_e8": D.dist_e8.values, "sym": D.sym.values, "level": D.level.values, "exit_ms": D.exit_abs.values,
                    "usd": D.y_usd.values, "stop": D.y_stop.values.astype(bool), "has_y": (D.no_fill.values == 0)})


def cap(idx):
    """replica over the picked rows (already in signal order); returns day sums of the accepted trades"""
    t, rej = sim_engine_rules(SIM.iloc[idx])
    dv = np.zeros(NDAYS)
    np.add.at(dv, DAYIDX[t.index.values], t.usd.values)
    return dv, len(t)


def boot_sd(v, rng):
    n = len(v); b = int(math.ceil(n ** (1 / 3))); k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(DRAWS, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    return float(v[idx.reshape(DRAWS, -1)[:, :n]].sum(axis=1).std())


def baseline(K):
    rng = np.random.default_rng([SEED, K, 0])
    p = K * NDAYS / N
    acc = np.zeros(NDAYS); ntr = []
    for _ in range(NRAND):
        idx = np.flatnonzero(rng.random(N) < p)
        dv, n = cap(idx); acc += dv; ntr.append(n)
    return acc / NRAND, float(np.mean(ntr))


def cell(args):
    K, rho, r0, r1, base = args
    out = []
    for rep in range(r0, r1):
        rng = np.random.default_rng([SEED, K, int(rho * 1000), rep + 1])
        s = rho * Z + math.sqrt(1 - rho * rho) * rng.standard_normal(N)
        th = np.quantile(s, 1 - K * NDAYS / N)
        idx = np.flatnonzero(s >= th)
        dv, n = cap(idx)
        dv = dv - base
        g = float(dv.sum())
        out.append((g, g > ZA * boot_sd(dv, rng), n))
    return K, rho, out


if __name__ == "__main__":
    t_start = time.time()
    res = {"rows": int(N), "days": int(NDAYS)}
    # (1) months table
    D["month"] = pd.to_datetime(D.day).dt.strftime("%Y-%m")
    D["has_trade"] = (D.no_fill == 0)
    mt = []
    for mo, g in D.groupby("month"):
        bp = g[g.base_pass == 1]
        mt.append({"month": mo, "candidate_rows": int(len(g)), "no_fill_rows": int(g.no_fill.sum()), "stops_candidates_xp2": int(g.y_stop.sum()), "base_pass_rows": int(len(bp)),
                   "stops_base_pass_xp2": int(bp.y_stop.sum())})
    mt.append({"month": "block", "candidate_rows": int(N), "no_fill_rows": int(D.no_fill.sum()), "stops_candidates_xp2": int(D.y_stop.sum()), "base_pass_rows": int((D.base_pass == 1).sum()),
               "stops_base_pass_xp2": int(D.y_stop[D.base_pass == 1].sum())})
    pd.DataFrame(mt).to_sql("kt_months", db, if_exists="replace", index=False)
    res["months"] = mt
    res["stop_floor_200"] = {"candidate_stop_rows": int(D.y_stop.sum()), "verdict": "pass" if D.y_stop.sum() >= 200 else "BLIND (b) before any fit, m = 1"}
    # (2) horizon and embargo, xp2 and xp0, traded rows
    for nm, ex in (("xp2", D.exit_abs), ("xp0", D.exit_abs0)):
        m = ex.notna() & (D.no_fill == 0)
        h = (ex[m] - D.sig_abs[m]) / 3.6e6
        q = {p: float(np.percentile(h, p)) for p in (50, 99, 99.9)}
        res[f"horizon_hours_{nm}"] = {"n": int(m.sum()), "p50": q[50], "p99": q[99], "p99_9": q[99.9], "max": float(h.max()), "embargo_hours": max(24.0, q[99.9]), "tail_rows_above_p99_9": int((h > q[99.9]).sum())}
    # (3) K table
    bases = {}
    with mp.Pool(NW) as pool:
        for K, (b, ntr) in zip(KS, pool.map(baseline, KS)):
            bases[K] = (b, ntr)
        jobs = []
        chunk = REPS // 8
        for K in KS:
            for rho in RHOS:
                for r0 in range(0, REPS, chunk):
                    jobs.append((K, rho, r0, r0 + chunk, bases[K][0]))
        agg = {}
        for K, rho, out in pool.imap_unordered(cell, jobs):
            agg.setdefault((K, rho), []).extend(out)
    rows = []
    for (K, rho), out in sorted(agg.items()):
        g = np.array([o[0] for o in out]); seen = np.array([o[1] for o in out]); n = np.array([o[2] for o in out])
        rows.append({"K": K, "rho": rho, "replicates": len(out), "power": float(seen.mean()), "mean_delta_sum_usd": float(g.mean()), "mean_delta_scaled_238d_usd": float(g.mean() * TEST_DAYS / NDAYS),
                     "mean_trades_taken": float(n.mean()), "baseline_trades_mean": bases[K][1], "baseline_sum_usd": float(bases[K][0].sum())})
    kt = pd.DataFrame(rows)
    kt.to_sql("kt_power", db, if_exists="replace", index=False)
    res["k_table"] = rows
    chosen = None
    for rho in RHOS:
        sub = kt[(kt.rho == rho) & (kt.power >= 0.8)]
        if len(sub):
            best = sub.power.max()
            K = int(sub[sub.power == best].K.min())
            chosen = {"rho": rho, "K": K, "power": float(best), "X_usd_238d": float(kt[(kt.rho == rho) & (kt.K == K)].mean_delta_scaled_238d_usd.iloc[0])}
            break
    res["chosen"] = chosen if chosen else "(a') blind: no K reaches power 0,8 at rho 0,20; m = 1"
    res["seconds"] = round(time.time() - t_start, 1)
    json.dump(res, open(f"{ROOT}/ktable.json", "w"), indent=1, default=str)
    print(json.dumps({k: v for k, v in res.items() if k != "k_table"}, indent=1, default=str))
    print(kt.round(3).to_string())
