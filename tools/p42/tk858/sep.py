#!/usr/bin/env python3
"""TK-858 dissection: per-feature separation a (4 % stops) vs b (≥ 1,5 % against, then no stop) vs c (other losers) -> /data/p42-tk858/dis/sep.md."""
import numpy as np
import pandas as pd

d = pd.read_csv("/data/p42-tk858/dis/features.csv")
F = ["tD_min", "t_peak_min", "against_max", "e1_L", "lot2_by_D", "near_L", "touched_L", "in_profit_share", "base_min", "rise60_share", "pull_max", "higher_lows",
     "buy_appr", "buy_leg", "buy_60", "vol_ratio", "rate_ratio", "vol60_ratio", "absorb", "btc_D", "mkt_D", "btc_60pre", "mkt_60pre",
     "coin_60pre", "coin_6h", "below_6h_hi", "atr5", "hour4"]


def auc(x, y):
    x, y = x.dropna().values, y.dropna().values
    if not len(x) or not len(y):
        return np.nan
    gt = (x[:, None] > y[None, :]).sum() + 0.5 * (x[:, None] == y[None, :]).sum()
    return gt / (len(x) * len(y))


rows = ["| feature (at D = first trade ≥ lot-1 entry +1,5 %; c: at its peak) | a median (mean) n=18 | b median (mean) n=42 | c median n=136 | AUC a>b | a range [min; max] | b range [min; max] |", "|---|---|---|---|---|---|---|"]
for f in F:
    a, b, c = d[d.g == "a"][f], d[d.g == "b"][f], d[d.g == "c"][f]
    rows.append(f"| {f} | {a.median():.3g} ({a.mean():.3g}) | {b.median():.3g} ({b.mean():.3g}) | {c.median():.3g} | {auc(a, b):.2f} | [{a.min():.3g}; {a.max():.3g}] | [{b.min():.3g}; {b.max():.3g}] |")
open("/data/p42-tk858/dis/sep.md", "w").write("\n".join(rows) + "\n")
print("\n".join(rows))
