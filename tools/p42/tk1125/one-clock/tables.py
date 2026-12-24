# Glue: TK-1125, the four countings of the site, old against new, as the readers printed them (`money.tsv`, `lots.tsv`), mean of the four grids.
#   tables.py <old read dir> <new read dir>
import sys

import pandas as pd


def read(d, k, name):
    sub = k if k[0] == "f" else k + "/last"
    return pd.read_csv(f"{d}/{sub}/{name}.tsv", sep="\t", na_values=["-"])


def row(d, k):
    m = read(d, k, "money")
    m = m[m["price"] == "cut_own"]
    x = m.mean(numeric_only=True)
    lots = read(d, k, "lots")
    worst = lots.groupby("phase")["usd_real"].min().mean()
    return {"$": f"{x['end_usd'] - 500:.0f}", "% of 500 $": f"{x['gain_pct']:.0f}", "drawdown, $ / %": f"{x['dd_usd']:.0f} / {x['dd_pct']:.1f}",
            "Sharpe": f"{x['sharpe']:.2f}", "trades / won": f"{x['trades']:.2f} / {x['won']:.2f}", "plus over minus": f"{x['plus_over_minus']:.2f}",
            "worst lot, $": f"{worst:.1f}", "Oct / Nov / Dec, $": f"{x['oct_usd']:.0f} / {x['nov_usd']:.0f} / {x['dec_usd']:.0f}",
            "long / short, $": f"{x['long_usd']:.0f} / {x['short_usd']:.0f}"}


R = {f"{n} {w}": row(d, k) for k, n in (("f1", "1x fixed"), ("f2", "2x fixed"), ("r1", "1x reinvested"), ("r2", "2x reinvested")) for w, d in (("old", sys.argv[1]), ("new", sys.argv[2]))}
print("| | " + " | ".join(R) + " |")
print("|---" * (len(R) + 1) + "|")
for key in next(iter(R.values())):
    print(f"| {key} | " + " | ".join(v[key] for v in R.values()) + " |")
