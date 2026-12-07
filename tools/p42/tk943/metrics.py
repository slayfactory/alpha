"""TK-943: the owner's key metrics (07.12, В-263) for a trade line — per year and per month: stops n · $, small minuses n · $, wins n · $,
Σ $, new P&L highs n, longest days without a new high (on the year's curve of closes, trades in time order)."""
import datetime as dt
import random

import numpy as np

DAY = 86_400_000


def kind(out):
    return {"stop": "stop", "loss": "small", "win": "win"}[out]


def curve(tr):
    """tr = list of dict(t, pnl, out) in time order -> (new highs n, longest days without a new high, max drawdown $)."""
    eq = hi = 0.0
    hi_t = None
    longest = dd = 0.0
    nh = 0
    t0 = tr[0]["t"] if tr else 0
    for e in tr:
        eq += e["pnl"]
        if eq > hi + 1e-9:
            longest = max(longest, (e["t"] - (hi_t if hi_t is not None else t0)) / DAY)
            hi, hi_t = eq, e["t"]
            nh += 1
        dd = max(dd, hi - eq)
    if tr:
        longest = max(longest, (tr[-1]["t"] - (hi_t if hi_t is not None else t0)) / DAY)
    return nh, longest, dd


def lines(tr):
    d = {}
    for k in ("stop", "small", "win"):
        x = [e["pnl"] for e in tr if kind(e["out"]) == k]
        d[k] = (len(x), sum(x))
    d["sum"] = sum(e["pnl"] for e in tr)
    d["n"] = len(tr)
    return d


def month(t):
    return dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc).strftime("%Y-%m")


def table(base, alt, title_a="base", title_b="model"):
    """markdown rows per month + year: stops / small / wins n ($) and new highs, base -> alt (both lists of trades of one year)."""
    base, alt = sorted(base, key=lambda e: e["t"]), sorted(alt, key=lambda e: e["t"])
    rows = ["| month | stops n ($) | small minuses n ($) | wins n ($) | Σ $ | new highs | longest days w/o high |", "|---|---|---|---|---|---|---|"]

    def cell(a, b, k):
        return f"{a[k][0]} → {b[k][0]} ({a[k][1]:+.0f} → {b[k][1]:+.0f})"

    hb = highs_by_month(base)
    ha = highs_by_month(alt)
    for m in sorted({month(e["t"]) for e in base} | {month(e["t"]) for e in alt}):
        a = lines([e for e in base if month(e["t"]) == m])
        b = lines([e for e in alt if month(e["t"]) == m])
        rows.append(f"| {m} | {cell(a, b, 'stop')} | {cell(a, b, 'small')} | {cell(a, b, 'win')} | {a['sum']:+.0f} → {b['sum']:+.0f} | "
                    f"{hb.get(m, 0)} → {ha.get(m, 0)} | |")
    a, b = lines(base), lines(alt)
    na, la, da = curve(base)
    nb, lb, db = curve(alt)
    rows.append(f"| **year** | {cell(a, b, 'stop')} | {cell(a, b, 'small')} | {cell(a, b, 'win')} | **{a['sum']:+.0f} → {b['sum']:+.0f}** | "
                f"**{na} → {nb}** | **{la:.0f} → {lb:.0f}** (dd {da:.0f} → {db:.0f} $) |")
    return rows


def highs_by_month(tr):
    eq = hi = 0.0
    out = {}
    for e in tr:
        eq += e["pnl"]
        if eq > hi + 1e-9:
            hi = eq
            out[month(e["t"])] = out.get(month(e["t"]), 0) + 1
    return out


def random_pct(pool, n, value, fn, reps=2000, seed=943):
    """percentile of `value` among `reps` random n-subsets of `pool` scored by fn(subset)."""
    if n == 0 or n > len(pool):
        return None
    rng = random.Random(seed)
    v = np.array([fn(rng.sample(pool, n)) for _ in range(reps)])
    return 100.0 * float((v < value).mean() + 0.5 * (v == value).mean()), float(np.percentile(v, 95))
