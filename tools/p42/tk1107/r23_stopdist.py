#!/usr/bin/env python3
"""TK-1107 R23: the stop-distance gate — skip when the stop (2.5 % of the entry, fixed) is wider than X NATR at entry, or the entry left the level by more than 0.5 %.

  r23_stopdist.py <legsdir> <trades-p1.jsonl> <m42 dir> <tk984 a/run dir> <out.md>

NATR = the engine's `natr_of` (src/breakout/data.rs): the sum of the true ranges of the p = 30 last closed 1-minute bars ÷ p ÷ the last close, >= p/2 bars with data; here read from the stored `.m42`
minute store (zstd day chunks, zigzag deltas, byte-shuffled; decoded in `m42.py`) at the last closed minute before the entry.  Level: `short-setup.csv` role `level` of the TK-984 p 1 cell directory.
"""
import csv
import json
import os
import sys
from collections import defaultdict

import numpy as np

import lib1107 as L
from m42 import natr30

THRESH = (1.2, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0)


def main(legsdir, trades, m42dir, a_run, out):
    c, _ = L.delta_legs(legsdir)
    tr = L.load_trades(trades)
    d = L.trade_lines(tr, c)
    d5 = d[d["size"] == 500].set_index(["sym", "sig"])
    raw = {}
    for ln in open(trades, encoding="utf-8"):
        t = json.loads(ln)
        raw.setdefault((t["sym"], t["sig"]), t)
    # level price per trade: short-setup role level in the p 1 cell dir of the window
    rel = {}
    lvl = {}
    for w in sorted({t["w"] for t in raw.values()}):
        for cell_dir in ("x_e25_cn_p1", "k5n_e25_p1"):
            dd = f"{a_run}/{w}/{cell_dir}"
            if not os.path.exists(f"{dd}/short-trades.csv"):
                continue
            for r in csv.DictReader(open(f"{dd}/short-trades.csv", encoding="utf-8")):
                rel[(w, r["sym"], r["level"], r["sig_ms"])] = int(r["entry_ms"])
            for r in csv.DictReader(open(f"{dd}/short-setup.csv", encoding="utf-8")):
                if r["role"] == "level":
                    lvl[(w, r["sym"], r["level"], r["sig_ms"])] = int(r["px_e8"])
    # offset of a window: the relative entry_ms of any trade of the window
    off = {}
    byw = defaultdict(list)
    for (w, sym, lv, sg), er in rel.items():
        byw[(w, sym, lv)].append((sg, er))
    for key, t in raw.items():
        cands = byw.get((t["w"], t["sym"], str(t["level"])), [])
        for sg, er in cands:
            off.setdefault(t["w"], {}).setdefault(t["ent"] - er, 0)
            off[t["w"]][t["ent"] - er] += 1
    t0 = {w: max(v, key=v.get) for w, v in off.items()}  # the window's constant: abs entry ms - relative entry ms
    out_rows = []
    for key, t in raw.items():
        if key not in tr:
            continue
        w = t["w"]
        natr = natr30(f"{m42dir}/{t['sym']}.m42", t["ent"])
        entry = t["entry_px_e8"]
        lpx = None
        if w in t0:
            for sg, er in byw.get((w, t["sym"], str(t["level"])), []):
                if t["ent"] - er == t0[w]:
                    lpx = lvl.get((w, t["sym"], str(t["level"]), sg))
                    break
        r5 = d5.loc[key] if key in d5.index else None
        out_rows.append(dict(key=key, day=t["day"], mo=tr[key]["mo"], yr=tr[key]["yr"], vessel=tr[key]["vessel"], natr=natr, entry=entry, level=lpx,
                             E=float(r5["E"]) if r5 is not None else np.nan, ED=float(r5["ED"]) if r5 is not None else np.nan, cells=tr[key]["cells"]))
    import pandas as pd
    x = pd.DataFrame(out_rows)
    x["ratio"] = 2.5 / (x.natr * 100)  # stop distance 2.5 % in NATR units (natr as a fraction)
    x["excur"] = np.where(x.level.notna(), (x.entry - x.level) / x.level * 100, np.nan)
    x = x[x.cells.map(lambda s: "K0N+e" in s)]
    P_ = []
    P = P_.append
    P("# TK-1107 R23 — the stop-distance gate (skip when the stop is wider than X NATR at entry; skip when the entry left the level by more than 0.5 %)\n")
    P("Seen data, not pre-registered: direction only. K0N+e, the 628 trades of the TK-984 p 1 run, 01.08.2025–30.11.2026. Stop = 2.5 % of the entry (fixed, `s_pm 2500`). NATR30 = the engine's NATR over the 30 last closed 1-minute bars "
      "(`natr_of`, the true ranges of the 30 bars summed ÷ 30 ÷ close), decoded from the stored minute store at the last closed minute before the entry (a re-implementation of the engine formula, not the engine value; ±1 minute at the edge). "
      "«stop in NATR» = 2.5 % ÷ NATR30. Money on E (engine fills, % of the deposit, 500 $) and E+Δ at 500 $ where the legs exist. A skip gain = − Σ of the skipped trades; Σ ÷ (500 × months) × 100 = pp a month of the year.\n")
    P(f"NATR read for {int(x.natr.notna().sum())} of {len(x)} trades (the rest: no minute store / fewer than 15 bars with data).\n")
    q = x.ratio.dropna()
    P("## 1. Stop distance in NATR units across the trades (K0N+e)\n")
    P("| quantile of the trades | 5 % | 25 % | 50 % | 75 % | 95 % | min | max |")
    P("|---|---|---|---|---|---|---|---|")
    P("| stop ÷ NATR30 | " + " | ".join(f"{np.quantile(q, p):.1f}" for p in (0.05, 0.25, 0.5, 0.75, 0.95)) + f" | {q.min():.1f} | {q.max():.1f} |")
    P(f"\nThe gate as written (stop wider than 1.2 NATR) fires on {int((x.ratio > 1.2).sum())} of {int(x.ratio.notna().sum())} trades: the base's own NATR floor is 0.4 % (`natr_min_pm 400`), the stop 2.5 %: the ratio is never below "
      f"{2.5 / (x.natr.max() * 100):.1f}. The wording of the plan row (a trader's NATR on his own bars) does not carry over to the engine's 30-minute-of-1-minute-bars NATR; neighbours X = 2 … 10 NATR are printed so the unit is read, none is picked.\n")
    P("## 2. Skip when stop ÷ NATR30 > X — K0N+e, S 500: skipped n (stops · small · wins), Σ E %, Σ E+Δ %, skip gain pp a month of the year on E+Δ and on E; never-errs = skip only losers\n")
    P("| X NATR | year | skipped n | stops · small · wins | Σ E % | Σ E+Δ % | plain gain on E+Δ | plain gain on E | never-errs on E+Δ |")
    P("|---|---|---|---|---|---|---|---|---|")
    for X in THRESH:
        for yr in ("2025", "2026"):
            g = x[(x.ratio > X) & (x.yr == yr)]
            den = 500 * L.MONTHS_N[yr] / 100
            cnt = "·".join(str(int((g.vessel == v).sum())) for v in ("stop", "small", "win"))
            edv = g.ED.fillna(g.E)
            P(f"| {X:g} | {yr} | {len(g)} | {cnt} | {g.E.sum() / 5:+.2f} | {edv.sum() / 5:+.2f} | {-edv.sum() / den:+.3f} | {-g.E.sum() / den:+.3f} | {-edv[edv < 0].sum() / den:+.3f} |")
    P("\n### 2b. The same over the 16 buckets (÷ (500 × 16)): the plain gate, its number without the 10 best skipped trades, the never-errs bound; and the unseen days 14–30.11\n")
    P("| X NATR | skipped n (stops · small · wins) | plain gain on E+Δ ÷ 16 | without the 10 best skipped | never-errs on E+Δ ÷ 16 | plain on E ÷ 16 | 14–30.11: skipped n · Σ E+Δ % |")
    P("|---|---|---|---|---|---|---|")
    for X in THRESH:
        g = x[x.ratio > X]
        edv = g.ED.fillna(g.E)
        cnt = "·".join(str(int((g.vessel == v).sum())) for v in ("stop", "small", "win"))
        u = g[g.day >= "2026-11-14"]
        P(f"| {X:g} | {len(g)} ({cnt}) | {-edv.sum() / (500 * 16) * 100:+.3f} | {L.sum_wo_best(list(-edv)) / (500 * 16) * 100:+.3f} | {-edv[edv < 0].sum() / (500 * 16) * 100:+.3f} | {-g.E.sum() / (500 * 16) * 100:+.3f} | {len(u)} · {u.ED.fillna(u.E).sum() / 5:+.2f} |")
    P("\nNote: Σ E % above is Σ of E ($ at 500) ÷ 5 = % of the 500 $ deposit.\n")
    P("## 3. The other half of the row: the entry left the level by more than 0.5 %\n")
    ex = x.excur.dropna()
    P(f"Level price found for {len(ex)} of {len(x)} trades. Entry − level ÷ level, %: 5 % {np.quantile(ex, .05):+.3f} · 50 % {np.quantile(ex, .5):+.3f} · 95 % {np.quantile(ex, .95):+.3f} · max |.| {np.abs(ex).max():.3f}; "
      f"trades with |entry − level| > 0.5 %: {int((np.abs(ex) > 0.5).sum())} (the base's entry zone e = 0.25 % and the lot-1 entry price keep them near the level).")
    g = x[np.abs(x.excur) > 0.5]
    P(f"Those trades by vessel: stops {int((g.vessel == 'stop').sum())} · small {int((g.vessel == 'small').sum())} · wins {int((g.vessel == 'win').sum())}; Σ E {g.E.sum() / 5:+.2f} % of S.")
    P("\n## 4. Month by month — trades with stop ÷ NATR30 above the K0N+e median (a split into halves, not a gate): n (stops · small · wins), Σ E % of 500\n")
    med = float(q.median())
    P(f"median stop ÷ NATR30 = {med:.1f}\n")
    P("| month | n above | stops · small · wins | Σ E % above | n below | stops · small · wins | Σ E % below |")
    P("|---|---|---|---|---|---|---|")
    for yr in ("2025", "2026"):
        for mo in L.month_index(yr):
            a = x[(x.mo == mo) & (x.ratio > med)]
            b = x[(x.mo == mo) & (x.ratio <= med)]
            ca = "·".join(str(int((a.vessel == v).sum())) for v in ("stop", "small", "win"))
            cb = "·".join(str(int((b.vessel == v).sum())) for v in ("stop", "small", "win"))
            P(f"| {mo} | {len(a)} | {ca} | {a.E.sum() / 5:+.2f} | {len(b)} | {cb} | {b.E.sum() / 5:+.2f} |")
    u = x[x.day >= "2026-11-14"]
    P(f"\nThe unseen days 14–30.11.2026: {len(u)} trades; stop ÷ NATR30 above the median in {int((u.ratio > med).sum())} (Σ E {u[u.ratio > med].E.sum() / 5:+.2f} %), below {int((u.ratio <= med).sum())} (Σ E {u[u.ratio <= med].E.sum() / 5:+.2f} %); 01–10.12: no engine trades with legs («не посчитано» for E+Δ).")
    open(out, "w", encoding="utf-8").write("\n".join(P_) + "\n")
    print("\n".join(P_))


if __name__ == "__main__":
    main(*sys.argv[1:6])
