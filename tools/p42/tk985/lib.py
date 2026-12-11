"""TK-985 shared code: rows, the TK-983 metrics (whole deposit, first-come, L1) in numpy, the M1 permutation model.

Rows: data/tk985/rows-<cell>.csv (dump.py). Basis PS-1332 §0: x = pnl / 2 500, kept = fc == 1, compounded in exit order.
"""
import csv
import datetime as dt
import math

import numpy as np

DAY = 86_400_000
TZ = dt.timezone.utc
LINES = [("K0N + e", "x_e25_cn"), ("K5N + e", "k5n_e25")]
YEARS = {"2025": ("2025-01-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-01")}
CL = {"win": 0, "small": 1, "stop": 2}


def ms(d):
    return int(dt.datetime.fromisoformat(d).replace(tzinfo=TZ).timestamp() * 1000)


def load(cell, root="data/tk985"):
    rows = []
    for r in csv.DictReader(open(f"{root}/rows-{cell}.csv", encoding="utf-8")):
        if r["fc"] != "1":
            continue
        rows.append(dict(sym=r["sym"], ent=int(r["ent"]), ext=int(r["ext"]), day=r["day"], mo=r["mo"], pnl=float(r["pnl"]), cl=r["cl"],
                         notional=float(r["notional"]), kind=r["kind"]))
    return rows


class Year:
    """one line-year in exit order: x (fraction of deposit), class code, month index, exit ms, entry day."""

    def __init__(self, rows, y):
        lo, hi = YEARS[y]
        rs = sorted([r for r in rows if lo <= r["day"] < hi], key=lambda r: r["ext"])
        self.y, self.lo, self.hi = y, ms(lo), ms(hi)
        self.rows = rs
        self.x = np.array([r["pnl"] / 2500 for r in rs])
        self.c = np.array([CL[r["cl"]] for r in rs])
        mos = sorted({r["mo"] for r in rs})
        self.mos = mos
        self.m = np.array([mos.index(r["mo"]) for r in rs])
        self.t = np.array([r["ext"] for r in rs], dtype=np.int64)
        self.f = np.array([r["notional"] / 2500 for r in rs])
        self.days = np.array([min(round((self.hi - self.lo) / DAY) - 1, max(0, (r["ext"] - self.lo) // DAY)) for r in rs])
        self.nd = round((self.hi - self.lo) / DAY)


def streaks(c):
    """max stops in a row, max minuses (non-win) in a row."""
    out = []
    for mask in (c == 2, c != 0):
        if not mask.any():
            out.append(0)
            continue
        z = np.concatenate(([0], mask.astype(np.int8), [0]))
        d = np.diff(z)
        out.append(int((np.where(d == -1)[0] - np.where(d == 1)[0]).max()))
    return out


def metrics(Y, x=None, c=None):
    """TK-983 metrics for returns x placed at Y's exit times / months (x, c default = observed)."""
    x = Y.x if x is None else x
    c = Y.c if c is None else c
    eq = np.cumprod(1 + x)
    pk = np.maximum.accumulate(np.concatenate(([1.0], eq)))[1:]
    prev = np.concatenate(([1.0], pk[:-1]))
    newhi = eq > prev + 1e-12
    th = np.concatenate(([Y.lo], Y.t[newhi], [Y.hi]))
    gap = float(np.diff(th).max()) / DAY
    dd = float((1 - eq / pk).max()) * 100
    nm = len(Y.mos)
    lm = np.zeros(nm)
    np.add.at(lm, Y.m, np.log1p(x))
    mv = (np.exp(lm) - 1) * 100
    ld = np.zeros(Y.nd)
    np.add.at(ld, Y.days, np.log1p(x))
    dr = np.exp(ld) - 1
    sh = dr.mean() / dr.std(ddof=1) * math.sqrt(365)
    ss, mm = streaks(c)
    win, sm, st = x[c == 0], x[c == 1], x[c == 2]
    loss = np.concatenate((sm, st))
    return dict(n=len(x), mean_mo=mv.mean(), sd_mo=mv.std(ddof=1), ge3=int((mv >= 3).sum()), neg=int((mv < 0).sum()), nmo=nm, worst_mo=mv.min(),
                dd=dd, gap=gap, sharpe=sh, st_n=len(st), sm_n=len(sm), w_n=len(win), wr=100 * len(win) / len(x), ss=ss, mm=mm,
                rr=win.mean() / abs(loss.mean()), months=mv)


def perm_draws(Y, n=2000, seed=985, x=None, c=None):
    """M1: returns (with their classes) permuted over the observed exit times; yields metric dicts."""
    rng = np.random.default_rng(seed)
    x = Y.x if x is None else x
    c = Y.c if c is None else c
    for _ in range(n):
        p = rng.permutation(len(x))
        yield metrics(Y, x[p], c[p])


def f(v, d=2):
    return f"{v:+.{d}f}".replace(".", ",").replace("-", "−")


def u(v, d=1):
    return f"{v:.{d}f}".replace(".", ",")
