#!/usr/bin/env python3
"""TK-873: report of the static breakeven bound — be_lots.csv (be_static.py) + the base lot table /data/tk865/dis/lots.csv.

  /data/tk592/venv/bin/python be_report.py [/data/tk873/static] > static.md
Money: engine $ × 5 (lev 5).
"""
import os
import sys

import pandas as pd

ST = sys.argv[1] if len(sys.argv) > 1 else "/data/tk873/static"
LOTS = os.environ.get("LOTS", "/data/tk865/dis/lots.csv")
L = 5.0
d = pd.read_csv(f"{ST}/be_lots.csv")
lots = pd.read_csv(LOTS)
P = print

s = lots[lots.kind == "stop"]
P("## Stops of the base: were they in profit first, did a take fill\n")
P(f"Stop lots {len(s)} of {len(lots)}, stop trades {s.trade.nunique()}, Σ net ×5 = {s.net.sum() * L:+.1f} $ (avg {s.net.mean() * L:+.2f} $ per lot).")
P(f"Takes filled before the stop: {int((s.takes > 0).sum())} lots (take 1 sits ≥ 1 NATR below the entry; max MPP before the stop = {s.mfe_life_pct.max():.3f} % = {(s.mfe_life_pct / s.natr_pct).max():.2f} NATR).")
P("MPP before the stop (price move in favour, % of the frame entry price): " + ", ".join(f"≥ {x:g} %: {int((s.mfe_life_pct >= x).sum())}" for x in (0.0001, 0.05, 0.1, 0.15, 0.2, 0.3)) + f" of {len(s)} lots; median {s.mfe_life_pct.median():.3f} %, mean {s.mfe_life_pct.mean():.3f} %.")
n_ = s.mfe_life_pct / s.natr_pct
P("In NATR: " + ", ".join(f"≥ {x:g}: {int((n_ >= x).sum())}" for x in (0.05, 0.1, 0.2, 0.3, 0.5, 1.0)) + f"; median {n_.median():.2f}, max {n_.max():.2f}.")
P(f"The stop distance is 2.5 % ({(2.5 / s.natr_pct).median():.1f} NATR median); the largest MPP before a stop is {s.mfe_life_pct.max() / 2.5:.2f} of it (R).")
P(f"Time from entry to the stop: median {s.t_end_s.median():.0f} s, min {s.t_end_s.min():.0f} s, max {s.t_end_s.max():.0f} s.\n")

P("## Static first-order bound per rule (lot level, no portfolio effect)\n")
P("Arm = the stop moves to the lot's entry price; exit = first tape trade ≥ entry price after arming, before the base exit. Δ = variant lot net − base lot net, ×5.\n")
P("| rule | lots armed (stops armed) | lots stopped at breakeven | stops saved n · Σ Δ $ | non-stop lots cut n · Σ Δ $ (worse n · $ / better n · $) | total Δ $ |")
P("|---|---|---|---|---|---|")
for r, g in d.groupby("rule", sort=False):
    a = g[g.armed == 1]
    t = g[g.trig == 1]
    st = t[t.kind == "stop"]
    w = t[t.kind != "stop"]
    worse, better = w[w.delta < 0], w[w.delta > 0]
    sa = int(((g.kind == "stop") & (g.armed == 1)).sum())
    P(f"| {r} | {len(a)} ({sa} of {int((g.kind == 'stop').sum())}) | {len(t)} | {len(st)} · {st.delta.sum() * L:+.1f} | {len(w)} · {w.delta.sum() * L:+.1f} ({len(worse)} · {worse.delta.sum() * L:+.1f} / {len(better)} · {better.delta.sum() * L:+.1f}) | {t.delta.sum() * L:+.1f} |")
P("")
P("Base: Σ lot net ×5 = " + f"{lots.net.sum() * L:+.1f} $ over {len(lots)} lots. Rules t1 / t2 = engine `bm=0` / `bm=2` (take 1 / take 2 filled); mXX = hypothetical «MPP ≥ XX %» (no such key).")
