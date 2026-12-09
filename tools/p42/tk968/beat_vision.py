#!/usr/bin/env python3
"""TK-968 FIX 2: BEATUSDT 2025-12-24 binance.vision aggTrades in [t, t + 60 s) vs TK-955 / TK-930 trades; the price grid.
  python3 beat_vision.py <aggTrades csv>"""
import csv
import sys

import numpy as np
from window import Window
import json

t = 1766605517945
A = []
for r in csv.reader(open(sys.argv[1])):
    if not r[0].isdigit():
        continue
    A.append((int(r[5]), float(r[1]), float(r[2]), int(r[3]), int(r[4]), r[6].lower() == "true", r[1]))
A = [a for a in A if t <= a[0] < t + 60_000]
n = sum(a[4] - a[3] + 1 for a in A)
print(f"vision aggTrades {len(A)} · trades by id {n} · sellQ {sum(a[2] for a in A if a[5]):.1f} · buyQ {sum(a[2] for a in A if not a[5]):.1f}")
dec = max(len(a[6].split('.')[1].rstrip('0')) if '.' in a[6] else 0 for a in A)
print("vision max price decimals in the minute", dec, "· prices off the 1e-4 grid", sum(abs(a[1] * 1e4 - round(a[1] * 1e4)) > 1e-6 for a in A))
za = np.load(f"/data/tk930/run/w/BEATUSDT-{t}.npz")
m = (za["tr_t"] >= t) & (za["tr_t"] < t + 60_000)
print(f"TK-930 trades {m.sum()} · sellQ {za['tr_qty'][m][za['tr_bm'][m]].sum():.1f}")
for l in open("/data/tk955/win/meta.jsonl"):
    mm = json.loads(l)
    if mm["sym"] == "BEATUSDT" and mm["ev"] == "trade" and mm["t"] == t:
        w = Window("/data/tk955/win", mm)
tr = w.trades
m = (tr["t"] >= t) & (tr["t"] < t + 60_000)
print(f"TK-955 trades {m.sum()} · sellQ {tr['q'][m][tr['bm'][m]].sum():.1f}")
p = w.bp.astype(np.int64)  # 1e-8 units
off = p % 10_000 != 0
print(f"TK-955 book rows {len(p)} · prices off the 1e-4 grid {off.sum()} ({off.mean():.2e}) · examples {sorted(set((p[off] / 1e8).tolist()))[:8]}")
tp = (tr["p"] * 1e8).round().astype(np.int64)
print("TK-955 trades off the 1e-4 grid", int((tp % 10_000 != 0).sum()))
