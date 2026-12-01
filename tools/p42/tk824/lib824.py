"""TK-824 (PS-1115 §4, PS-1120): loaders and statistics for the R2 strengthening pass. Runs on srv (numpy, pandas).

Reuses the TK-822 inventory without copies: lib822 (windows, metrics, bootstrap), lots (lots from the engine order log),
replica (tape cache) - /data/p42-tk822/code, and the tick-store reader tools/p42/tk816/tape.py - /data/p42-tk816/code.
Money: engine notional 500 $ -> position 1 500 $ (x3, preferences p. 42); one lot = 750 $. Day = UTC date of the lot-1
entry of the trade. Periods: A = 01.01-24.09.2026, B = 25.09-24.11.2026. Nothing from 01.12.2026 on is read here.
"""
import math
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
sys.path.insert(0, "/data/p42-tk816/code")
import lib822 as L  # noqa: E402
import lots as LOTS  # noqa: E402

BASE = "/data/p42-tk822/base"
DB = "/data/p42-tk824/tk824.sqlite"
MULT = L.MULT
KEY = ["win", "sym", "sig_ms"]
PER_DAYS = {k: pd.date_range(lo, hi, freq="D").date for k, (lo, hi) in L.PERIODS.items()}
LAST_DAY = "2026-11-30"  # PS-1120: history ends 30.11; later days are forward and are not read


def load_orders(root=BASE, var="r2"):
    fr = []
    for w in L.WIN:
        df = pd.read_csv(f"{root}/{w}/{var}/short-orders.csv", keep_default_na=False)
        df["win"] = w
        fr.append(df)
    return pd.concat(fr, ignore_index=True)


def load_setup(root=BASE, var="r2"):
    fr = []
    for w in L.WIN:
        df = pd.read_csv(f"{root}/{w}/{var}/short-setup.csv", keep_default_na=False)
        df["win"] = w
        fr.append(df)
    return pd.concat(fr, ignore_index=True)


def load_trades(root=BASE, var="r2"):
    """Owned trades (window entry days only), periods A / B; money still on the 500 $ notional."""
    t = L.load_trades(root=root, var=var)
    return t[t.period.notna()].reset_index(drop=True)


def daily(dates, usd, period):
    """Sum per UTC day of the period (zeros kept) -> numpy array."""
    idx = PER_DAYS[period]
    pos = {d: i for i, d in enumerate(idx)}
    s = np.zeros(len(idx))
    for d, v in zip(dates, usd):
        if d in pos:
            s[pos[d]] += v
    return s


def boot(v, n_boot=10000, seed=824, alpha=0.05):
    """Circular block bootstrap by days of the period sum; block = ceil(n^(1/3)). -> (lo, hi, share of sums <= 0)."""
    v = np.asarray(v, float)
    n = len(v)
    b = int(math.ceil(n ** (1 / 3)))
    rng = np.random.default_rng(seed)
    k = int(math.ceil(n / b))
    st = rng.integers(0, n, size=(n_boot, k))
    idx = (st[:, :, None] + np.arange(b)[None, None, :]) % n
    sums = v[idx.reshape(n_boot, -1)[:, :n]].sum(axis=1)
    return float(np.quantile(sums, alpha / 2)), float(np.quantile(sums, 1 - alpha / 2)), float((sums <= 0).mean())


def dd_rehigh(v):
    """Max drawdown by daily closes ($) and days between new highs: (mdd, longest, mean, tail)."""
    cum = np.cumsum(v)
    peak = np.maximum.accumulate(np.concatenate([[0.0], cum]))[1:]
    mdd = float((peak - cum).max()) if len(v) else 0.0
    gaps, last, hi = [], -1, 0.0
    for i, c in enumerate(cum):
        if c > hi + 1e-12:
            gaps.append(i - last)
            last, hi = i, c
    tail = len(cum) - 1 - last
    return mdd, int(max(gaps + [tail])) if len(v) else 0, float(np.mean(gaps)) if gaps else float("nan"), int(tail)


def win_loss(x):
    """Separate average win and loss with counts (preferences: no mixed per-trade mean)."""
    x = np.asarray(x, float)
    w, lo = x[x > 0], x[x <= 0]
    return {"n": int(len(x)), "sum": float(x.sum()), "win_n": int(len(w)), "win_avg": float(w.mean()) if len(w) else 0.0,
            "loss_n": int(len(lo)), "loss_avg": float(lo.mean()) if len(lo) else 0.0}


def db(path=DB):
    return sqlite3.connect(path)


def put(name, df, path=DB):
    c = db(path)
    df.to_sql(name, c, if_exists="replace", index=False)
    c.commit()
    c.close()


def md(df, floatfmt="{:.2f}"):
    cols = list(df.columns)
    out = ["| " + " | ".join(cols) + " |", "|" + "---|" * len(cols)]
    for r in df.itertuples(index=False):
        out.append("| " + " | ".join(floatfmt.format(x) if isinstance(x, float) else str(x) for x in r) + " |")
    return "\n".join(out)


def power(mu, sig, days, z):
    """Power of a one-sided z-test of the daily mean over `days` days (normal approximation)."""
    return float(0.5 * (1 + math.erf((mu * math.sqrt(days) / sig - z) / math.sqrt(2)))) if sig > 0 else 0.0
