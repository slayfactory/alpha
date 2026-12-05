#!/usr/bin/env python3
"""TK-863 phase 1 tables: outcome split of the base trades by level-quality features (reads features.csv of dissect.py).

  python3 analyze.py features.csv [explore]       -> markdown on stdout

Outcome classes (lev 5 money = engine $ × 5): win = P&L > 0; stop = kind == stop; loss = P&L <= 0 and not a stop.
Windows: A = 01.01–24.11 (TK-847 windows), F = forward + live 25.11–05.12 (reported apart, tiny).
Only counts, sums, means (no median, no t-stat over trades — alpha-research rules); every cut is marked «found on this data».
"""
import sys

import numpy as np
import pandas as pd

d = pd.read_csv(sys.argv[1])
d["cls"] = np.where(d.kind == "stop", "stop", np.where(d.pnl5 > 0, "win", "loss"))
d["F"] = d.src.isin(["fwd", "live"])
d["day"] = pd.to_datetime(d.ent_ms, unit="ms", utc=True).dt.strftime("%Y-%m-%d")


def row(name, g):
    n = len(g)
    if n == 0:
        return f"| {name} | 0 |  |  |  |  |  |  |"
    w, l, s = g[g.cls == "win"], g[g.cls == "loss"], g[g.cls == "stop"]
    fa, ff = g[~g.F], g[g.F]
    return (f"| {name} | {n} | {g.pnl5.sum():+.1f} | {g.pnl5.mean():+.2f} | {len(w)} · {w.pnl5.mean() if len(w) else 0:+.2f} | "
            f"{len(l)} · {l.pnl5.mean() if len(l) else 0:+.2f} | {len(s)} · {s.pnl5.sum():+.1f} | {len(ff)} · {ff.pnl5.sum():+.1f} |")


HDR = ("| group | n | Σ $ | mean $ | wins n · avg | losses n · avg | stops n · Σ $ | F n · Σ $ |\n|---|---|---|---|---|---|---|---|")


def table(title, groups):
    out = [f"\n**{title}**\n", HDR]
    for name, g in groups:
        out.append(row(name, g))
    return "\n".join(out)


def buckets(col, edges, labels=None, unit=""):
    g = []
    lo = -np.inf
    for i, e in enumerate(list(edges) + [np.inf]):
        m = (d[col] > lo) & (d[col] <= e) if i else (d[col] <= e)
        nm = labels[i] if labels else (f"≤ {e:g}{unit}" if i == 0 else (f"> {lo:g}{unit}" if e == np.inf else f"{lo:g}–{e:g}{unit}"))
        g.append((nm, d[m]))
        lo = e
    return g


def flag(col, name_on="1", name_off="0"):
    return [(f"{col} = {name_on}", d[d[col] == 1]), (f"{col} = {name_off}", d[d[col] == 0])]


HYP = [  # id, name, mask, action, factor (size multiplier of the cut set; 0 = skip)
    ("H1", "stale first pivot: gap1 ≥ 2 d", lambda: d.gap1_min >= 2880, "skip", 0.0),
    ("H1b", "same set, half size", lambda: d.gap1_min >= 2880, "size ×0.5", 0.5),
    ("H2", "far first pivot (gap1 ≥ 1 d) not visible on 4h/1d (k=1)", lambda: (d.gap1_min >= 1440) & (d.vis1_4h_k1 == 0) & (d.vis1_1d_k1 == 0), "skip", 0.0),
    ("H3", "tight cluster: all pivots in ONE 4h candle", lambda: d.span_4h == 0, "size ×1.5", 1.5),
    ("H3b", "tight cluster: pivots in ≤ 2 adjacent 1h candles", lambda: d.span_1h == 1, "size ×1.5", 1.5),
    ("H4", "weak 4h swing: first pivot swing k=1 but not k=2", lambda: (d.vis1_4h_k1 == 1) & (d.vis1_4h_k2 == 0), "skip", 0.0),
    ("H5", "L far above the 14 d floor (≥ 3 NATR4h) — level inside a big range", lambda: d.below_14d_natr4h > 3, "size ×0.5", 0.5),
    ("H6", "support just above a floor: pos14 in (0.05, 0.2]", lambda: (d.pos_14d > 0.05) & (d.pos_14d <= 0.2), "skip", 0.0),
    ("H7", "heavily tested support: ≥ 3 pivots", lambda: d.n_mem >= 3, "skip", 0.0),
]


def hyp_tables():
    out = ["| id | cut set (definition) | action | n | Σ $ set | mean set | mean rest | stops n · Σ $ | wins n · Σ $ | losses n · Σ $ | F n · Σ $ | windows set<rest | Δ$ static (all) | Δ$ w/o best trade of set |",
           "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for hid, nm, mk, act, f in HYP:
        m = mk()
        g, rest = d[m], d[~m]
        w, l, st = g[g.cls == "win"], g[g.cls == "loss"], g[g.cls == "stop"]
        ws = []
        for win, gg in d.assign(W=d.src.replace({"fwd": "F", "live": "F"})).groupby("W"):
            a, b = gg[m.loc[gg.index]], gg[~m.loc[gg.index]]
            if len(a) >= 3 and len(b) >= 3:
                ws.append(a.pnl5.mean() < b.pnl5.mean())
        delta = (f - 1) * g.pnl5.sum()
        delta_x = (f - 1) * (g.pnl5.sum() - g.pnl5.max()) if f < 1 else (f - 1) * (g.pnl5.sum() - g.pnl5.max())
        out.append(f"| {hid} | {nm} | {act} | {len(g)} | {g.pnl5.sum():+.1f} | {g.pnl5.mean():+.2f} | {rest.pnl5.mean():+.2f} | {len(st)} · {st.pnl5.sum():+.1f} | {len(w)} · {w.pnl5.sum():+.1f} | {len(l)} · {l.pnl5.sum():+.1f} | "
                   f"{int(g.F.sum())} · {g[g.F].pnl5.sum():+.1f} | {sum(ws)}/{len(ws)} | {delta:+.1f} | {delta_x:+.1f} |")
    return "\n".join(out)


if len(sys.argv) > 2 and sys.argv[2] == "hyp":
    print(hyp_tables())
    for hid, nm, mk, act, f in HYP:
        g = d[mk()]
        top = g.sort_values("pnl5", ascending=False).head(3)
        print(f"{hid} best wins in the set (must not be cut): " + ", ".join(f"{r.sym} {r.day} {r.pnl5:+.1f}" for r in top.itertuples()))
    sys.exit()

if len(sys.argv) > 2 and sys.argv[2] == "explore":
    pd.set_option("display.width", 200)
    for c in ["age_first_min", "gap1_min", "span_min", "first_vs_rest_pct", "first_vs_rest_natr30", "bounce_peak_pct", "bounce_peak_natr30", "touches_between", "natr30", "natr4h",
              "below_1d_pct", "below_3d_pct", "below_7d_pct", "below_14d_pct", "pos_7d", "pos_14d", "above_7d_pct", "hist_days"]:
        print(c, d[c].quantile([.05, .25, .5, .75, .9, .95]).round(3).to_dict())
    for c in [c for c in d.columns if c.startswith(("span_", "vis", "oneswing", "nsw_"))]:
        print(c, d[c].value_counts().sort_index().to_dict())
    sys.exit()

print(f"Trades {len(d)} (A {int((~d.F).sum())}, F {int(d.F.sum())}); Σ $ {d.pnl5.sum():+.2f}; lev 5 = 2 500 $ position, % of 500 $ margin = $ / 5.")
print(table("All trades", [("all", d), ("A 01.01–24.11", d[~d.F]), ("F 25.11–05.12", d[d.F])]))

T = []
T.append(table("1. Time gap of the FIRST pivot from the next one (gap1, hours)",
               buckets("gap1_min", [180, 720, 1440, 2880, 4320], ["≤ 3 h", "3–12 h", "12–24 h", "1–2 d", "2–3 d", "> 3 d"])))
T.append(table("1b. Age of the first pivot at the signal (days)",
               buckets("age_first_min", [720, 1440, 2880, 4320], ["≤ 0.5 d", "0.5–1 d", "1–2 d", "2–3 d", "> 3 d"])))
T.append(table("2. Price travelled away from L between the first and the second pivot (bounce peak, in NATR 30m)",
               buckets("bounce_peak_natr30", [2, 4, 6, 10], ["≤ 2", "2–4", "4–6", "6–10", "> 10"])))
T.append(table("3. Price gap first pivot vs the rest (%, always ≤ τ = 0.2 %)", buckets("first_vs_rest_pct", [-0.1, 0.0, 0.1], ["< −0.1", "−0.1…0 (0 = first is L)", "0…0.1", "> 0.1"])))
for tf in ("1h", "4h", "1d"):
    T.append(table(f"4. Collapse on {tf} candles (UTC): all members inside ONE {tf} candle / span", [(f"span {tf} = 0", d[d[f"span_{tf}"] == 0]), (f"span {tf} = 1", d[d[f"span_{tf}"] == 1]),
                                                                                                   (f"span {tf} ≥ 2", d[d[f"span_{tf}"] >= 2])]))
for tf in ("1h", "4h", "1d"):
    for k in (1, 2):
        T.append(table(f"5. FIRST pivot visible as a confirmed {tf} swing low (k={k})", flag(f"vis1_{tf}_k{k}")))
for tf in ("4h", "1d"):
    for k in (1, 2):
        T.append(table(f"5b. ANY member visible on {tf} (k={k})", flag(f"visany_{tf}_k{k}")))
        T.append(table(f"5c. All members inside ±{k} candles of ONE {tf} swing low near L (one swing)", flag(f"oneswing_{tf}_k{k}")))
for h in (1, 3, 7, 14):
    T.append(table(f"6. Range floor below L within {h} d (below_{h}d, %)", buckets(f"below_{h}d_pct", [0.3, 1, 3, 6], ["≤ 0.3", "0.3–1", "1–3", "3–6", "> 6"])))
for h in (7, 14):
    T.append(table(f"7. Position of L in the {h} d range (0 = floor, 1 = top)", buckets(f"pos_{h}d", [0.05, 0.2, 0.4], ["≤ 0.05 (L = floor)", "0.05–0.2", "0.2–0.4", "> 0.4"])))
print("\n".join(T))
