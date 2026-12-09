#!/usr/bin/env python3
"""TK-973: per-line statistics of the cell outcomes written by tk973.py events.

  python3 report.py grid <npz dir> <out.csv>        every (coin, definition, direction, period, cell) → one row of the prereg stats
  python3 report.py months <npz> <def> <dir> <T> <S> <H> <period>   monthly table of one line (markdown)
Periods: tick = 12.12.2025–07.12.2026 exact prints; tick250 = same, entry 250 ms after the break print; bar = 01.01–11.12.2025 minute
bars; calbar = the bar method on the tick-era events (calibration). dir: L / S / B (both, one account, trades in entry order).
"""
import collections
import datetime as dt
import glob
import math
import os
import sys

import numpy as np

EXIT_TAKE, EXIT_STOP, EXIT_TIME = 1, 2, 3
PERIODS = {"tick": (dt.date(2025, 12, 12), dt.date(2026, 12, 7)), "bar": (dt.date(2025, 1, 1), dt.date(2025, 12, 11))}


def load(path):
    z = np.load(path)
    return {k: z[k] for k in z.files}


FEES = {"vip0": (5.0, 2.0), "vip9": (1.7, 0.0)}   # (taker, maker) bps, Binance USDT-M; outcomes are stored at VIP 0


def trades(z, di, dr, period, ci, fee="vip0"):
    """→ arrays (te ms, net bps, kind) of one line, entry-time order; net re-priced to the fee tier (gross = stored net + VIP 0 fees)."""
    ev = z["ev"]
    m = ev[:, 0] == di
    if dr != 0:
        m &= ev[:, 1] == dr
    if period in ("tick", "tick250", "calbar"):
        m &= ev[:, 2] == 1
        src = {"tick": z["res"][:, 0], "tick250": z["res"][:, 1], "calbar": z["cal"]}[period]
    else:
        m &= ev[:, 2] == 0
        src = z["res"][:, 0]
    idx = np.nonzero(m)[0]
    r = src[idx, ci]
    ok = ~np.isnan(r[:, 1])
    idx, r = idx[ok], r[ok]
    o = np.argsort(ev[idx, 3], kind="stable")
    net, kind = r[o, 1].copy(), r[o, 0]
    if fee != "vip0":
        (t0, m0), (t1, m1) = FEES["vip0"], FEES[fee]
        tk = kind == EXIT_TAKE
        net[tk] += (t0 + m0) - (t1 + m1)
        net[~tk] += 2 * t0 - 2 * t1
    return ev[idx, 3][o], net, kind


def month_of(ms):
    d = dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc)
    return f"{d.year}-{d.month:02d}"


def months_between(a, b):
    out, y, m = [], a.year, a.month
    while (y, m) <= (b.year, b.month):
        out.append(f"{y}-{m:02d}")
        y, m = (y + 1, 1) if m == 12 else (y, m + 1)
    return out


def run_len(flags):
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def stats(te, net, kind, period):
    p = "bar" if period == "bar" else "tick"
    a, b = PERIODS[p]
    ms = months_between(a, b)
    by = collections.defaultdict(list)
    for t, x, k in zip(te, net, kind):
        by[month_of(t)].append((x, k))
    mon = []
    for mo in ms:
        v = by.get(mo, [])
        x = np.array([q[0] for q in v]) if v else np.zeros(0)
        k = np.array([q[1] for q in v]) if v else np.zeros(0)
        pct = (np.prod(1 + x / 1e4) - 1) * 100 if len(x) else 0.0
        mon.append(dict(month=mo, n=len(x), wr=(x > 0).mean() * 100 if len(x) else float("nan"), bps=x.sum(), pct=pct,
                        stops=int((k == EXIT_STOP).sum()), stops_bps=x[k == EXIT_STOP].sum(),
                        small=int(((k == EXIT_TIME) & (x < 0)).sum()), small_bps=x[(k == EXIT_TIME) & (x < 0)].sum()))
    pcts = np.array([m["pct"] for m in mon])
    eq = np.cumprod(1 + net / 1e4) if len(net) else np.zeros(0)
    t0 = dt.datetime(a.year, a.month, a.day, tzinfo=dt.timezone.utc).timestamp() * 1000
    t1 = (dt.datetime(b.year, b.month, b.day, tzinfo=dt.timezone.utc).timestamp() + 86400) * 1000
    hi, last_hi, gap = 1.0, t0, 0.0
    for t, e in zip(te, eq):
        if e > hi:
            gap = max(gap, (t - last_hi) / 864e5)
            hi, last_hi = e, t
    gap = max(gap, (t1 - last_hi) / 864e5)
    wins, losses = net[net > 0], net[net < 0]
    sd = pcts.std(ddof=1) if len(pcts) > 1 else float("nan")
    return dict(n=len(net), wr=(net > 0).mean() * 100 if len(net) else float("nan"), bps=net.sum(),
                mean_bps=net.mean() if len(net) else float("nan"),
                total_pct=(eq[-1] - 1) * 100 if len(eq) else 0.0, months=len(ms), months_pos=int((pcts > 0).sum()),
                months_neg=int((pcts < 0).sum()), m_mean=pcts.mean(), m_sd=sd,
                sharpe=pcts.mean() / sd * math.sqrt(12) if sd and sd > 0 else float("nan"),
                perehai_days=gap, worst=net.min() if len(net) else float("nan"), loss_row=run_len(net < 0),
                stop_row=run_len(kind == EXIT_STOP), stops=int((kind == EXIT_STOP).sum()), stops_bps=net[kind == EXIT_STOP].sum(),
                small=int(((kind == EXIT_TIME) & (net < 0)).sum()), small_bps=net[(kind == EXIT_TIME) & (net < 0)].sum(),
                takes=int((kind == EXIT_TAKE).sum()), rr=wins.mean() / -losses.mean() if len(wins) and len(losses) else float("nan"),
                avg_win=wins.mean() if len(wins) else float("nan"), avg_loss=losses.mean() if len(losses) else float("nan"),
                n_win=len(wins), n_loss=len(losses)), mon


COLS = ["sym", "def", "dir", "period", "fee", "T", "S", "H", "n", "wr", "bps", "mean_bps", "total_pct", "months", "months_pos", "months_neg", "m_mean",
        "m_sd", "sharpe", "perehai_days", "worst", "loss_row", "stop_row", "stops", "stops_bps", "small", "small_bps", "takes", "rr",
        "avg_win", "avg_loss", "n_win", "n_loss"]
RUNS = [("tick", "vip0"), ("tick250", "vip0"), ("calbar", "vip0"), ("bar", "vip0"), ("tick", "vip9"), ("bar", "vip9")]


def cmd_grid(d, out, only=None):
    with open(out, "w") as fo:
        fo.write(",".join(COLS) + "\n")
        for f in ([f"{d}/{only}.npz"] if only else sorted(glob.glob(f"{d}/*.npz"))):
            sym = os.path.basename(f)[:-4]
            z = load(f)
            for di, dn in enumerate(z["defs"]):
                for dr, dl in ((1, "L"), (-1, "S"), (0, "B")):
                    for period, fee in RUNS:
                        for ci, (T, S, H) in enumerate(z["cells_def"]):
                            s, _ = stats(*trades(z, di, dr, period, ci, fee), period)
                            row = [sym, dn, dl, period, fee, T, S, H] + [s[c] for c in COLS[8:]]
                            fo.write(",".join(f"{v:.4g}" if isinstance(v, float) else str(v) for v in row) + "\n")


def cmd_months(path, dn, dl, T, S, H, period):
    z = load(path)
    di = list(z["defs"]).index(dn)
    ci = [tuple(c) for c in z["cells_def"]].index((int(T), int(S), int(H)))
    s, mon = stats(*trades(z, di, {"L": 1, "S": -1, "B": 0}[dl], period, ci), period)
    print("| month | n | win % | net bps | % unlev. | stops n · bps | small losses n · bps |")
    print("|---|---|---|---|---|---|---|")
    for m in mon:
        print(f"| {m['month']} | {m['n']} | {m['wr']:.0f} | {m['bps']:+.0f} | {m['pct']:+.2f} | {m['stops']} · {m['stops_bps']:+.0f} | {m['small']} · {m['small_bps']:+.0f} |")
    print(s)


if __name__ == "__main__":
    if sys.argv[1] == "grid":
        cmd_grid(sys.argv[2], sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else None)
    elif sys.argv[1] == "months":
        cmd_months(*sys.argv[2:9])
