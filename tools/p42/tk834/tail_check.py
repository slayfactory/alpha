#!/usr/bin/env python3
"""TK-834 (verifier items 2-4, 6): leave-one-out, p=1 hold time, shift of the changed rt->rt exits in bp, rt->trail count. Reads engine outputs, seconds. Runs on srv.

  python3 tail_check.py [xp=2]  -> stdout and /data/p42-tk834/tail_check.txt
Every number is «found on these data» (PS-1120). Units: trade level, engine notional x3 = 1 500 $ position.
Shift of an exit in bp: single-lot trades without takes, same entry; gross = 250 * (entry - exit) / entry  ->  worse_bp = (gross_R0 - gross_V1) / 250 * 1e4.
"""
import importlib.util
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("ev834", os.path.join(HERE, "eval.py"))
ev = importlib.util.module_from_spec(spec)
argv = sys.argv
sys.argv = [argv[0]]
spec.loader.exec_module(ev)
XP = argv[1] if len(argv) > 1 else "2"
out = []
SIZE = 250.0


def trades(vid):
    fr = []
    for w in ev.L.WIN:
        tr, m = ev.own_trades(vid, w)
        lots = pd.read_csv(f"{ev.vdir(vid, w)}/short-lots.csv", keep_default_na=False)[["sym", "sig_ms", "lot2"]]
        x = tr[m].merge(lots, on=["sym", "sig_ms"], how="left")
        x["win"] = w
        fr.append(x)
    t = pd.concat(fr, ignore_index=True)
    t["usd"] = t.net * ev.G.MULT
    t["period"] = t.day.map(ev.L.period_of)
    return t[t.period.notna()].reset_index(drop=True)


r0, v1 = trades(f"r0_x{XP}"), trades(f"v1_x{XP}")
k = ["win", "sym", "sig_ms"]
j = r0.merge(v1, on=k, suffixes=("_0", "_v"))
j["d"] = j.usd_v - j.usd_0
for p in ("A", "B"):
    x = j[j.period_0 == p]
    tot = x.d.sum()
    by = x.groupby("sym").d.sum().sort_values(ascending=False)
    top = x.sort_values("d", ascending=False)
    out.append(f"[{p}] V1 xp={XP}: ΣΔ {tot:+.2f} $ over {len(x)} trades; best symbol {by.index[0]} {by.iloc[0]:+.2f} -> without it {tot - by.iloc[0]:+.2f}; "
               f"best trade {top.iloc[0].sym} {top.iloc[0].d:+.2f} -> without it {tot - top.iloc[0].d:+.2f}; without best 2 trades {tot - top.d.iloc[:2].sum():+.2f}; without best 3 {tot - top.d.iloc[:3].sum():+.2f}")
    rt = x[x.kind_0 == "rt"]
    n_tr = int((rt.kind_v == "trail").sum())
    out.append(f"[{p}] R0 rt exits {len(rt)}; of them V1 trail {n_tr} ({100 * n_tr / len(rt):.1f} %), Σ {rt[rt.kind_v == 'trail'].d.sum():+.2f} $; V1 rt {int((rt.kind_v == 'rt').sum())} Σ {rt[rt.kind_v == 'rt'].d.sum():+.2f} $")
    s = rt[(rt.kind_v == "trail")].sort_values("d", ascending=False)
    out.append(f"     rt->trail trades |Δ| > 1 $: {int((s.d.abs() > 1).sum())}, |Δ| <= 1 $: {int((s.d.abs() <= 1).sum())} (Δ of those: {', '.join(f'{v:+.2f}' for v in s[s.d.abs() <= 1].d)})")
    # shift of changed rt->rt exits, single lot, no takes, same entry
    q = rt[(rt.kind_v == "rt") & (rt.lot2_0 == 0) & (rt.lot2_v == 0) & (rt.takes_0 == 0) & (rt.takes_v == 0) & (rt.entry_ms_0 == rt.entry_ms_v)].copy()
    q["worse_bp"] = (q.gross_0 - q.gross_v) / SIZE * 1e4
    ch = q[q.worse_bp.abs() > 1e-3]
    out.append(f"[{p}] rt->rt single-lot no-take trades {len(q)}: mean worse {q.worse_bp.mean():.2f} bp; unchanged {len(q) - len(ch)}; changed {len(ch)} ({100 * len(ch) / max(len(q), 1):.0f} %), "
               f"mean worse among changed {ch.worse_bp.mean():.2f} bp, median {ch.worse_bp.median():.2f}; better in {int((ch.worse_bp < 0).sum())}")
# p=1: trade sets and hold time
r0p, v1p = trades(f"r0_x{XP}_p1"), trades(f"v1_x{XP}_p1")
for p in ("A",):
    a, b = v1[v1.period == p], v1p[v1p.period == p]
    miss = a.merge(b[k], on=k, how="left", indicator=True)
    miss = miss[miss._merge == "left_only"]
    out.append(f"[{p}] V1 p=3 trades {len(a)}, p=1 trades {len(b)}; V1 p=3 trades absent at p=1: {len(miss)} (of them with Δ >= 30 $ to R0 p=3: "
               + ", ".join(f"{r.sym} {r.d:+.1f}" for r in miss.merge(j[k + ['d']], on=k).sort_values('d', ascending=False).head(4).itertuples()) + ")")
    for nm, t in (("R0 p=3", r0[r0.period == p]), ("V1 p=3", a), ("R0 p=1", r0p[r0p.period == p]), ("V1 p=1", b)):
        hh = ((t.exit_ms - t.entry_ms) / 3.6e6).sum()
        out.append(f"     {nm}: trades {len(t)}, Σ hold {hh:.1f} h, Σ$ {t.usd.sum():+.2f}")
nl = chr(10)
txt = nl.join(out)
open("/data/p42-tk834/tail_check.txt", "w", encoding="utf-8").write(txt + nl)
print(txt)
