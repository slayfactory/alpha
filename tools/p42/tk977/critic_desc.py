"""Fable critic, descriptive (NOT a verdict read): all E / B / K entries of the fill files by coverage x wall-left bucket.
No one-position filter (per-signal means). Net = taker + taker, 7.0 bps, 4 ms. Output: desc.json."""
import glob, json, os, sys
import numpy as np
from multiprocessing import Pool

OUT = sys.argv[1]
ZB = np.array([2500.0, 12500.0, 50000.0])
HI = (0, 1, 3)  # 2 s, 10 s, 300 s
FEE = 7.0


def one(p):
    sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
    z = np.load(p)
    row = z["row"].astype(np.int8)
    k = np.isin(row, (0, 1, 5)) & ~z["dirty"].astype(bool)
    k &= ~((row == 1) & ((z["dk"] < 0) | (z["dk"] > 1)))
    ix = np.flatnonzero(k)
    if not len(ix):
        return sym, day, {}
    row = row[ix]
    cov = z["cov"][ix].astype(bool)
    zl = z["zl_dec"][ix]
    zb = np.searchsorted(ZB, zl, "right")
    cell = z["cell"][ix]
    spread = z["spread"][ix]
    dirn = z["dirn"][ix]
    ent = z["ent"][ix][:, 0, :]          # 4 ms, [2500, 500]
    ex = z["ex"][ix][:, 0][:, HI, :]     # [n, 3 holds, 2 sizes]
    okent = np.isfinite(ent[:, 0]) & ~z["far"][ix].astype(bool)
    r = ex / ent[:, None, :]
    net = np.where(dirn[:, None, None] == 1, (r - 1) * 1e4, (1 - r) * 1e4) - FEE
    res = {}
    for ri in (0, 1, 5):
        for c in (0, 1):
            for b in range(4):
                m = (row == ri) & (cov == bool(c)) & (zb == b)
                if not m.any():
                    continue
                mo = m & okent
                a = dict(n=int(m.sum()), nok=int(mo.sum()), cells=[int((m & (cell == j)).sum()) for j in range(4)])
                sp = spread[mo]
                sp = sp[np.isfinite(sp)]
                a["sp_n"], a["sp_sum"] = int(len(sp)), float(sp.sum())
                a["sp_pos_n"], a["sp_pos_sum"] = int((sp > 0).sum()), float(sp[sp > 0].sum())
                for hi in range(3):
                    for si in range(2):
                        v = net[mo, hi, si]
                        f = np.isfinite(v)
                        a[f"n_{hi}_{si}"] = int(f.sum())
                        a[f"s_{hi}_{si}"] = float(v[f].sum())
                        a[f"big_{hi}_{si}"] = int((np.abs(v[f]) > 300).sum())
                        a[f"w_{hi}_{si}"] = int((v[f] > 0).sum())
                    # eaten cell only, 2500 $
                    v = net[mo & (cell == 0), hi, 0]
                    f = np.isfinite(v)
                    a[f"en_{hi}"], a[f"es_{hi}"] = int(f.sum()), float(v[f].sum())
                    v = net[mo & (cell == 0), hi, 1]
                    f = np.isfinite(v)
                    a[f"en5_{hi}"], a[f"es5_{hi}"] = int(f.sum()), float(v[f].sum())
                res[f"{ri}|{c}|{b}"] = a
    return sym, day, res


if __name__ == "__main__":
    files = sorted(glob.glob(f"{OUT}/f/*/*.npz"))
    agg, per_coin = {}, {}
    with Pool(5) as P:
        for sym, day, res in P.imap_unordered(one, files, chunksize=8):
            y = day[:4]
            for key, a in res.items():
                g = agg.setdefault(f"{y}|{key}", {})
                for kk, v in a.items():
                    if kk == "cells":
                        g[kk] = [x + w for x, w in zip(g.get(kk, [0] * 4), v)]
                    else:
                        g[kk] = g.get(kk, 0) + v
                pc = per_coin.setdefault(f"{y}|{key}", {})
                pc[sym] = pc.get(sym, 0) + a["n"]
    for key, g in agg.items():
        pc = sorted(per_coin[key].items(), key=lambda t: -t[1])
        g["coins"] = len(pc)
        g["top3"] = pc[:3]
    json.dump(dict(files=len(files), agg=agg), open(f"{OUT}/critic/desc.json", "w"))
    print("done", len(files))
