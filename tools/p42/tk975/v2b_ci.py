#!/usr/bin/env python3
"""TK-975 V2b descriptive checks of the candidate cells: day-bootstrap 95 % of net VIP 3, long / short split, worst days, coin spread.
  python3 v2b_ci.py <v2b ev dir>"""
import glob
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import v2b  # noqa: E402,F401  (sets the V2b grid)
import tk975 as T  # noqa: E402
import v2 as V  # noqa: E402

parts = [(os.path.basename(f)[:-4], np.load(f)) for f in sorted(glob.glob(f"{sys.argv[1]}/*.npz"))]
parts = [(s, p) for s, p in parts if "li" in p.files]
R = {k: np.concatenate([p[k] for _, p in parts]) for k in ("li", "d", "t0", "rank", "te", "kind", "g")}
R["sym"] = np.concatenate([np.full(len(p["li"]), s) for s, p in parts])
rng = np.random.default_rng(975)
for line, uni, cell in (("X720", "U50", (100, 150, 1800)), ("X720", "U50", (200, 150, 900)), ("X720", "U100", (200, 0, 1800)),
                        ("X336", "U100", (200, 150, 1800)), ("X720", "U50", (50, 0, 300)), ("X336", "U50", (150, 0, 300))):
    j = T.CELLS.index(cell)
    idx = V.trades_of(R, V.LINES.index(line), uni, j)
    nt = V.net(R, idx, j)
    day = R["te"][idx] // T.DAY_MS
    ud, inv = np.unique(day, return_inverse=True)
    s, c = np.bincount(inv, weights=nt), np.bincount(inv)
    k = rng.integers(0, len(ud), size=(2000, len(ud)))
    bs = s[k].sum(1) / c[k].sum(1)
    lo, hi = np.quantile(bs, [0.025, 0.975])
    dd = R["d"][idx]
    top = np.sort(s)[:3]
    syms = R["sym"][idx]
    us, cs = np.unique(syms, return_counts=True)
    print(f"{line}|{uni} o{cell[0]} S{cell[1] or '-'} t{cell[2]}: n {len(idx)} days {len(ud)} coins {len(us)} (max/coin {cs.max()}) "
          f"net VIP 3 {nt.mean():.2f} CI [{lo:.2f}; {hi:.2f}] | long n {int((dd == 1).sum())} {nt[dd == 1].mean():.2f} "
          f"short n {int((dd == -1).sum())} {nt[dd == -1].mean():.2f} | top-day share of trades {c.max() / len(idx):.2f} "
          f"worst 3 days Σ bps {np.round(top, 0).tolist()} | w/o top-5 days {np.delete(nt, np.isin(day, ud[np.argsort(-c)[:5]])).mean():.2f}")
