#!/usr/bin/env python3
"""TK-968 critic FIX 2: which DATA piece moves the park between the TK-954 input (TK-930 windows) and the TK-955 windows.
Per smoke setup: the TK-930 dict z930 (park.npz exact, FIX 1) vs the TK-955 dict of the same ±60 s (Window.old_format). Swap one piece at a
time from TK-955 into z930 — book rows (init + u_*), trades (tr_*), normals (norm*) — and count park cells within 2 % of park.npz.
Row / trade stream counts and duplicate prints beside. Out: stdout.
  python3 fix2.py <smoke dir>   (PYTHONPATH = tk954 code, tk955 code)"""
import json
import sys
from collections import Counter

import numpy as np
import park
from window import Window

sm = sys.argv[1]
z = np.load("/data/tk954/out/park.npz")
keys = z["keys"].tolist(); kw = {k: i for i, k in enumerate(keys)}
win, tau, XA = z["win"], z["tau"], z["X"]
FAM = {f[0]: f[1] for f in park.FEATS}
m930 = {}
for l in open("/data/tk930/run/meta.jsonl"):
    m = json.loads(l)
    if m.get("status") == "ok":
        m930[f"{m['ev']}|{m['sym']}|{m['t_in']}"] = m
m955 = {}
for l in open("/data/tk955/win/meta.jsonl"):
    m = json.loads(l)
    m955[f"{m['ev']}|{m['sym']}|{m['t']}"] = m
info = [json.loads(l) for l in open(f"{sm}/info.jsonl")]
want = sorted({f"{r['ev']}|{r['sym']}|{r['t']}" for r in info if "err" not in r} & set(kw) & set(m930) & set(m955))
park.LIQ = park.load_liq("/data/tk931/liq", {k.split("|")[1] for k in want})
ROWS = ("init_b_px", "init_b_q", "init_a_px", "init_a_q", "u_t", "u_snap", "u_u", "u_bid", "u_px", "u_qty")
TRS = ("tr_t", "tr_px", "tr_qty", "tr_bm")
tot = Counter(); eqs = Counter(); famd = {v: Counter() for v in ("rows", "trades", "norm", "all")}
for k in want:
    ma, mb = m930[k], m955[k]
    t = int(ma["t"]); tick = float(ma["tick"])
    zf = np.load(f"/data/tk930/run/w/{ma['sym']}-{ma['t']}.npz"); za = {q: zf[q] for q in zf.files}
    zb = Window("/data/tk955/win", mb).old_format(t)
    NORM = [q for q in za if q.startswith("norm")]
    sel = np.flatnonzero(win == kw[k]); A = XA[sel]
    yr = ma["day"][:4]
    # streams over [t − 60 s, t + 60 s]
    def rows(zz):
        return Counter(zip(zz["u_t"].tolist(), zz["u_bid"].tolist(), np.round(zz["u_px"] / tick).astype(np.int64).tolist(), np.round(zz["u_qty"], 6).tolist()))
    ra, rb = rows(za), rows(zb)
    com = sum((ra & rb).values())
    def trs(zz, lo, hi):
        m = (zz["tr_t"] >= lo) & (zz["tr_t"] < hi)
        q, bm = zz["tr_qty"][m], zz["tr_bm"][m].astype(bool)
        tup = Counter(zip(zz["tr_t"][m].tolist(), zz["tr_px"][m].tolist(), q.tolist(), bm.tolist()))
        return int(m.sum()), float(q[bm].sum()), float(q[~bm].sum()), sum(v - 1 for v in tup.values())
    print(f"{k} {ma['day']} rows 930 {sum(ra.values())} · 955 {sum(rb.values())} · common {com} | "
          f"trades [t, t+60 s) 930 n/sellQ/buyQ/dup {trs(za, t, t + 60000)} · 955 {trs(zb, t, t + 60000)} | normals equal "
          f"{all(np.array_equal(za[q], zb.get(q)) for q in NORM)}")
    for v in ("rows", "trades", "norm", "all"):
        zz = dict(za)
        src = {"rows": ROWS, "trades": TRS, "norm": NORM, "all": ROWS + TRS + tuple(NORM)}[v]
        for q in src:
            zz[q] = zb[q]
        _, res, err = park.compute(zz, ma, (ma["ev"], ma["sym"], int(ma["t_in"])), t - park.WIN, t + park.WIN)
        if res is None:
            print("  ", v, "ERR", err); continue
        B = res[1]
        c = np.isclose(np.nan_to_num(B, nan=-9e9), np.nan_to_num(A, nan=-9e9), rtol=0.02, atol=1e-3)
        tot[(v, yr)] += c.size; eqs[(v, yr)] += int(c.sum())
        for j in np.flatnonzero(~c.all(0)):
            famd[v][FAM[park.NAMES[j]]] += int((~c[:, j]).sum())
        print(f"   swap {v:6s} cells within 2 % {c.mean():.4f}")
print("--- equal share (within 2 %) by swapped piece and year")
for (v, yr) in sorted(tot):
    print(f"{v:6s} {yr} {eqs[(v, yr)] / tot[(v, yr)]:.4f} of {tot[(v, yr)]}")
for v, c in famd.items():
    print(f"differing cells by family, swap {v}: {c.most_common(8)}")
