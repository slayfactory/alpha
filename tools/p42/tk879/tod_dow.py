#!/usr/bin/env python3
"""TK-879 session add-on (owner 05.12: time of day and weekdays): per-4h-bucket and per-weekday table of the 436 base trades, $ at lev 5.

  python3 tod_dow.py <features.csv of TK-874> > tod_dow.md        (srv venv python: numpy, pandas, scipy)

Time = signal time, GMT+4 (column `sig`); weekday Mon..Sun of the same clock. Columns: n, sum $, wins n x avg, losses n x avg (non-stop), stops n x sum,
stop share, hypergeometric P of the stop count (one-sided, vs 35 / 436), A1 / A2 / F sums (A1 = 01.01-30.06, A2 = 01.07-24.11, F = 25.11+).
Post-hoc description of the same 436 trades; no test here survives a correction for the cuts looked at.
"""
import sys

import numpy as np
import pandas as pd
from scipy.stats import hypergeom

GMT4, HOUR = 4 * 3_600_000, 3_600_000
DOW = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]


def cell(g, tot_n, tot_stops):
    st = g[g.cls == "stop"]
    w = g[g.cls == "win"]
    lo = g[g.cls == "loss"]
    ns = g[g.cls != "stop"]
    p = hypergeom.sf(len(st) - 1, tot_n, tot_stops, len(g)) if len(g) else float("nan")
    avg = lambda x: f"{len(x)}·{x.usd.mean():+.1f}" if len(x) else "0"
    return (
        f"{len(g)} | {g.usd.sum():+.1f} | {g.usd.sum() / len(g):+.2f} | {avg(w)} | {avg(lo)} | {len(st)}·{st.usd.sum():+.1f} | "
        f"{100 * len(st) / len(g):.0f} % | {p:.2f} | "
        f"{g[g.period == 'A1'].usd.sum():+.1f} ({(g.period == 'A1').sum()}) | {g[g.period == 'A2'].usd.sum():+.1f} ({(g.period == 'A2').sum()}) | "
        f"{g[g.period == 'F'].usd.sum():+.1f} ({(g.period == 'F').sum()})"
    )


def table(m, key, labels, title):
    print(f"\n### {title}\n")
    print("| bucket | n | Σ $ | mean $/trade | wins n·avg | losses n·avg | stops n·Σ | stop share | P(stops) | A1 Σ (n) | A2 Σ (n) | F Σ (n) |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|")
    tn, ts = len(m), int((m.cls == "stop").sum())
    for k, lab in enumerate(labels):
        g = m[m[key] == k]
        print(f"| {lab} | {cell(g, tn, ts)} |" if len(g) else f"| {lab} | 0 | | | | | | | | | | |")
    print(f"| **all** | {cell(m, tn, ts)} |")


def main():
    m = pd.read_csv(sys.argv[1])
    m["cls"] = np.where(m["kind3"] == "stop", "stop", np.where(m["usd"] > 0, "win", "loss"))
    assert len(m) == 436 and abs(m.usd.sum() - 763.1) < 0.2, (len(m), m.usd.sum())
    t = m["sig"] + GMT4
    m["h"] = (t // HOUR) % 24
    m["b4"] = m["h"] // 4
    m["dow"] = ((t // 86_400_000) + 3) % 7  # 1970-01-01 = Thursday -> Mon = 0
    print("# TK-879 — time of day and weekday (signal time, GMT+4), 436 base trades, lev 5, $\n")
    print("Base: n 436, Σ", f"{m.usd.sum():+.1f}", "$, stops", int((m.cls == "stop").sum()), ", non-stop mean", f"{m[m.cls != 'stop'].usd.mean():+.2f}", "$.")
    table(m, "b4", [f"{4 * i:02d}–{4 * i + 4:02d}" for i in range(6)], "4-hour buckets of the signal hour (GMT+4)")
    table(m, "dow", DOW, "Weekday of the signal (GMT+4)")
    # session cut for reference: 00-04 vs rest
    s = m[m.b4 == 0]
    r = m[m.b4 != 0]
    print(f"\nSession 00–04 vs rest: {len(s)} trades Σ {s.usd.sum():+.1f} $ ({s.usd.mean():+.2f}/trade) vs {len(r)} trades Σ {r.usd.sum():+.1f} $ ({r.usd.mean():+.2f}/trade).")


if __name__ == "__main__":
    main()
