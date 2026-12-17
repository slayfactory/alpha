"""TK-1124: the three-vessel month model, its generators and the calibration rows.

Shared by fit_model.py (fit + calibration table) and explore runs. numpy only, seeded.
A "history" = 17 periods (16 full months + the 10 days of 2026-12), the same shape as the measured one.
Result unit: % of the deposit (the TK-1001 base K0N + e, no fees).
"""
import csv
import math
import os

import numpy as np

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
DATA = os.path.join(ROOT, "kb", "task", "TK-1001", "data")

NPER = 17
LENS = np.array([1.0] * 16 + [10.0 / 31.0])  # period length in months; the last one is 10 days
QBLOCKS = [(0, 3), (3, 6), (6, 9), (9, 12), (12, 15)]  # 5 full quarters from 2025-08; months 16-17 are a tail


def load():
    rows = list(csv.DictReader(open(os.path.join(DATA, "trade_btc.csv"), encoding="utf-8")))
    months = sorted({r["day"][:7] for r in rows})
    mon = {m: i for i, m in enumerate(months)}
    cls = {"win": 0, "small": 1, "stop": 2}
    t_m = np.array([mon[r["day"][:7]] for r in rows])
    t_c = np.array([cls[r["class"]] for r in rows])
    t_x = np.array([float(r["pct"]) for r in rows])
    t_day = np.array([(np.datetime64(r["day"]) - np.datetime64("2025-08-01")).astype(int) for r in rows])
    mrows = {r["period"]: r for r in csv.DictReader(open(os.path.join(DATA, "month.csv"), encoding="utf-8"))}
    month_csv = np.array([float(mrows[m]["result_pct"]) for m in months])
    return dict(months=months, t_m=t_m, t_c=t_c, t_x=t_x, t_day=t_day, month_csv=month_csv)


# ---------------------------------------------------------------- statistics of one history

def longest_run(neg):
    """neg: bool [H, 17] -> longest run of True per row"""
    best = np.zeros(neg.shape[0], dtype=int)
    cur = np.zeros(neg.shape[0], dtype=int)
    for j in range(neg.shape[1]):
        cur = np.where(neg[:, j], cur + 1, 0)
        best = np.maximum(best, cur)
    return best


def rows_of(R, S=None, extra=False):
    """R: [H, 17] monthly results (%), S: [H, 17] stop counts (optional) -> the calibration statistics, each [H]"""
    q = np.stack([R[:, a:b].sum(1) for a, b in QBLOCKS if b <= R.shape[1]], 1)
    out = {
        "neg": (R < 0).sum(1).astype(float),
        "ge3": (R >= 3).sum(1).astype(float),
        "worst_month": R.min(1),
        "worst_quarter": q.min(1),
        "sd": R.std(1, ddof=1),
        "run": longest_run(R < 0).astype(float),
        "total": R.sum(1),
    }
    if extra:
        out["best_month"] = R.max(1)
    if S is not None:
        out["stops_q"] = np.stack([S[:, a:b].sum(1) for a, b in QBLOCKS if b <= S.shape[1]], 1).max(1).astype(float)
    return out


def band(x, obs):
    """model band 5-95 % (a value is inside iff both tails hold >= 5 %), tail shares of the measured value"""
    x = np.sort(x)
    h = len(x)
    k = math.ceil(0.05 * h)
    lo, hi = x[k - 1], x[h - k]
    ple = float(np.mean(x <= obs + 1e-12))
    pge = float(np.mean(x >= obs - 1e-12))
    return dict(lo=float(lo), hi=float(hi), mean=float(x.mean()), p_le=ple, p_ge=pge,
                ok=bool(ple >= 0.05 and pge >= 0.05))


ROW_NAMES = ["neg", "ge3", "worst_month", "worst_quarter", "sd", "run", "total", "stops_q"]


def measured_rows(R17, S17=None, extra=False):
    d = rows_of(R17[None, :], None if S17 is None else S17[None, :], extra)
    return {k: float(v[0]) for k, v in d.items()}


def calibrate(R, obs, S=None, extra=False):
    d = rows_of(R, S, extra)
    return {k: dict(obs=obs[k], **band(d[k], obs[k])) for k in obs}


# ---------------------------------------------------------------- generators

class Params:
    """the three-vessel model. shares sum to 1: win = 1 - stop - small.
    flow: n0 trades a full month, sd_n = sd of that number (0 -> Poisson).
    sizes: mean (% of deposit) and cv (spread) inside each vessel; gamma shaped.
    regime: q = share of bad months, stop share in a bad month s_bad (the good-month share is solved so the mean stop share stays `stop`).
    """

    def __init__(self, n0=39.15, sd_n=0.0, stop=0.072, small=0.393, W=0.4317, S=0.1230, L=1.5578,
                 cvW=1.24, cvS=0.72, cvL=0.37, q=0.0, s_bad=0.0, edge_bps=0.0, big=0.0, B=0.0, cvB=0.0, lev=1.0):
        self.__dict__.update(locals())
        del self.__dict__["self"]

    def good_stop(self):
        if self.q <= 0:
            return self.stop
        return max(0.0, (self.stop - self.q * self.s_bad) / (1 - self.q))


def gamma_mc(rng, mean, cv, n):
    if cv <= 1e-9:
        return np.full(n, mean)
    k = 1.0 / (cv * cv)
    return rng.gamma(k, mean / k, n)


def flow(rng, p, H):
    """number of trades [H, 17]"""
    lam = p.n0 * LENS[None, :] * np.ones((H, 1))
    if p.sd_n > 0:
        # gamma-Poisson: variance of a full month = n0 + n0^2 / r  -> r from sd_n
        extra = p.sd_n ** 2 - p.n0
        if extra > 0:
            r = p.n0 ** 2 / extra
            lam = lam * rng.gamma(r, 1.0 / r, (H, NPER))
    return rng.poisson(lam)


def draw_trades(rng, p, H):
    """H histories of trades in time order: N [H,17], idx = H*17 cell of every trade, x = result of every trade (% of deposit),
    is_stop. x = (raw - extra cost) * leverage."""
    N = flow(rng, p, H)
    stop = np.full((H, NPER), p.stop)
    if p.q > 0:
        bad = rng.random((H, NPER)) < p.q
        stop = np.where(bad, p.s_bad, p.good_stop())
    tot = int(N.sum())
    idx = np.repeat(np.arange(H * NPER), N.ravel())
    sh_stop = stop.ravel()[idx]
    u = rng.random(tot)
    is_stop = u < sh_stop
    is_small = (~is_stop) & (u < sh_stop + p.small)
    is_big = (~is_stop) & (~is_small) & (u < sh_stop + p.small + p.big)  # 4th vessel, only when big > 0
    is_win = ~(is_stop | is_small | is_big)
    x = np.empty(tot)
    x[is_big] = gamma_mc(rng, p.B, p.cvB, int(is_big.sum()))
    x[is_win] = gamma_mc(rng, p.W, p.cvW, int(is_win.sum()))
    x[is_small] = -gamma_mc(rng, p.S, p.cvS, int(is_small.sum()))
    x[is_stop] = -gamma_mc(rng, p.L, p.cvL, int(is_stop.sum()))
    x = (x - p.edge_bps / 100.0) * p.lev
    return N, idx, x, is_stop


def gen_vessels(rng, p, H, with_stops=False):
    """three vessels with size spread, optional regime; independent trades inside a month"""
    N, idx, x, is_stop = draw_trades(rng, p, H)
    R = np.bincount(idx, weights=x, minlength=H * NPER).reshape(H, NPER)
    if with_stops:
        return R, np.bincount(idx[is_stop], minlength=H * NPER).reshape(H, NPER)
    return R


# ---------------------------------------------------------------- the 21 figures of the third tier (trade by trade, in time order)

TEND = 16 + 10.0 / 31.0
KEYS = ["expect", "avgWin", "avgLoss", "rr", "pf", "maxWin", "maxLoss", "lossRun", "sharpe", "total", "maxDD", "wait",
        "plusM", "ge3", "plusQ", "worstM", "worstQ", "q05", "sd", "runNeg", "stopsQ"]
FIT_KEYS = {"expect", "avgWin", "avgLoss", "rr", "pf", "total"}  # follow from the fitted means and shares: not a check


def figures(X, Tm, ntr, R, S):
    """X [h, n+1] trade results in time order (padded with 0, at least one pad column), Tm same shape, time in months (pad = TEND),
    ntr [h], R, S [h, 17] month results and stop counts -> dict of the 21 figures, each [h]"""
    pos, neg = X > 0, X < 0
    sumW = (X * pos).sum(1)
    sumL = -(X * neg).sum(1)
    nW, nL = pos.sum(1), neg.sum(1)
    out = {}
    out["expect"] = X.sum(1) / ntr
    out["avgWin"] = sumW / np.maximum(nW, 1)
    out["avgLoss"] = -sumL / np.maximum(nL, 1)
    out["rr"] = np.where((nW > 0) & (nL > 0), (sumW / np.maximum(nW, 1)) / (sumL / np.maximum(nL, 1)), 0.0)
    out["pf"] = np.where(sumL > 0, sumW / np.where(sumL > 0, sumL, 1), 0.0)
    out["maxWin"] = X.max(1)
    out["maxLoss"] = X.min(1)
    c = np.cumsum(neg, 1)
    reset = np.maximum.accumulate(np.where(~neg, c, 0), 1)
    out["lossRun"] = (c - reset).max(1).astype(float)
    E = np.cumsum(X, 1)
    prev = np.concatenate([np.zeros((X.shape[0], 1)), np.maximum.accumulate(np.maximum(E, 0), 1)[:, :-1]], 1)
    newhigh = E > prev
    peak = np.maximum.accumulate(np.maximum(E, 0), 1)
    out["maxDD"] = (peak - E).max(1)
    lp = np.maximum.accumulate(np.where(newhigh, Tm, 0.0), 1)
    lp_prev = np.concatenate([np.zeros((X.shape[0], 1)), lp[:, :-1]], 1)
    out["wait"] = (Tm - lp_prev).max(1)
    m16 = R[:, :16]
    sd16 = m16.std(1, ddof=1)
    out["sharpe"] = np.where(sd16 > 0, m16.mean(1) / np.where(sd16 > 0, sd16, 1) * np.sqrt(12), 0.0)
    out["total"] = R.sum(1)
    out["plusM"] = (R > 0).sum(1).astype(float)
    out["ge3"] = (R >= 3).sum(1).astype(float)
    qsum = np.stack([R[:, a:b].sum(1) for a, b in QBLOCKS], 1)
    out["plusQ"] = (qsum > 0).sum(1).astype(float)
    out["worstM"] = R.min(1)
    out["worstQ"] = qsum.min(1)
    out["q05"] = np.quantile(m16, 0.05, axis=1)
    out["sd"] = R.std(1, ddof=1)
    out["runNeg"] = longest_run(R < 0).astype(float)
    out["stopsQ"] = np.stack([S[:, a:b].sum(1) for a, b in QBLOCKS], 1).max(1).astype(float)
    return out


def gen_figures(rng, p, H, chunk=2000):
    """simulate H histories trade by trade; the 21 figures of every history"""
    acc = {k: [] for k in KEYS}
    for c0 in range(0, H, chunk):
        h = min(chunk, H - c0)
        N, idx, x, is_stop = draw_trades(rng, p, h)
        hist, mon = idx // NPER, idx % NPER
        tot_h = N.sum(1)
        start_h = np.concatenate([[0], np.cumsum(tot_h)[:-1]])
        pos = np.arange(len(idx)) - start_h[hist]
        first = np.cumsum(N, 1) - N  # trades before each month inside a history
        j = pos - first[hist, mon]
        t = mon + (j + 0.5) / np.maximum(N[hist, mon], 1) * LENS[mon]
        nmax = int(tot_h.max()) + 1
        X = np.zeros((h, nmax))
        Tm = np.full((h, nmax), TEND)
        X[hist, pos] = x
        Tm[hist, pos] = t
        R = np.bincount(idx, weights=x, minlength=h * NPER).reshape(h, NPER)
        S = np.bincount(idx[is_stop], minlength=h * NPER).reshape(h, NPER)
        f = figures(X, Tm, np.maximum(tot_h, 1), R, S)
        for k in KEYS:
            acc[k].append(f[k])
    return {k: np.concatenate(v) for k, v in acc.items()}


def measured_figures(data, lev=1.0, bps=0.0):
    """the same 21 figures of the 639 stored trades (file order = time order)"""
    mstart = [int((np.datetime64(m + "-01") - np.datetime64("2025-08-01")).astype(int)) for m in data["months"]]
    mdays = [mstart[i + 1] - mstart[i] for i in range(16)] + [31]
    n = len(data["t_x"])
    x = (data["t_x"] - bps / 100.0) * lev
    m = data["t_m"]
    t = np.array([m[i] + (data["t_day"][i] - mstart[m[i]] + 0.5) / mdays[m[i]] for i in range(n)])
    X = np.zeros((1, n + 1))
    Tm = np.full((1, n + 1), TEND)
    X[0, :n] = x
    Tm[0, :n] = t
    R = np.bincount(m, weights=x, minlength=NPER)[None, :]
    S = np.bincount(m[data["t_c"] == 2], minlength=NPER)[None, :]
    f = figures(X, Tm, np.array([n]), R, S)
    return {k: float(v[0]) for k, v in f.items()}


def calibrate_figures(F, obsF):
    return {k: dict(obs=obsF[k], **band(F[k], obsF[k])) for k in KEYS}


def gen_fixed(rng, p, H):
    """the owner's page: one fixed size per vessel, Poisson trades, independent"""
    q = Params(**{**p.__dict__, "sd_n": 0.0, "cvW": 0.0, "cvS": 0.0, "cvL": 0.0})
    return gen_vessels(rng, q, H)


def gen_trade_bootstrap(rng, data, H, p=None):
    """real trades drawn independently; the number a month from the same flow as the model"""
    p = p or Params()
    N = flow(rng, p, H)
    tot = int(N.sum())
    idx = np.repeat(np.arange(H * NPER), N.ravel())
    x = rng.choice(data["t_x"], tot)
    return np.bincount(idx, weights=x, minlength=H * NPER).reshape(H, NPER)


def day_series(data):
    """daily result [497] and the month of every day"""
    nd = int(data["t_day"].max()) + 1
    d = np.zeros(nd)
    np.add.at(d, data["t_day"], data["t_x"])
    # real month boundaries: day index of the first day of each month
    first = []
    for m in data["months"]:
        first.append(int((np.datetime64(m + "-01") - np.datetime64("2025-08-01")).astype(int)))
    return d, np.array(first + [nd])


def gen_day_blocks(rng, data, H, B):
    """the real calendar cut into blocks of B days, drawn with return (circular), laid on the real months"""
    d, edges = day_series(data)
    nd = len(d)
    nb = math.ceil(nd / B)
    starts = rng.integers(0, nd, (H, nb))
    pos = (starts[:, :, None] + np.arange(B)[None, None, :]) % nd
    series = d[pos].reshape(H, nb * B)[:, :nd]
    cs = np.concatenate([np.zeros((H, 1)), np.cumsum(series, 1)], 1)
    return cs[:, edges[1:]] - cs[:, edges[:-1]]
