#!/usr/bin/env python3
"""TK-870 H1 causes: the tables of <dir>/rt_lots.csv written by causes.py (one row per rt lot) — slippage today, fee share, static upper bound, the maker counterfactual per (rm, rx), A1 / A2.

  /data/tk592/venv/bin/python causes_report.py <dir>
"""
from __future__ import annotations

import datetime as dt
import sys

import numpy as np
import pandas as pd

A1_END = int(dt.datetime(2026, 7, 1, tzinfo=dt.timezone.utc).timestamp() * 1000)   # A1 = 01.01–30.06, A2 = 01.07–24.11


def q(s, f):
    return float(np.nanpercentile(s, f)) if len(s) else float("nan")


def main(d):
    r = pd.read_csv(f"{d}/rt_lots.csv")
    r["a"] = np.where(r.trig_ms < A1_END, "A1", "A2")
    out = []
    P = out.append
    P(f"rt lots: {len(r)} (after a take {int(r.after_take.sum())}, before it {int((1 - r.after_take).sum())}); coins with a tick: {int((r.tick > 0).sum())}")
    P(f"trigger → fill latency, ms: median {r.lat_fill.median():.0f}, p90 {q(r.lat_fill, 90):.0f}, share ≥ 100 ms {(r.lat_fill >= 100).mean():.1%}")
    P("")
    P("| class | n | slip bps mean | median | p90 | slip ticks median | p90 | Σ slip $ | Σ taker fee $ | Σ fee saved if maker $ |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    for name, m in (("after a take", r.after_take == 1), ("before a take", r.after_take == 0), ("all", r.after_take >= 0)):
        s = r[m]
        P(f"| {name} | {len(s)} | {s.slip_bps.mean():.2f} | {s.slip_bps.median():.2f} | {q(s.slip_bps, 90):.2f} | {s.slip_ticks.median():.2f} | {q(s.slip_ticks, 90):.2f} | "
          f"{s.slip_usd.sum():.2f} | {s.fee_taker.sum():.2f} | {s.fee_saved.sum():.2f} |")
    g = r[r.tick > 0]
    nm = g[g.marketable == 0]
    P("")
    P(f"tape check: the engine exit price is reproduced by the tape rule (first exit-side trade ≥ trigger + 4 ms) in {g.base_chk.mean():.1%} of lots")
    P(f"marketable on arrival (the last trade before the order is live is already strictly through the limit → the market exit as the base): {int(g.marketable.sum())} of {len(g)} ({g.marketable.mean():.1%})")
    P(f"static upper bound (the {len(nm)} non-marketable rt lots filled AT the limit as maker, the limit = the threshold rounded down to the tick; the marketable lots Δ = 0): "
      f"slippage {nm.slip_lim_usd.sum():+.2f} $ + fee {nm.fee_saved.sum():+.2f} $ = {nm.static_gain_usd.sum():+.2f} $ ({nm.static_gain_usd.mean():+.3f} $ per lot); "
      f"A1 {nm[nm.a == 'A1'].static_gain_usd.sum():+.2f} $, A2 {nm[nm.a == 'A2'].static_gain_usd.sum():+.2f} $; of which fee saved {nm.fee_saved.sum():+.2f} $, slippage {nm.slip_lim_usd.sum():+.2f} $")
    P("")
    P("| rm | rx % | no order | marketable | fill n (share) | give-up n (share) | no result n | Σ Δ$ | fills Σ Δ$ | give-ups Σ Δ$ | give-up mean Δ$ | A1 Σ Δ$ | A2 Σ Δ$ | fill median s | give median s |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for rm in (1, 2):
        for rx in (50, 60, 100, 200, 500):
            k = f"rm{rm}_rx{rx}"
            if f"{k}_out" not in g:
                continue
            o, dd, t = g[f"{k}_out"], g[f"{k}_d"], g.get(f"{k}_t")
            f, gv = o == "fill", o == "give"
            P(f"| {rm} | {rx / 1000:g} | {int((o == 'noorder').sum())} | {int((o == 'mkt').sum())} | {int(f.sum())} ({f.mean():.1%}) | {int(gv.sum())} ({gv.mean():.1%}) | {int((o == 'end').sum())} | {dd.sum():+.2f} | "
              f"{dd[f].sum():+.2f} | {dd[gv].sum():+.2f} | {dd[gv].mean():+.3f} | {dd[g.a == 'A1'].sum():+.2f} | {dd[g.a == 'A2'].sum():+.2f} | "
              f"{t[f].median():.2f} | {t[gv].median():.2f} |")
    P("")
    P("by depth (rm 1, rx 0.1 %): " + "; ".join(
        f"{n}: fill {(s['rm1_rx100_out'] == 'fill').mean():.1%}, Σ Δ$ {s['rm1_rx100_d'].sum():+.2f}"
        for n, s in (("after a take", g[g.after_take == 1]), ("before a take", g[g.after_take == 0]))))
    txt = "\n".join(out)
    open(f"{d}/report.md", "w").write(txt + "\n")
    print(txt)


if __name__ == "__main__":
    main(sys.argv[1])
