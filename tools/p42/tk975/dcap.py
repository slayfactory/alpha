#!/usr/bin/env python3
"""TK-975 capital row (critic FIX 5): max concurrent positions and % per month on capital with K equal slots (a trade is skipped when
all K slots are busy), fixed cell R38 top-100 VIP 3. 2025 = D1 bars (`d/bars`), 2026 = V2b tick rows (`v2b/ev`, X720 top-100).
  python3 dcap.py <d/bars> <v2b/ev>"""
import datetime as dt
import glob
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import v2b  # noqa: E402,F401
import tk975 as T  # noqa: E402

Y1 = (T.aday(dt.date(2025, 12, 12)) + 1) * T.DAY_MS


def net(kind, g):
    return g - 3.5 - np.where(kind == 1, 1.4, 3.5)


def bars(src):
    A = np.concatenate([a for a in (np.load(f) for f in glob.glob(f"{src}/*.npy")) if len(a)])
    A = A[(A[:, 0] == 0) & (A[:, 2] < Y1)]
    return A[:, 2].astype(np.int64), A[:, 3].astype(np.int64), net(A[:, 4], A[:, 5])


def ticks(src):
    j = T.CELLS.index((200, 150, 1800))
    t0, t1, nt = [], [], []
    for f in glob.glob(f"{src}/*.npz"):
        a = np.load(f)
        if "li" not in a.files:
            continue
        s = (a["li"] == 1) & (a["rank"] <= 100) & (a["kind"][:, j] >= 1)
        t0 += list(a["te"][s])
        t1 += list(a["te"][s] + a["off"][s, j])
        nt += list(net(a["kind"][s, j], a["g"][s, j]))
    return np.array(t0, np.int64), np.array(t1, np.int64), np.array(nt)


def report(name, t0, t1, nt):
    o = np.argsort(t0)
    t0, t1, nt = t0[o], t1[o], nt[o]
    ev = sorted([(t, 1) for t in t0] + [(t, -1) for t in t1], key=lambda x: (x[0], x[1]))
    cur = mx = 0
    for _, v in ev:
        cur += v
        mx = max(mx, cur)
    print(f"{name}: n {len(t0)}, max concurrent positions {mx}")
    for K in (3, 5, 10):
        ends, took = [], np.zeros(len(t0), bool)
        for i, (a, b) in enumerate(zip(t0, t1)):
            ends = [e for e in ends if e > a]
            if len(ends) < K:
                ends.append(b)
                took[i] = True
        mo = np.array([dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m") for t in t0])
        ms = sorted(set(mo))
        pct = np.array([nt[took & (mo == m)].sum() / K / 100 for m in ms])
        print(f"  K {K}: trades taken {took.sum()} of {len(t0)} | % on capital per month mean {pct.mean():+.2f}, median {np.median(pct):+.2f}, "
              f"worst {pct.min():+.2f}, best {pct.max():+.2f}, months + {(pct > 0).sum()} / {len(ms)} | year Σ {pct.sum():+.1f} %")


report("2025 bars", *bars(sys.argv[1]))
report("2026 ticks", *ticks(sys.argv[2]))


def compound(name, t0, t1, nt, K=10):
    """Unleveraged, 100 % reinvest: each position = equity at its entry / K (K ≥ max concurrent → no trade skipped, ≤ 100 % deployed);
    P&L booked at the exit. Monthly: n, win, % on equity, daily Sharpe (annualised) of the month."""
    o = np.argsort(t1)
    eq, cur = 1.0, {}
    o0 = np.argsort(t0)
    size = np.zeros(len(t0))
    ev = sorted([(t0[i], 0, i) for i in range(len(t0))] + [(t1[i], 1, i) for i in range(len(t0))], key=lambda x: (x[0], -x[1]))
    daily = {}
    for t, kind, i in ev:
        if kind == 0:
            size[i] = eq / K
        else:
            pnl = size[i] * nt[i] / 1e4
            eq += pnl
            d = t // T.DAY_MS
            daily[d] = daily.get(d, 0.0) + pnl
    _ = (o, o0, cur)
    days = np.array(sorted(daily))
    eqd = np.cumsum([daily[d] for d in days]) + 1.0
    prev = np.concatenate([[1.0], eqd[:-1]])
    ret = np.array([daily[d] for d in days]) / prev
    mo_d = np.array([dt.datetime.fromtimestamp(d * 86400, dt.timezone.utc).strftime("%Y-%m") for d in days])
    mo_t = np.array([dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m") for t in t1])
    print(f"\n{name}, K {K}: equity ×{eq:.3f}; | month | n | win | % on equity | Sharpe (daily, ann.) |")
    for m in sorted(set(mo_d)):
        r = ret[mo_d == m]
        q = mo_t == m
        sh = r.mean() / r.std() * np.sqrt(365) if len(r) > 1 and r.std() > 0 else float("nan")
        print(f"| {m} | {int(q.sum())} | {100 * (nt[q] > 0).mean():.0f} % | {(np.prod(1 + r) - 1) * 100:+.2f} | {sh:.1f} |")
    print(f"year Sharpe (daily, ann., trading days) {ret.mean() / ret.std() * np.sqrt(365):.2f}")


compound("2025 bars", *bars(sys.argv[1]))
compound("2026 ticks", *ticks(sys.argv[2]))
