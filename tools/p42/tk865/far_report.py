#!/usr/bin/env python3
"""TK-865 phase 2 report: tables from farsim.py output.

  python far_report.py <dir> gate            the simulator against the engine's base exits (lots without takes)
  python far_report.py <dir> grid [F % of the lot, default 50]   Δ$ of the far part per rule set (lev 5), months, without the best trade
  python far_report.py <dir> placebo         the same far take / stop at shifted entry times (±12 / ±24 h) — drift control
Money: engine $ × 5 (lev 5). Δ = far part (F % of the lot, within the base final leg) under the far rules minus the same part under the base exit.
"""
from __future__ import annotations

import sys

import numpy as np
import pandas as pd

FEE_T, FEE_M, REFUND = 3.5e-4, 1.4e-4, 0.9
LEV = 5.0


def gate(d):
    r = pd.read_csv(f"{d}/far_gate.csv")
    r = r[r.takes == 0]
    r["dbps"] = (r.far_px - r.exit_px) / r.exit_px * 1e4
    r["dt"] = (r.far_ms - r.exit_ms) / 1000.0
    ok_kind = ((r.kind == "rt") & (r.kind_far == "rt")) | ((r.kind == "stop") & (r.kind_far == "stop"))
    print(f"lots without takes: {len(r)}; same exit kind {ok_kind.sum()} ({ok_kind.mean() * 100:.1f} %)")
    s = r[ok_kind]
    print(f"same kind: |Δt| ≤ 1 s {(s.dt.abs() <= 1).mean() * 100:.1f} %, ≤ 10 s {(s.dt.abs() <= 10).mean() * 100:.1f} %; |Δpx| ≤ 2 bp {(s.dbps.abs() <= 2).mean() * 100:.1f} %, ≤ 10 bp {(s.dbps.abs() <= 10).mean() * 100:.1f} %; mean Δpx {s.dbps.mean():+.2f} bp")
    print("kinds engine → sim: " + ", ".join(f"{a}→{b} {n}" for (a, b), n in r.groupby(["kind", "kind_far"]).size().items()))
    f = np.minimum(0.5 * r.N, r.exit_sz)
    dd = f * (r.exit_px - r.far_px) / r.e_px
    print(f"Σ of the exit-price difference over these lots (far part 50 %, engine $): {dd.sum():+.3f} (lev 5: {dd.sum() * LEV:+.2f})")


def grid(d, F=50.0, sfx="grid"):
    F = F / 100.0
    r = pd.read_csv(f"{d}/far_{sfx}.csv")
    g = pd.read_csv(f"{d}/grid_{sfx}.csv")
    r["f"] = np.minimum(F * r.N, r.exit_sz)
    fee_far = np.where(r.kind_far == "x", FEE_M, FEE_T)
    r["dl"] = r.f * ((r.exit_px - r.far_px) / r.e_px + REFUND * (FEE_T - fee_far))
    out = []
    for ci, c in g.iterrows():
        s = r[r.cfg == ci]
        mt = s.groupby("trade").agg(dl=("dl", "sum"), month=("month", "first"))
        mm = mt.groupby("month").dl.sum()
        reach = (s.kind_far == "x").mean() * 100
        out.append(dict(cfg=ci, name=c["name"], X=c.X, d_usd=s.dl.sum() * LEV, months=f"{(mm > 0).sum()}+/{(mm < 0).sum()}−", no_best=(mt.dl.sum() - mt.dl.max()) * LEV, best=mt.dl.max() * LEV,
                        reach=reach, stop=(s.kind_far == "stop").mean() * 100, trail=(s.kind_far == "trail").mean() * 100, rt=(s.kind_far == "rt").mean() * 100,
                        timek=((s.kind_far == "time") | (s.kind_far == "stall")).mean() * 100, be=(s.kind_far == "be").mean() * 100, end=(s.kind_far == "end").mean() * 100,
                        hold_min=s.far_s.median() / 60, win=int((s.dl > 0).sum()), loss=int((s.dl < 0).sum())))
    o = pd.DataFrame(out)
    print(f"far part = {F * 100:.0f} % of the lot, Δ$ at lev 5 vs the base final leg; {len(r.trade.unique())} trades, {len(r) // len(g)} lots; {len(g)} rule sets\n")
    print("| # | rule set | Δ$ | months | w/o best trade | best trade | X reached % | stop % | trail % | rt % | time/stall % | be % | end % | median hold, min | lots Δ>0 / Δ<0 |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for _, x in o.iterrows():
        print(f"| {x.cfg} | {x['name']} | {x.d_usd:+.1f} | {x.months} | {x.no_best:+.1f} | {x.best:+.1f} | {x.reach:.1f} | {x.stop:.1f} | {x.trail:.1f} | {x.rt:.1f} | {x.timek:.1f} | {x.be:.1f} | {x.end:.1f} | {x.hold_min:.1f} | {x.win} / {x.loss} |")
    o.to_csv(f"{d}/{sfx}_summary.csv", index=False)


def placebo(d):
    p = pd.read_csv(f"{d}/placebo.csv")
    r = pd.read_csv(f"{d}/far_grid.csv")
    g = pd.read_csv(f"{d}/grid_grid.csv")
    print("Far take X before the +2.5 % stop (no return rule, 24 h), per lot start: real signal entry vs the same coin at shifted times (placebo)\n")
    print("| X NATR | real: reach % | real: mean gross % | placebo −24 h | −12 h | +12 h | +24 h  (reach % / mean gross %) |\n|---|---|---|---|---|---|---|")
    for X in (5.0, 10.0, 15.0, 20.0):
        ci = g[(g.X == X) & (g.rf < 0) & (g.a == 0) & (g["T"] == 0) & (g.tau == 0) & (g.be == 0)].cfg.iloc[0]
        s = r[r.cfg == ci]
        reach = (s.kind_far == "x").mean() * 100
        gm = ((1 - s.far_px / s.e_px) * 100).mean()
        cells = []
        for sh in (-24, -12, 12, 24):
            q = p[(p.X == X) & (p["shift"] == sh)]
            cells.append(f"{(q.kind == 'x').mean() * 100:.1f} / {q.gross.mean() * 100:+.3f}")
        print(f"| {X:g} | {reach:.1f} | {gm:+.3f} | " + " | ".join(cells) + " |")


if __name__ == "__main__":
    d, m = sys.argv[1], sys.argv[2]
    {"gate": gate, "grid": lambda d: grid(d, float(sys.argv[3]) if len(sys.argv) > 3 else 50.0, sys.argv[4] if len(sys.argv) > 4 else "grid"), "placebo": placebo}[m](d)
