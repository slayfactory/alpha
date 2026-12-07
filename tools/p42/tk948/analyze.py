#!/usr/bin/env python3
"""TK-948 (prereg PS-1224): small losses of K0 / K5N dissected, kinds per year and month, candidates E1–E6 (engine) and S1–S2 (static) by the three lines.

  /data/tk592/venv/bin/python -I analyze.py <trades.csv> <tk948 runs root> <sim_l2.csv> <out.md> <changes.csv>

Lines: stop = engine stop exit; small = non-stop ≤ 0 $; win > 0 $. Money = net × 5 (500 $ margin, lev 5, p = 3), simple P&L.
New highs / longest gap / dd = the TK-946 curve (cumulative $ by exit time over the year span; gap counts the span end).
"""
import collections
import csv
import os
import sys
from datetime import datetime, timezone

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import causes  # noqa: E402

DAY = 86_400_000
SPAN = {"2025": ("2025-01-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-05")}
YEARS = ("2025", "2026")
BASES = (("K0", "c0", "k0"), ("K5N", "c5n", "k5"))
EC = {"E1": "rf 0,1 %", "E2": "rf 0,3 %", "E3": "rs 10 s", "E4": "xc 1", "E5": "e2 0,15 %", "E6": "w2 30 %"}
SC = {"S1": "no lot 2", "S2a": "lot 2 own return at its entry", "S2b": "lot 2 own return at entry + 10 bps"}
KINDS = [("A", "lot 2 caught, back before take 1"), ("B", "entry at / below the exit line (< 20 bps above the level), back before take 1"),
         ("C", "lot 1 alone, back before take 1"), ("D", "take 1 filled, then back to the level")]


def f1(x):
    return f"{x:+,.1f}".replace(",", " ").replace(".", ",").replace("-", "−")


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return float("nan")


def cls(kind, pnl):
    return "stop" if kind == "stop" else "small" if pnl <= 0 else "win"


def kind_of(r):
    if r["takes"] > 0:
        return "D"
    if r["dist_bps"] < 20:
        return "B"
    return "A" if r["lot2"] == "1" else "C"


def load_base(p):
    rows = []
    for r in csv.DictReader(open(p)):
        for c in ("pnl", "gross", "fees", "net1", "net2", "dist_bps", "e2_bps", "tk1_bps", "touch_s", "hold_s", "mfe_bps", "mae_bps", "beyond_bps", "mae_pre_touch_bps",
                  "post_min_bps", "post_max_bps", "age_d", "hour4", "t_mfe_s"):
            r[c] = num(r[c])
        r["takes"], r["ent"], r["ext"], r["sig_abs"] = int(r["takes"]), int(r["ent"]), int(r["ext"]), int(r["sig_abs"])
        r["post_tk1"], r["post_stop"] = num(r["post_tk1"]), num(r["post_stop"])
        r["c"] = cls(r["kind"], r["pnl"])
        r["m"] = r["day"][5:7]
        r["k"] = kind_of(r) if r["c"] == "small" else ""
        rows.append(r)
    return rows


def load_cell(root, year, cell):
    wins = causes.W25 if year == "2025" else causes.W26
    sub = "y25" if year == "2025" else "y26"
    out = []
    for w, t0, lo, hi in wins:
        base = causes.ms(t0)
        for r in csv.DictReader(open(f"{root}/{sub}/{w}/{cell}/short-trades.csv")):
            ent = base + int(r["entry_ms"])
            day = causes.day_of(ent)
            if not (lo <= day <= hi) or (w == "fwd" and day > "2026-12-03" and r["kind"] == "forced"):
                continue
            pnl = float(r["net"]) * 5
            out.append(dict(sym=r["sym"], sig_abs=base + int(r["sig_ms"]), ent=ent, ext=base + int(r["exit_ms"]), day=day, m=day[5:7], kind=r["kind"], pnl=pnl,
                            takes=int(r["takes"]), c=cls(r["kind"], pnl)))
    return out


def curve(rs, y):
    a, b = (causes.ms(x) for x in SPAN[y])
    cum = peak = dd = 0.0
    last, gap, nh = a, 0, 0
    for r in sorted(rs, key=lambda z: z["ext"]):
        cum += r["pnl"]
        if cum > peak + 1e-9:
            gap = max(gap, r["ext"] - last)
            peak, last = cum, r["ext"]
            nh += 1
        dd = max(dd, peak - cum)
    gap = max(gap, b - last)
    return nh, gap / DAY, dd


def lines(rs):
    o = {}
    for c in ("stop", "small", "win"):
        xs = [r for r in rs if r["c"] == c]
        o[c] = (len(xs), sum(r["pnl"] for r in xs))
    return o


def ln(t):
    return f"{t[0]} · {f1(t[1])}"


def months(rs, y):
    ms_ = collections.defaultdict(list)
    for r in rs:
        ms_[r["m"]].append(r)
    return ms_


def stat(rs, y):
    L = lines(rs)
    nh, gap, dd = curve(rs, y)
    return dict(L=L, S=sum(r["pnl"] for r in rs), nh=nh, gap=gap, dd=dd, n=len(rs))


def main():
    tp, root, simp, outp, chp = sys.argv[1:6]
    base = load_base(tp)
    sim = {(r["base"], r["sym"], int(r["ent"])): r for r in csv.DictReader(open(simp))}
    W = []
    B = {(b, y): [r for r in base if r["base"] == b and r["year"] == y] for b, _, _ in BASES for y in YEARS}

    # ---------------------------------------------------------------- §0 gate
    W.append("## 0. Base (gate = TK-917 / TK-946 to the cent)\n")
    W.append("| base | year | trades | stops n · $ | small losses n · $ | wins n · $ | Σ $ | new highs | longest d w/o high | dd $ |")
    W.append("|---|---|---|---|---|---|---|---|---|---|")
    for b, cell, _ in BASES:
        for y in YEARS:
            s = stat(B[(b, y)], y)
            eng = load_cell(root, y, cell)
            assert abs(sum(r["pnl"] for r in eng) - s["S"]) < 0.01 and len(eng) == s["n"], (b, y)
            W.append(f"| {b} | {y} | {s['n']} | {ln(s['L']['stop'])} | {ln(s['L']['small'])} | {ln(s['L']['win'])} | {f1(s['S'])} | {s['nh']} | {s['gap']:.0f} | {s['dd']:.0f} |")
    W.append("\nThe TK-948 engine batch reproduces both bases (c0 / c5n byte-equal to TK-928 in all 23 windows; Σ checked here).\n")

    # ---------------------------------------------------------------- §1 mechanics
    W.append("## 1. What a small loss is mechanically\n")
    W.append("### 1.1 Exit path (all trades)\n")
    W.append("| base | year | line | n | exit rt | stop | trail | level touched | take 1 filled | lot 2 filled | lot 1 $ | lot 2 $ | gross $ | fees $ |")
    W.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for b, _, _ in BASES:
        for y in YEARS:
            for c in ("small", "stop", "win"):
                xs = [r for r in B[(b, y)] if r["c"] == c]
                W.append(f"| {b} | {y} | {c} | {len(xs)} | {sum(r['kind'] == 'rt' for r in xs)} | {sum(r['kind'] == 'stop' for r in xs)} | {sum(r['kind'] == 'trail' for r in xs)} | "
                         f"{sum(r['touch_s'] == r['touch_s'] for r in xs)} | {sum(r['takes'] > 0 for r in xs)} | {sum(r['lot2'] == '1' for r in xs)} | "
                         f"{f1(sum(num(r['net1']) for r in xs))} | {f1(sum(num(r['net2']) for r in xs if r['lot2'] == '1'))} | {f1(sum(r['gross'] for r in xs))} | {f1(-sum(r['fees'] for r in xs))} |")
    W.append("")

    # the at-risk population: touched, no take, exit rt (small) vs the same start that went on (touched, then a take)
    W.append("### 1.2 Small losses next to the trades that touched the level and went on to take 1 (same start)\n")
    W.append("Rows: buckets of one attribute; cells: small losses n · $ | trades with take 1 (wins mostly) n · $. Base K5N and K0, per year.\n")

    def bucket_table(title, f, edges, labels):
        W.append(f"**{title}**\n")
        W.append("| base | year | " + " | ".join(labels) + " |")
        W.append("|---|---|" + "---|" * len(labels))
        for b, _, _ in BASES:
            for y in YEARS:
                cells = []
                for i, lab in enumerate(labels):
                    lo_, hi_ = edges[i], edges[i + 1]
                    sm = [r for r in B[(b, y)] if r["c"] == "small" and lo_ <= f(r) < hi_]
                    tk = [r for r in B[(b, y)] if r["c"] != "stop" and r["takes"] > 0 and lo_ <= f(r) < hi_]
                    cells.append(f"{len(sm)} · {f1(sum(r['pnl'] for r in sm))} \\| {len(tk)} · {f1(sum(r['pnl'] for r in tk))}")
                W.append(f"| {b} | {y} | " + " | ".join(cells) + " |")
        W.append("")

    inf = float("inf")
    bucket_table("Entry distance above the level, bps", lambda r: r["dist_bps"], [-inf, 10, 15, 20, 25, inf], ["< 10", "10–15", "15–20", "20–25", "≥ 25"])
    bucket_table("Seconds from entry to the level touch", lambda r: r["touch_s"], [-inf, 1, 10, 60, 600, inf], ["< 1", "1–10", "10–60", "60–600", "≥ 600"])
    bucket_table("How far below the level the price went (bps of the level, before the exit)", lambda r: r["beyond_bps"], [-inf, 3, 10, 20, 40, inf],
                 ["< 3", "3–10", "10–20", "20–40", "≥ 40"])
    bucket_table("Hold time, s", lambda r: r["hold_s"], [-inf, 10, 60, 300, 1800, inf], ["< 10", "10–60", "60–300", "300–1800", "≥ 1800"])
    bucket_table("Coin age, days", lambda r: r["age_d"], [-inf, 30, 90, 365, inf], ["≤ 30", "31–90", "91–365", "> 365"])
    bucket_table("Entry hour GMT+4", lambda r: r["hour4"], [0, 4, 8, 12, 16, 20, 24], ["00–04", "04–08", "08–12", "12–16", "16–20", "20–24"])
    bucket_table("Take-1 distance from entry, bps (≈ 1 NATR step)", lambda r: r["tk1_bps"], [-inf, 45, 50, 60, 80, inf], ["< 45", "45–50", "50–60", "60–80", "≥ 80"])

    W.append("### 1.3 Path of small losses (tick replay; MFE = best price in our favour, MAE = worst against, both from the entry)\n")
    W.append("| base | year | n | MFE < 50 % of take-1 distance | 50–80 % | ≥ 80 % | MAE before the touch ≥ 30 bps | exit within 10 s | gross > 0 (fees made it a loss) n · $ | "
             "within 60 min after the exit: price reached the take-1 price | … reached the stop price |")
    W.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for b, _, _ in BASES:
        for y in YEARS:
            xs = [r for r in B[(b, y)] if r["c"] == "small"]
            fr = [r["mfe_bps"] / r["tk1_bps"] for r in xs]
            gp = [r for r in xs if r["gross"] > 0]
            W.append(f"| {b} | {y} | {len(xs)} | {sum(f < .5 for f in fr)} | {sum(.5 <= f < .8 for f in fr)} | {sum(f >= .8 for f in fr)} | "
                     f"{sum(r['mae_pre_touch_bps'] >= 30 for r in xs)} | {sum(r['hold_s'] < 10 for r in xs)} | {len(gp)} · {f1(sum(r['pnl'] for r in gp))} | "
                     f"{sum(r['post_tk1'] == 1 for r in xs)} | {sum(r['post_stop'] == 1 for r in xs)} |")
    W.append("")

    # ---------------------------------------------------------------- §2 kinds
    W.append("## 2. Kinds of small losses\n")
    W.append("Kinds (mutually exclusive, in this order): " + "; ".join(f"**{k}** — {t}" for k, t in KINDS) + ".\n")
    W.append("| base | year | " + " | ".join(f"{k} n · $" for k, _ in KINDS) + " | all |")
    W.append("|---|---|" + "---|" * (len(KINDS) + 1))
    for b, _, _ in BASES:
        for y in YEARS:
            xs = [r for r in B[(b, y)] if r["c"] == "small"]
            W.append(f"| {b} | {y} | " + " | ".join(ln((sum(r['k'] == k for r in xs), sum(r['pnl'] for r in xs if r['k'] == k))) for k, _ in KINDS) +
                     f" | {ln((len(xs), sum(r['pnl'] for r in xs)))} |")
    W.append("\nPer kind, where the $ sits (lot 1 / lot 2 / fees), K5N:\n")
    W.append("| year | kind | n | lot 1 $ | lot 2 $ | of which fees $ | median entry dist bps | median depth below level bps | exits within 10 s |")
    W.append("|---|---|---|---|---|---|---|---|---|")
    for y in YEARS:
        for k, _ in KINDS:
            xs = [r for r in B[("K5N", y)] if r["k"] == k]
            if not xs:
                continue
            md = sorted(r["dist_bps"] for r in xs)[len(xs) // 2]
            mb = sorted(r["beyond_bps"] for r in xs)[len(xs) // 2]
            W.append(f"| {y} | {k} | {len(xs)} | {f1(sum(num(r['net1']) for r in xs))} | {f1(sum(num(r['net2']) for r in xs if r['lot2'] == '1'))} | "
                     f"{f1(-sum(r['fees'] for r in xs))} | {md:.1f} | {mb:.1f} | {sum(r['hold_s'] < 10 for r in xs)} |")
    W.append("")
    for b, _, _ in BASES:
        W.append(f"**{b} — small losses by month and kind (n · $)**\n")
        W.append("| month | " + " | ".join(f"{y} {k}" for y in YEARS for k, _ in KINDS) + " | 2025 all | 2026 all |")
        W.append("|---|" + "---|" * (2 * len(KINDS) + 2))
        for m in [f"{i:02d}" for i in range(1, 13)]:
            cells = []
            for y in YEARS:
                for k, _ in KINDS:
                    xs = [r for r in B[(b, y)] if r["k"] == k and r["m"] == m]
                    cells.append(ln((len(xs), sum(r["pnl"] for r in xs))) if xs else "0")
            for y in YEARS:
                xs = [r for r in B[(b, y)] if r["c"] == "small" and r["m"] == m]
                cells.append(ln((len(xs), sum(r["pnl"] for r in xs))) if xs else "0")
            W.append(f"| {m} | " + " | ".join(cells) + " |")
        W.append("")

    # ---------------------------------------------------------------- §3 candidates
    W.append("## 3. Candidates (PS-1224) — stops / small losses / wins, base → variant\n")
    V = {}
    for b, cell, pre in BASES:
        for y in YEARS:
            V[(b, y, "base")] = B[(b, y)]
            for e in EC:
                V[(b, y, e)] = load_cell(root, y, pre + e)
            for s in SC:
                rs = []
                for r in B[(b, y)]:
                    x = dict(r)
                    if r["lot2"] == "1":
                        q = sim[(b, r["sym"], r["ent"])]
                        new2 = 0.0 if s == "S1" else float(q["n2_a" if s == "S2a" else "n2_b"])
                        x["pnl"] = r["pnl"] - float(q["net2"]) + new2
                    x["c"] = cls(x["kind"], x["pnl"])
                    rs.append(x)
                V[(b, y, s)] = rs
    names = {"base": "base", **EC, **SC}
    W.append("| variant | base | year | trades | stops n · $ | small losses n · $ | wins n · $ | Σ $ (Δ) | new highs | longest d w/o high | dd $ | months Δ$ + / − |")
    W.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
    summ = {}
    for v in names:
        for b, _, _ in BASES:
            for y in YEARS:
                s0, s1 = stat(V[(b, y, "base")], y), stat(V[(b, y, v)], y)
                summ[(v, b, y)] = (s0, s1)
                m0, m1 = months(V[(b, y, "base")], y), months(V[(b, y, v)], y)
                dm = [sum(r["pnl"] for r in m1.get(m, [])) - sum(r["pnl"] for r in m0.get(m, [])) for m in sorted(set(m0) | set(m1))]
                mp = f"{sum(d > 0.005 for d in dm)} / {sum(d < -0.005 for d in dm)}" if v != "base" else ""
                d = s1["S"] - s0["S"]

                def tr(a, c):
                    return ln(s1["L"][c]) if v == "base" else f"{ln(s1['L'][c])} ({s1['L'][c][0] - s0['L'][c][0]:+d}; {f1(s1['L'][c][1] - s0['L'][c][1])})"
                W.append(f"| {v} {names[v] if v != 'base' else ''} | {b} | {y} | {s1['n']} | {tr(0, 'stop')} | {tr(0, 'small')} | {tr(0, 'win')} | {f1(s1['S'])}"
                         f"{'' if v == 'base' else ' (' + f1(d) + ')'} | {s1['nh']} | {s1['gap']:.0f} | {s1['dd']:.0f} | {mp} |")
    W.append("")
    # pass table
    W.append("### 3.1 Prereg rule (check-year, both bases: small $ better, stops $ not worse by more than the small gain, ΔΣ > 0, dd ≤ 1,2 × base)\n")
    W.append("| variant | K5N 2025 Δ small $ / Δ stops $ / ΔΣ | K5N 2026 | K0 2025 | K0 2026 | holds 2025 (both bases) | holds 2026 (both bases) |")
    W.append("|---|---|---|---|---|---|---|")

    def ok(v, b, y):
        s0, s1 = summ[(v, b, y)]
        dsm = s1["L"]["small"][1] - s0["L"]["small"][1]
        dst = s1["L"]["stop"][1] - s0["L"]["stop"][1]
        return dsm > 0 and dst >= -dsm and s1["S"] > s0["S"] and s1["dd"] <= 1.2 * s0["dd"]

    def dl(v, b, y):
        s0, s1 = summ[(v, b, y)]
        return f"{f1(s1['L']['small'][1] - s0['L']['small'][1])} / {f1(s1['L']['stop'][1] - s0['L']['stop'][1])} / {f1(s1['S'] - s0['S'])}"
    for v in list(EC) + list(SC):
        W.append(f"| {v} {names[v]} | {dl(v, 'K5N', '2025')} | {dl(v, 'K5N', '2026')} | {dl(v, 'K0', '2025')} | {dl(v, 'K0', '2026')} | "
                 f"{'yes' if ok(v, 'K5N', '2025') and ok(v, 'K0', '2025') else 'no'} | {'yes' if ok(v, 'K5N', '2026') and ok(v, 'K0', '2026') else 'no'} |")
    W.append("")
    for yp, yc in (("2025", "2026"), ("2026", "2025")):
        cand = [v for v in list(EC) + list(SC) if summ[(v, "K5N", yp)][1]["L"]["small"][1] > summ[(v, "K5N", yp)][0]["L"]["small"][1]]
        if cand:
            pick = max(cand, key=lambda v: summ[(v, "K5N", yp)][1]["S"] - summ[(v, "K5N", yp)][0]["S"])
            W.append(f"- Pick on {yp} (K5N, best ΔΣ among the {len(cand)} that cut small-loss $): **{pick} {names[pick]}** → check {yc}: "
                     f"K5N {'PASS' if ok(pick, 'K5N', yc) else 'FAIL'}, K0 {'PASS' if ok(pick, 'K0', yc) else 'FAIL'}.")
    W.append("")

    # class changes for engine cells (same signal) and static
    W.append("### 3.2 What changed, trade by trade (same signal = coin + signal ms; counts and $ of the variant trade)\n")
    W.append("| variant | base | year | small → win | small → stop | win → small | win → stop | stop → non-stop | new trades n · $ | gone trades n · $ |")
    W.append("|---|---|---|---|---|---|---|---|---|---|")
    chg = []
    for v in list(EC) + list(SC):
        for b, _, _ in BASES:
            for y in YEARS:
                m0 = {(r["sym"], r["sig_abs"]): r for r in V[(b, y, "base")]}
                m1 = {(r["sym"], r["sig_abs"]): r for r in V[(b, y, v)]}
                t = collections.defaultdict(lambda: [0, 0.0])
                for k, r1 in m1.items():
                    r0 = m0.get(k)
                    if r0 is None:
                        t["new"][0] += 1
                        t["new"][1] += r1["pnl"]
                        continue
                    if r0["c"] != r1["c"] or abs(r0["pnl"] - r1["pnl"]) > 0.005:
                        chg.append(dict(variant=v, base=b, year=y, sym=k[0], sig_abs=k[1], day=r0["day"], c0=r0["c"], c1=r1["c"], pnl0=round(r0["pnl"], 3),
                                        pnl1=round(r1["pnl"], 3), kind0=r0["kind"], kind1=r1["kind"], skind=r0.get("k", "")))
                    if r0["c"] != r1["c"]:
                        t[(r0["c"], r1["c"])][0] += 1
                        t[(r0["c"], r1["c"])][1] += r1["pnl"] - r0["pnl"]
                for k, r0 in m0.items():
                    if k not in m1:
                        t["gone"][0] += 1
                        t["gone"][1] += r0["pnl"]
                st_ns = [t[("stop", "small")][0] + t[("stop", "win")][0], t[("stop", "small")][1] + t[("stop", "win")][1]]
                W.append(f"| {v} | {b} | {y} | {ln(t[('small', 'win')])} | {ln(t[('small', 'stop')])} | {ln(t[('win', 'small')])} | {ln(t[('win', 'stop')])} | "
                         f"{ln(st_ns)} | {ln(t['new'])} | {ln(t['gone'])} |")
    W.append("\n(Δ$ columns of transitions = variant $ − base $ of those trades.)\n")
    W.append("### 3.2b Δ$ by what the trade was in the base (same signal): small-loss kinds A / B / C / D, base wins, base stops\n")
    W.append("| variant | base | year | A Δ$ | B Δ$ | C Δ$ | D Δ$ | base wins Δ$ | base stops Δ$ |")
    W.append("|---|---|---|---|---|---|---|---|---|")
    for v in list(EC) + list(SC):
        for b, _, _ in BASES:
            for y in YEARS:
                m1 = {(r["sym"], r["sig_abs"]): r for r in V[(b, y, v)]}
                acc = collections.defaultdict(float)
                for r0 in V[(b, y, "base")]:
                    r1 = m1.get((r0["sym"], r0["sig_abs"]))
                    g = r0["k"] if r0["c"] == "small" else r0["c"]
                    acc[g] += (r1["pnl"] if r1 else 0.0) - r0["pnl"]
                W.append(f"| {v} | {b} | {y} | " + " | ".join(f1(acc[g]) for g in ("A", "B", "C", "D", "win", "stop")) + " |")
    W.append("")
    with open(chp, "w", newline="") as f:
        wr = csv.DictWriter(f, ["variant", "base", "year", "sym", "sig_abs", "day", "skind", "c0", "c1", "kind0", "kind1", "pnl0", "pnl1"])
        wr.writeheader()
        wr.writerows(chg)

    # month tables for every candidate on K5N and K0: Δ small $, Δ stops $, Δ wins $ per month
    W.append("### 3.3 Months: Δ per line (variant − base), small $ / stops $ / wins $\n")
    for v in list(EC) + list(SC):
        for b, _, _ in BASES:
            W.append(f"**{v} {names[v]} — {b}**\n")
            W.append("| month | 2025 Δ small · Δ stops · Δ wins $ | 2025 ΔΣ | 2026 Δ small · Δ stops · Δ wins $ | 2026 ΔΣ |")
            W.append("|---|---|---|---|---|")
            for m in [f"{i:02d}" for i in range(1, 13)]:
                cells = []
                for y in YEARS:
                    a0 = [r for r in V[(b, y, "base")] if r["m"] == m]
                    a1 = [r for r in V[(b, y, v)] if r["m"] == m]
                    L0, L1 = lines(a0), lines(a1)
                    cells.append(f"{f1(L1['small'][1] - L0['small'][1])} · {f1(L1['stop'][1] - L0['stop'][1])} · {f1(L1['win'][1] - L0['win'][1])}")
                    cells.append(f1(sum(r["pnl"] for r in a1) - sum(r["pnl"] for r in a0)))
                W.append(f"| {m} | " + " | ".join(cells) + " |")
            W.append("")
    open(outp, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
