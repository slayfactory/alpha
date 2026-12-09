#!/usr/bin/env python3
"""TK-975 capital model A with the order-book size cost (coordinator 10.12): one position at a time across all coins, 100 % of equity,
compounding, a signal during an open trade skipped; stored trades only (2025 = D1 bars R38 top-100, 2026 = V2b ticks X720 top-100,
fixed cell take +200 / stop 150 / 30 min, net Bybit VIP 3).

  python3 cap3.py <d/bars> <v2b/ev> <book/walk.jsonl> <out.md>

Size cost per trade at size S = equity at the entry: entry walk(S) − walk(500 $) (the stored result is at 500 $ prints) + the exit:
stop (kind 2) — stop walk(S) − walk(500); time exit (kind 3); take (kind 1, maker) — 0. Walk(S) = the weighted mean VWAP walk of the
161-trade book sample (book.py; entry legs weighted stops 1 / others 562 / 120) by rank bucket 1–10 / 11–30 / 31–60 / 61–100, linear in
log S between the measured sizes 0,5 … 50 k$ (flat beyond 50 k$ = optimistic there), 0 below 500 $.
Cost models: «v1» = entry book before the fill print, time exit charged the entry curve (the first run; critic third pass reproduces it);
«measured» (main) = entry on the first book update after the fill print (`entry2`), time exit on its own measured book (`time`).
Equal entry times are ordered by rank (a key known at entry); on bars the slot is free at the end of the exit minute.
"""
import datetime as dt
import glob
import json
import os
import re
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import v2b  # noqa: E402,F401
import tk975 as T  # noqa: E402

DAY = 86_400_000
Y1 = (T.aday(dt.date(2025, 12, 12)) + 1) * T.DAY_MS
SIZES = np.array([500, 1_000, 2_000, 5_000, 10_000, 20_000, 50_000], float)
BUCKETS = ((1, 10), (11, 30), (31, 60), (61, 100))
DEPOSITS = (1_000, 2_000, 5_000, 10_000, 20_000, 50_000)


def net(kind, g):
    return g - 3.5 - np.where(kind == 1, 1.4, 3.5)


def curves(src):
    R = [json.loads(x) for x in open(src)]
    out = {}
    for leg in ("entry", "entry2", "stop", "time"):
        for lo, hi in BUCKETS:
            rs = [r for r in R if leg in r and "walk" in r[leg] and abs(r[leg].get("last_vs_mid_bps", 0)) <= 25 and lo <= r["rank"] <= hi]
            W = np.array([1.0 if r["kind"] == 2 else 562 / 120 for r in rs])
            w = np.array([[min(300.0, r[leg]["walk"][str(int(s))]) if r[leg]["walk"][str(int(s))] is not None else 300.0 for s in SIZES] for r in rs])
            out[(leg, lo)] = ((W[:, None] * w).sum(0) / W.sum(), len(rs))
    return out


MODELS = {"v1": ("entry", "stop", "entry"), "measured": ("entry2", "stop", "time")}


def extra(C, leg, rank, S):
    lo = next(b[0] for b in BUCKETS if b[0] <= rank <= b[1])
    m = C[(leg, lo)][0]
    if S <= SIZES[0]:
        return 0.0
    return max(0.0, float(np.interp(np.log(S), np.log(SIZES), m)) - m[0])


def bars(src):
    A = np.concatenate([a for a in (np.load(f) for f in sorted(glob.glob(f"{src}/*.npy"))) if len(a)])
    A = A[(A[:, 0] == 0) & (A[:, 2] < Y1)]
    return A[:, 2].astype(np.int64), A[:, 3].astype(np.int64), A[:, 4].astype(int), A[:, 5], A[:, 7].astype(int)


def ticks(src):
    j = T.CELLS.index((200, 150, 1800))
    t0, t1, k, g, rk = [], [], [], [], []
    for f in sorted(glob.glob(f"{src}/*.npz")):
        a = np.load(f)
        if "li" not in a.files:
            continue
        s = (a["li"] == 1) & (a["rank"] <= 100) & (a["kind"][:, j] >= 1)
        t0 += list(a["te"][s])
        t1 += list(a["te"][s] + a["off"][s, j])
        k += list(a["kind"][s, j])
        g += list(a["g"][s, j])
        rk += list(a["rank"][s])
    return np.array(t0, np.int64), np.array(t1, np.int64), np.array(k, int), np.array(g), np.array(rk, int)


def mon(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%Y-%m")


def runs(b):
    best = cur = 0
    for v in b:
        cur = cur + 1 if v else 0
        best = max(best, cur)
    return best


def model_a(name, t0, t1, kind, g, rank, C, dep, rel, model="measured"):
    le, ls_, lt = MODELS[model]
    o = np.lexsort((rank, t0))  # equal entry times: the bigger coin first (a key known at entry)
    eq, busy = float(dep), -1
    rows = []  # (t0, t1, kind, net bps after cost, cost bps, pnl $, equity before)
    for i in o:
        if t0[i] < busy:
            continue
        S = eq
        cost = extra(C, le, rank[i], S) + (extra(C, ls_, rank[i], S) if kind[i] == 2 else extra(C, lt, rank[i], S) if kind[i] == 3 else 0.0)
        nb = float(net(kind[i], g[i])) - cost
        pnl = S * nb / 1e4
        rows.append((t0[i], t1[i], kind[i], nb, cost, pnl, eq))
        eq += pnl
        busy = t1[i] + rel  # bars: the slot is free at the end of the exit minute
    a = np.array(rows, dtype=float)
    te, tx, kd, nb, cost, pnl, eqb = a.T
    d0, d1 = int(t0.min() // DAY), int(t1.max() // DAY)
    alld = np.arange(d0, d1 + 1)
    dp = np.zeros(len(alld))
    np.add.at(dp, (tx // DAY).astype(np.int64) - d0, pnl)
    eqd = dep + np.cumsum(dp)
    prev = np.concatenate([[dep], eqd[:-1]])
    ret = dp / prev
    hi, last, dd = -1.0, 0, np.zeros(len(alld), int)
    for k, v in enumerate(eqd):
        if v > hi + 1e-9:
            hi, last = v, k
        dd[k] = k - last
    md = np.array([mon(int(d) * DAY) for d in alld])
    mt = np.array([mon(int(t)) for t in tx])
    st, sm, w, ls = kd == 2, (kd != 2) & (nb <= 0), nb > 0, nb <= 0
    head = (f"**{name}, start {dep:,} $** — taken {len(a)} of {len(t0)}, end equity {eqd[-1]:,.0f} $ (×{eqd[-1] / dep:.2f}), mean size cost "
            f"{cost.mean():.1f} bps (last month {cost[mt == mt[-1]].mean():.1f}), net after cost {nb.mean():+.1f} bps, win {100 * w.mean():.0f} %, "
            f"R:R {nb[w].mean() / -nb[ls].mean():.2f}, Sharpe {ret.mean() / ret.std() * np.sqrt(365):.2f}, max days to a new high {dd.max()}, "
            f"max minuses / stops in a row {runs(ls)} / {runs(st)}; stops {int(st.sum())} · {pnl[st].sum():+,.0f} $; small losses {int(sm.sum())} · {pnl[sm].sum():+,.0f} $")
    tab = ["| month | % | win | stops n · $ | small losses n · $ | size cost bps | max days to a new high |", "|---|---|---|---|---|---|---|"]
    for m in sorted(set(md)):
        r = ret[md == m]
        x = mt == m
        tab.append(f"| {m} | {(np.prod(1 + r) - 1) * 100:+.2f} | {100 * w[x].mean() if x.any() else 0:.0f} % | {int((x & st).sum())} · {pnl[x & st].sum():+,.0f} | "
                   f"{int((x & sm).sum())} · {pnl[x & sm].sum():+,.0f} | {cost[x].mean() if x.any() else 0:.1f} | {dd[md == m].max()} |")
    summ = (dep, eqd[-1] / dep, None, cost.mean(), nb.mean(),
            100 * w.mean(), ret.mean() / ret.std() * np.sqrt(365), int(dd.max()), len(a))
    return head, tab, summ


def fmt(s):
    s = re.sub(r"(\d),(\d{3})", r"\1 \2", s)
    s = re.sub(r"(\d),(\d{3})", r"\1 \2", s)
    return re.sub(r"(?<![\d-])([+-]?)(\d+)\.(\d+)", lambda m: m.group(1).replace("-", "−") + m.group(2) + "," + m.group(3), s)


def main(sb, stk, walk, out):
    C = curves(walk)
    txt = ["Walk curves (mean bps at 0,5 / 1 / 2 / 5 / 10 / 20 / 50 k$, n books):"]
    for (leg, lo), (m, n) in C.items():
        txt.append(f"- {leg} ranks {lo}+: " + " / ".join(f"{v:.1f}" for v in m) + f" (n {n})")
    data = (("2025 (bars)", bars(sb), 60_000), ("2026 (ticks, from 13 Dec 2025)", ticks(stk), 0))
    txt += ["", "| cost model | start | 2025 ×equity · cost bps · net bps · Sharpe · max days to a new high | 2026 ×equity · cost · net · Sharpe · max days |", "|---|---|---|---|"]
    for model in MODELS:
        for dep in DEPOSITS:
            cells = []
            for name, d_, rel in data:
                _, _, sm = model_a(name, *d_, C, dep, rel, model)
                cells.append(f"×{sm[1]:.2f} · {sm[3]:.1f} · {sm[4]:+.1f} · {sm[6]:.2f} · {sm[7]}")
            txt.append(f"| {model} | {dep:,} $ | {cells[0]} | {cells[1]} |")
    for name, d_, rel in data:
        for dep in DEPOSITS:
            h, tab, _ = model_a(name, *d_, C, dep, rel)
            txt += ["", h, ""] + tab
    s = fmt("\n".join(txt)) + "\n"
    open(out, "w").write(s)
    print(s)


if __name__ == "__main__":
    main(*sys.argv[1:5])
