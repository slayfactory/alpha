#!/usr/bin/env python3
"""TK-832 third pass gate (PS-1136): swb=0 does not change the output.
  g_base  (sw=0, lat=4)                  vs the ready R2 output /data/p42-tk822/base/<w>/r2
  g_w2x2  (sw=2 swf=1 swc=1 swb=0, E200) vs the second-pass W2 output /data/p42-tk832/w2/<w>/x2_w2
  g_w2x0  (same, E0)                     vs /data/p42-tk832/w2/<w>/x0_w2
Byte for byte: trades, lots, setup.
  gate3.py <run-out-root> [id ...]   (ids: all by default; TK-832 merge gate with master: g_base only)
"""
import hashlib
import os
import sys

WIN = "m01 m02 m03 m04 m05 m06 wa wb wc n1".split()
REF = {
    "g_base": "/data/p42-tk822/base/{w}/r2",
    "g_w2x2": "/data/p42-tk832/w2/{w}/x2_w2",
    "g_w2x0": "/data/p42-tk832/w2/{w}/x0_w2",
}
FILES = ["short-trades.csv", "short-lots.csv", "short-setup.csv"]


def md5(p):
    return hashlib.md5(open(p, "rb").read()).hexdigest() if os.path.exists(p) else None


root = sys.argv[1]
ids = sys.argv[2:] or list(REF)
bad = 0
for i, ref in ((i, REF[i]) for i in ids):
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
