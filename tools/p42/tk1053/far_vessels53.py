#!/usr/bin/env python3
"""TK-1053 pre-count (MODEL on stored raw rows, no fees / funding / engine fills): the far part's own return per setup under 'take at +kR, else the stop S 6 % / the 24 h cap' (k in 4,5,6,8; H0 = no take),
split into vessel lines: takes (n, sum % of far notional), stops (n, sum), cap-ended (n, sum, positive / negative). Input: mfe_mae_raw.json of mfe_mae53.py + kb/task/TK-1026/data/trades.csv (e8 per row, same order).
  python tools/p42/tk1053/far_vessels53.py <mfe_mae_raw.json> kb/task/TK-1026/data/trades.csv"""
import csv
import json
import sys

import numpy as np

K = (4, 5, 6, 8)


def main(raw, trades):
    res = json.load(open(raw))
    e8 = [int(r["e8"]) for r in csv.DictReader(open(trades))]
    print("| take | year | n | takes n · sum % | stops n · sum % | cap-ended n · sum % (up n · down n) | mean % per far part | share of far parts with a take |")
    print("|---|---|---|---|---|---|---|---|")
    for kk in (None,) + K:
        for per in ("2025", "2026", "all"):
            n = tk = st = cp = 0
            stk = stp = cpk = cpu = cpd = 0
            tot = 0.0
            for x, e in zip(res, e8):
                rec = x["rec"]
                if not x["full"] or rec is None or (per != "all" and x["per"] != per):
                    continue
                n += 1
                t = rec.get(f"k{kk}") if kk else None
                if t:
                    g = kk * 2.5
                    tk += 1; tot += g; stk += g
                else:
                    g = 100.0 * (e - rec["end_px"]) / e
                    tot += g
                    if rec["stopped"]:
                        st += 1; stp += g
                    else:
                        cp += 1; cpk += g; cpu += g > 0; cpd += g <= 0
            name = "H0 (no take)" if kk is None else f"+{kk}R ({kk * 2.5:.1f} %)"
            print(f"| {name} | {per} | {n} | {tk} · {stk:+.0f} | {st} · {stp:+.0f} | {cp} · {cpk:+.0f} ({cpu} · {cpd}) | {tot / max(n, 1):+.2f} | {100 * tk / max(n, 1):.0f} % |")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
