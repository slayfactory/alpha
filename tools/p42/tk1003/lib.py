"""TK-1003 shared helpers: rows of the two base cells, first-come set, periods, the metric block (three cost lines, months, перехай)."""
import csv
import datetime as dt
import math

import numpy as np

CELLS = ("K0N", "K5N")
LAST = {"K0N": "2026-12-10", "K5N": "2026-12-08"}          # last entry day each cell's rows hold
PERIODS = (("2025", "2025-08-01", "2025-12-31"), ("2026", "2026-01-01", "2026-12-10"), ("2026 to 13.11", "2026-01-01", "2026-11-13"), ("14.11-10.12", "2026-11-14", "2026-12-10"))
DAY = 30.4375


def load(path):
    out = []
    for r in csv.DictReader(open(path, encoding="utf-8")):
        for k in ("pnl", "pct", "hold_min", "liq30", "vol30", "age", "pre1", "pre4", "pre24", "rng24", "pos24", "fund_bps", "beta30"):
            r[k] = float(r[k]) if r[k] != "" else float("nan")
        for k in ("sig", "ent", "ext", "fc", "age_floor"):
            r[k] = int(r[k])
        r["mo"] = r["day"][:7]
        out.append(r)
    out.sort(key=lambda r: (r["ent"], r["sym"]))
    return out


def first_come(rows):
    """Rows (sorted by entry, sym) → the one-position set: a row is kept when it enters at or after the exit of the last kept one (ev_tape / TK-983 rule)."""
    out, busy = [], -1
    for r in sorted(rows, key=lambda r: (r["ent"], r["sym"])):
        if r["ent"] >= busy:
            out.append(r)
            busy = r["ext"]
    return out


def inp(rows, lo, hi):
    return [r for r in rows if lo <= r["day"] <= hi]


def ndays(lo, hi, cell=None):
    if cell is not None:
        hi = min(hi, LAST[cell])
    return (dt.date.fromisoformat(hi) - dt.date.fromisoformat(lo)).days + 1


def lines(rows):
    """stops, small minuses, wins as (n, Σ %), net, n."""
    o = {}
    for c in ("stop", "small", "win"):
        v = [r["pct"] for r in rows if r["cl"] == c]
        o[c] = (len(v), float(sum(v)))
    o["n"] = len(rows)
    o["net"] = float(sum(r["pct"] for r in rows))
    return o


def pp_month(x, lo, hi, cell):
    return x / (ndays(lo, hi, cell) / DAY)


def months_of(lo, hi, cell):
    d0, d1 = dt.date.fromisoformat(lo), dt.date.fromisoformat(min(hi, LAST[cell]))
    out, d = [], dt.date(d0.year, d0.month, 1)
    while d <= d1:
        out.append(d.isoformat()[:7])
        d = dt.date(d.year + (d.month == 12), d.month % 12 + 1, 1)
    return out


def rehigh(rows, lo, hi, cell):
    """Days of the longest stretch without a new high of the cumulative Σ % (entry day), incl. the open tail at the end of the window."""
    d0 = dt.date.fromisoformat(lo)
    n = ndays(lo, hi, cell)
    day = np.zeros(n)
    for r in rows:
        day[(dt.date.fromisoformat(r["day"]) - d0).days] += r["pct"]
    cum = np.cumsum(day)
    best, last, hi_v = 0, -1, 0.0
    longest = 0
    for i in range(n):
        if cum[i] > hi_v + 1e-12:
            hi_v, last = float(cum[i]), i
        longest = max(longest, i - last)
    return longest


def key_metrics(rows, lo, hi, cell):
    """Window metrics of a first-come set: three lines, net, pp a month, worst month, months ≥ 3 %, stops a month, win rate, перехай (days)."""
    g = inp(rows, lo, hi)
    ln = lines(g)
    ms = months_of(lo, hi, cell)
    mv = {m: 0.0 for m in ms}
    for r in g:
        mv[r["mo"]] += r["pct"]
    ln["months"] = mv
    ln["pp"] = pp_month(ln["net"], lo, hi, cell)
    ln["worst"] = min(mv.values()) if mv else float("nan")
    ln["ge3"] = sum(v >= 3.0 for v in mv.values())
    ln["stops_mo"] = ln["stop"][0] / (ndays(lo, hi, cell) / DAY)
    ln["win_rate"] = ln["win"][0] / ln["n"] * 100 if ln["n"] else float("nan")
    ln["rehigh"] = rehigh(g, lo, hi, cell)
    return ln


def fc(x, d=2, sign=True):
    if x is None or (isinstance(x, float) and not math.isfinite(x)):
        return "—"
    s = f"{x:+.{d}f}" if sign else f"{x:.{d}f}"
    return s.replace(".", ",")


def cost_cells(ln):
    return " | ".join(f"{ln[c][0]} · {fc(ln[c][1])}" for c in ("stop", "small", "win"))
