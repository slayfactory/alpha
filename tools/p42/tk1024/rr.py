#!/usr/bin/env python3
"""TK-1024 risk:reward count of the wide-stop cells (owner 12.12: «При стопе 4-8% ... риск реварт ... Проверь сам»). Descriptive, no engine run, seen data.

Reads the stored trade files through the one reader (`lib.py`: first-come, entries up to 13.11.2026, % of the deposit at position = deposit, no leverage) and adds
the planned take / stop prices from `short-orders.csv` (lot 0, first `place` event of take1 … take8 and of the stop) — the trade file has no NATR, the engine's own take prices carry it.

  planned R:R of a trade = (take distance from the lot-0 entry fill, % of entry) / stop %      (take 1, take 8, mean of the 8 takes = the take half if all 8 fill)
  realized: win = pnl > 0, loss = pnl <= 0 (stops + small minuses; the card's R:R definition of tools/p42/tk999/report.py), stops split out
  R multiple of a trade = pnl % of the deposit (net of fee, slip, funding) / S      («R_dep»: the risk of the FULL position = S % of the deposit)
  R_fill = pnl % / (S x share of the position filled): lot 2 is a later limit (e2) and stays unfilled in many trades, then the loss at the stop is ~ S / 2 of the deposit
Means only (owner rule: no medians). Decimal comma as the card.

  srv: PYTHONPATH=/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python rr.py <out.md>
"""
import csv
import os
import sys

import lib as L

NEW, OLD = "/data/tk1024/run", "/data/tk985/p3/run"
CELLS = [(2.5, 1), (4, 2), (5, 2), (6, 2), (8, 2), (6, 3), (6, 4), (10, 2)]      # (S %, M); base first, S 10 for contrast
T = L.T


def root_of(cell):
    return NEW if os.path.isdir(f"{NEW}/n1/{cell}") else OLD


def planned(root, cell, wins):
    """{(w, sym, level, sig): {role: px_e8}} lot 0, first `place` of take1..take8 and stop."""
    out = {}
    for w in wins:
        b = T.ms_of(T.WINDOWS[w][0])
        p = f"{root}/{w}/{cell}/short-orders.csv"
        if not os.path.exists(p):
            continue
        for r in csv.DictReader(open(p, encoding="utf-8")):
            ro = r["role"]
            if r["lot"] != "0" or r["event"] != "place" or not (ro.startswith("take") or ro == "stop"):
                continue
            d = out.setdefault((w, r["sym"], int(r["level"]), b + int(r["sig_ms"])), {})
            d.setdefault(ro, int(r["px_e8"]))
    return out


def enrich(line, s, m):
    cell = L.name(line, s, m)
    root = root_of(cell)
    rr = L.rows(root, cell)
    pl = planned(root, cell, {r["w"] for r in rr})
    out = []
    for r in rr:
        d = pl.get((r["w"], r["sym"], r["level"], r["sig"]), {})
        e = r["ent_px"]
        tk = [(e - d[f"take{i}"]) / e * 100.0 for i in range(1, 9) if f"take{i}" in d]
        stp = (d["stop"] - e) / e * 100.0 if "stop" in d else None
        l2 = any(o[0] == 1 and o[1] == "e2" and o[2] == "fill" for o in r["orders"])
        pc = r["pnl"] / 25.0
        out.append(dict(r=r, pc=pc, l2=l2, tk=tk, stp=stp, R=pc / s, Rf=pc / (s * (1.0 if l2 else 0.5))))
    return cell, root, out


def per(ts, p):
    return [t for t in ts if (t["r"]["mo"] < "2026") == (p == "2025")]


def mean(x):
    return sum(x) / len(x) if x else None


def f(x, w=2, sign=False):
    if x is None:
        return "—"
    return (f"{x:+.{w}f}" if sign else f"{x:.{w}f}").replace(".", ",")


def pair(a, b, w=2, sign=False):
    return f"{f(a, w, sign)} · {f(b, w, sign)}"


def planned_stats(ts, s):
    ok = [t for t in ts if len(t["tk"]) == 8]
    d1, d8, dm = [t["tk"][0] for t in ok], [t["tk"][7] for t in ok], [mean(t["tk"]) for t in ok]
    i8 = max(range(len(ok)), key=lambda i: d8[i]) if ok else None
    return dict(n=len(ts), ok=len(ok), d1=mean(d1), r1=mean(d1) / s if ok else None, r1max=max(d1) / s if ok else None,
                d8=mean(d8), r8=mean(d8) / s if ok else None, r8max=max(d8) / s if ok else None,
                rm=mean(dm) / s if ok else None, who8=(ok[i8]["r"]["sym"], ok[i8]["r"]["day"]) if ok else None,
                stp=mean([t["stp"] for t in ts if t["stp"] is not None]), stpdev=max((abs(t["stp"] - s) for t in ts if t["stp"] is not None), default=None))


def real_stats(ts, s):
    n = len(ts)
    w = [t for t in ts if t["pc"] > 0]
    ls = [t for t in ts if t["pc"] <= 0]
    st = [t for t in ts if t["r"]["cl"] == "stop"]
    sm = [t for t in ts if t["r"]["cl"] == "small"]
    aw, al = mean([t["pc"] for t in w]), mean([t["pc"] for t in ls])
    rr = aw / abs(al) if w and ls else None
    best = max(ts, key=lambda t: t["R"])
    bestf = max(ts, key=lambda t: t["Rf"])
    return dict(n=n, wr=100.0 * len(w) / n, be=100.0 / (1.0 + rr) if rr else None, w=(len(w), aw), l=(len(ls), al), st=(len(st), mean([t["pc"] for t in st])),
                sm=(len(sm), mean([t["pc"] for t in sm])), rr=rr, mR=mean([t["R"] for t in ts]), best=best, bestf=bestf, worstR=min(t["R"] for t in ts),
                r1=sum(1 for t in ts if t["R"] >= 1), r2=sum(1 for t in ts if t["R"] >= 2), l2=sum(1 for t in ts if t["l2"]),
                wR=mean([t["R"] for t in w]), stR=mean([t["R"] for t in st]), wRf=mean([t["Rf"] for t in w]), stRf=mean([t["Rf"] for t in st]),
                tot=sum(t["pc"] for t in ts), ws=(mean([t["pc"] for t in w]) / abs(mean([t["pc"] for t in st])) if w and st else None))


def nav(t):                                  # (n, avg %)
    return f"{t[0]} · {f(t[1], 2, True)}" if t[0] else "0 · —"


READING = """
## Reading (measured, seen data; labels, no verdict, В-282; K0N pooled 16 months, table D; K5N is the same direction)

Owner's claim (verbatim): «При стопе 4-8% у нас практически никогда не будет достигать риск реварт того значение, которое позволит стратегии жить нормальной жизнью. Проверь сам, скажи нам средний риск реварт при 4-8% и максимальный риск ревард на сделке, который возможен.»

1. **Planned (the ladder as the engine places it): the claim holds on the plan.** Take 1 pays 0,30 / 0,20 / 0,15 of the stop at S 4 / 6 / 8 (M 2); the mean of the 8 takes is 0,91 / 0,61 / 0,46 (base S 2,5 M 1: 0,24 and 0,73 — the plan was never above 1 either; R:R of the plan scales with M / S, so S 6 M 4 is 0,41 and 1,22). The 8th take: mean 1,52 / 1,01 / 0,76 R. **Maximum possible on a trade (plan, 8th take / S, max over trades, one coin BASUSDT 23.10.2025): 10,05 / 6,70 / 5,02 R** at S 4 / 6 / 8 M 2 (base 8,04; S 6 M 4 13,39) — one outlier NATR, not the typical trade.
2. **Realized: the best trade the stored cells made in 16 months is 0,58–1,15 R** — the same trade, EVAAUSDT 16.11.2025, +4,62 % of the deposit at every S of M 2 (+4,86 % at M 3, +5,02 % at M 4; base +3,65 % = 1,46 R). R ≥ 1: 1 / 0 / 0 trades of ≈ 610 at S 4 / 6 / 8 (base 3 of 615); R ≥ 2: none in any cell. How often the far takes fill is not counted here.
3. **Realized R:R (avg win / abs(avg loss), losses = stops + small minuses): 2,33 / 2,53 / 2,41 at S 4 / 6 / 8 M 2 against 1,29 for the base** — the average loss is the small minus (−0,12 %; 93–97 % of the losses at S 4–8, base 85 %), stops are 4,1 / 2,3 / 1,8 % of the trades (base 6,8 %). Against the stop alone the R:R is poor and falls with S: avg win / abs(avg stop) 0,29 / 0,20 / 0,15 (base 0,28), i.e. one stop costs ≈ 3,4 / 5,0 / 6,7 average wins (base 3,6).
4. **Break-even WR 30,1 / 28,4 / 29,3 against the actual 43,0 / 43,6 / 43,8 %** (+12,9 / +15,2 / +14,5 pp; base 43,7 vs 54,3 = +10,6 pp): the wide cells live on the win rate and few stops, not on R per trade. Mean R per trade is +0,030 / +0,023 / +0,017 (base +0,033): not higher at any S (R is divided by S, so a wider stop lowers it mechanically; the money per trade in % of the deposit is in table D, Σ P&L).
5. **The stop itself is bounded**: avg stop −1,0 R on the filled lots (R_fill); on the deposit −0,5 … −0,65 S, which suggests lot 2 (a later limit) is mostly unfilled when a stop is hit (inferred from the avg stop R_dep, not counted per stop; table C); worst trade R: 2025 −1,03 … −1,04 at S 4–8 (base −1,06); 2026 −1,04 / −0,99 / −0,55 / −0,53 at S 4 / 5 / 6 / 8 (base −1,22): no gap beyond ≈ 1,2 S in 16 months.
6. **Arithmetic buffer (not a forecast)**: the 16-month Σ would be erased by 33 / 26 / 18 more stops at S 4 / 6 / 8 (seen 25 / 14 / 11 stops of ≈ 610 trades). At S 8 the margin is the thinnest, at S 4 the widest.

**Weak points.** Seen data: the block S 4–8 × M 2–4 was found after the look (TK-1024); this count adds no trial (descriptive, 8 cells × 2 lines already read). The best trade and the max planned R are single trades. The mean R is a mixed per-trade mean as the brief asked (RULEBOOK form: sum + count — tables C, D). Planned distances are the lot-0 take prices of the order log from the lot-0 entry fill; the NATR is not in the trade file, so it is taken from the take prices (the stop distance equals S to 0,015 % — check table). 2026 has 11 months, 2025 has 5; n of stops per cell and period is 3–22, so every stop average is a small-count mean.

**Development paths.** What works: the wide stop cuts the stop count 1,7–3,8× (S 4–8) and WR stays 13–15 pp over break-even (base +10,6); M 2 lifts the avg win from +0,43–0,45 to +0,62–0,70 %. Why R stays low (guess, not counted): the far takes of the plan are rarely paid and the trail half returns less than the plan (the trade file has `takes` filled per trade — not read here). Next: (a) S 4 × M 4 (plan ratio M / S = 1: mean-of-8 plan R:R ≈ 1,8, model) read on the same days; (b) how many takes are filled and what the trail half returns (R of the realized exit vs the plan); (c) the owner names the R:R he needs, then the table D column «break-even WR» is the check; (d) any change needs its own prereg on days not yet seen (the block is «found after the look»).
"""


def main(out):
    P = []
    P.append("# TK-1024 — risk:reward of the wide-stop cells (descriptive count on stored trade files, no engine run; measured, seen data)\n")
    P.append("Units: % of the deposit at position = deposit, no leverage (trade P&L net of fee, slip 1 bp, funding; engine fill line); entries 01.08.2025–13.11.2026, 2025 = 5 months, 2026 = 11 months; "
             "first-come, one position (the TK-1024 reader `tools/p42/tk1024/lib.py`). S = stop % of the entry price, M = take-ladder scale (8 takes from M×1 to M×5 NATR on 50 % of the lot, rest trailed). "
             "Pairs `a · b` = 2025 · 2026. Script `tools/p42/tk1024/rr.py`. Decimal comma as the card.\n")
    chk = []
    allr = {}
    for line in L.LINES:
        data = {}
        for s, m in CELLS:
            cell, root, ts = enrich(line, s, m)
            data[(s, m)] = (cell, ts)
        allr[line] = data
        P.append(f"\n## {line}\n")
        P.append("### A. Planned R:R of the take ladder (take distance from the lot-0 entry fill, % of entry; R = distance / S; mean over trades of the period · max over trades)\n")
        P.append("| cell (S, M) | trades | take 1 dist % mean | take 1 R:R mean | take 1 R:R max | take 8 dist % mean | take 8 R:R mean | take 8 R:R max (symbol, entry day) | mean of 8 takes R:R mean | stop dist % mean (check = S) |")
        P.append("|---|---|---|---|---|---|---|---|---|---|")
        for (s, m), (cell, ts) in data.items():
            ps = {p: planned_stats(per(ts, p), s) for p in L.PER}
            a, b = ps["2025"], ps["2026"]
            chk.append((line, cell, a["n"] - a["ok"], b["n"] - b["ok"], max(a["stpdev"] or 0, b["stpdev"] or 0)))
            P.append(f"| {cell} (S {f(s, 1)}, M {m}) | {a['n']} · {b['n']} | {pair(a['d1'], b['d1'])} | {pair(a['r1'], b['r1'])} | {pair(a['r1max'], b['r1max'])} | {pair(a['d8'], b['d8'])} | {pair(a['r8'], b['r8'])} | "
                     f"{pair(a['r8max'], b['r8max'])} ({a['who8'][0]} {a['who8'][1]} · {b['who8'][0]} {b['who8'][1]}) | {pair(a['rm'], b['rm'])} | {pair(a['stp'], b['stp'])} |")
        for p in L.PER:
            P.append("")
            P.append(f"### B-{p}. Realized, {line} {p} (win = P&L > 0; loss = P&L ≤ 0 = stops + small minuses; R:R = avg win / abs(avg loss); break-even WR = 1 / (1 + R:R); R = trade P&L % / S)\n")
            P.append("| cell | trades | WR % | break-even WR % | WR − break-even pp | wins n · avg % | losses n · avg % | of them stops n · avg % | small minuses n · avg % | stops % of trades | realized R:R | avg win / abs(avg stop) | mean R | best trade R (symbol, entry day) | R ≥ 1 n (%) | R ≥ 2 n (%) | worst R |")
            P.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
            for (s, m), (cell, ts) in data.items():
                x = real_stats(per(ts, p), s)
                b = x["best"]
                P.append(f"| {cell} | {x['n']} | {f(x['wr'], 1)} | {f(x['be'], 1)} | {f(x['wr'] - x['be'], 1, True)} | {nav(x['w'])} | {nav(x['l'])} | {nav(x['st'])} | {nav(x['sm'])} | {f(100.0 * x['st'][0] / x['n'], 1)} | {f(x['rr'])} | {f(x['ws'])} | {f(x['mR'], 3, True)} | "
                         f"{f(b['R'], 2, True)} R = {f(b['pc'], 2, True)} % ({b['r']['sym']} {b['r']['day']}) | {x['r1']} ({f(100.0 * x['r1'] / x['n'], 1)}) | {x['r2']} ({f(100.0 * x['r2'] / x['n'], 1)}) | {f(x['worstR'], 2, True)} |")
        P.append("")
        P.append(f"### C-{line}. Lot 2 and the stop in R (lot 2 = later limit e2; unfilled → a stop costs ≈ S/2 of the deposit; R_dep = P&L % / S, R_fill = P&L % / (S × share of the position filled)); `2025 · 2026`\n")
        P.append("| cell | trades | lot 2 filled n | Σ P&L % (n) | avg stop R_dep | avg stop R_fill | avg win R_dep | avg win R_fill |")
        P.append("|---|---|---|---|---|---|---|---|")
        for (s, m), (cell, ts) in data.items():
            xs = {p: real_stats(per(ts, p), s) for p in L.PER}
            a, b = xs["2025"], xs["2026"]
            P.append(f"| {cell} | {a['n']} · {b['n']} | {a['l2']} · {b['l2']} | {pair(a['tot'], b['tot'], 1, True)} | {pair(a['stR'], b['stR'], 2, True)} | {pair(a['stRf'], b['stRf'], 2, True)} | "
                     f"{pair(a['wR'], b['wR'], 2, True)} | {pair(a['wRf'], b['wRf'], 2, True)} |")
        P.append("")
        P.append(f"### D-{line}. Both periods pooled (16 months, 2025 + 2026 trades together; means over trades; the first-number columns of the card are not changed)\n")
        P.append("| cell | trades | WR % | break-even WR % | realized R:R | avg win / abs(avg stop) | stops n (%) | planned take 1 R:R mean · max | planned take 8 R:R mean · max | planned mean-of-8 R:R mean | best trade R (symbol, entry day) | R ≥ 1 n | mean R | Σ P&L % 16 mo | avg stop % | stops that would erase Σ (arithmetic: Σ / abs(avg stop)) |")
        P.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for (s, m), (cell, ts) in data.items():
            x, pp_ = real_stats(ts, s), planned_stats(ts, s)
            b = x["best"]
            P.append(f"| {cell} | {x['n']} | {f(x['wr'], 1)} | {f(x['be'], 1)} | {f(x['rr'])} | {f(x['ws'])} | {x['st'][0]} ({f(100.0 * x['st'][0] / x['n'], 1)}) | {f(pp_['r1'])} · {f(pp_['r1max'])} | {f(pp_['r8'])} · {f(pp_['r8max'])} | "
                     f"{f(pp_['rm'])} | {f(b['R'], 2, True)} R = {f(b['pc'], 2, True)} % ({b['r']['sym']} {b['r']['day']}) | {x['r1']} | {f(x['mR'], 3, True)} | {f(x['tot'], 1, True)} | {f(x['st'][1], 2, True)} | {f(abs(x['tot'] / x['st'][1]), 1)} |")
    P.append("\n## Checks\n")
    P.append("| line | cell | trades without all 8 takes in the order log (2025 · 2026) | max abs(actual stop % − S) |\n|---|---|---|---|")
    for line, cell, a, b, dev in chk:
        P.append(f"| {line} | {cell} | {a} · {b} | {f(dev, 3)} |")
    P.append(READING)
    open(out, "w", encoding="utf-8").write("\n".join(P) + "\n")
    print("\n".join(P))


if __name__ == "__main__":
    main(sys.argv[1])
