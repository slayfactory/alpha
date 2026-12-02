#!/usr/bin/env python3
"""TK-832 second pass gate: (1) sw=0 (g_base, lat=4) vs the ready R2 output; (2) sw=2 swf=0 swc=0 in E0 (g_v2x0) vs the first-pass V2 output x0_v2, byte for byte.
  gate2.py <run-out-root>
"""
import hashlib
import os
import sys

WIN = "m01 m02 m03 m04 m05 m06 wa wb wc n1".split()
REF = {"g_base": "/data/p42-tk822/base/{w}/r2", "g_v2x0": "/data/p42-tk832/batch/{w}/x0_v2"}
FILES = ["short-trades.csv", "short-lots.csv", "short-setup.csv"]


def md5(p):
    return hashlib.md5(open(p, "rb").read()).hexdigest() if os.path.exists(p) else None


root = sys.argv[1]
bad = 0
for i, ref in REF.items():
    ok = 0
    for w in WIN:
        for f in FILES:
            a, b = md5(f"{root}/{w}/{i}/{f}"), md5(f"{ref.format(w=w)}/{f}")
            if a is None or a != b:
                bad += 1
                print("MISMATCH", i, w, f, a, b)
            else:
                ok += 1
    print(i, "identical files:", ok, "of", len(WIN) * len(FILES))
print("GATE", "PASS" if bad == 0 else f"FAIL ({bad})")
