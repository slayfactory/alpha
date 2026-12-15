#!/usr/bin/env python3
"""TK-1107 Wave 1 (1D): the age table COUNT-AGE (object O20) from the P-PATH table `path_trades.csv`.

  python3 count_age.py <path_trades.csv> <out dir>        (stdlib only; writes count_age.csv · count_age_long.csv · count_age.md)

Per trade: the age at which the price first prints below the broken level L (or never), the class (stop / small minus / win), and for each age T (30 s, 60 s, 5 min, 30 min) the flags of three rules read at the same age:
  L     «not below L by age T» (alive at T and no print below L in (0, T])        — the rule of O20 / ST-C1 / SM-01's mirror;
  tw0   price-alone twin: alive at T and the last print at age <= T is above the entry (the short is under water);
  tw10  price-alone twin: alive at T and the price never printed 10 bps our way in (0, T] (the stuck-exit definition at the same age).
First closed bar after the entry (5 min / 30 min / 1 h, clock bars): `touched` = the position is still open at the bar close (the 222 / 79 / 43 of the plan, 615 seen trades); the bar-close forms
  bcL0 (close not below L), bcL05 / bcL1 (close not >= 0.5 / 1 ATR(14) below L), bctw0 (close above the entry), bctw10 (close >= 10 bps above the entry).
Money = `pnl_pct` of the stored engine row, % of the deposit, position = deposit (no leverage; the engine fee VIP 3, delay 4 ms): the base outcome of the trades a rule would TOUCH, NOT the P&L of an action.
Counts and sums by class; the groups are the 615 seen trades (entries to 13.11.2026), the 24 trades of the 27 read days 14.11 – 10.12 apart, and the 639; months = entry month. Counts and sums only.
"""
from __future__ import annotations

import csv
import sys
from collections import defaultdict

AGES = ("30s", "60s", "5m", "30m")
BCS = ("5m", "30m", "1h")
CLS = ("stop", "small", "win")
FORMS_T = ("open", "L", "tw0", "tw10")
FORMS_BC = ("bcL0", "bcL05", "bcL1", "bctw0", "bctw10")
OUTCOLS = ["id", "sym", "day", "mo", "unseen", "cl", "kind", "pnl_pct", "life_s", "ent_vs_L_bps", "age_lt_L_ms", "age_le_L_ms", "below_L_in_life", "depthL_life_bps", "mfe_life_bps", "mae_life_bps",
           "age_mfe10_ms", "full24"]


def num(x):
    return None if x in ("", None) else float(x)


def load(path):
    rows = []
    for r in csv.DictReader(open(path, encoding="utf-8")):
        if r.get("error"):
            continue
        d = {k: (v if k in ("id", "sym", "w", "day", "mo", "cl", "kind", "miss_days") else num(v)) for k, v in r.items()}
        d["unseen"] = int(d["unseen"])
        rows.append(d)
    return rows


def flags(r):
    """{form_key: bool} for every rule form of the row."""
    f = {}
    for nm in AGES:
        alive = r[f"alive_{nm}"] == 1
        f[f"open_{nm}"] = alive
        f[f"L_{nm}"] = alive and r[f"belowL_{nm}"] == 0
        f[f"tw0_{nm}"] = alive and r[f"ret_{nm}_bps"] < 0
        f[f"tw10_{nm}"] = alive and r[f"mfe_{nm}_bps"] < 10
    for nm in BCS:
        t = r[f"bc{nm}_touched"] == 1
        f[f"touched_{nm}"] = t
        f[f"bcL0_{nm}"] = t and r[f"bc{nm}_vs_L_bps"] >= 0
        a = r[f"bc{nm}_below_L_atr"]
        f[f"bcL05_{nm}"] = t and a is not None and a < 0.5
        f[f"bcL1_{nm}"] = t and a is not None and a < 1.0
        f[f"bctw0_{nm}"] = t and r[f"bc{nm}_vs_e8_bps"] > 0
        f[f"bctw10_{nm}"] = t and r[f"bc{nm}_vs_e8_bps"] >= 10
    return f


def cnt(rows, key, f):
    """{class: [n, sum pnl %]} of the rows with the flag."""
    out = {c: [0, 0.0] for c in CLS}
    for r in rows:
        if f[r["id"]][key]:
            out[r["cl"]][0] += 1
            out[r["cl"]][1] += r["pnl_pct"]
    return out


def cell(x):
    return f"{x[0]} · {x[1]:+.2f}"


def qs(v):
    v = sorted(v)
    if not v:
        return "—"
    q = lambda p: v[min(len(v) - 1, int(p * (len(v) - 1) + 0.5))]
    return f"{q(0.25):.0f} / {q(0.5):.0f} / {q(0.75):.0f}"


def bin_counts(vals, edges):
    out = [0] * (len(edges) + 1)
    for x in vals:
        i = 0
        while i < len(edges) and x >= edges[i]:
            i += 1
        out[i] += 1
    return out


def main(path, outdir):
    rows = load(path)
    f = {r["id"]: flags(r) for r in rows}
    seen = [r for r in rows if not r["unseen"]]
    new = [r for r in rows if r["unseen"]]
    md = []
    P = md.append

    # the per-trade table
    cols = list(OUTCOLS)
    for nm in AGES:
        cols += [f"alive_{nm}", f"belowL_{nm}", f"depthL_{nm}_bps", f"mfe_{nm}_bps", f"mae_{nm}_bps", f"ret_{nm}_bps", f"fireL_{nm}", f"fireTw0_{nm}", f"fireTw10_{nm}"]
    for nm in BCS:
        cols += [f"bc{nm}_age_ms", f"bc{nm}_touched", f"bc{nm}_vs_L_bps", f"bc{nm}_vs_e8_bps", f"bc{nm}_atr_bps", f"bc{nm}_below_L_atr"]
    with open(f"{outdir}/count_age.csv", "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(cols)
        for r in rows:
            fl = f[r["id"]]
            line = []
            for c in cols:
                if c == "life_s":
                    v = r["life_ms"] / 1000.0
                elif c.startswith("fireL_"):
                    v = int(fl[f"L_{c[6:]}"])
                elif c.startswith("fireTw0_"):
                    v = int(fl[f"tw0_{c[8:]}"])
                elif c.startswith("fireTw10_"):
                    v = int(fl[f"tw10_{c[9:]}"])
                else:
                    v = r.get(c)
                line.append("" if v is None else (f"{v:.4f}" if isinstance(v, float) else v))
            w.writerow(line)

    P("# COUNT-AGE (O20) — the age at which the price first prints below L, by class, at 30 s / 60 s / 5 min / 30 min")
    P("")
    P("Source: `path_trades.csv` of the pass P-PATH (tick store, the 639 K0N + e first-come trades 01.08.2025 – 10.12.2026). Labels: **измерено** on seen data, not pre-registered; directions, no verdict. "
      "Money = stored engine net, % of the deposit, position = deposit, no leverage (fee: engine, VIP 3; delay 4 ms): the base outcome of the touched trades, not the P&L of an action. Counts and sums only.")
    P("")
    nc = {c: sum(1 for r in seen if r["cl"] == c) for c in CLS}
    nn = {c: sum(1 for r in new if r["cl"] == c) for c in CLS}
    P(f"Trades: seen {len(seen)} (stops {nc['stop']} · small minuses {nc['small']} · wins {nc['win']}); the 27 days 14.11 – 10.12: {len(new)} (stops {nn['stop']} · small {nn['small']} · wins {nn['win']}); "
      f"window complete to +24 h (`full24`): {sum(1 for r in rows if r['full24'] == 1)} of {len(rows)}.")
    P("")

    # 1. the facts of O20 as counts
    P("## 1. The facts of O20 as counts (life = from the entry to the exit)")
    P("")
    P("| group · class | n | printed below L in life | never printed below L in life | never 10 bps our way in life | never 10 bps our way within 60 s of life |")
    P("|---|---|---|---|---|---|")
    for gname, g in (("seen 615", seen), ("27 days", new)):
        for c in CLS:
            x = [r for r in g if r["cl"] == c]
            b = sum(1 for r in x if r["below_L_in_life"] == 1)
            m10 = sum(1 for r in x if r["mfe_life_bps"] < 10)
            m10_60 = sum(1 for r in x if r["mfe_60s_bps"] < 10)
            P(f"| {gname} · {c} | {len(x)} | {b} | {len(x) - b} | {m10} | {m10_60} |")
    P("")
    P("Depth below L reached in life (bps of L; positive = below L), by class — counts in bins and the quartiles 25 / 50 / 75 (the «middle of the spread» of the critic's count; seen 615):")
    P("")
    edges = (0.0001, 10, 30, 100)
    P("| class | n | never below L | 0 – 10 | 10 – 30 | 30 – 100 | ≥ 100 | quartiles 25 / 50 / 75 |")
    P("|---|---|---|---|---|---|---|---|")
    for c in CLS:
        v = [r["depthL_life_bps"] for r in seen if r["cl"] == c]
        b = bin_counts([max(x, 0.0) for x in v], edges)
        P(f"| {c} | {len(v)} | {b[0]} | {b[1]} | {b[2]} | {b[3]} | {b[4]} | {qs(v)} |")
    P("")
    P("Age of the first print below L (24 h window from the entry, after the exit too), seen 615, counts by class:")
    P("")
    P("| class | ≤ 30 s | 30 – 60 s | 1 – 5 min | 5 – 30 min | 30 min – 24 h | never in 24 h |")
    P("|---|---|---|---|---|---|---|")
    for c in CLS:
        v = [r["age_lt_L_ms"] for r in seen if r["cl"] == c]
        b = [0] * 6
        for a in v:
            if a is None:
                b[5] += 1
            else:
                b[0 if a <= 30e3 else 1 if a <= 60e3 else 2 if a <= 300e3 else 3 if a <= 1800e3 else 4] += 1
        P(f"| {c} | " + " | ".join(str(x) for x in b) + " |")
    P("")
    P("Checks against the plan and the critic (seen 615): "
      f"stops that reached +250 bps against the entry in life (the engine's 2.5 % stop was hit by a print): {sum(1 for r in seen if r['cl'] == 'stop' and r['mae_life_bps'] >= 249.9)} of {nc['stop']}; "
      f"touched at the first 5 min / 30 min / 1 h close (open at the close, to the ms): " + " · ".join(f"{nm} {sum(1 for r in seen if r[f'bc{nm}_touched'] == 1)}" for nm in BCS)
      + "; with a 1 s margin (open more than 1 s after the close): "
      + " · ".join(f"{nm} {sum(1 for r in seen if r[f'bc{nm}_touched'] == 1 and r['life_ms'] - r[f'bc{nm}_age_ms'] > 1000)}" for nm in BCS)
      + " (the plan's 222 / 79 / 43 are the 1 s margin at 5 min and the exact count at 30 min / 1 h: five 5-min trades exit 27 – 640 ms after the close).")
    P("")

    # 2. the age table
    def age_table(g, title):
        P(f"## {title}")
        P("")
        P("Cell = n · Σ pnl % of the deposit of the trades the form touches (base outcome). «of 100 firings on stops» = stops ÷ all fired × 100; base = stops ÷ all trades of the group.")
        P("")
        P("| T | class | n | open at T (no price condition) | printed below L by T | fire L: not below L by T | twin tw0: above the entry at T | twin tw10: never 10 bps our way by T |")
        P("|---|---|---|---|---|---|---|---|")
        for nm in AGES:
            a = cnt(g, f"L_{nm}", f)
            op = cnt(g, f"open_{nm}", f)
            t0 = cnt(g, f"tw0_{nm}", f)
            t10 = cnt(g, f"tw10_{nm}", f)
            for c in CLS:
                x = [r for r in g if r["cl"] == c]
                bl = sum(1 for r in x if r[f"alive_{nm}"] == 1 and r[f"belowL_{nm}"] == 1)
                P(f"| {nm} | {c} | {len(x)} | {cell(op[c])} | {bl} | {cell(a[c])} | {cell(t0[c])} | {cell(t10[c])} |")
            tot = lambda d: (sum(d[c][0] for c in CLS), sum(d[c][1] for c in CLS))
            tl, t0t, t10t = tot(a), tot(t0), tot(t10)
            pr = lambda d, t: f"{100.0 * d['stop'][0] / t[0]:.1f}" if t[0] else "—"
            base = 100.0 * sum(1 for r in g if r["cl"] == "stop") / max(1, len(g))
            tp = tot(op)
            P(f"| {nm} | all | {len(g)} | {tp[0]} · {tp[1]:+.2f}; stops of 100 open {pr(op, tp)} | {sum(1 for r in g if r[f'alive_{nm}'] == 1 and r[f'belowL_{nm}'] == 1)} | {tl[0]} · {tl[1]:+.2f}; stops of 100 firings {pr(a, tl)} (base {base:.1f}) | "
              f"{t0t[0]} · {t0t[1]:+.2f}; {pr(t0, t0t)} | {t10t[0]} · {t10t[1]:+.2f}; {pr(t10, t10t)} |")
        P("")

    age_table(seen, "2. The age table — the 615 seen trades")
    age_table(new, "3. The age table — the 24 trades of the 27 read days 14.11 – 10.12 (apart; a count, no cut is chosen on them)")

    # 4. first bar closes
    P("## 4. The first closed bar after the entry (clock bars) — the touched trades and the forms at the close")
    P("")
    P("`touched` = the position is open at the first bar close after the entry (plan: 222 / 79 / 43 on the 615: stops 35 · 18 · 10, small 75 · 25 · 16, wins 112 · 36 · 17). Cell = n · Σ pnl %.")
    P("")
    P("| group | bar | class | n | touched | close not below L (bcL0) | not ≥ 0.5 ATR below L (bcL05) | not ≥ 1 ATR below L (bcL1) | twin: close above the entry (bctw0) | twin: close ≥ 10 bps above the entry (bctw10) |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    for gname, g in (("seen 615", seen), ("27 days", new)):
        for nm in BCS:
            cc = {k: cnt(g, f"{k}_{nm}", f) for k in ("touched", "bcL0", "bcL05", "bcL1", "bctw0", "bctw10")}
            for c in CLS:
                P(f"| {gname} | {nm} | {c} | {sum(1 for r in g if r['cl'] == c)} | " + " | ".join(cell(cc[k][c]) for k in ("touched", "bcL0", "bcL05", "bcL1", "bctw0", "bctw10")) + " |")
            P(f"| {gname} | {nm} | all | {len(g)} | " + " | ".join(f"{sum(cc[k][c][0] for c in CLS)} · {sum(cc[k][c][1] for c in CLS):+.2f}" for k in ("touched", "bcL0", "bcL05", "bcL1", "bctw0", "bctw10")) + " |")
    P("")

    # 5. by year and month
    P("## 5. By year and month (entry month; counts stop · small · win; fire L = not below L by age T)")
    P("")
    P("| month | trades S · s · W | " + " | ".join(f"fire L {nm} S · s · W" for nm in AGES) + " | printed below L in life S · s · W |")
    P("|---|---|" + "---|" * (len(AGES) + 1))
    long_rows = []

    def trio(g, key=None, fn=None):
        d = {c: 0 for c in CLS}
        for r in g:
            if (f[r["id"]][key] if key else fn(r)):
                d[r["cl"]] += 1
        return d

    def fmt(d):
        return f"{d['stop']} · {d['small']} · {d['win']}"

    months = sorted({r["mo"] for r in seen})
    for yr, ms in (("2025", [m for m in months if m < "2026"]), ("2026", [m for m in months if m >= "2026"])):
        for m in ms:
            g = [r for r in seen if r["mo"] == m]
            P(f"| {m} | {fmt(trio(g, fn=lambda r: True))} | " + " | ".join(fmt(trio(g, f'L_{nm}')) for nm in AGES) + f" | {fmt(trio(g, fn=lambda r: r['below_L_in_life'] == 1))} |")
            for nm in AGES:
                for form in FORMS_T:
                    d = cnt(g, f"{form}_{nm}", f)
                    for c in CLS:
                        long_rows.append(("seen", m, form, nm, c, d[c][0], round(d[c][1], 4)))
        g = [r for r in seen if r["mo"][:4] == yr]
        P(f"| **{yr}** ({len(ms)} buckets) | {fmt(trio(g, fn=lambda r: True))} | " + " | ".join(fmt(trio(g, f'L_{nm}')) for nm in AGES) + f" | {fmt(trio(g, fn=lambda r: r['below_L_in_life'] == 1))} |")
    P(f"| **27 days 14.11 – 10.12** (apart) | {fmt(trio(new, fn=lambda r: True))} | " + " | ".join(fmt(trio(new, f'L_{nm}')) for nm in AGES) + f" | {fmt(trio(new, fn=lambda r: r['below_L_in_life'] == 1))} |")
    for nm in AGES:
        for form in FORMS_T:
            d = cnt(new, f"{form}_{nm}", f)
            for c in CLS:
                long_rows.append(("27days", "2026-11-14..12-10", form, nm, c, d[c][0], round(d[c][1], 4)))
    P("")
    P("The same by month for the twins and the money of every cell: `count_age_long.csv` (group, month, form, age, class, n, Σ pnl %).")
    P("")

    # 6. the named lists
    def named(g, title, keyf, extra):
        P(f"## {title}")
        P("")
        P("| id | day | class · kind | pnl % | life s | entry vs L bps | first print below L (24 h) ms | below L in life | depth below L in life bps | best move our way in life bps | " + " | ".join(extra[0]) + " |")
        P("|---|---|---|---|---|---|---|---|---|---|" + "---|" * len(extra[0]))
        for r in sorted((x for x in g if keyf(x)), key=lambda x: x["ent"]):
            a = r["age_lt_L_ms"]
            P(f"| {r['id']} | {r['day']} | {r['cl']} · {r['kind']} | {r['pnl_pct']:+.2f} | {r['life_ms'] / 1000.0:.1f} | {r['ent_vs_L_bps']:.1f} | {'never' if a is None else int(a)} | "
              f"{'yes' if r['below_L_in_life'] == 1 else 'no'} | {r['depthL_life_bps']:.1f} | {r['mfe_life_bps']:.1f} | " + " | ".join(fn(r) for fn in extra[1]) + " |")
        P("")

    ex_stop = (["fire L 60 s", "fire L 5 min", "fire L 30 min"], [lambda r, nm=nm: ("yes" if f[r["id"]][f"L_{nm}"] else "no") for nm in ("60s", "5m", "30m")])
    named(seen, f"6. The {nc['stop']} stops named (seen 615)", lambda r: r["cl"] == "stop", ex_stop)
    named(new, f"7. The {nn['stop']} stops of the 27 read days named (apart)", lambda r: r["cl"] == "stop", ex_stop)
    ex_t = (["bar close vs L bps", "bar close below L (ATR)", "fire bcL0", "fire bcL05"],
            [lambda r: f"{r['bc30m_vs_L_bps']:.1f}", lambda r: "" if r["bc30m_below_L_atr"] is None else f"{r['bc30m_below_L_atr']:.2f}",
             lambda r: "yes" if f[r["id"]]["bcL0_30m"] else "no", lambda r: "yes" if f[r["id"]]["bcL05_30m"] else "no"])
    n79 = sum(1 for r in seen if r["bc30m_touched"] == 1)
    named(seen, f"8. The {n79} touched trades at the first 30-min bar close named (seen 615; close = next multiple of 30 min after the entry)", lambda r: r["bc30m_touched"] == 1, ex_t)

    with open(f"{outdir}/count_age.md", "w", encoding="utf-8") as fh:
        fh.write("\n".join(md) + "\n")
    with open(f"{outdir}/count_age_long.csv", "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["group", "month", "form", "age", "class", "n", "sum_pnl_pct"])
        w.writerows(long_rows)
    print("written", len(rows), "trades;", n79, "touched at 30 min", file=sys.stderr)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
