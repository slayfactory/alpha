#!/usr/bin/env python3
"""TK-914: equity metrics of the base, the engine cells and the derived subgroup cells (the idea applied only to one subgroup, the rest keeps the base trade).

  python3 stats.py <out dir with rows.csv> <engine run root> <tk911 tickf.csv>

Per base × year × cell: n, Σ $ (% of the 500 $ margin), Sharpe (daily P&L by exit day, √365), max dd $ (% margin), longest / mean days to a new high,
wins n·avg, non-stop losses n·avg, stops n·Σ, months (+ / −), halves (2025: H1 01–06 / H2 07–12; 2026: A1 01.01–30.06 / A2 01.07–24.11 / F 25.11+),
Σ without the best / worst trade, one position at a time not modelled. Derived cells (subgroup only) assume no slot effect (p = 3; checked: 0 extra trades in the engine cells).
"""
import csv
import datetime as dt
import sys
from collections import defaultdict

import numpy as np

DAY = 86_400_000


def exits(run, tickf):
    t0 = {}
    for r in csv.DictReader(open(tickf)):
        t0[r["w"]] = r["t0"]
    memo = {}

    def get(w, cell, sym, sig):
        if (w, cell) not in memo:
            d = f"{run}/fwd/{cell}" if w == "fwd" else f"{run}/hist/{w}/{cell}"
            b = int(dt.datetime.fromisoformat(t0[w]).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
            memo[(w, cell)] = {(x["sym"], x["sig_min"]): b + int(x["exit_ms"]) for x in csv.DictReader(open(f"{d}/short-trades.csv"))}
        return memo[(w, cell)].get((sym, sig))
    return get


def metrics(tr):
    """tr: list of (exit_ms, $, class) -> dict"""
    if not tr:
        return None
    by = defaultdict(float)
    for x, p, _ in tr:
        by[x // DAY] += p
    d0, d1 = min(by), max(by)
    s = np.array([by.get(d, 0.0) for d in range(d0, d1 + 1)])
    eq = np.cumsum(s)
    peak = np.maximum.accumulate(np.concatenate([[0.0], eq]))[1:]
    dd = float((peak - eq).max())
    hi, last, gaps = 0.0, -1, []
    for i, v in enumerate(eq):
        if v > hi + 1e-9:
            gaps.append(i - last)
            hi, last = v, i
    gaps.append(len(eq) - 1 - last)
    ps = [p for _, p, _ in tr]
    w = [p for _, p, c in tr if p > 0 and c != "stop"]  # TK-925: exclusive classes (TK-914 verifier defect 1: stop-class trades with $ > 0 were counted as wins too)
    lo = [p for _, p, c in tr if p <= 0 and c != "stop"]
    st = [p for _, p, c in tr if c == "stop"]
    mon = defaultdict(float)
    for x, p, _ in tr:
        mon[dt.datetime.utcfromtimestamp(x / 1000).strftime("%Y-%m")] += p
    return dict(n=len(tr), tot=sum(ps), sh=float(s.mean() / s.std(ddof=1) * np.sqrt(365)) if s.std() > 0 else 0.0, dd=dd, gmax=max(gaps), gmean=float(np.mean(gaps)),
                nw=len(w), aw=np.mean(w) if w else 0, nl=len(lo), al=np.mean(lo) if lo else 0, ns=len(st), ss=sum(st), mon=dict(mon),
                wob=sum(ps) - max(ps), wow=sum(ps) - min(ps))


def half(y, ms):
    d = dt.datetime.utcfromtimestamp(ms / 1000).strftime("%m-%d")
    if y == "2025":
        return "H1" if d <= "06-30" else "H2"
    return "A1" if d <= "06-30" else "A2" if d <= "11-24" else "F"


def main(out, run, tickf):
    R = list(csv.DictReader(open(f"{out}/rows.csv")))
    get = exits(run, tickf)
    base = {}
    cells = defaultdict(dict)
    for r in R:
        k = (r["base"], r["year"], r["w"], r["sym"], r["sig_min"])
        cb = "cn" if r["base"] == "K0N" else "c5n"
        if k not in base:
            base[k] = (get(r["w"], cb, r["sym"], r["sig_min"]), float(r["pnl"]), r["cls"], r)
        if r["idea"] == "far":
            ck = r["ckind"]
            cells[r["cell"]][k] = (get(r["w"], cb + r["cell"], r["sym"], r["sig_min"]), float(r["cpnl"]), "stop" if ck == "stop" else ("win" if float(r["cpnl"]) > 0 else "loss"), ck)
    defs = [("base", None, None)]
    for c in ("h10", "h20"):
        defs += [(c, c, None), (f"{c}·X only", c, lambda r: r["grp"] == "X"), (f"{c}·spot-pair only", c, lambda r: r["grp"] != "X"),
                 (f"{c}·08–12 only", c, lambda r: r["hour"] == "08–12"), (f"{c}·X & 08–12", c, lambda r: r["grp"] == "X" and r["hour"] == "08–12")]
    L = ["# TK-914 far take — equity metrics (money = engine net × 5, 500 $ margin, lev 5, p = 3; derived cells: the far take only on the subgroup, the rest = base trade)\n",
         "| base | year | cell | n | Σ $ (% margin) | Sharpe | dd $ (% margin) | re-high max / mean d | wins n·avg | losses n·avg | stops n·Σ | halves Δ vs base | months + / − | Σ w/o best | Σ w/o worst |",
         "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    MON = ["# TK-914 far take — months (Δ $ vs base)\n"]
    for b in ("K0N", "K5N"):
        for y in ("2025", "2026"):
            keys = [k for k in base if k[0] == b and k[1] == y]
            ref = None
            refh = None
            for nm, c, sel in defs:
                tr, hs = [], defaultdict(float)
                for k in keys:
                    x, p, cl, r = base[k]
                    if c is not None and (sel is None or sel(r)):
                        v = cells[c].get(k)
                        if v[3] == "gone":
                            continue
                        x, p, cl = v[0], v[1], v[2]
                    tr.append((x, p, cl))
                    hs[half(y, x)] += p
                m = metrics(tr)
                if ref is None:
                    ref, refh = m, hs
                hd = " / ".join(f"{h} {hs[h] - refh[h]:+.0f}" for h in sorted(refh)) if nm != "base" else " / ".join(f"{h} {hs[h]:+.0f}" for h in sorted(hs))
                mp = sum(1 for mo in ref["mon"] if m["mon"].get(mo, 0) - ref["mon"][mo] > 0.005) if nm != "base" else sum(1 for v in m["mon"].values() if v > 0)
                mn = sum(1 for mo in ref["mon"] if m["mon"].get(mo, 0) - ref["mon"][mo] < -0.005) if nm != "base" else sum(1 for v in m["mon"].values() if v < 0)
                L.append(f"| {b} | {y} | {nm} | {m['n']} | {m['tot']:+.1f} ({m['tot'] / 5:+.0f} %) | {m['sh']:.2f} | {m['dd']:.1f} ({m['dd'] / 5:.0f} %) | {m['gmax']} / {m['gmean']:.1f} | "
                         f"{m['nw']}·{m['aw']:+.2f} | {m['nl']}·{m['al']:+.2f} | {m['ns']}·{m['ss']:+.1f} | {hd} | {mp} / {mn} | {m['wob']:+.1f} | {m['wow']:+.1f} |")
                if nm != "base":
                    MON.append(f"- {b} {y} {nm}: " + ", ".join(f"{mo[5:]} {m['mon'].get(mo, 0) - ref['mon'][mo]:+.0f}" for mo in sorted(ref["mon"])))
    open(f"{out}/far-stats.md", "w").write("\n".join(L) + "\n\n" + "\n".join(MON) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(*sys.argv[1:4])
