#!/usr/bin/env python3
"""TK-1107 Wave 1A (critic item 10): ST-C1 first-bar-close count — analysis of `c1.json` (written by w1a_c1.py).  Plain python + numpy; `python -I w1a_c1_an.py <c1.json> <out.md>`.

Rule (mirrored for the short): at the first closed bar after the entry (5 / 30 / 60 min, epoch-aligned) cover when the close is above L - d (d bps below the broken level L; a negative d = the close above L by at least that much); only trades
still open at that close can fire. Price-alone twin: the same touched trades ranked by the close above the FILL price (adverse move in bps) — the top n with n = the rule's fires, and fixed X bps.
Money: pp = pnl / 25 of the engine row (% of the deposit); the cover's change = 12.5 * Σ over the lots (g_cover - g_exit) / 25 with 12.5 pnl units per % of price move per filled lot (0.5 of the deposit; the second lot from `short-lots.csv`: a model).
Months: 16 buckets of the seen window (2025 = 5, 2026 = 11) + the 27 unseen days apart (seen, used up). Every number is seen, not pre-registered.
"""
import json
import sys

import numpy as np

BARS = (5, 30, 60)
DEPTH = (-200, -100, -50, -25, 0, 50, 100)
ADV = (-25, 0, 25, 50, 100, 200)


def f2(x, w=2):
    return f"{x:+.{w}f}"


def tab(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "|".join("---" for _ in head) + "|"]
    for r in rows:
        out.append("| " + " | ".join(str(c) for c in r) + " |")
    return "\n".join(out) + "\n"


def main(src, dst):
    R = json.load(open(src))
    out = []
    P = out.append
    seen = [r for r in R if not r["u"]]
    un = [r for r in R if r["u"]]
    P("# TK-1107 Wave 1A — ST-C1 (critic item 10): the first closed bar after the entry, the close against the broken level L, with the price-alone twin (m)\n")
    P("Stored rows: K0N first-come `x_e25_cn`, 615 trades 01.08.2025–13.11.2026 (16 monthly buckets) and 24 trades of the 27 unseen days (14.11–10.12.2026: seen, used up; no cut may be chosen on them). "
      "Bars from the tick store, epoch-aligned; the first close = the next multiple of the bar length after the fill; a trade is touched when the engine exit is later than that close. "
      "Money = % of the deposit (pp = pnl / 25); pp a month = Σ / 16 pooled, Σ / 5 for 2025, Σ / 11 for 2026. The cover's money is a model (section 0): the lots' exit returns against the cover at the first print ≥ close + 4 ms, "
      "at 12.5 pnl units per 1 % per lot. The 30-min / 1-h / 5-min reach counts reproduce the plan's C5 (79 / 43 / 222 touched).\n")
    # calibration
    F0 = 12.5                                         # pnl units per % of price move per filled lot: 0.5 of the deposit x 25 (the engine's lot size, not fitted)

    def g2(r, g):
        """return % of the second lot's own fill price for a price that gives `g` % against the first fill."""
        return 100.0 * (1.0 - (1.0 - g / 100.0) * r["e"] / r["p2"])
    for r in R:
        r["pp"] = r["pnl"] / 25.0
        r["gx2"] = g2(r, r["gx"]) if r["lot2"] == 1 and r["p2"] else 0.0
    P("## 0. The cover model (no fitted figure) and its check on the stored rows\n")
    P("One lot = 0.5 of the deposit, i.e. 12.5 pnl units per 1 % of price move (pp = pnl units / 25); the second lot (`short-lots.csv`: fill time and price) counts when it was filled. "
      "Engine exit return of a trade = price at the exit time against each lot's own fill. The cover at the first close: lot 1 covered at the first print ≥ close + 4 ms; lot 2 covered the same way if it was filled by the close, "
      "else never opened (its engine money drops out). Δ of a trade = 12.5 × [(cover − exit return of lot 1) + (lot 2: cover − exit return, or − exit return when never opened)] / 25 pp; fees and funding of the lots are not re-timed (m / mod). "
      "Check of the constant on the 615 stored rows with |exit return| > 1.5 % (gross ÷ the model gross 12.5 × Σ lots' exit returns):\n")
    rows = []
    for nm, flt in (("one lot (lot2 = 0)", lambda r: r["lot2"] == 0), ("two lots (lot2 = 1)", lambda r: r["lot2"] == 1)):
        sel = [r for r in seen if flt(r) and abs(r["gx"]) > 1.5]
        w = [abs(r["gross"] / (F0 * (r["gx"] + r["gx2"])) - 1.0) for r in sel if abs(r["gx"] + r["gx2"]) > 1e-9]
        rows.append([nm, len([r for r in seen if flt(r)]), len(sel), f"{sum(1 for v in w if v <= 0.10)} of {len(sel)}", f"{sum(1 for v in w if 0.10 < v <= 0.30)} of {len(sel)}", f"{sum(1 for v in w if v > 0.30)} of {len(sel)}"])
    P(tab(["group", "trades", "with |exit return| > 1.5 %", "gross within ±10 % of the model", "±10 … 30 %", "over 30 %"], rows))
    ed = np.array([1e4 * (r["e"] - r["L"]) / r["L"] for r in seen])
    P(f"Fill against the broken level L (bps, fill − L over L; the engine sells at or just above L, then the break down is expected): of the 615 fills {int(np.sum(ed <= 0))} sit at or below L, "
      f"{int(np.sum((ed > 0) & (ed <= 10)))} above L by 0–10 bps, {int(np.sum((ed > 10) & (ed <= 20)))} by 10–20 bps, {int(np.sum(ed > 20))} by more than 20 bps. "
      "So «the close above L − d» and «the close above the fill by X» are two rulers 9–24 bps apart on the same price: the level adds little beyond the price twin (printed below). (m)\n")
    nstop = sum(1 for r in seen if r["cl"] == "stop")
    P(f"Base rate: {nstop} stops of {len(seen)} trades ({100 * nstop / len(seen):.1f} %). Reach by bar (touched = trade still open at the first close):\n")
    rr = []
    for b in BARS:
        t = [r for r in seen if r["B"].get(str(b))]
        s = sum(1 for r in t if r["cl"] == "stop")
        rr.append([f"{b} min", len(t), s, sum(1 for r in t if r["cl"] == "small"), sum(1 for r in t if r["cl"] == "win"), f"{100 * s / max(len(t), 1):.1f} per 100"])
    P(tab(["bar", "touched", "stops", "small minuses", "wins", "stops per 100 touched"], rr))
    for r in R:
        for b in BARS:
            v = r["B"].get(str(b))
            if v:
                tc, c, gc, cn = v
                r[f"d{b}"] = 1e4 * (r["L"] - c) / r["L"]              # depth of the close below L, bps (negative = above L)
                r[f"a{b}"] = 1e4 * (c - r["e"]) / r["e"]              # close above the fill, bps (positive = price against the short)
                d1 = gc - r["gx"]                                      # lot 1: cover against the engine exit, % of the first fill
                if r["lot2"] == 1 and r["p2"]:
                    d1 += (g2(r, gc) - r["gx2"]) if r["t2"] <= tc else -r["gx2"]
                r[f"D{b}"] = F0 * d1 / 25.0                           # the cover's change of the trade's money, pp
                r[f"g{b}"] = gc

    def stats(ts):
        ks = {c: [r for r in ts if r["cl"] == c] for c in ("stop", "small", "win")}
        return [len(ts)] + [f"{len(ks[c])} · {f2(sum(r['pp'] for r in ks[c]))}" for c in ("stop", "small", "win")]

    def byyear(ts, key):
        t5 = sum(r[key] for r in ts if r["mo"] < "2026")
        t6 = sum(r[key] for r in ts if r["mo"] >= "2026")
        return t5, t6

    def rule_row(nm, ts, b):
        t5, t6 = byyear(ts, f"D{b}")
        return [nm, len(ts), sum(1 for r in ts if r["cl"] == "stop"), sum(1 for r in ts if r["cl"] == "small"), sum(1 for r in ts if r["cl"] == "win"),
                f2(sum(r["pp"] for r in ts)), f2((t5 + t6) / 16), f2(t5 / 5), f2(t6 / 11)]

    HEAD = ["rule (fires)", "n", "stops", "small", "wins", "own money of the fired Σ pp", "Δ pp / mo pooled (m)", "2025", "2026"]
    sec = 1
    for b in (30, 60, 5):
        t = [r for r in seen if r["B"].get(str(b))]
        P(f"## {sec}. {b}-minute bar: {len(t)} touched trades (m)\n")
        sec += 1
        P(f"### {b}-min a. The close against L — bins of the depth below L (bps), class n · Σ pp (own money)\n")
        edges = [(-1e9, -200, "above L by over 200"), (-200, -100, "above L by 100–200"), (-100, -50, "above L by 50–100"), (-50, 0, "above L by 0–50"), (0, 50, "below L by 0–50"), (50, 200, "below L by 50–200"), (200, 1e9, "below L by over 200")]
        rows = []
        for lo, hi, nm in edges:
            ts = [r for r in t if lo < r[f"d{b}"] <= hi]
            s = sum(1 for r in ts if r["cl"] == "stop")
            rows.append([nm] + stats(ts) + [f"{100 * s / max(len(ts), 1):.1f}"])
        P(tab(["close vs L", "n", "stops n · Σ pp", "small minuses n · Σ pp", "wins n · Σ pp", "stops per 100"], rows))
        P(f"### {b}-min b. The rule (cover when the close is above L − d) against the price-alone twin (the same number of fires, ranked by the close above the fill) and the plain numbers (m)\n")
        rows = []
        ov = []
        for d in DEPTH:
            ts = [r for r in t if r[f"d{b}"] <= d]
            n = len(ts)
            rows.append(rule_row(f"rule d = {d} bps (close above L − d)", ts, b))
            tw = sorted(t, key=lambda r: -r[f"a{b}"])[:n]
            rows.append(rule_row(f"twin: top {n} by close above fill", tw, b))
            ov.append(f"d = {d}: rule {n} fires, twin top {n} — {len({tuple(r['k']) for r in ts} & {tuple(r['k']) for r in tw})} trades in common")
        for X in ADV:
            ts = [r for r in t if r[f"a{b}"] >= X]
            rows.append(rule_row(f"twin: close ≥ fill + {X} bps", ts, b))
        rows.append(rule_row("always fires (every touched trade)", t, b))
        hind = [r for r in t if r[f"D{b}"] > 0]
        rows.append(rule_row("hindsight bound (only trades with Δ > 0)", hind, b))
        stp = [r for r in t if r["cl"] == "stop"]
        rows.append(rule_row("never-errs on stops (fires = the touched stops)", stp, b))
        P(tab(HEAD, rows))
        P("Overlap of the rule's fires and the twin's at the same count: " + "; ".join(ov) + ".\n")
        P("`Δ` is the model change of the engine money (cover at the close instead of the engine exit), not the own money of the fired set.\n")
    # by month for 30 min, rule d = 50 and its twin
    b = 30
    t = [r for r in seen if r["B"].get(str(b))]
    for d in (-50, 50):
        ts = [r for r in t if r[f"d{b}"] <= d]
        n = len(ts)
        tw = sorted(t, key=lambda r: -r[f"a{b}"])[:n]
        P(f"## {sec}. 30-min bar by month: rule d = {d} bps ({n} fires) and the twin top {n} (n fires · Δ pp; the stop / small / win split of the fires) (m)\n")
        rows = []
        for m in sorted({r["mo"] for r in seen}):
            def cell(S):
                q = [r for r in S if r["mo"] == m]
                return f"{len(q)} · {f2(sum(r[f'D{b}'] for r in q))} (s{sum(1 for r in q if r['cl'] == 'stop')} / m{sum(1 for r in q if r['cl'] == 'small')} / w{sum(1 for r in q if r['cl'] == 'win')})"
            rows.append([m, len([r for r in seen if r["mo"] == m]), cell(ts), cell(tw)])
        P(tab(["month", "trades", f"rule d = {d}: n · Δ", f"twin top {n}: n · Δ"], rows))
        sec += 1
    # unseen
    P(f"## {sec}. The 27 unseen days (24 trades, 14.11–10.12.2026: seen, used up) — the same counts, no cut chosen here (m)\n")
    rows = []
    for b in BARS:
        t = [r for r in un if r["B"].get(str(b))]
        for d in (-50, 0, 50):
            ts = [r for r in t if r[f"d{b}"] <= d]
            tw = sorted(t, key=lambda r: -r[f"a{b}"])[:len(ts)]
            rows.append([f"{b} min · d = {d}", len(t), f"{len(ts)} (s{sum(1 for r in ts if r['cl'] == 'stop')} / m{sum(1 for r in ts if r['cl'] == 'small')} / w{sum(1 for r in ts if r['cl'] == 'win')})",
                         f2(sum(r[f'D{b}'] for r in ts)), f"{len(tw)} (s{sum(1 for r in tw if r['cl'] == 'stop')})", f2(sum(r[f'D{b}'] for r in tw))])
        rows.append([f"{b} min · always", len(t), len(t), f2(sum(r[f'D{b}'] for r in t)), "", ""])
    P(tab(["bar · rule", "touched", "fires", "Δ pp over the 27 days (m)", "twin fires", "twin Δ pp"], rows))
    open(dst, "w", encoding="utf-8").write("\n".join(out))
    print("written", dst)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
