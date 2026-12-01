"""TK-816 report from the DB (tk816.sqlite): python3 -I report.py"""
import sqlite3, sys, datetime as dt, math, collections
import numpy as np, pandas as pd
sys.path.insert(0, "/data/p42-tk800"); sys.path.insert(0, "/data/p42-tk816/code")
import tk800_run as T, tk684_metrics as M
M.MARGIN = 500.0
con = sqlite3.connect("/data/p42-tk816/tk816.sqlite")
od = pd.read_sql("select * from orders", con)
td = pd.read_sql("select * from trades", con)
SC = ["A0", "A1", "A2", "A3", "A4", "A5", "B1", "B2", "B2b"]
CC = ["A4c", "A5c"]
PER = T.PERIODS[:2]
td["d"] = pd.to_datetime(td["day"]).dt.date
def recs(S, tf="F0", df=None):
    d = td if df is None else df
    return [{"day": r.d, "net": getattr(r, "net_%s_%s" % (S, tf)) * 3.0, "kind": r.kind} for r in d.itertuples()]
def per_rows(S, tf="F0"):
    out = {}
    for pn, lo, hi in PER:
        tr = recs(S, tf)
        s = T.stats(tr, lo, hi)
        sel = [t for t in tr if dt.date.fromisoformat(lo) <= t["day"] <= dt.date.fromisoformat(hi)]
        w = [t["net"] for t in sel if t["net"] > 0]
        l = [t["net"] for t in sel if t["net"] <= 0 and t["kind"] != "stop"]
        st = [t["net"] for t in sel if t["kind"] == "stop"]
        allloss = [t["net"] for t in sel if t["net"] <= 0]
        s.update(nw=len(w), aw=np.mean(w) if w else 0, nl=len(l), al=np.mean(l) if l else 0, ns=len(st), as_=np.mean(st) if st else 0, ss=sum(st),
                 rr=(np.mean(w) / -np.mean(allloss)) if w and allloss else float("nan"), rr_nostop=(np.mean(w) / -np.mean(l)) if w and l else float("nan"))
        out[pn] = s
    return out
print("## Headline (position 1 500 $, margin 500 $, tariff F0 = owner Bybit 3,15/1,26 bps)")
print("| сценарий | период | N | Σ $ | % маржи | компаунд % | просадка $ (%) | Шарп | перехай дл./сред./хвост | выигр. n / ср. $ | проигр. без стопа n / ср. $ | стопы n / ср. $ / Σ $ | R:R (все проигр.) |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for S in SC:
    for pn, s in per_rows(S).items():
        print(f"| {S} | {pn} | {s['n']} | {s['sum']:+.1f} | {s['pct']:+.1f} | {s['comp']:+.1f} | {s['dd']:.1f} ({s['ddp']:.1f} %) | {s['sharpe']:.2f} | {s['longest']}/{s['mean']:.1f}/{s['tail']} | {s['nw']} / {s['aw']:+.2f} | {s['nl']} / {s['al']:+.2f} | {s['ns']} / {s['as_']:+.2f} / {s['ss']:+.1f} | {s['rr']:.2f} |")
print()
print("## Tariff sensitivity (Σ $ on position 1 500 $)")
print("| сценарий | тариф | 01.01–24.09 Σ $ | 25.09–24.11 Σ $ |")
print("|---|---|---|---|")
for S in ("A0", "A4", "A5", "B1", "B2", "B2b"):
    for tf in ("F0", "F1", "F2"):
        r = per_rows(S, tf)
        print(f"| {S} | {tf} | {r[PER[0][0]]['sum']:+.1f} | {r[PER[1][0]]['sum']:+.1f} |")
print()
# per order type
od["period"] = np.where(od["day"] <= "2026-09-24", PER[0][0], PER[1][0])
od["otype_g"] = od["otype"].str.replace(r"^stop:.*$", lambda m: m.group(0), regex=True)
print("## By order type (bps worse than engine fill; + = worse for us); orders at lot sizes ×3")
print("| вид заявки | период | n | A1 ср. | A2 ср. | A3 ср. | A4 ср. | A4 мед. | A4 p90 | A5 ср. | B1 ср. | B1 p90 | B2 ср. | B2 p90 | B1 cap+empty | B2 cap+empty |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for ty, g in od.groupby("otype"):
    for pn in [PER[0][0], PER[1][0], "all"]:
        h = g if pn == "all" else g[g["period"] == pn]
        if not len(h):
            continue
        c1 = int(h["fl_B1"].isin(["cap", "empty", "nodata"]).sum()); c2 = int(h["fl_B2"].isin(["cap", "empty", "nodata"]).sum())
        print(f"| {ty} | {pn} | {len(h)} | {h['bps_A1'].mean():+.2f} | {h['bps_A2'].mean():+.2f} | {h['bps_A3'].mean():+.2f} | {h['bps_A4'].mean():+.2f} | {h['bps_A4'].median():+.2f} | {np.percentile(h['bps_A4'], 90):+.2f} | {h['bps_A5'].mean():+.2f} | {h['bps_B1'].mean():+.2f} | {np.percentile(h['bps_B1'], 90):+.2f} | {h['bps_B2'].mean():+.2f} | {np.percentile(h['bps_B2'], 90):+.2f} | {c1} | {c2} |")
print()
print("## Marginal Σ $ per order type (only that type corrected, others engine), position 1 500 $")
mg = [c for c in td.columns if c.startswith("mg_")]
rows = collections.defaultdict(dict)
for pn, lo, hi in PER:
    sel = td[(td["d"] >= dt.date.fromisoformat(lo)) & (td["d"] <= dt.date.fromisoformat(hi))]
    for c in mg:
        S, ty = c[3:].split("__", 1)
        if S not in SC:
            continue
        rows[(ty, pn)][S] = sel[c].sum() * 3.0
    rows[("total (all together)", pn)] = {S: (sel["net_%s_F0" % S].sum() - sel["net_A0_F0"].sum()) * 3.0 for S in SC[1:]}
print("| вид | период | A1 | A2 | A3 | A4 | A5 | B1 | B2 | B2b |")
print("|---|---|---|---|---|---|---|---|---|---|")
for (ty, pn), v in sorted(rows.items(), key=lambda x: (x[0][1], x[0][0])):
    print(f"| {ty} | {pn} | " + " | ".join(f"{v.get(S, float('nan')):+.1f}" for S in SC[1:]) + " |")
print()
for S in ("A4", "B1"):
    print("## Flags (%s): orders by fill flag" % S)
    print(od.groupby("otype")["fl_" + S].value_counts().unstack(fill_value=0).to_string())
print("## Size vs side turnover in 2 s after arrival (200 ms): share of orders with Q / turnover > 10 %, > 50 %, > 100 % (turnover 0 counted as > 100 %)")
od["ratio"] = np.where(od["vside_2s"] > 0, od["q_usd"] / od["vside_2s"].clip(lower=1e-9), 9e9)
for ty, g in od.groupby("otype"):
    print(ty, len(g), "%.0f%% %.0f%% %.0f%%" % tuple(100 * (g["ratio"] > x).mean() for x in (0.1, 0.5, 1.0)))
print()
print("## Per-trade correction S − A0, $ per trade on 1 500 $ (F0): mean, p10 (worse tail), p90, worst, best")
for S in ("A4", "B1", "B2", "B2b"):
    for pn, lo, hi in PER:
        sel = td[(td["d"] >= dt.date.fromisoformat(lo)) & (td["d"] <= dt.date.fromisoformat(hi))]
        dlt = (sel["net_%s_F0" % S] - sel["net_A0_F0"]) * 3.0
        print(S, pn, "n", len(sel), "mean %+.2f p10 %+.2f p90 %+.2f worst %+.2f best %+.2f" % (dlt.mean(), np.percentile(dlt, 10), np.percentile(dlt, 90), dlt.min(), dlt.max()))
print()
print("## Worst 10 orders by $ cost under A4 (bps × size)")
od["cost4"] = od["bps_A4"] * od["q_usd"] / 1e4
print(od.sort_values("cost4", ascending=False).head(10)[["win", "sym", "otype", "q_usd", "bps_A4", "cost4", "fl_A4"]].to_string(index=False))
print()
print("## Worst 10 orders by $ cost under B2 (bps × size)")
od["cost_b2"] = od["bps_B2"] * od["q_usd"] / 1e4
print(od.sort_values("cost_b2", ascending=False).head(10)[["win", "sym", "otype", "q_usd", "bps_B2", "cost_b2", "fl_B2"]].to_string(index=False))
print()
print("## Worst 10 coins by Σ cost under B2 (all orders)")
cg2 = od.groupby("sym").agg(n=("cost_b2", "size"), cost=("cost_b2", "sum"), bps=("bps_B2", "mean")).sort_values("cost", ascending=False).head(10)
print(cg2.to_string())
print()
print("## Worst 10 coins by Σ cost under A4 (all orders)")
cg = od.groupby("sym").agg(n=("cost4", "size"), cost=("cost4", "sum"), bps=("bps_A4", "mean")).sort_values("cost", ascending=False).head(10)
print(cg.to_string())
print()
print("## Small vs large coins: cost by engine-trade size of coin turnover — A4 mean bps by q_usd/side-print-turnover not computed; coin count", od["sym"].nunique())
