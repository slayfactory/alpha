"""TK-1003: the kinds (feature bins), the rolling history of a coin, the pools. Everything here is a function of data known BEFORE the entry.
Definitions are the ones written in the pre-registration (kb/task/TK-1003/prereg.md)."""
from collections import defaultdict

import numpy as np

from lib import first_come, lines

DAYMS = 86_400_000


def add_history(rows):
    """Rolling past of a coin from the SAME cell's rows (all rows, shadow results: the engine's result of every earlier row, whether or not a pool would have taken it).
    pn90: earlier rows of the coin entered in the last 90 days (setups); ps92 / ps183 / ps365: earlier STOP rows of the coin that EXITED in the last 92 / 183 / 365 days;
    pr183, pnet183: number and Σ % of the coin's earlier rows exited in the last 183 days. Rows that exit at or after this entry are unknown at this moment."""
    by = defaultdict(list)
    for r in rows:
        by[r["sym"]].append(r)
    for v in by.values():
        for r in v:
            e = r["ent"]
            r["pn90"] = sum(1 for q in v if e - 90 * DAYMS <= q["ent"] < e)
            closed = [q for q in v if q["ext"] < e]
            for M in (92, 183, 365):
                w = [q for q in closed if q["ext"] >= e - M * DAYMS]
                r[f"ps{M}"] = sum(q["cl"] == "stop" for q in w)
                r[f"pr{M}"] = len(w)
                r[f"pnet{M}"] = sum(q["pct"] for q in w)


QUART = ("liq30", "vol30", "pre24", "rng24", "beta30")
FEATS = ("liq30", "vol30", "age", "pre24", "rng24", "fund_bps", "beta30", "pn90", "ps183", "pnet183")
LABELS = {"liq30": "liquidity (30-day median quote volume)", "vol30": "volatility (30-day median daily range)", "age": "age in the store (days)", "pre24": "move in the 24 h before the entry",
          "rng24": "24 h range before the entry", "fund_bps": "funding rate at the entry (bps)", "beta30": "beta to BTC (30 days, hourly)", "pn90": "earlier setups on the coin (90 days)",
          "ps183": "earlier stops on the coin (183 days)", "pnet183": "coin's own earlier result (183 days)"}


def edges(rows25):
    """Quartile edges of the quartile features on the 2025 trades (first-come set of K0N, 01.08–31.12.2025): fixed once, used for every period and both cells."""
    return {k: [float(x) for x in np.nanpercentile([r[k] for r in rows25 if r[k] == r[k]], [25, 50, 75])] for k in QUART}


def label(r, k, E):
    x = r[k] if k in r else float("nan")
    if k in QUART:
        if x != x:
            return "n/a"
        e = E[k]
        return "Q1" if x <= e[0] else "Q2" if x <= e[1] else "Q3" if x <= e[2] else "Q4"
    if k == "age":
        return "<90" if x < 90 else "90-179" if x < 180 else "180-364" if x < 365 else ">=365"
    if k == "fund_bps":
        return "n/a" if x != x else "<0" if x < 0 else "0-1" if x <= 1.0001 else ">1"
    if k == "pn90":
        return "0" if x == 0 else "1" if x == 1 else "2+"
    if k == "ps183":
        return "0" if x == 0 else "1+"
    if k == "pnet183":
        return "none" if r["pr183"] == 0 else "neg" if r["pnet183"] < 0 else "nonneg"
    raise KeyError(k)


def bins(k):
    return {**{q: ("Q1", "Q2", "Q3", "Q4", "n/a") for q in QUART}, "age": ("<90", "90-179", "180-364", ">=365"), "fund_bps": ("<0", "0-1", ">1", "n/a"), "pn90": ("0", "1", "2+"),
            "ps183": ("0", "1+"), "pnet183": ("none", "neg", "nonneg")}[k]


# ───────────────────────────── rolling pools (2b) ─────────────────────────────
ROLL = {
    "R1": ("≥ 1 stop of the coin in the last 92 days", lambda r: r["ps92"] >= 1),
    "R2": ("≥ 1 stop of the coin in the last 365 days", lambda r: r["ps365"] >= 1),
    "R3": ("coin's own record of the last 183 days: ≥ 2 earlier rows and Σ % < 0", lambda r: r["pr183"] >= 2 and r["pnet183"] < 0),
}


def pick_cells(rows25, E, min_n=20):
    """2a, the mechanical rule: on the 2025 first-come trades of K0N take every (feature, bin) cell with n ≥ min_n and Σ % < 0;
    A1 = the cell with the lowest Σ % (the largest gain if dropped); A2 = for each feature its lowest-Σ cell among those, all of them together."""
    cells = []
    for k in FEATS:
        for b in bins(k):
            g = [r for r in rows25 if label(r, k, E) == b and b != "n/a"]
            if len(g) >= min_n:
                s = sum(r["pct"] for r in g)
                cells.append((k, b, len(g), s))
    neg = [c for c in cells if c[3] < 0]
    A1 = [min(neg, key=lambda c: c[3])] if neg else []
    A2 = []
    for k in FEATS:
        ck = [c for c in neg if c[0] == k]
        if ck:
            A2.append(min(ck, key=lambda c: c[3]))
    return cells, A1, A2


def make_pool(cellset, E):
    keys = {(k, b) for k, b, *_ in cellset}
    fs = sorted({k for k, _ in keys})
    return lambda r: any((k, label(r, k, E)) in keys for k in fs)


def apply_pool(rows, excl):
    """(kept first-come set after dropping the excluded rows, first-come set of the excluded rows alone). A dropped row frees its slot: a later row takes it."""
    keep = [r for r in rows if not excl(r)]
    drop = [r for r in rows if excl(r)]
    return first_come(keep), first_come(drop)
