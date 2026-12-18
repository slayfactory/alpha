"""TK-1125 R0: the coins that traded in P1a / P1b / N2 but have no fill in the base (no base capital, left out of every % of R0).

Usage: python r0_extra_coins.py <wick-only dir> <out dir>.  Writes extra-coins.csv (one row per table and coin: cells with a trade, trades, net $ over
those cells, its own capital $ as that table stored it) and prints the list. No pooled mean: counts and $ (last).
"""
import os
import sys
import pandas as pd

ROOT, OUT = sys.argv[1], sys.argv[2]
rd = lambda p, **k: pd.read_csv(os.path.join(ROOT, p), **k)
base = set(rd("e1-exit-grid/base-per-coin.csv").iloc[:, 0].astype(str))
if not any(c.endswith("USDT") for c in base):
    base = {c + "USDT" for c in base}
rows = []
p1a = rd("p1a-phase-step/metrics-by-coin-variant.csv")
p1b = rd("p1b-leg-floor/per-coin-variants.csv")
n2 = rd("n2-nonsense/per-coin-variants.csv") if os.path.exists(os.path.join(ROOT, "n2-nonsense/per-coin-variants.csv")) else None
for tab, d, ccol, tcol, ucol, capcol in (("P1a phase / step", p1a, "coin", "trades", "net_usd", "capital_usd"),
                                         ("P1b leg / floor", p1b, "sym", "trades", "usd", "capital")):
    if ucol not in d.columns or tcol not in d.columns:
        print(tab, "columns:", d.columns.tolist())
        continue
    d = d.copy()
    d[ccol] = d[ccol].astype(str)
    d = d[~d[ccol].isin(base) & (d[tcol] > 0)]
    for c, g in d.groupby(ccol):
        rows.append(dict(table=tab, coin=c, cells_with_trades=len(g), trades=int(g[tcol].sum()), net_usd_sum_over_cells=round(float(g[ucol].sum()), 1),
                         own_capital_usd_max=float(g[capcol].max()) if capcol in g else None))
E = pd.DataFrame(rows)
E.to_csv(os.path.join(OUT, "extra-coins.csv"), index=False)
print(E.to_string())
