#!/usr/bin/env python3
"""TK-832 gate: sw=0 runs of the new binary vs ready R0 outputs, byte for byte (short-trades.csv, short-lots.csv, short-setup.csv).
  gate.py <gate-out-root>    # <root>/<win>/<id>/ vs ready outputs of the TK-822 / TK-831 / TK-833 runs
"""
import hashlib
import os
import sys

WIN = "m01 m02 m03 m04 m05 m06 wa wb wc n1".split()
REF = {
    "g_base": "/data/p42-tk822/base/{w}/r2", "g_basep": "/data/p42-tk822/h8/{w}/r2", "g_elat": "/data/p42-tk822/exec/{w}/elat",
    "g_elatp": "/data/p42-tk831/run/{w}/l200p", "g_x0": "/data/p42-tk833/run/{w}/a200x0", "g_x2": "/data/p42-tk833/run/{w}/a200x200",
    "g_x0p": "/data/p42-tk833/run/{w}/a200x0p", "g_x2p": "/data/p42-tk833/run/{w}/a200x200p",
}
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
