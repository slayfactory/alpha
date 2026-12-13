#!/usr/bin/env python3
"""TK-1042 gates (PS-1382 §4): G-reader (affected Δ = raw csv Δ for every stage-2 cell against its control) and G-count / G-model-engine for the re-sell cells: the engine's re-entry fills (att 2) against the stage-1 model's fills
(maker limit at L x (1 - d), first print strictly above, within W min of the break; only fills at or after the base exit) on the same setups - counts, matched parent setups, fill time and price.
  srv: S2ROOTS=... PYTHONPATH=/data/tk1042/code:/data/tk1036/code:/data/tk1029/code:/data/tk1024/code:/data/tk985/code-s1b-a3 python gates42.py <any run root> <retests.csv> <out dir>
"""
import csv

import numpy as np

import affected as A
import collect as C
import lib as L
import model as M
import read42 as X

W = [(w, t0, lo, hi) for w, (t0, lo, hi) in L.T.WINDOWS.items()]
print("## G-reader (affected Δ = raw csv Δ)\n")
bad = 0
for c in X.S2 + X.BC:
    b = X.ctl_of(c)
    base = A.load_trades(lambda w, b=b: f"{X.find_root(b)}/{w}/{b}", W)
    act = A.load_trades(lambda w, c=c: f"{X.find_root(c)}/{w}/{c}", W)
    for y in ("2025", "2026"):
        d, raw = A.check_identity(base, act, y)
        ok = abs(d - raw) < 1e-6
        bad += 0 if ok else 1
        print(f"- {c} {y}: affected {d:+.4f} raw {raw:+.4f} {'OK' if ok else 'MISMATCH'}")
print(f"\nG-reader {'PASS' if not bad else f'FAIL {bad}'}\n")

CFG = {"b1_l1": (30, 15), "b2_l1": (30, 15), "b6_l1": (30, 15), "b3_l1": (0, 15), "b4_l1": (0, 15), "b5_l1": (0, 3)}
rows = [r for r in csv.DictReader(open(X.RD.RT)) if r["t_break"]]
model = {}
for d, w in sorted(set(CFG.values())):
    for r in rows:
        per, ent, ext, L8 = r["period"], int(r["ent"]), int(r["ext"]), int(r["level_e8"])
        t, p, _v, bf, okd = C.STORES[per].span(r["sym"], ent, ent + 27 * 3_600_000)
        if len(t) == 0:
            continue
        br = M.break_of(t, p, ent, L8, 100)
        if br is None:
            continue
        f = M.fill_event(t, p, int(t[br[0]]), L8, d, w, "maker")
        if f is None or int(t[f[0]]) < ext:
            continue
        model[(d, w, r["w"], r["sym"], int(r["sig"]))] = (int(t[f[0]]), f[1], per)
print("## G-count / G-model-engine (engine re-entry fills against the model's fills at or after the base exit; setups keyed by (window, symbol, signal))\n")
print("| cell | d bp / W min | model fills 2025 / 2026 | engine fills 2025 / 2026 | matched setups | engine only | model only | fill time within 1 s | median engine − model price (e8) |\n|---|---|---|---|---|---|---|---|---|")
for c, (d, w) in CFG.items():
    base, re, cred, un = X.credit(c)
    eng = {}
    for pk, rs in cred.items():
        eng[(pk[0], pk[1], pk[3])] = rs[0]
    mod = {k[2:]: v for k, v in model.items() if k[0] == d and k[1] == w}
    m = set(eng) & set(mod)
    dt = [abs(eng[k]["ent"] - mod[k][0]) for k in m]
    dp = [eng[k]["ent_px"] - mod[k][1] for k in m]
    n = lambda dct, per: sum(1 for k, v in dct.items() if (v["mo"] < "2026" if isinstance(v, dict) else v[2] == "2025") == (per == "2025"))
    print(f"| {c} | {d} / {w} | {n(mod, '2025')} / {n(mod, '2026')} | {n(eng, '2025')} / {n(eng, '2026')} | {len(m)} | {len(set(eng) - set(mod))} | {len(set(mod) - set(eng))} | {sum(1 for x in dt if x <= 1000)} of {len(dt)} | {int(np.median(dp)) if dp else '—'} |")
