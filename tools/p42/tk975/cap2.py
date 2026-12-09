#!/usr/bin/env python3
"""TK-975 capital rows, owner 10.12 «у меня же фул деп + компаунд»: no leverage, 100 % of equity, compounding, stored trades only.

  python3 cap2.py <d/bars> <v2b/ev> <out.md>

(A) one position at a time across all coins, 100 % of equity per trade; a signal while a trade is open is skipped.
(B) the free equity goes to the trades that start at the same moment (same entry timestamp: ms on ticks, the minute on 2025 bars),
    split equally; a trade that starts while equity is deployed gets only the free part (cash returned by closed trades), none → skipped.
P&L booked at the exit (net VIP 3: taker 3,5 / maker 1,4 bps). 2025 = D1 bars (R38, 01.01 – 12.12.2025), 2026 = V2b ticks (X720 top-100,
13.12.2025 – 06.12.2026), the fixed cell take +200 / stop 150 / 30 min (dcap.py inputs).
Per month: trades taken, % on equity (exits of the month), win rate, stops n · %, small losses n · % (time exits ≤ 0), Sharpe (daily
returns over every calendar day of the month, × √365), max days to a new high (equity at day ends, carried in from earlier months).
"""
import datetime as dt
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
_argv, sys.argv = sys.argv, sys.argv[:3]
with __import__("contextlib").redirect_stdout(__import__("io").StringIO()):
    import dcap  # noqa: E402  (bars(), ticks(); its import runs its own report on argv[1:3] — silenced)
sys.argv = _argv

DAY = 86_400_000


def mon(ms):
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%Y-%m")


def kinds(src_bars, src_ticks):
    """kind per trade (2 = stop, 3 = time exit, 1 = take) in the same order as dcap.bars / dcap.ticks."""
    import glob

    A = np.concatenate([a for a in (np.load(f) for f in glob.glob(f"{src_bars}/*.npy")) if len(a)])
    A = A[(A[:, 0] == 0) & (A[:, 2] < dcap.Y1)]
    kb = A[:, 4].astype(int)
    rb = A[:, 7].astype(int)
    j = dcap.T.CELLS.index((200, 150, 1800))
    kt, rt = [], []
    for f in glob.glob(f"{src_ticks}/*.npz"):
        a = np.load(f)
        if "li" not in a.files:
            continue
        s = (a["li"] == 1) & (a["rank"] <= 100) & (a["kind"][:, j] >= 1)
        kt += list(a["kind"][s, j])
        rt += list(a["rank"][s])
    return kb, np.array(kt, int), rb, np.array(rt, int)


def simulate(t0, t1, nt, mode, rank, rel):
    """rank: the tie key for equal entry times (known at entry; critic third pass: not the exit time); rel: the slot / cash is free at
    t1 + rel (bars: 60 000 = the end of the exit minute; ticks: 0)."""
    """-> taken mask, pnl per trade (fraction of equity at the start of the whole run = 1), exit times."""
    n = len(t0)
    o = np.lexsort((rank, t0))
    taken = np.zeros(n, bool)
    alloc = np.zeros(n)
    pnl = np.zeros(n)
    free = 1.0
    openq = []  # (exit time, i)
    i = 0
    while i < n:
        t = t0[o[i]]
        grp = [o[k] for k in range(i, n) if t0[o[k]] == t] if mode == "B" else [o[i]]
        # exits before this moment return cash
        openq.sort()
        while openq and openq[0][0] + rel <= t:
            _, j = openq.pop(0)
            free += alloc[j] * (1 + nt[j] / 1e4)
            pnl[j] = alloc[j] * nt[j] / 1e4
        if mode == "A":
            if not openq:
                j = grp[0]
                taken[j], alloc[j], free = True, free, 0.0
                openq.append((t1[j], j))
        else:
            if free > 1e-12:
                share = free / len(grp)
                for j in grp:
                    taken[j], alloc[j] = True, share
                    openq.append((t1[j], j))
                free = 0.0
        i += len(grp)
    for _, j in openq:
        pnl[j] = alloc[j] * nt[j] / 1e4
    return taken, pnl, alloc


def table(name, t0, t1, nt, kd, mode, rank, rel):
    taken, pnl, alloc = simulate(t0, t1, nt, mode, rank, rel)
    q = taken
    days = (t1[q] // DAY).astype(np.int64)
    d0, d1 = int(t0.min() // DAY), int(t1.max() // DAY)
    alld = np.arange(d0, d1 + 1)
    dp = np.zeros(len(alld))
    np.add.at(dp, days - d0, pnl[q])
    eq = 1.0 + np.cumsum(dp)
    prev = np.concatenate([[1.0], eq[:-1]])
    ret = dp / prev
    hi, last, dd = -1.0, 0, np.zeros(len(alld), int)
    for k, v in enumerate(eq):
        if v > hi + 1e-12:
            hi, last = v, k
        dd[k] = k - last
    md = np.array([mon(int(d) * DAY) for d in alld])
    mt = np.array([mon(int(t)) for t in t1])
    pct = lambda m: pnl[m] / prev_eq[m] * 100  # noqa: E731
    # % of equity per trade, relative to equity at the trade's exit day start
    prev_eq = np.ones(len(t1))
    prev_eq[q] = prev[days - d0]
    st, sm, w = q & (kd == 2), q & (kd != 2) & (nt <= 0), q & (nt > 0)
    out = [f"**{name} — model {mode}**: trades taken {int(q.sum())} of {len(q)} (skipped {int((~q).sum())}), equity ×{eq[-1]:.3f}, "
           f"win {100 * (nt[q] > 0).mean():.0f} %, R:R {nt[w].mean() / -nt[q & (nt <= 0)].mean():.2f}, stops {int(st.sum())} · {pct(st).sum():+.1f} %, "
           f"small losses {int(sm.sum())} · {pct(sm).sum():+.1f} %, Sharpe {ret.mean() / ret.std() * np.sqrt(365):.2f}, max days to a new high {dd.max()}, "
           f"max minuses / stops in a row {runs(nt[q][np.argsort(t0[q])] <= 0)} / {runs(kd[q][np.argsort(t0[q])] == 2)}",
           "", "| month | taken | % on equity | win | stops n · % | small losses n · % | Sharpe | max days to a new high |", "|---|---|---|---|---|---|---|---|"]
    for m in sorted(set(md)):
        r = ret[md == m]
        x = q & (mt == m)
        sh = r.mean() / r.std() * np.sqrt(365) if r.std() > 0 else float("nan")
        out.append(f"| {m} | {int(x.sum())} | {(np.prod(1 + r) - 1) * 100:+.2f} | {100 * (nt[x] > 0).mean() if x.any() else 0:.0f} % | "
                   f"{int((x & st).sum())} · {pct(x & st).sum():+.2f} | {int((x & sm).sum())} · {pct(x & sm).sum():+.2f} | {sh:.1f} | {dd[md == m].max()} |")
    return "\n".join(out) + "\n"


def runs(b):
    best = cur = 0
    for v in b:
        cur = cur + 1 if v else 0
        best = max(best, cur)
    return best


def main(sb, st, out):
    import contextlib
    import io

    with contextlib.redirect_stdout(io.StringIO()):
        b, t = dcap.bars(sb), dcap.ticks(st)
    kb, kt, rb, rt = kinds(sb, st)
    txt = []
    for mode in ("A", "B"):
        txt.append(table("2025 (bars)", *b, kb, mode, rb, 60_000))
        txt.append(table("2026 (ticks, from 13 Dec 2025)", *t, kt, mode, rt, 0))
    import re

    txt = [re.sub(r"(?<![\d-])([+-]?)(\d+)\.(\d+)", lambda m: m.group(1).replace("-", "−") + m.group(2) + "," + m.group(3), x) for x in txt]
    open(out, "w").write("\n".join(txt))
    print("\n".join(txt))


if __name__ == "__main__":
    main(*sys.argv[1:4])
