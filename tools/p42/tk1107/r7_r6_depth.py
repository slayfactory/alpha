#!/usr/bin/env python3
"""TK-1107 R7 (depth gate on the E+Delta legs) and R6 (a larger k of the depth-sized position, re-sized on E+Delta and on the P line).

  r7_r6_depth.py <legsdir> <trades-p1.jsonl> <cap-p1.csv> <depth_entry.csv> <out_r7.md> <out_r6.md>

Lines: E engine, E+D = E + Delta (TK-989, our order at zero delay and no impact, ladder 500 and 2500 only), B = TK-984 book replay, P = TK-984 depth-sizing line
(P(s) = E(500) s/500 + B(s) - B(500) s/500, TK-984 PS-1345).  Depth D = ASK $ within 1 % of the mid at the engine's entry (TK-984 primary); R7's bucket uses the BID $ (cap984 dep1_usd).
"""
import math
import sys
from collections import defaultdict

import numpy as np
import pandas as pd

import lib1107 as L
from lib1107 import CELLS

LADDER = (500, 2500, 5000, 10000, 25000, 50000, 100000, 250000)
BUCKETS = ((0, 25e3, "< 25 k$"), (25e3, 100e3, "25 – 100 k$"), (100e3, 500e3, "100 – 500 k$"), (500e3, 1e18, "≥ 500 k$"))


def interp(r_at, s):
    xs = sorted(r_at)
    if s <= xs[0]:
        return r_at[xs[0]]
    if s >= xs[-1]:
        return r_at[xs[-1]]
    for a, b in zip(xs, xs[1:]):
        if a <= s <= b:
            w = (math.log(s) - math.log(a)) / (math.log(b) - math.log(a))
            return r_at[a] + w * (r_at[b] - r_at[a])


def bucket_of(x):
    if x != x:
        return "no reading"
    for lo, hi, nm in BUCKETS:
        if lo <= x < hi:
            return nm
    return "no reading"


def main(legsdir, trades, capcsv, depthcsv, out7, out6):
    c, _ = L.delta_legs(legsdir)
    tr = L.load_trades(trades)
    d = L.trade_lines(tr, c)
    cap = pd.read_csv(capcsv)
    dep = pd.read_csv(depthcsv)
    # per-trade cap info
    capd = {}
    for (sym, sig), g in cap.groupby(["sym", "sig"]):
        gg = g[g.status == "ok"]
        capd[(sym, int(sig))] = dict(bid=float(g.dep1_usd.dropna().iloc[0]) if g.dep1_usd.notna().any() else float("nan"),
                                     B={int(r.size): float(r.net) for r in gg.itertuples() if r.size in LADDER})
    depd = {(r.sym, int(r.sig)): (r.bid_usd, r.ask_usd) for r in dep.itertuples()}
    gate = [abs(capd[k]["bid"] - depd[k][0]) for k in capd if k in depd and capd[k]["bid"] == capd[k]["bid"] and depd[k][0] == depd[k][0]]
    d["bid"] = [capd.get((r.sym, int(r.sig)), {}).get("bid", float("nan")) for r in d.itertuples()]
    d["ask"] = [depd.get((r.sym, int(r.sig)), (float("nan"), float("nan")))[1] for r in d.itertuples()]
    d["bucket"] = d.bid.map(bucket_of)
    # B line at size S: cap-p1 net at the same S (replay), else nan
    d["B"] = [capd.get((r.sym, int(r.sig)), {}).get("B", {}).get(int(r.size), float("nan")) for r in d.itertuples()]

    # ------------------------------------------------------------------------------------------------ R7
    P7 = []
    P = P7.append
    P("# TK-1107 R7 — depth gate at the signal: skip the coin when the bid within 1 % of the mid is under X k$ (the < 25 k$ bucket), on the E+Δ legs\n")
    P("Seen data, not pre-registered: direction only. Depth = bid $ within 1 % of the mid at the engine's entry on the captured vendor book (TK-984 `dep1_usd`; recomputed here: max |diff| "
      f"{max(gate):.2f} $ over {len(gate)} trades). Window 01.08.2025–30.11.2026; lines: E engine fills, E+Δ (zero delay, no impact; legs-uncovered trades at E), B = the order-book replay (TK-989: wrong at the return exits). "
      "Money: % of the deposit S; a row's Σ = the sum of the trades' results in % of S (not per trade). pp a month of a year = Σ ÷ (S × months) × 100, months 5 / 11, printed beside the month rows. "
      "Skip gain = − Σ of the skipped trades. Plain = skip every trade of the bucket (the rule); never-errs = skip only the trades that lost (hindsight, an upper bound).\n")
    P(f"Coverage: {int(d[(d['size'] == 500) & d.cells.map(lambda x: 'K0N+e' in x)].bid.notna().sum())} of {int(((d['size'] == 500) & d.cells.map(lambda x: 'K0N+e' in x)).sum())} K0N+e trades have a depth reading (the rest: no stored book).\n")
    for S in (500, 2500):
        P(f"\n## S = {S} $ — by depth bucket, per cell and year: n (stops · small minuses · wins) and Σ % of S on E, E+Δ, B\n")
        P("| cell | bucket | year | n | stops · small · wins | Σ E % | Σ E+Δ % | Σ B % | skip gain on E+Δ, pp a month of the year |")
        P("|---|---|---|---|---|---|---|---|---|")
        for cell in CELLS:
            for _, _, nm in BUCKETS + ((0, 0, "no reading"),):
                for yr in ("2025", "2026"):
                    g = L.cell_view(d, cell, S)
                    g = g[(g.bucket == nm) & (g.yr == yr)]
                    if g.empty:
                        continue
                    cnt = "·".join(str(int((g.vessel == v).sum())) for v in ("stop", "small", "win"))
                    den = S * L.MONTHS_N[yr] / 100
                    Bs = g.B.sum() / S * 100 if g.B.notna().all() else (g.B.sum() / S * 100)
                    P(f"| {cell} | {nm} | {yr} | {len(g)} | {cnt} | {g.E.sum() / S * 100:+.2f} | {g.ED.sum() / S * 100:+.2f} | {Bs:+.2f} (n_B {int(g.B.notna().sum())}) | {-g.ED.sum() / den:+.3f} |")
    P("\n## The < 25 k$ bucket on the two lines: the rule, its never-errs bound, and what the other vessels pay\n")
    P("| cell | S | year | trades skipped | stops · small · wins | plain skip gain, pp a month of the year (E+Δ) | never-errs bound (E+Δ, skip only losers) | plain on E | plain on B | wins lost: Σ E+Δ % of S | stops cut: Σ E+Δ % of S | small minuses cut: Σ E+Δ % of S |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for cell in CELLS:
        for S in (500, 2500):
            for yr in ("2025", "2026"):
                g = L.cell_view(d, cell, S)
                g = g[(g.bucket == "< 25 k$") & (g.yr == yr)]
                den = S * L.MONTHS_N[yr] / 100
                cnt = "·".join(str(int((g.vessel == v).sum())) for v in ("stop", "small", "win"))
                lose = -g.ED[g.ED < 0].sum() / den
                P(f"| {cell} | {S} | {yr} | {len(g)} | {cnt} | {-g.ED.sum() / den:+.3f} | {lose:+.3f} | {-g.E.sum() / den:+.3f} | {-g.B.sum() / den:+.3f} | "
                  f"{g[g.vessel == 'win'].ED.sum() / S * 100:+.2f} | {g[g.vessel == 'stop'].ED.sum() / S * 100:+.2f} | {g[g.vessel == 'small'].ED.sum() / S * 100:+.2f} |")
    P("\n## The < 25 k$ rule over the 16 buckets (the plan's unit: Σ 2025 + Σ 2026 ÷ (S × 16)), the plain number beside the bounds, and without the 10 best skipped trades\n")
    P("| cell | S | trades skipped (stops · small · wins) | plain skip gain on E+Δ ÷ 16 | … without the 10 best skipped trades | never-errs bound on E+Δ ÷ 16 | plain on E ÷ 16 | plain on B ÷ 16 (the plan's +0.89 / +0.71 line) | 14–30.11 (the read days of the 17th bucket): skipped n · Σ E+Δ % of S |")
    P("|---|---|---|---|---|---|---|---|---|")
    for cell in CELLS:
        for S in (500, 2500):
            g = L.cell_view(d, cell, S)
            g = g[g.bucket == "< 25 k$"]
            gain = list(-g.ED)
            cnt = "·".join(str(int((g.vessel == v).sum())) for v in ("stop", "small", "win"))
            u = g[g.day >= "2026-11-14"]
            P(f"| {cell} | {S} | {len(g)} ({cnt}) | {sum(gain) / (S * 16) * 100:+.3f} | {L.sum_wo_best(gain) / (S * 16) * 100:+.3f} | {-g.ED[g.ED < 0].sum() / (S * 16) * 100:+.3f} | {-g.E.sum() / (S * 16) * 100:+.3f} | {-g.B.sum() / (S * 16) * 100:+.3f} | {len(u)} · {u.ED.sum() / S * 100:+.2f} |")
    P("\n## The < 25 k$ bucket, month by month (K0N+e): trades n (stops · small · wins) and Σ % of S on E+Δ\n")
    P("| month | S | n | stops · small · wins | Σ E % | Σ E+Δ % | Σ B % |")
    P("|---|---|---|---|---|---|---|")
    for S in (500, 2500):
        for yr in ("2025", "2026"):
            for mo in L.month_index(yr):
                g = L.cell_view(d, "K0N+e", S)
                g = g[(g.bucket == "< 25 k$") & (g.mo == mo)]
                if g.empty:
                    continue
                cnt = "·".join(str(int((g.vessel == v).sum())) for v in ("stop", "small", "win"))
                P(f"| {mo} | {S} | {len(g)} | {cnt} | {g.E.sum() / S * 100:+.2f} | {g.ED.sum() / S * 100:+.2f} | {g.B.sum() / S * 100:+.2f} |")
    g = L.cell_view(d, "K0N+e", 500)
    gu = g[(g.day >= "2026-11-14")]
    P(f"\nThe unseen days 14–30.11.2026 (K0N+e, S 500): {len(gu)} trades, of them in the < 25 k$ bucket {int((gu.bucket == '< 25 k$').sum())} "
      f"(Σ E+Δ {gu[gu.bucket == '< 25 k$'].ED.sum() / 500 * 100:+.2f} % of S); 01–10.12: no legs, no book stored for the legs-based line («не посчитано»).")
    # thresholds beside the 25 k$ line (found after the look: the 25 k$ cut is TK-984's bucket edge; neighbours shown, none picked)
    P("\n## Neighbours of the 25 k$ edge (K0N+e, S 500, E+Δ; the edge is TK-984's bucket edge — neighbours printed so the cut is not read alone)\n")
    P("| X k$ | year | skipped n | stops · small · wins | skip gain pp a month of the year | never-errs bound |")
    P("|---|---|---|---|---|---|")
    for X in (10e3, 15e3, 25e3, 40e3, 60e3, 100e3):
        for yr in ("2025", "2026"):
            g = L.cell_view(d, "K0N+e", 500)
            g = g[(g.bid < X) & (g.yr == yr)]
            den = 500 * L.MONTHS_N[yr] / 100
            cnt = "·".join(str(int((g.vessel == v).sum())) for v in ("stop", "small", "win"))
            P(f"| {X / 1e3:.0f} | {yr} | {len(g)} | {cnt} | {-g.ED.sum() / den:+.3f} | {-g.ED[g.ED < 0].sum() / den:+.3f} |")
    open(out7, "w", encoding="utf-8").write("\n".join(P7) + "\n")
    print("\n".join(P7[:60]))

    # ------------------------------------------------------------------------------------------------ R6
    P6 = []
    P = P6.append
    P("# TK-1107 R6 — the depth-sized position with a larger k: s = min(deposit, k × ask $ within 1 %), re-sized on the E+Δ line and on the TK-984 line P\n")
    P("Seen data, not pre-registered: direction only; TK-984 chose k on 2025 Aug–Dec and read 2026 as a check, k* = 0.10 sat on the grid edge — this read extends the grid upward (0.15 / 0.20 / 0.30, found after the look at the 0.10 edge). "
      "Rule per trade: s = min(deposit, k × D), D = ASK $ within 1 % of mid at entry (TK-984 primary; a trade without a stored book gets the coin's median covered D of the year, else the year median, as TK-984); "
      "result of the trade at size s = s × r(s), r = the per-$ result at s from the line's ladder, log-linear between ladder points, flat below 500. "
      "Line E+Δ: ladder 500 and 2 500 only (TK-989 legs), so the E+Δ read stops at the deposit 2 500 $ (above 2 500 it would be a guess); line P: ladder 500 … 250 000 (TK-984 replay), deposits 2 500 / 5 000 / 10 000. "
      "Engine timeline kept (cap-rejected signals stay rejected, as TK-984: conservative). pp a month of a year = Σ ÷ (deposit × months) × 100, months 5 / 11. Per-coin caps: not counted here.\n")
    # D per trade (ask), fallbacks
    medc = defaultdict(list)
    for r in d[d["size"] == 500].itertuples():
        if r.ask == r.ask:
            medc[(r.yr, r.sym)].append(r.ask)
            medc[(r.yr, None)].append(r.ask)
    d["D"] = [r.ask if r.ask == r.ask else float(np.median(medc.get((r.yr, r.sym)) or medc[(r.yr, None)])) for r in d.itertuples()]
    byk = {}
    for key in {(r.sym, r.sig) for r in d.itertuples()}:
        byk[key] = {}
    rowd = {(r.sym, r.sig, r.size): r for r in d.itertuples()}
    base_trades = d[d["size"] == 500]

    def line_r(key, line):
        """returns {size: result per $} on the line for the trade."""
        r500, r2500 = rowd[(key[0], key[1], 500)], rowd[(key[0], key[1], 2500)]
        if line == "E+D":
            return {500: r500.ED / 500, 2500: r2500.ED / 2500}
        e500 = r500.E
        cd = capd.get(key)
        if cd is None or 500 not in cd["B"]:
            return {500: e500 / 500, 250000: e500 / 500}  # engine scaled, no size cost (uncovered by cap-p1: flat per $)
        B = cd["B"]
        return {s: (e500 * s / 500 + B[s] - B[500] * s / 500) / s for s in LADDER if s in B}

    flat_gate = {}
    ks = (0.10, 0.15, 0.20, 0.30)
    res = {}  # (cell, dep, line, k or 'flat', yr) -> (Sigma $, sizes list, n capped)
    mon = defaultdict(float)
    for cell in CELLS:
        ts = [r for r in base_trades.itertuples() if cell in r.cells]
        for line, deps in (("E+D", (2500,)), ("P", (2500, 5000, 10000))):
            rl = {(r.sym, r.sig): line_r((r.sym, r.sig), line) for r in ts}
            for dep_ in deps:
                for k in ("flat",) + ks:
                    for yr in ("2025", "2026"):
                        tot, sizes, capped, n = 0.0, [], 0, 0
                        for r in ts:
                            if r.yr != yr:
                                continue
                            s = dep_ if k == "flat" else min(dep_, k * r.D)
                            n += 1
                            sizes.append(s)
                            capped += s < dep_ - 1e-9
                            if s > 0:
                                tot += s * interp(rl[(r.sym, r.sig)], s)
                            if line == "E+D" and dep_ == 2500 and cell == "K0N+e":
                                mon[(r.mo, k)] += (s * interp(rl[(r.sym, r.sig)], s)) if s > 0 else 0.0
                        res[(cell, dep_, line, k, yr)] = (tot, sizes, capped, n)
    P("## 1. Level by k — pp a month of the year (Σ ÷ (deposit × months)); «size» = Σ of s over the year ÷ (n × deposit); «cut» = trades with s < deposit / trades of the year\n")
    P("| cell | deposit | line | year | n | flat | k 0.10 | k 0.15 | k 0.20 | k 0.30 | size share (k 0.10 / 0.15 / 0.20 / 0.30) | cut (k 0.10 / 0.15 / 0.20 / 0.30) |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for cell in CELLS:
        for line, deps in (("E+D", (2500,)), ("P", (2500, 5000, 10000))):
            for dep_ in deps:
                for yr in ("2025", "2026"):
                    den = dep_ * L.MONTHS_N[yr] / 100
                    cells_ = []
                    for k in ("flat",) + ks:
                        tot, sizes, capped, n = res[(cell, dep_, line, k, yr)]
                        cells_.append(f"{tot / den:+.2f}")
                    sz = " / ".join(f"{sum(res[(cell, dep_, line, k, yr)][1]) / (res[(cell, dep_, line, k, yr)][3] * dep_) * 100:.0f} %" for k in ks)
                    cu = " / ".join(f"{res[(cell, dep_, line, k, yr)][2]}/{res[(cell, dep_, line, k, yr)][3]}" for k in ks)
                    P(f"| {cell} | {dep_} | {'E+Δ' if line == 'E+D' else 'P'} | {yr} | {res[(cell, dep_, line, 'flat', yr)][3]} | " + " | ".join(cells_) + f" | {sz} | {cu} |")
    P("\nGate: TK-984 printed for K0N+e at 2 500 $ on line P, k 0.10: 2025 +2.67 against flat +2.20, 2026 +2.50 against flat +2.18 (depth.txt; their uncovered trades use an extrapolated per-$ return, here the engine scaled flat per $).\n")
    P("## 2. Δ against flat (pp a month of the year) — the sign, by k, year, line\n")
    P("| cell | deposit | line | year | k 0.10 | k 0.15 | k 0.20 | k 0.30 |")
    P("|---|---|---|---|---|---|---|---|")
    for cell in CELLS:
        for line, deps in (("E+D", (2500,)), ("P", (2500, 5000, 10000))):
            for dep_ in deps:
                for yr in ("2025", "2026"):
                    den = dep_ * L.MONTHS_N[yr] / 100
                    f_ = res[(cell, dep_, line, "flat", yr)][0] / den
                    P(f"| {cell} | {dep_} | {'E+Δ' if line == 'E+D' else 'P'} | {yr} | " + " | ".join(f"{res[(cell, dep_, line, k, yr)][0] / den - f_:+.2f}" for k in ks) + " |")
    P("\n### 2b. Over the 16 buckets: Δ against flat ÷ 16, and the changed trades (s < deposit) alone, with and without their 10 best — E+Δ, deposit 2 500 $\n")
    P("| cell | k | trades cut / all | Δ vs flat ÷ 16 | … without the 10 best changed trades | the changed trades' Σ at flat (% of 2 500) | at capped size | stops · small · wins among the cut | 14–30.11: cut / trades |")
    P("|---|---|---|---|---|---|---|---|---|")
    for cell in CELLS:
        ts_ = [r for r in base_trades.itertuples() if cell in r.cells]
        rl_ = {(r.sym, r.sig): line_r((r.sym, r.sig), "E+D") for r in ts_}
        for k in ks:
            ch, dl, fl, cp = [], [], 0.0, 0.0
            for r in ts_:
                s_ = min(2500, k * r.D)
                if s_ < 2500 - 1e-9:
                    f_ = 2500 * interp(rl_[(r.sym, r.sig)], 2500)
                    c_ = s_ * interp(rl_[(r.sym, r.sig)], s_) if s_ > 0 else 0.0
                    ch.append(r)
                    dl.append(c_ - f_)
                    fl += f_
                    cp += c_
            cnt = "·".join(str(sum(1 for r in ch if r.vessel == v)) for v in ("stop", "small", "win"))
            un = [r for r in ts_ if r.day >= "2026-11-14"]
            P(f"| {cell} | {k} | {len(ch)} / {len(ts_)} | {sum(dl) / (2500 * 16) * 100:+.3f} | {L.sum_wo_best(dl) / (2500 * 16) * 100:+.3f} | {fl / 2500 * 100:+.2f} | {cp / 2500 * 100:+.2f} | {cnt} | {sum(1 for r in un if k * r.D < 2500)} / {len(un)} |")
    P("\n## 3. K0N+e, deposit 2 500 $, line E+Δ — month by month: Σ % of the deposit (flat | k 0.15 | k 0.30), trades n (stops · small · wins) and how many of them are cut below the deposit at k 0.15\n")
    P("| month | n | stops · small · wins | flat % | k 0.15 % | k 0.30 % | trades cut at k 0.15 (stops · small · wins) |")
    P("|---|---|---|---|---|---|---|")
    for yr in ("2025", "2026"):
        for mo in L.month_index(yr):
            g = base_trades[(base_trades.mo == mo) & base_trades.cells.map(lambda x: "K0N+e" in x)]
            cut = g[g.D * 0.15 < 2500]
            cnt = "·".join(str(int((g.vessel == v).sum())) for v in ("stop", "small", "win"))
            cc = "·".join(str(int((cut.vessel == v).sum())) for v in ("stop", "small", "win"))
            P(f"| {mo} | {len(g)} | {cnt} | {mon[(mo, 'flat')] / 2500 * 100:+.2f} | {mon[(mo, 0.15)] / 2500 * 100:+.2f} | {mon[(mo, 0.3)] / 2500 * 100:+.2f} | {cc} |")
    P("\n## 4. The trades the cap touches at k 0.15 (K0N+e, deposit 2 500 $, E+Δ): what they were\n")
    P("| year | cut trades | stops · small · wins | Σ at flat size, % of 2 500 | Σ at capped size, % of 2 500 | unseen 14–30.11: cut / trades |")
    P("|---|---|---|---|---|---|")
    ts = [r for r in base_trades.itertuples() if "K0N+e" in r.cells]
    rl = {(r.sym, r.sig): line_r((r.sym, r.sig), "E+D") for r in ts}
    for yr in ("2025", "2026"):
        cutl = [r for r in ts if r.yr == yr and 0.15 * r.D < 2500]
        flat_ = sum(2500 * interp(rl[(r.sym, r.sig)], 2500) for r in cutl)
        cap_ = sum(min(2500, 0.15 * r.D) * interp(rl[(r.sym, r.sig)], min(2500, 0.15 * r.D)) for r in cutl if r.D > 0)
        cnt = "·".join(str(sum(1 for r in cutl if r.vessel == v)) for v in ("stop", "small", "win"))
        un = [r for r in ts if r.day >= "2026-11-14"]
        P(f"| {yr} | {len(cutl)} | {cnt} | {flat_ / 2500 * 100:+.2f} | {cap_ / 2500 * 100:+.2f} | {sum(1 for r in un if 0.15 * r.D < 2500)} / {len(un)} |")
    open(out6, "w", encoding="utf-8").write("\n".join(P6) + "\n")
    print("\n".join(P6[:70]))


if __name__ == "__main__":
    main(*sys.argv[1:7])
