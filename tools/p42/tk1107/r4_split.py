#!/usr/bin/env python3
"""TK-1107 R4: where E+Delta - E sits, by leg class, by vessel and by month; the 2 500 $ size premium; the lot-notional pp-per-bp scale (D6).

  r4_split.py <legsdir> <trades-p1.jsonl> <out.md>

Money: % of the deposit S (500 or 2500, position = deposit, no leverage), fee Bybit VIP 3 as in the engine, engine fills (E) and E+Delta (zero delay, no impact, the TK-989 line).
pp a month of a year = the year's Sigma / (S x months in the window) x 100, months 5 (2025 Aug-Dec) / 11 (2026 Jan-Nov): the TK-989 unit, printed beside the month rows, never alone.
"""
import sys

import numpy as np
import pandas as pd

import lib1107 as L
from lib1107 import CELLS, CLS, SIZES


def main(legsdir, trades, out):
    c, delta = L.delta_legs(legsdir)
    tr = L.load_trades(trades)
    d = L.trade_lines(tr, c)
    P_ = []
    P = P_.append
    P("# TK-1107 R4 — where the fill difference E+Δ − E sits (stored TK-989 legs, rebuilt with the TK-989 code)\n")
    P("Seen data, not pre-registered: direction only. Unit: % of the deposit S (position = deposit, no leverage), fee Bybit VIP 3 (maker 1.4 / taker 3.5 bps a leg) as the engine applies it; engine fills E; "
      "E+Δ = our order at zero delay and no impact (the true line is at or below it on return exits). Window 01.08.2025–30.11.2026 (T: 628 K0N+e trades, 596 with legs; legs-uncovered trades stay at E). "
      "«pp a month» of a year = Σ of the year ÷ (S × months) × 100, months 5 (2025 Aug–Dec) / 11 (2026 Jan–Nov), printed next to the month rows; it is a sum ÷ a count, not a statement about a typical month.\n")
    P("## 0. Gate: the rebuilt levels equal the TK-989 print\n")
    P("| cell | S | 2025 E | 2025 E+Δ | 2026 E | 2026 E+Δ | TK-989 printed (2025 / 2026 E+Δ) |")
    P("|---|---|---|---|---|---|---|")
    printed = {("K0N+e", 500): "2.55 / 2.38", ("K0N+e", 2500): "1.22 / 1.35", ("K5N+e", 500): "3.20 / 3.17", ("K5N+e", 2500): "2.04 / 2.33"}
    for cell, S, v in L.check_levels(d):
        P(f"| {cell} | {S} | {v[0][1]:.2f} | {v[0][2]:.2f} | {v[1][1]:.2f} | {v[1][2]:.2f} | {printed[(cell, S)]} |")

    P("\n## 1. Δ by leg class (the exit class and the two entry legs), pp a month of the year, with the legs behind it\n")
    P("Δ$ of a class = Σ over its legs of Δ_bps(class, S, era) × leg notional ÷ 1e4 (TK-989 round 3 item 3); + = E+Δ higher than E. Legs = legs of the cell's covered trades.\n")
    P("| cell | S | year | trades (cov.) | Δ total | e1 (n) | e2 (n) | e12 (n) | rt (n) | trail (n) | stop (n) |")
    P("|---|---|---|---|---|---|---|---|---|---|---|")
    legkey = c.assign(cellsets=[None] * len(c))
    cellkeys = {cell: {k for k, v in tr.items() if cell in v["cells"]} for cell in CELLS}
    c["key"] = list(zip(c.sym, c.sig.astype(int)))
    for cell in CELLS:
        for S in SIZES:
            for yr in ("2025", "2026"):
                g = d[(d["size"] == S) & d.cells.map(lambda x: cell in x) & (d.yr == yr)]
                cc = c[(c["size"] == S) & c.key.isin(cellkeys[cell]) & (c.year == yr)]
                cells_ = []
                for cl in CLS:
                    x = cc[cc.cls == cl]
                    cells_.append(f"{x.d_usd.sum() / (S * L.MONTHS_N[yr]) * 100:+.3f} ({len(x)})")
                P(f"| {cell} | {S} | {yr} | {len(g)} ({int(g.covered.sum())}) | {g.D.sum() / (S * L.MONTHS_N[yr]) * 100:+.2f} | " + " | ".join(cells_) + " |")

    P("\n### 1b. The same Δ over the 16 buckets (Σ 2025 + Σ 2026) ÷ (S × 16), and without its 10 best changed trades (the 10 trades with the largest Δ$; changed = a trade with legs)\n")
    P("| cell | S | Δ total ÷ 16 | rt | trail | stop | entry legs (e1+e2+e12) | changed trades | Δ total ÷ 16 without the 10 best | the 10 best changed trades alone |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    for cell in CELLS:
        for S in SIZES:
            g = d[(d["size"] == S) & d.cells.map(lambda x: cell in x)]
            ch = g[g.covered]
            tot = g.D.sum() / (S * 16) * 100
            byc = {cl: g["D_" + cl].sum() / (S * 16) * 100 for cl in CLS}
            ent = byc["e1"] + byc["e2"] + byc["e12"]
            wo = L.sum_wo_best(list(ch.D)) / (S * 16) * 100
            P(f"| {cell} | {S} | {tot:+.3f} | {byc['rt']:+.3f} | {byc['trail']:+.3f} | {byc['stop']:+.3f} | {ent:+.3f} | {len(ch)} | {wo:+.3f} | {tot - wo:+.3f} |")
    P("\n## 2. The weights: pp a month for 1 bp on a class of legs (lot-notional weighted) — settles D6\n")
    P("pp per bp = Σ leg notional ÷ (S × months) × 0.01: what 1 bp worse (better) on every leg of the class costs (earns) in the unit of the year. "
      "Entry legs = e1 + e2 + e12, exit legs = rt + trail + stop. «16 buckets» = (Σ 2025 + Σ 2026) ÷ 16 × 0.01, the plan's unit. Legs per trade beside (leg-count weights).\n")
    P("| cell | S | year | trades | notional of entry legs, share of S per trade | pp per bp entry legs | pp per bp exit legs | pp per bp all legs | legs per trade | TK-989 printed scale (all legs, pooled cells) |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    scale989 = {(500, "2025"): 0.691, (500, "2026"): 0.497, (2500, "2025"): 0.691, (2500, "2026"): 0.497}
    for cell in CELLS:
        for S in SIZES:
            for yr in ("2025", "2026"):
                g = d[(d["size"] == S) & d.cells.map(lambda x: cell in x) & (d.yr == yr)]
                cc = c[(c["size"] == S) & c.key.isin(cellkeys[cell]) & (c.year == yr)]
                ent = cc[cc.cls.isin(["e1", "e2", "e12"])].n_usd.sum()
                ex = cc[cc.cls.isin(["rt", "trail", "stop"])].n_usd.sum()
                den = S * L.MONTHS_N[yr]
                ncov = max(int(g.covered.sum()), 1)
                P(f"| {cell} | {S} | {yr} | {len(g)} | {ent / ncov / S * 100:.0f} % | {ent / den * 0.01:.3f} | {ex / den * 0.01:.3f} | {(ent + ex) / den * 0.01:.3f} | {len(cc) / ncov:.2f} | {scale989[(S, yr)]:.3f} |")
    P("\n| cell | S | 16 buckets: entry legs | exit legs | all legs |  SM-11 scale (615 trades ÷ 16 × 1 bp) | R1 scale (50 % × TK-989 0.50 … 0.69) |")
    P("|---|---|---|---|---|---|---|")
    for cell in CELLS:
        for S in SIZES:
            sc = {}
            for nm, cls_ in (("ent", ["e1", "e2", "e12"]), ("ex", ["rt", "trail", "stop"])):
                tot = 0.0
                for yr in ("2025", "2026"):
                    cc = c[(c["size"] == S) & c.key.isin(cellkeys[cell]) & (c.year == yr) & c.cls.isin(cls_)]
                    tot += cc.n_usd.sum() / S
                sc[nm] = tot / 16 * 0.01
            P(f"| {cell} | {S} | {sc['ent']:.3f} | {sc['ex']:.3f} | {sc['ent'] + sc['ex']:.3f} | 0.384 | 0.25 … 0.345 |")
    P("\nD6 reading: with lot-notional weights, 1 bp on every entry leg is worth the «16 buckets» entry figure above (the second lot e2 fills in part of the trades, so the entry notional is below one deposit per trade, see the share column); "
      "SM-11's 0.384 assumes one full-deposit entry leg per trade, R1's 0.25 … 0.345 takes half of all legs at TK-989's pooled scale. The figure above is the single one to use for 1 bp on the entry side; the exit side has its own.\n")

    P("\n## 3. Δ by the trade's vessel (stops / small minuses / wins), with the trade counts\n")
    P("The vessel is the trade's own result on E (stop = kind stop; small minus = negative non-stop; win = positive). Δ$ of a trade = all its legs.\n")
    P("| cell | S | year | stops n · E% · Δpp | small minuses n · E% · Δpp | wins n · E% · Δpp | all n · E% · Δpp |")
    P("|---|---|---|---|---|---|---|")
    for cell in CELLS:
        for S in SIZES:
            for yr in ("2025", "2026"):
                g = d[(d["size"] == S) & d.cells.map(lambda x: cell in x) & (d.yr == yr)]
                den = S * L.MONTHS_N[yr] / 100
                row = []
                for v in ("stop", "small", "win"):
                    x = g[g.vessel == v]
                    row.append(f"{len(x)} · {x.E.sum() / den:+.2f} · {x.D.sum() / den:+.3f}")
                row.append(f"{len(g)} · {g.E.sum() / den:+.2f} · {g.D.sum() / den:+.3f}")
                P(f"| {cell} | {S} | {yr} | " + " | ".join(row) + " |")

    P("\n## 4. The 2 500 $ size premium (E+Δ at 500 − E+Δ at 2 500) by leg class, pp a month of the year\n")
    P("The engine line E is the same at both sizes (flat %), so the premium is the difference of the Δ$ of the legs. Never-errs ceiling of «size for free»: the whole premium.\n")
    P("| cell | year | premium total | e1 | e2 | e12 | rt | trail | stop |")
    P("|---|---|---|---|---|---|---|---|---|")
    for cell in CELLS:
        for yr in ("2025", "2026"):
            row = []
            tot = 0.0
            for cl in CLS:
                a5 = c[(c["size"] == 500) & c.key.isin(cellkeys[cell]) & (c.year == yr) & (c.cls == cl)].d_usd.sum() / (500 * L.MONTHS_N[yr]) * 100
                a25 = c[(c["size"] == 2500) & c.key.isin(cellkeys[cell]) & (c.year == yr) & (c.cls == cl)].d_usd.sum() / (2500 * L.MONTHS_N[yr]) * 100
                row.append(a5 - a25)
                tot += a5 - a25
            P(f"| {cell} | {yr} | {tot:+.2f} | " + " | ".join(f"{x:+.3f}" for x in row) + " |")

    P("\n## 5. Month by month (K0N+e and K5N+e; n = trades with legs / all trades; stops · small minuses · wins counts)\n")
    P("E% / E+Δ% = Σ of the month ÷ S × 100 (one month, no divisor). Δ by class in pp of that month.\n")
    for S in SIZES:
        P(f"\n### S = {S} $\n")
        P("| month | cell | n (cov.) | stops · small · wins | E % | E+Δ % | Δ pp | rt | trail | stop | e1+e2+e12 |")
        P("|---|---|---|---|---|---|---|---|---|---|---|")
        for yr in ("2025", "2026"):
            for mo in L.month_index(yr):
                for cell in CELLS:
                    g = d[(d["size"] == S) & d.cells.map(lambda x: cell in x) & (d.mo == mo)]
                    if g.empty:
                        continue
                    cnt = "·".join(str(int((g.vessel == v).sum())) for v in ("stop", "small", "win"))
                    ent = g.D_e1.sum() + g.D_e2.sum() + g.D_e12.sum()
                    P(f"| {mo} | {cell} | {len(g)} ({int(g.covered.sum())}) | {cnt} | {g.E.sum() / S * 100:+.2f} | {g.ED.sum() / S * 100:+.2f} | {g.D.sum() / S * 100:+.3f} | "
                      f"{g.D_rt.sum() / S * 100:+.3f} | {g.D_trail.sum() / S * 100:+.3f} | {g.D_stop.sum() / S * 100:+.3f} | {ent / S * 100:+.3f} |")

    P("\n## 6. The unseen days 14.11–30.11 (the legs end 30.11; 01–10.12 has no legs) — K0N+e\n")
    P("| S | days | n | stops · small · wins | E % (Σ ÷ S) | E+Δ % | Δ pp |")
    P("|---|---|---|---|---|---|---|")
    for S in SIZES:
        g = d[(d["size"] == S) & d.cells.map(lambda x: "K0N+e" in x) & (d.day >= "2026-11-14")]
        cnt = "·".join(str(int((g.vessel == v).sum())) for v in ("stop", "small", "win"))
        P(f"| {S} | 14–30.11.2026 | {len(g)} | {cnt} | {g.E.sum() / S * 100:+.2f} | {g.ED.sum() / S * 100:+.2f} | {g.D.sum() / S * 100:+.3f} |")
    P("\n(The 17th bucket of the critic — 01–10.12, 13 K0N fc = 1 trades on E — is in the E-line file `base-buckets.md`; the engine legs for those days are not stored, so Δ for them is «не посчитано».)\n")
    txt = "\n".join(P_)
    open(out, "w", encoding="utf-8").write(txt + "\n")
    print(txt)


if __name__ == "__main__":
    main(*sys.argv[1:4])
