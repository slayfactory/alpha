#!/usr/bin/env python3
"""TK-1036: monthly table (% of the deposit, position = deposit, no leverage) of the key engine cells, by the entry month; 16 months; the target rungs 2 / 3 / 4 / 5 % a month are marked by the count of months at or above them.
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 python monthly36.py <run root> > monthly.md
"""
import sys

import lib as L

CELLS = ["x_e25_cn", "a8_l1", "a1_l1", "cn_s6p0_m2", "a8_l2", "a1_l2", "a3_l2", "a4_l2"]
rows = {c: L.rows(sys.argv[1], c) for c in CELLS}
months = sorted({r["mo"] for c in CELLS for r in rows[c]})
print("| month | " + " | ".join(CELLS) + " |\n|---|" + "---|" * len(CELLS))
tot = {c: {} for c in CELLS}
for m in months:
    cells = []
    for c in CELLS:
        s = sum(r["pnl"] for r in rows[c] if r["mo"] == m) / 25.0
        tot[c][m] = s
        cells.append(f"{s:+.1f}")
    print(f"| {m} | " + " | ".join(cells) + " |")
print("| months ≥ 3 % | " + " | ".join(str(sum(1 for v in tot[c].values() if v >= 3)) for c in CELLS) + " |")
print("| months ≥ 5 % | " + " | ".join(str(sum(1 for v in tot[c].values() if v >= 5)) for c in CELLS) + " |")
print("| months < 0 | " + " | ".join(str(sum(1 for v in tot[c].values() if v < 0)) for c in CELLS) + " |")
print("| worst month | " + " | ".join(f"{min(tot[c].values()):+.1f}" for c in CELLS) + " |")
print("| mean over 16 months | " + " | ".join(f"{sum(tot[c].values()) / 16:+.2f}" for c in CELLS) + " |")


# ---- amendment 1, B4 (c): win rate, Sharpe and the four vessel lines by month for A8 L1, A8 L2, A1 L2; the monthly Δ A8 L1 - base with the top-3-month share (`--detail`)
if "--detail" in sys.argv:
    import calendar
    import datetime as dt

    import numpy as np

    def lines(r):
        if r["kind"] == "stop":
            return "stops"
        if r["pnl"] > 0:
            return "small wins" if r["kind"] in ("rt", "be") else "long wins"
        return "small minuses"

    def day(ms):
        return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime("%Y-%m-%d")

    for c in ("a8_l1", "a8_l2", "a1_l2"):
        rc = L.rows(sys.argv[1], c)
        print(f"\n### {c}: by entry month (% of the deposit, position = deposit; Sharpe = daily P&L by exit day inside the month × √365)\n")
        print("| month | n | WR % | Sharpe | long wins n / pp | small wins n / pp | small minuses n / pp | stops n / pp | total pp |\n|---|---|---|---|---|---|---|---|---|")
        for m in months:
            x = [r for r in rc if r["mo"] == m]
            y, mm = int(m[:4]), int(m[5:])
            nd = calendar.monthrange(y, mm)[1]
            daily = np.zeros(nd)
            for r in x:
                d = day(r["ext"])
                if d[:7] == m:
                    daily[int(d[8:]) - 1] += r["pnl"] / 25.0
            sd = daily.std(ddof=1)
            sh = daily.mean() / sd * np.sqrt(365) if sd > 0 else float("nan")
            v = {k: [0, 0.0] for k in ("long wins", "small wins", "small minuses", "stops")}
            for r in x:
                k = lines(r)
                v[k][0] += 1
                v[k][1] += r["pnl"] / 25.0
            wr = 100.0 * sum(1 for r in x if r["pnl"] > 0) / len(x) if x else float("nan")
            print(f"| {m} | {len(x)} | {wr:.0f} | {sh:+.1f} | " + " | ".join(f"{v[k][0]} / {v[k][1]:+.1f}" for k in v) + f" | {sum(r['pnl'] for r in x) / 25.0:+.1f} |")
    print("\n### monthly Δ A8 L1 − base (pp of the deposit; paired by setup, the setups of one cell only count with 0 in the other)\n")
    a8, bs = L.rows(sys.argv[1], "a8_l1"), L.rows(sys.argv[1], "x_e25_cn")
    ca, cb = {L.skey(r): r for r in a8}, {L.skey(r): r for r in bs}
    dm = {m: 0.0 for m in months}
    for k in set(ca) | set(cb):
        r0 = cb.get(k) or ca.get(k)
        dm[r0["mo"]] += ((ca[k]["pnl"] if k in ca else 0.0) - (cb[k]["pnl"] if k in cb else 0.0)) / 25.0
    tot = sum(dm.values())
    top3 = sorted(dm.values(), reverse=True)[:3]
    print("| month | Δ |\n|---|---|")
    for m in months:
        print(f"| {m} | {dm[m]:+.2f} |")
    print(f"| total over 16 months | {tot:+.2f} |\n| top 3 months | {sum(top3):+.2f} = {100 * sum(top3) / tot:.0f} % of the total |")
    print(f"| months with Δ < 0 | {[m for m in months if dm[m] < 0]} |")
