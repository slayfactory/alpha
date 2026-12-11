#!/usr/bin/env python3
"""TK-988 gate extra: how many first triggers (ml, any) survive rule (7) at other path spans (no outcome). python spans.py <out dir> <shard i/n> → <out>/spans_<i>.pkl"""
import glob
import os
import pickle
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk977"))
sys.path.insert(0, os.path.join(HERE, "..", "tk956"))
import run as r977  # noqa: E402
from sim import covered2  # noqa: E402

SPANS = (60_000, 300_000, 900_000, 1_860_000, 3_660_000)


def main():
    out, sh = sys.argv[1], sys.argv[2]
    i, n = map(int, sh.split("/"))
    rows = []
    fs = sorted(glob.glob(f"{out}/trig/*/*.pkl"))[i::n]
    for f in fs:
        r = pickle.load(open(f, "rb"))
        mm = [m for m in r.get("moments", []) if m["kind"] == "ml" and m["w"] == "any"]
        if not mm:
            continue
        sym, day = mm[0]["sym"], mm[0]["day"]
        A, meta, S = r977.store_arrays(f"/box/alpha/tk956/store/{sym}/{day}.t956")
        t = np.array([m["t"] for m in mm], np.int64)
        cv = np.stack([covered2(t, S, sp) for sp in SPANS], 1)
        for m, c in zip(mm, cv):
            rows.append(dict(sym=sym, day=day, ep=m["ep"], th=m["th"], t=m["t"], dirty=m["dirty"], clean=m["clean"], fwd=m["fwd"], reach=m["reach"], cov=[bool(x) for x in c]))
    pickle.dump(rows, open(f"{out}/spans_{i}.pkl", "wb"))
    print("done", len(rows))


if __name__ == "__main__":
    main()
