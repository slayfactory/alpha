#!/usr/bin/env python3
"""TK-956 amendment 9b §7 check: the step-2 frame at the signal from a per-candidate window store vs the full coin-day store (same candidates).

  python3 sigcheck.py <cands subset csv> <full store> <window store>
"""
import csv
import os
import sys

import numpy as np

sys.path.insert(0, "/data/tk956/code/tk956")
import apply as A  # noqa: E402
from model import FEATS  # noqa: E402


def main(cs, full, win):
    for r in csv.DictReader(open(cs)):
        sig, L = int(r["sig_abs"]), int(r["L_e8"]) / 1e8
        pf = f"{full}/{r['sym']}/{A.day_of(sig)}.t956"
        pw = A.store_file(win, r["sym"], sig)
        xf, tf = A.sig_frame(pf, sig, L) if os.path.exists(pf) else (None, None)
        xw, tw = A.sig_frame(pw, sig, L) if pw else (None, None)
        if xf is None or xw is None:
            print(r["sym"], sig, "full", tf, "win", tw, pw)
            continue
        same = (xf == xw) | (np.isnan(xf) & np.isnan(xw))
        diff = [(FEATS[i], float(xf[i]), float(xw[i])) for i in np.flatnonzero(~same)]
        print(r["sym"], r["month"], sig, "t full", tf, "t win", tw, "features differing", len(diff), "of", len(FEATS), diff[:8])


if __name__ == "__main__":
    main(*sys.argv[1:4])
