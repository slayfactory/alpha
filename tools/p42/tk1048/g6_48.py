#!/usr/bin/env python3
"""TK-1048 gate G6 (protocol PS-1387 §10): the first 1-minute bar in the store (`first` of scores48.csv) against the exchange's `onboardDate` (Binance USDT-M exchangeInfo) for the coins that were
listed inside the store window (first bar after 2025-01-01, i.e. age < 90 d is possible); a gap > 2 days is a written deviation (the store start 12.12.2024 censors only coins older than 600 days).
  srv: /data/tk592/venv/bin/python -I g6_48.py /data/tk1048/out/scores48.csv        (stdout = the table)
"""
import csv
import datetime as dt
import json
import sys
import urllib.request

EPOCH = dt.date(1970, 1, 1)
first = {}
for r in csv.DictReader(open(sys.argv[1])):
    first[r["sym"]] = int(r["first"])
info = json.load(urllib.request.urlopen("https://fapi.binance.com/fapi/v1/exchangeInfo", timeout=60))
onb = {s["symbol"]: s.get("onboardDate") for s in info["symbols"]}
cut = (dt.date(2025, 1, 1) - EPOCH).days
rows = []
for s, f in sorted(first.items()):
    if f >= cut and onb.get(s):
        d = (dt.datetime.fromtimestamp(onb[s] / 1000, dt.timezone.utc).date() - EPOCH).days
        rows.append((s, EPOCH + dt.timedelta(f), EPOCH + dt.timedelta(d), f - d))
print(f"G6 age check: {len(rows)} coins with a first bar after 2025-01-01 and an onboardDate (of {len(first)} coins in the table)")
gaps = [g for *_x, g in rows]
print(f"gap first bar - onboardDate, days: min {min(gaps)}, median {sorted(gaps)[len(gaps) // 2]}, max {max(gaps)}; |gap| > 2 d: {sum(1 for g in gaps if abs(g) > 2)}")
print("| coin | first bar | onboardDate | gap d |\n|---|---|---|---|")
for s, a, b, g in rows:
    if abs(g) > 2:
        print(f"| {s} | {a} | {b} | {g:+d} |")
print(f"G6 {'PASS' if all(abs(g) <= 2 for g in gaps) and len(rows) >= 20 else 'DEVIATION'} (≥ 20 coins required: {len(rows)})")
