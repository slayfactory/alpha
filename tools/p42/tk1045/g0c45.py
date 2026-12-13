#!/usr/bin/env python3
"""TK-1045 Gate G0-c (protocol section 10): the far-part structure runs; the far-part cells' lot-0 fill equals the base lot-0 fill (ms and price) on ALL setups of the 14 windows;
at the `tx` exit of an F-cell the engine's lot table has no other lot open (every other exit of the setup comes earlier).

  srv: PYTHONPATH=/data/tk1045/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python g0c45.py <h383 run root> [cells comma]
"""
import csv
import sys

import ev_tape as T

root = sys.argv[1]
cells = (sys.argv[2] if len(sys.argv) > 2 else "f0a,f0b,f1,f1s,f0n,f1n,f1kn").split(",")
WINS = ("y08", "y09", "y10", "y11", "y12", "m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc")
for c in cells:
    n = same = 0
    late_other = ntx = 0
    for w in WINS:
        base = {(r["sym"], r["level"], r["sig_ms"]): (r["entry_ms"], r["entry_px_e8"]) for r in csv.DictReader(open(f"{root}/{w}/x_e25_cn/short-trades.csv"))}
        for r in csv.DictReader(open(f"{root}/{w}/{c}/short-trades.csv")):
            k = (r["sym"], r["level"], r["sig_ms"])
            if k in base:
                n += 1
                same += base[k] == (r["entry_ms"], r["entry_px_e8"])
        # other lots closed before the tx exit
        ev = {}
        for r in csv.DictReader(open(f"{root}/{w}/{c}/short-orders.csv")):
            if r["event"] == "fill" and r["role"] in ("tx", "rt", "stop", "trail", "sb") or (r["event"] == "fill" and r["role"].startswith("take")):
                ev.setdefault((r["sym"], r["level"], r["sig_ms"]), []).append((int(r["ms"]), r["role"]))
        for k, v in ev.items():
            tx = [m for m, role in v if role == "tx"]
            if tx:
                ntx += 1
                late_other += sum(1 for m, role in v if role != "tx" and m > max(tx))
    print(f"{c}: setups {n}, lot-0 fill (ms, price) equal to the base {same}; trades with a tx exit {ntx}; exits of other lots AFTER the tx exit {late_other}")
