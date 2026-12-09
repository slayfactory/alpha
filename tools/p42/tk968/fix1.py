#!/usr/bin/env python3
"""TK-968 critic FIX 1: the refactored park.compute (TK-968 branch) on the OLD TK-954 window input (/data/tk930/run/w) for the smoke
setups must reproduce /data/tk954/out/park.npz exactly (code vs data split).
  python3 fix1.py <smoke dir> <liq dir>   (PYTHONPATH = the tk954 code dir with the branch park.py)"""
import json
import sys

import numpy as np
import park

sm, ldir = sys.argv[1], sys.argv[2]
z = np.load("/data/tk954/out/park.npz")
keys = z["keys"].tolist(); kw = {k: i for i, k in enumerate(keys)}
win, tau, X = z["win"], z["tau"], z["X"]
assert z["feats"].tolist() == park.NAMES
info = [json.loads(l) for l in open(f"{sm}/info.jsonl")]
meta = {}
for l in open("/data/tk930/run/meta.jsonl"):
    m = json.loads(l)
    if m.get("status") == "ok":
        meta[f"{m['ev']}|{m['sym']}|{m['t_in']}"] = m
want = []
for r in info:
    if "err" in r:
        continue
    for k in (f"{r['ev']}|{r['sym']}|{r['t']}", f"{r['ev']}|{r['sym']}|{r.get('t_in', r['t'])}"):
        if k in kw and k in meta:
            want.append(k); break
want = sorted(set(want))
park.LIQ = park.load_liq(ldir, {meta[k]["sym"] for k in want})
tot = exact = 0
bad = []
for k in want:
    m = meta[k]
    key, res, err = park._one("/data/tk930/run", m["ev"], m)
    sel = np.flatnonzero(win == kw[k])
    if res is None:
        print(k, "ERR", err); bad.append(k); continue
    t_new, X_new = res
    # extra=True must leave the 129 columns unchanged
    t = int(m["t"]); zf = np.load(f"/data/tk930/run/w/{m['sym']}-{m['t']}.npz")
    _, (t_x, X_x, XE), _ = park.compute({q: zf[q] for q in zf.files}, m, key, t - park.WIN, t + park.WIN, extra=True)
    same_tau = np.array_equal(t_new, tau[sel])
    eqm = (X_new == X[sel]) | (np.isnan(X_new) & np.isnan(X[sel]))
    eqx = np.array_equal(t_x, t_new) and bool(((X_x == X_new) | (np.isnan(X_x) & np.isnan(X_new))).all())
    tot += eqm.size; exact += int(eqm.sum())
    print(k, "frames", len(t_new), "tau equal", same_tau, "cells exact %.6f" % eqm.mean(), "extra=True same 129", eqx, "XE finite %.3f" % np.isfinite(XE).mean())
    if not (same_tau and eqm.all() and eqx):
        bad.append(k)
print(f"TOTAL setups {len(want)} · cells exact {exact}/{tot} = {exact / max(tot, 1):.6f} · setups not exact {len(bad)} {bad}")
