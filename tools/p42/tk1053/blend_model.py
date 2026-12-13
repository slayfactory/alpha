#!/usr/bin/env python3
"""TK-1053 pre-count (MODEL, no engine): linear blend base + w x (cell - base) on the 16 stored monthly P&L of TK-1045 (kb/task/TK-1045/result/robust/robust_h383.md).
w = fp / 50 (F3n / F2n / F0n / F1n ran `fp 50`); the blend ignores the busy-slot displacement and the rounding of lots, so it is an expectation, not the engine.
  python tools/p42/tk1053/blend_model.py kb/task/TK-1045/result/robust/robust_h383.md
Prints per cell and w: pp a month, monthly Sharpe (mean / sample std x sqrt 12; checked against the card: base 3.12, F3n 1.98), worst month, worst 3 consecutive months, months >= 0, months below the base,
a day-free DD proxy (max peak-to-trough of the cumulated monthly P&L)."""
import re
import sys

import numpy as np


def parse(path):
    txt = open(path, encoding="utf-8").read()
    out = {}
    for m in re.finditer(r"## `(\w+)` .*?\n\n\| month.*?\n\|[-| ]+\n((?:\|.*\n)+)", txt):
        rows = [r.strip("|\n ").split("|") for r in m.group(2).strip().split("\n")]
        pl = np.array([float(r[1]) for r in rows])
        dl = np.array([float(r[2]) for r in rows])
        out[m.group(1)] = (pl, pl - dl)
    return out


def stats(x):
    mu, sd = x.mean(), x.std(ddof=1)
    c = np.cumsum(x)
    dd = float((np.maximum.accumulate(np.r_[0, c])[1:] - c).max())
    w3 = min(x[i:i + 3].sum() for i in range(len(x) - 2))
    return mu, mu / sd * np.sqrt(12), x.min(), w3, int((x >= 0).sum()), dd


def main(path):
    d = parse(path)
    base = None
    for k, (pl, b) in d.items():
        if base is None:
            base = b
    print("cell,w,pp_month,sharpe,worst_month,worst_3m,months_ge0,cum_dd_pp,months_above_base")
    mu, sh, wm, w3, m0, dd = stats(base)
    print(f"base,0,{mu:.2f},{sh:.2f},{wm:.1f},{w3:.1f},{m0},{dd:.1f},-")
    for k in ("f3n", "f2n", "f0n", "f1n"):
        if k not in d:
            continue
        pl, _ = d[k]
        for w in (0.1, 0.2, 0.4, 0.66, 1.0):
            x = base + w * (pl - base)
            mu, sh, wm, w3, m0, dd = stats(x)
            print(f"{k},{w},{mu:.2f},{sh:.2f},{wm:.1f},{w3:.1f},{m0},{dd:.1f},{int((x > base).sum())}")
        r = np.corrcoef(pl - base, base)[0, 1]
        print(f"# {k}: corr(delta, base) = {r:.2f}")


if __name__ == "__main__":
    main(sys.argv[1])
