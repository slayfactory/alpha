#!/usr/bin/env python3
"""TK-1107 Wave 1A W-20 (local, seconds): does the monthly supply of long (trail) wins predict the far part's monthly Δ?
Supply = K0N first-come trail wins by ENTRY month (TK-1003 rows.csv, 16 seen months; kind trail, class win). Far-part Δ by month = (a) the TK-1024 «far take alone ×2» minus the base (monthly.md K0N block, the ledger
lever of W-01), (b) the engine p10k4 and p10h0 monthly Δ (printed in far.md section 2.2). 16 points, descriptive: Spearman ρ with a 90 % month-bootstrap interval and an exact permutation share; same month and
the supply of the month before (lag 1, the only form a switch could use). One realisation, 16 months: not a test.
  local: python tools/p42/tk1107/w1a_w20.py <repo root> > kb/task/TK-1107/data/wave1-1a/w20.md
"""
import csv
import re
import sys

import numpy as np
from scipy.stats import rankdata


def main(root):
    rows = list(csv.DictReader(open(f"{root}/kb/task/TK-1003/data/rows.csv", encoding="utf-8")))
    k0 = [r for r in rows if r["cell"] == "K0N" and r["fc"] == "1" and r["day"] <= "2026-11-13"]
    months = sorted({r["day"][:7] for r in k0})
    assert len(months) == 16
    tw = {m: sum(1 for r in k0 if r["day"][:7] == m and r["kind"] == "trail" and r["cl"] == "win") for m in months}
    allw = {m: sum(1 for r in k0 if r["day"][:7] == m and r["cl"] == "win") for m in months}
    ntr = {m: sum(1 for r in k0 if r["day"][:7] == m) for m in months}
    txt = open(f"{root}/kb/task/TK-1024/data/monthly.md", encoding="utf-8").read().split("### K5N")[0]
    base, far = {}, {}
    for ln in txt.splitlines():
        m = re.match(r"\| (20\d\d-\d\d) \| ([+-][\d.]+) \(\d+\) \| ([+-][\d.]+) \(\d+\)", ln)
        if m:
            base[m.group(1)], far[m.group(1)] = float(m.group(2)), float(m.group(3))
    d_far = {m: far[m] - base[m] for m in months}
    f = open(f"{root}/kb/task/TK-1107/data/wave1-1a/far.md", encoding="utf-8").read()
    sec = f.split("### 2.2 By month")[1].split("27 unseen days")[0]
    d4, d0 = {}, {}
    for ln in sec.splitlines():
        m = re.match(r"\| (20\d\d-\d\d) \| \d+ \| ([+-][\d.]+) \| ([+-][\d.]+) \|", ln)
        if m:
            d4[m.group(1)], d0[m.group(1)] = float(m.group(2)), float(m.group(3))
    assert len(d4) == 16, len(d4)
    print("# TK-1107 Wave 1A — W-20: the monthly supply of long wins against the far part's monthly Δ (descriptive, local; seen, 16 points)\n")
    print("Supply = K0N first-come trail wins by entry month; Δ = pp of the deposit in the month. «ρ» = Spearman; interval = 90 % bootstrap over the 16 months (4000 draws, seed 1107); «perm» = share of 20 000 "
          "permutations of the months with |ρ| at least as large. Descriptive: 16 months, one realisation, five related looks. (m)\n")
    print("| month | trades | wins | trail wins | far take alone ×2 Δ (TK-1024) | p10k4 Δ (engine) | p10h0 Δ (engine) |\n|---|---|---|---|---|---|---|")
    for m in months:
        print(f"| {m} | {ntr[m]} | {allw[m]} | {tw[m]} | {d_far[m]:+.2f} | {d4[m]:+.2f} | {d0[m]:+.2f} |")
    x = np.array([tw[m] for m in months], float)
    rng = np.random.default_rng(1107)

    def pear(a, b):
        a = a - a.mean()
        b = b - b.mean()
        d = np.sqrt((a * a).sum() * (b * b).sum())
        return float((a * b).sum() / d) if d > 0 else float("nan")

    def line(name, y, lag):
        xs = x[:-1] if lag else x
        ys = y[1:] if lag else y
        rx, ry = rankdata(xs), rankdata(ys)
        r0 = pear(rx, ry)
        bs = []
        for _ in range(4000):
            i = rng.integers(0, len(xs), len(xs))
            if len(set(xs[i])) < 2 or len(set(ys[i])) < 2:
                continue
            bs.append(pear(rankdata(xs[i]), rankdata(ys[i])))
        pm_ = np.array([rng.permutation(ry) for _ in range(20000)])
        rxc = rx - rx.mean()
        prm = pm_ - pm_.mean(axis=1, keepdims=True)
        cor = (prm * rxc).sum(axis=1) / np.sqrt((prm * prm).sum(axis=1) * (rxc * rxc).sum())
        perm = float(np.mean(np.abs(cor) >= abs(r0) - 1e-12))
        return f"| {name} | {'lag 1 (the month before)' if lag else 'same month'} | {len(xs)} | {r0:+.2f} | {np.percentile(bs, 5):+.2f} / {np.percentile(bs, 95):+.2f} | {int(round(perm * 20000))} of 20000 |"
    print("\n| far part Δ | supply used | points | Spearman ρ | 90 % bootstrap | permutations at least as extreme |\n|---|---|---|---|---|---|")
    for nm, d in (("far take alone ×2 (ledger lever)", d_far), ("p10k4 engine", d4), ("p10h0 engine", d0)):
        y = np.array([d[m] for m in months], float)
        for lag in (False, True):
            print(line(nm, y, lag))
    neg = [m for m in months if d_far[m] < 0]
    pos = [m for m in months if d_far[m] >= 0]
    def bands(ms):
        return (f"{sum(1 for m in ms if tw[m] <= 5)} of {len(ms)} months with 0–5 trail wins, {sum(1 for m in ms if 6 <= tw[m] <= 9)} with 6–9, {sum(1 for m in ms if tw[m] >= 10)} with 10 or more "
                f"(Σ {sum(tw[m] for m in ms)} trail wins)")
    print(f"\nMonths where the far take alone was negative: {len(neg)} ({', '.join(neg)}): {bands(neg)}; months at zero or above: {len(pos)}: {bands(pos)} — a split of 16 months, no more. (m)")
    q = {}
    for m in months:
        q.setdefault(("2025" if m < "2026" else "2026") + ("-Q1" if m[5:] in ("01", "02", "03") else "-Q2" if m[5:] in ("04", "05", "06") else "-Q3" if m[5:] in ("07", "08", "09") else "-Q4"), []).append(tw[m])
    print("\nTrail wins by quarter (n of months · sum): " + "; ".join(f"{k} {len(v)} · {sum(v)}" for k, v in sorted(q.items())) + ". (m)")


if __name__ == "__main__":
    main(sys.argv[1])
