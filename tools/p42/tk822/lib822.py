"""TK-822 (PS-1115 §2): common loaders and metrics for the R2 engine audit. Runs on srv, numpy/pandas only.

Money: engine notional 500 $ -> position 1 500 $ (x3, preferences p. 42); percents of the 500 $ margin.
Day = UTC day of the event (engine DAY_MS grid). Period membership = UTC date of lot-1 entry (tk800_run.py WIN).
"""
import datetime as dt
import math

import numpy as np
import pandas as pd

D = dt.date
MULT = 3.0
MARGIN = 500.0
OUT_FIX1 = "/data/p42-tk800/out-fix1"
# window: (T0, first owned entry day, last owned entry day, orders dir)
WIN = {
    "m01": ("2025-12-12", "2026-01-01", "2026-01-31", "/data/p42-tk789/orders"),
    "m02": ("2026-01-12", "2026-02-01", "2026-02-28", "/data/p42-tk789/orders"),
    "m03": ("2026-02-09", "2026-03-01", "2026-03-31", "/data/p42-tk789/orders"),
    "m04": ("2026-03-12", "2026-04-01", "2026-04-30", "/data/p42-tk789/orders"),
    "m05": ("2026-04-11", "2026-05-01", "2026-05-31", "/data/p42-tk789/orders"),
    "m06": ("2026-05-12", "2026-06-01", "2026-06-30", "/data/p42-tk789/orders"),
    "wa": ("2026-06-17", "2026-07-01", "2026-08-25", "/data/p42-tk789/orders"),
    "wb": ("2026-07-25", "2026-08-26", "2026-09-24", "/data/p42-tk789/orders"),
    "wc": ("2026-09-01", "2026-09-25", "2026-11-13", "/data/p42-tk816/orders"),
    "n1": ("2026-10-25", "2026-11-14", "2026-11-24", "/data/p42-tk816/orders"),
}
PERIODS = {"A": ("2026-01-01", "2026-09-24"), "B": ("2026-09-25", "2026-11-24")}
EPOCH = dt.datetime(1970, 1, 1)


def t0_ms(w):
    return int((dt.datetime.fromisoformat(WIN[w][0]) - EPOCH).total_seconds() * 1000)


def period_of(day):
    for k, (lo, hi) in PERIODS.items():
        if D.fromisoformat(lo) <= day <= D.fromisoformat(hi):
            return k
    return None


def load_trades(root=OUT_FIX1, var="r2"):
    """Owned R2 trades of all windows; ms columns converted to epoch ms; money still on the 500 $ notional."""
    fr = []
    for w, (t0, lo, hi, _) in WIN.items():
        df = pd.read_csv(f"{root}/{w}/{var}/short-trades.csv")
        z = t0_ms(w)
        df["win"] = w
        df["sig_key"] = df["sig_ms"]
        for c in ("sig_ms", "entry_ms", "exit_ms"):
            df[c + "_ep"] = df[c] + z
        df["entry_date"] = pd.to_datetime(df["entry_ms_ep"], unit="ms").dt.date
        df["exit_date"] = pd.to_datetime(df["exit_ms_ep"], unit="ms").dt.date
        df = df[(df.entry_date >= D.fromisoformat(lo)) & (df.entry_date <= D.fromisoformat(hi))]
        fr.append(df)
    t = pd.concat(fr, ignore_index=True)
    t["period"] = t.entry_date.map(period_of)
    return t


def load_orders(var="r2"):
    fr = []
    for w, (t0, lo, hi, od) in WIN.items():
        df = pd.read_csv(f"{od}/{w}/{var}/short-orders.csv", keep_default_na=False)
        df["win"] = w
        df["ms_ep"] = df["ms"] + t0_ms(w)
        fr.append(df)
    return pd.concat(fr, ignore_index=True)


def daily_series(dates, pnl, lo, hi):
    """P&L per calendar UTC day lo..hi (zeros kept), index = date."""
    idx = pd.date_range(lo, hi, freq="D").date
    s = pd.Series(0.0, index=idx)
    g = pd.Series(np.asarray(pnl, float), index=list(dates)).groupby(level=0).sum()
    for d, v in g.items():
        if d < idx[0]:
            d = idx[0]
        if d > idx[-1]:
            d = idx[-1]
        s[d] += v
    return s


def metrics(daily, trade_net):
    """daily: Series $ per day (position 1 500 $); trade_net: array $ per trade. Returns dict (preferences p. 35, 39)."""
    v = daily.values
    cum = np.cumsum(v)
    peak = np.maximum.accumulate(np.concatenate([[0.0], cum]))[1:]
    dd = peak - cum
    mdd = float(dd.max()) if len(dd) else 0.0
    # days between new equity highs (closed curve by day)
    gaps, last = [], -1
    hi_val = 0.0
    for i, c in enumerate(cum):
        if c > hi_val + 1e-12:
            gaps.append(i - last)
            last, hi_val = i, c
    tail = len(cum) - 1 - last
    under = float((dd > 1e-12).mean()) if len(dd) else 0.0
    sd = v.std(ddof=1) if len(v) > 1 else float("nan")
    sharpe = float(v.mean() / sd * math.sqrt(365)) if sd and sd > 0 else float("nan")
    # 100 % reinvest: account x (1 + day P&L / 500)
    acc = np.cumprod(1.0 + v / MARGIN)
    tn = np.asarray(trade_net, float)
    win, los = tn[tn > 0], tn[tn <= 0]
    return {
        "sum_usd": float(v.sum()),
        "sum_pct_margin": float(v.sum() / MARGIN * 100),
        "n_trades": int(len(tn)),
        "n_days": int(len(v)),
        "sharpe_day": sharpe,
        "mdd_usd": mdd,
        "mdd_pct_margin": mdd / MARGIN * 100,
        "rehigh_longest_d": int(max(gaps + [tail])) if len(v) else 0,
        "rehigh_mean_d": float(np.mean(gaps)) if gaps else float("nan"),
        "rehigh_p90_d": float(np.percentile(gaps, 90)) if gaps else float("nan"),
        "rehigh_tail_d": int(tail),
        "underwater_share": under,
        "compound_pct": float((acc[-1] - 1) * 100) if len(acc) else 0.0,
        "win_n": int(len(win)),
        "win_avg": float(win.mean()) if len(win) else 0.0,
        "loss_n": int(len(los)),
        "loss_avg": float(los.mean()) if len(los) else 0.0,
    }


def block_boot_ci(daily, n_boot=10000, seed=822, alpha=0.05):
    """Circular block bootstrap CI of the period sum over days; block = ceil(n^(1/3))."""
    v = np.asarray(daily, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    k = int(math.ceil(n / b))
    starts = rng.integers(0, n, size=(n_boot, k))
    idx = (starts[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1)
    return float(np.quantile(sums, alpha / 2)), float(np.quantile(sums, 1 - alpha / 2))
