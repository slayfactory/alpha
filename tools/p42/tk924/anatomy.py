#!/usr/bin/env python3
"""TK-924 anatomy: per month, what happened to the base trades' far part — fell 10 NATR first / squeezed +2,5 % first and fell later /
squeezed and never fell / neither; the alt market after the signal; noise check of the Nov–Dec 2026 hit count.

  python3 anatomy.py <collect out dir> <out md>
"""
import datetime as dt
import math
import os
import pickle
import sys
from collections import defaultdict

import numpy as np

IN, OUT = sys.argv[1], sys.argv[2]
X, STOP = 10.0, 0.025
MONTHS = [f"2025-{m:02d}" for m in range(1, 13)] + [f"2026-{m:02d}" for m in range(1, 13)]
EP = dt.date(1970, 1, 1)
rows = pickle.load(open(f"{IN}/trades.pkl", "rb"))
H0 = (dt.date(2025, 1, 1) - EP).days * 24
NH = ((dt.date(2026, 12, 7) - EP).days * 24) - H0
syms = sorted(fn[:-4] for fn in os.listdir(f"{IN}/coins"))
M = np.full((len(syms), NH), np.nan, np.float32)
for k, s in enumerate(syms):
    r = pickle.load(open(f"{IN}/coins/{s}.pkl", "rb"))
    for i, t in zip(r["idx"], r["trades"]):
        rows[i]["bar"] = t
    for d, v in r["days"].items():
        a = d * 24 - H0
        if 0 <= a < NH - 23:
            M[k, a:a + 24] = v[6]
bi = syms.index("BTCUSDT")


def alt(h, span=24):
    i, j = h - H0, h - H0 + span
    if i < 0 or j >= NH:
        return float("nan")
    r = M[:, j] / M[:, i] - 1
    r = r[np.isfinite(r)]
    return float(np.median(r)) if len(r) > 50 else float("nan")


def btc(h, span=24):
    i, j = h - H0, h - H0 + span
    if i < 0 or j >= NH or not (np.isfinite(M[bi, i]) and np.isfinite(M[bi, j])):
        return float("nan")
    return float(M[bi, j] / M[bi, i] - 1)


L = []
P = L.append
P("# TK-924 — anatomy of the far part per month (bar replay from the base entry: 10 NATR60 down vs +2,5 % up, 24 h)\n")
P("Classes of every base trade: **take** = 10 NATR reached before +2,5 %; **squeeze→fell** = +2,5 % first, 10 NATR reached later within 24 h; "
  "**squeeze** = +2,5 % first, never 10 NATR; **neither** = no touch in 24 h. Alt f24 = median 24 h return of all contracts from the signal hour; "
  "«alt ↓» = f24 < −1 %, «alt ↑» = f24 > +1 %; BTC f24 likewise. Counts, not medians.\n")
for name, b in (("K0", "c0"), ("K5N", "c5n")):
    P(f"\n## {name}\n")
    P("| month | n | take | squeeze→fell | squeeze | neither |  alt ↓ · mid · ↑ (n) | take in alt ↓ · mid · ↑ | BTC ↓ · mid · ↑ | take in BTC ↓ · mid · ↑ |")
    P("|---|---|---|---|---|---|---|---|---|---|")
    tot = defaultdict(lambda: defaultdict(int))
    for m in MONTHS:
        rs = [r for r in rows if r["base"] == b and r["inb"] and dt.datetime.fromtimestamp(r["ent"] / 1000, dt.timezone.utc).strftime("%Y-%m") == m]
        if not rs:
            continue
        c = defaultdict(int)
        for r in rs:
            bar = r.get("bar")
            if not bar or bar["f"] is None:
                c["nobar"] += 1
                continue
            mpp, mpu, res, nb = bar["f"]
            nat = bar["natr"]
            fell = mpp >= X * nat
            cls = "take" if res == "take" else ("sqf" if res == "stop" and fell else "sq" if res == "stop" else "nei")
            c[cls] += 1
            h = r["sig"] // 3_600_000 + 1
            fa, fb = alt(h), btc(h)
            ga = "na" if math.isnan(fa) else "d" if fa < -0.01 else "u" if fa > 0.01 else "m"
            gb = "na" if math.isnan(fb) else "d" if fb < -0.01 else "u" if fb > 0.01 else "m"
            c["a" + ga] += 1
            c["b" + gb] += 1
            if cls == "take":
                c["ta" + ga] += 1
                c["tb" + gb] += 1
        for k, v in c.items():
            tot["2025" if m < "2026" else "2026a" if m <= "2026-10" else "2026nd"][k] += v
        P(f"| {m} | {len(rs)} | {c['take']} | {c['sqf']} | {c['sq']} | {c['nei']} | {c['ad']} · {c['am']} · {c['au']} ({c['ana']} na) | "
          f"{c['tad']} · {c['tam']} · {c['tau']} | {c['bd']} · {c['bm']} · {c['bu']} | {c['tbd']} · {c['tbm']} · {c['tbu']} |")
    P("")
    for k, lab in (("2025", "2025"), ("2026a", "Jan–Oct 2026"), ("2026nd", "Nov–Dec 2026")):
        c = tot[k]
        n = c["take"] + c["sqf"] + c["sq"] + c["nei"]
        P(f"- {lab}: n {n} — take {c['take']} ({100 * c['take'] / n:.0f} %), squeeze→fell {c['sqf']} ({100 * c['sqf'] / n:.0f} %), squeeze {c['sq']} ({100 * c['sq'] / n:.0f} %), "
          f"neither {c['nei']} ({100 * c['nei'] / n:.0f} %); take rate in alt ↓ {c['tad']}/{c['ad']} = {100 * c['tad'] / max(c['ad'], 1):.0f} %, "
          f"mid {c['tam']}/{c['am']} = {100 * c['tam'] / max(c['am'], 1):.0f} %, alt ↑ {c['tau']}/{c['au']} = {100 * c['tau'] / max(c['au'], 1):.0f} %; "
          f"BTC ↓ {c['tbd']}/{c['bd']}, mid {c['tbm']}/{c['bm']}, ↑ {c['tbu']}/{c['bu']}")
# noise: how low is the lowest 2-month window among 23 by chance (months independent, per-trade hit p constant)
P("\n## Noise check of «the lowest 2-month window» (engine hits, months treated as independent, per-trade hit probability = Jan 2025 – Oct 2026 rate)\n")
rng = np.random.default_rng(924)
for name, b in (("K0", "c0"), ("K0N", "cn"), ("K5N", "c5n")):
    seq = []
    for m in MONTHS:
        rs = [r for r in rows if r["base"] == b and r["inb"] and dt.datetime.fromtimestamp(r["ent"] / 1000, dt.timezone.utc).strftime("%Y-%m") == m]
        if rs:
            seq.append((m, len(rs), sum(r["hit"] for r in rs)))
    pre = [x for x in seq if x[0] <= "2026-10"]
    p = sum(x[2] for x in pre) / sum(x[1] for x in pre)
    ns = np.array([x[1] for x in seq])
    obs = (seq[-1][2] + seq[-2][2]) / (seq[-1][1] + seq[-2][1])
    sims = rng.binomial(ns[None, :], p, size=(20000, len(ns)))
    w = (sims[:, :-1] + sims[:, 1:]) / (ns[:-1] + ns[1:])
    last = w[:, -1]
    mn = w.min(axis=1)
    P(f"- {name}: p {100 * p:.1f} %, Nov+Dec 2026 {seq[-2][2] + seq[-1][2]}/{seq[-2][1] + seq[-1][1]} = {100 * obs:.1f} %; "
      f"P(this specific window ≤ obs) = {np.mean(last <= obs + 1e-12):.3f}; P(the lowest of {w.shape[1]} windows ≤ obs) = {np.mean(mn <= obs + 1e-12):.3f}")
open(OUT, "w").write("\n".join(L) + "\n")
print("ok")
