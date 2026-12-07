"""TK-931 extras: K5N months table for the same-sign splits + data coverage by month.
args: out_dir (trades_liq.csv inside) coverage.csv liq/log.csv"""
import sys
import pandas as pd

out, cov, logp = sys.argv[1:4]
md = []
t = pd.read_csv(f"{out}/trades_liq.csv")
t["m"] = pd.to_datetime(t.ent, unit="ms").dt.strftime("%Y-%m")
k = t[t.cell == "c5n"]
S = ["C-L15", "C-S5", "M-L60", "M-S15", "M-S60"]
md.append("\n## K5N by month — flagged n · Σ $ per split (1 500 $ position)\n")
md.append("| month | trades | Σ $ | " + " | ".join(S) + " |")
md.append("|---|---|---|" + "---|" * len(S))
for m, g in k.groupby("m"):
    cells = []
    for s in S:
        v = g[g[s] & g.coin_ok & (g.mk_ok if s.startswith("M") else True)]
        cells.append(f"{len(v)} · {v.usd.sum():+.1f}")
    md.append(f"| {m} | {len(g)} | {g.usd.sum():+.1f} | " + " | ".join(cells) + " |")
c = pd.read_csv(cov)
c = c[(c.hour >= "2025-06-28 05") & (c.hour <= "2026-12-06 21")]
c["m"] = c.hour.str[:7]
l = pd.read_csv(logp, header=None, names=["h", "w", "s", "n"])
a = l[l.w == "*"].copy(); a["m"] = a.h.str[:7]
md.append("\n## CHD binance_futures coverage by month (status object counts per hour; rows = our extracted USDT liquidation rows)\n")
md.append("| month | hours | hours published | hours with liq files | liq gap hours (liq < 10 % of trades files) | liq files / hour | downloaded all-symbol hours | liq rows / downloaded hour (median) |")
md.append("|---|---|---|---|---|---|---|---|")
for m, g in c.groupby("m"):
    gap = ((g.trades > 0) & (g.liquidations < 0.1 * g.trades)).sum()
    aa = a[a.m == m]
    md.append(f"| {m} | {len(g)} | {(g.trades > 0).sum()} | {(g.liquidations > 0).sum()} | {gap} | {g.liquidations.mean():.0f} | {len(aa)} | {aa.n.median():.0f} |")
open(f"{out}/tables.md", "a").write("\n".join(md) + "\n")
print("\n".join(md))
