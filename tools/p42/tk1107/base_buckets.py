#!/usr/bin/env python3
"""TK-1107: the base lines K0N + e / K5N + e on the engine line E, month by month with the 17th bucket (the 27 unseen days 14.11-10.12.2026) beside the 16.

  base_buckets.py <TK-1003 rows.csv> <out.md>        stdlib only (runs on the PC)

rows.csv: fc = 1 rows of the cell (the engine's one-position-at-a-time trades), pct = the trade result in % of the deposit (E line, fixed size), cl = stop / small / win.
Buckets: 2025-08 .. 2026-10 whole months (15), 2026-11 = 01-13.11 (the 16th, the K window), the 17th = 14.11-10.12 (27 days, the unseen days of TK-1000).
"""
import csv
import sys
from collections import defaultdict


def bucket(day):
    if day <= "2026-11-13":
        return day[:7]
    return "17th 14.11-10.12"


def main(path, out):
    rows = [r for r in csv.DictReader(open(path, encoding="utf-8")) if r["fc"] == "1"]
    L = []
    P = L.append
    P("# TK-1107 — the base lines on E, by bucket, with the 17th bucket (14.11–10.12.2026) beside the 16\n")
    P("Source: `kb/task/TK-1003/data/rows.csv`, fc = 1 rows (first-come, one place), % of the deposit on the engine line E, fee Bybit VIP 3. Label: измерено. "
      "The 17th bucket (27 days) was unseen for the rule choice and is used up once read: a second rule checked on it is in-sample. Seen data: the 16 buckets, found after the look for any rule written after reading them.\n")
    for cell in ("K0N", "K5N"):
        rs = [r for r in rows if r["cell"] == cell]
        by = defaultdict(lambda: defaultdict(lambda: [0, 0.0]))
        for r in rs:
            b = bucket(r["day"])
            by[b][r["cl"]][0] += 1
            by[b][r["cl"]][1] += float(r["pct"])
        P(f"\n## {cell} + e — trades n · Σ % by vessel and NET % of the deposit, per bucket\n")
        P("| bucket | n | stops n · Σ% | small minuses n · Σ% | wins n · Σ% | NET % |")
        P("|---|---|---|---|---|---|")
        tot16 = [0, 0.0]
        tot17 = [0, 0.0]
        keys = sorted(k for k in by if not k.startswith("17th")) + ["17th 14.11-10.12"]
        for b in keys:
            if b not in by:
                continue
            v = by[b]
            n = sum(x[0] for x in v.values())
            net = sum(x[1] for x in v.values())
            P(f"| {b} | {n} | {v['stop'][0]} · {v['stop'][1]:+.2f} | {v['small'][0]} · {v['small'][1]:+.2f} | {v['win'][0]} · {v['win'][1]:+.2f} | {net:+.2f} |")
            tgt = tot17 if b.startswith("17th") else tot16
            tgt[0] += n
            tgt[1] += net
        P(f"\n- 16 buckets (01.08.2025–13.11.2026): {tot16[0]} trades, Σ {tot16[1]:+.2f} % → {tot16[1] / 16:.2f} a month (÷ 16) — the unit of the plan; ÷ 15.4 (calendar 470 days) {tot16[1] / 15.4:.2f}.")
        P(f"- 17th bucket (14.11–10.12): {tot17[0]} trades, Σ {tot17[1]:+.2f} %.")
        s17 = tot16[1] + tot17[1]
        P(f"- 17 buckets (to 10.12): {tot16[0] + tot17[0]} trades, Σ {s17:+.2f} % → {s17 / 17:.2f} a month (÷ 17).")
        rung16 = int(tot16[1] / 16)
        rung17 = int(s17 / 17)
        P(f"- Rung (ladder 2 → 3 → 4 → 5, unleveraged, 500 $): ÷ 16 reads rung {rung16}, next {rung16 + 1}; ÷ 17 reads rung {rung17}, next {rung17 + 1}. «Next rung» of the plan is read on the ÷ 16 line; the ÷ 17 line is the same engine line with the unseen days added and is the more recent state.")
    open(out, "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L))


if __name__ == "__main__":
    main(*sys.argv[1:3])
