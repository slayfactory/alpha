#!/usr/bin/env python3
"""TK-988 own-units pass (prereg § «Own units», F9): per approached wall episode with P ≥ 2 500 $ of `cands.npz`, at its approach time (`first_zone`):
the wall price P_w, the 60-min level L (closed minute bars, age ≥ 5 min), x_w = d (P_w − L) / L · 1e4, NATR(30), k = P_open / norm_open (its usual level size).
No outcome, no trade — a count of episodes in the zone (an upper bound of triggers: the price also has to come within D under the wall).

  python own.py <cands.npz> <out.npz> [--shard i/n] [--store /box/alpha/tk956/store]
"""
import json
import os
import struct
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "..", "tk956"))
sys.path.insert(0, os.path.join(HERE, "..", "tk977"))
import pack  # noqa: E402
import lvl  # noqa: E402
from extract import WARM  # noqa: E402
from go import load_cands  # noqa: E402

STORE = "/box/alpha/tk956/store"
BIG = np.iinfo(np.int64).max


def header_meta(sp):
    """the JSON header of a TK-956 file (no decompression): tick, k0, cov."""
    with open(sp, "rb") as f:
        buf = f.read(10)
        assert buf[:6] == pack.MAGIC
        return json.loads(f.read(struct.unpack("<I", buf[6:10])[0]))["meta"]


def one_day(sp, lv, C, idx):
    meta = header_meta(sp)
    tick = float(meta["tick"])
    gs = set(meta["cov"]["gaps"])
    un = sorted(a for a, b in meta["cov"]["unv"] if a in gs and b - a >= WARM)
    cut = un[0] + WARM if un else BIG                                           # as tk977/run.py store_arrays
    cc = C["c"][idx]                                                            # absolute level index: P_w = c · tick (drv: px[c − off])
    d = np.where(C["ask"][idx], 1, -1)
    pw = cc * tick
    fz = C["first_zone"][idx]
    Lm = lv.at(fz)
    Lp = np.where(d == 1, Lm["hi"], Lm["lo"])
    age = np.where(d == 1, Lm["agehi"], Lm["agelo"])
    with np.errstate(all="ignore"):
        xw = d * (pw - Lp) / Lp * 1e4
    return dict(d=d, xw=xw, natr=Lm["natr"], age=age, valid=Lm["valid"], clean=fz < cut, P=C["P"][idx], k=C["P_open"][idx] / C["norm_open"][idx],
                dirty=C["dirty"][idx], fz=fz, t0=C["t0"][idx], id=C["id"][idx])


def main():
    a = sys.argv[1:]
    cands, out = a[0], a[1]
    opt = {a[i]: a[i + 1] for i in range(2, len(a), 2)}
    C, days = load_cands(cands)
    names = sorted(days)
    if "--shard" in opt:
        i, n = map(int, opt["--shard"].split("/"))
        names = names[i::n]
    store = opt.get("--store", STORE)
    acc, errs, lvc = {}, 0, {}
    for j, nm in enumerate(names):
        sym, day = nm.split(":")
        sp = f"{store}/{sym}/{day}.t956"
        if not os.path.exists(sp):
            errs += 1
            continue
        if sym not in lvc:
            lvc.clear()
            lvc[sym] = lvl.load(sym)
        try:
            r = one_day(sp, lvc[sym], C, days[nm])
        except Exception as e:      # noqa: BLE001
            print("ERR", nm, repr(e)[:200], flush=True)
            errs += 1
            continue
        n = len(r["d"])
        for k, v in r.items():
            acc.setdefault(k, []).append(v)
        acc.setdefault("sym", []).append(np.full(n, sym))
        acc.setdefault("day", []).append(np.full(n, day))
        if j % 100 == 0:
            print(j, len(names), nm, flush=True)
    np.savez(out, **{k: np.concatenate(v) for k, v in acc.items()})
    print("done", len(names), "coin-days,", errs, "errors", flush=True)


if __name__ == "__main__":
    main()
