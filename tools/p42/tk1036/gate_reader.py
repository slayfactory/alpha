#!/usr/bin/env python3
"""TK-1036 gate G-reader (protocol section 5): affected Δ = the raw csv Δ of the same rows (`affected.check_identity`, every cell of the A family against the control of its line, both years).
  srv: PYTHONPATH=/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 python gate_reader.py <run root>
"""
import sys

import affected as A
import lib as L

ROOT = sys.argv[1]
W = [(w, t0, lo, hi) for w, (t0, lo, hi) in L.T.WINDOWS.items()]
ctl = {"l1": "x_e25_cn", "l2": "cn_s6p0_m2"}
bad = 0
for ln, c0 in ctl.items():
    base = A.load_trades(lambda w, c0=c0: f"{ROOT}/{w}/{c0}", W)
    for a in ("a1", "a2", "a3", "a4", "a7", "a8", "a9"):
        act = A.load_trades(lambda w, a=a, ln=ln: f"{ROOT}/{w}/{a}_{ln}", W)
        for y in ("2025", "2026"):
            d, raw = A.check_identity(base, act, y)
            ok = abs(d - raw) < 1e-6
            bad += 0 if ok else 1
            print(f"{a}_{ln} {y} affected {d:+.4f} raw {raw:+.4f} {'OK' if ok else 'MISMATCH'}")
print("G-reader", "PASS" if not bad else f"FAIL {bad}")
