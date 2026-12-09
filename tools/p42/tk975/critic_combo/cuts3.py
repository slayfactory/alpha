#!/usr/bin/env python3
"""Critic «level + wall» stage 3: leverage on the hot entries only / mixed, per-trade sd, BTC-flat difference. Run from the directory that holds out/ (python3 code/cuts3.py)."""
import json, sys
import numpy as np
sys.path.insert(0, __file__.rsplit("/", 1)[0])
import cuts as C
D = 1440
a = np.load("out/all.npy"); J = json.load(open("out/all.json"))
Y = np.array(J["year"]); v0 = a[:, C.CI["var"]] == 0; a, Y = a[v0], Y[v0]
col = lambda n: a[:, C.CI[n]]
d, m, kx, kind = col("d").astype(int), col("m"), col("kx"), col("kind").astype(int)
nt = C.net(kind, col("g")); day = (m // D).astype(int)
hot = col("pre15") >= 118.3
print("| year | set | L | taken | equity x | max dd |")
for y in (2024, 2025, 2026):
    for lab, q in (("hot", (Y == y) & hot), ("hot longs", (Y == y) & hot & (d == 1)), ("rest", (Y == y) & ~hot)):
        for L in (1, 2, 3, 5):
            e, dd, t = C.seq_equity(m[q], kx[q], nt[q], L)
            print(f"| {y} | {lab} | {L} | {t} | x{e:.2f} | {100*dd:.0f} % |")
    q = Y == y
    # mixed: L on hot, 1 on rest
    for L in (2, 3, 5):
        x = np.where(hot[q], L, 1) * nt[q]
        e, dd, t = C.seq_equity(m[q], kx[q], x, 1)
        print(f"| {y} | all, hot x{L} / rest x1 | - | {t} | x{e:.2f} | {100*dd:.0f} % |")
for lab, q in (("hot", hot), ("rest", ~hot)):
    print(lab, "sd per trade", round(nt[q].std(), 1), "stop share", round(100 * (kind[q] == 2).mean(), 1), "take share", round(100 * (kind[q] == 1).mean(), 1))
# BTC flat vs with: delta CI
import glob
brv = np.zeros(len(a)); b24 = np.zeros(len(a)); b60 = np.zeros(len(a))
for src, q in (("k24", Y == 2024), ("m42", Y != 2024)):
    brv[q], b24[q], b60[q] = C.btc_feats("out", src, m[q])
x = d * b24
rng = np.random.default_rng(975)
for y in (2024, 2025, 2026, 0):
    q = ((Y == y) if y else np.ones(len(Y), bool)) & ~np.isnan(x)
    h = (np.abs(x[q]) <= 100)
    ud, inv = np.unique(day[q] + 100000 * Y[q], return_inverse=True)
    sh, ch = np.bincount(inv, weights=nt[q] * h, minlength=len(ud)), np.bincount(inv, weights=h, minlength=len(ud))
    sr, cr = np.bincount(inv, weights=nt[q] * ~h, minlength=len(ud)), np.bincount(inv, weights=~h, minlength=len(ud))
    k = rng.integers(0, len(ud), (2000, len(ud)))
    df = sh[k].sum(1) / np.maximum(ch[k].sum(1), 1) - sr[k].sum(1) / np.maximum(cr[k].sum(1), 1)
    print(f"BTC flat - not flat {y or 'pooled'}: {nt[q][h].mean() - nt[q][~h].mean():+.1f} [{np.quantile(df, .025):+.1f}; {np.quantile(df, .975):+.1f}] n flat {int(h.sum())}")
# hot share by BTC flat
print("hot & BTC flat n", int((hot & (np.abs(x) <= 100)).sum()), "net", round(nt[hot & (np.abs(x) <= 100)].mean(), 1), "| hot & BTC not flat n", int((hot & (np.abs(x) > 100)).sum()), "net", round(nt[hot & (np.abs(x) > 100)].mean(), 1))
