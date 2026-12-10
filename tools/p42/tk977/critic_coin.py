"""Fable critic, descriptive: E first fires per coin x month (main population): n, eaten within 2 s, valid (cov & ZL >= 12 500 $)."""
import glob, json, os, sys
import numpy as np
from multiprocessing import Pool
OUT = sys.argv[1]
def one(p):
    sym, day = os.path.basename(os.path.dirname(p)), os.path.basename(p)[:10]
    z = np.load(p)
    k = (z["row"] == 0) & ~z["dirty"].astype(bool)
    cell = z["cell"][k]
    v = z["cov"][k].astype(bool) & (z["zl_dec"][k] >= 12500)
    return sym, day[:7], int(k.sum()), int((cell == 0).sum()), int(v.sum()), int((v & (cell == 0)).sum())
if __name__ == "__main__":
    files = sorted(glob.glob(f"{OUT}/f/*/*.npz"))
    a = {}
    with Pool(5) as P:
        for sym, mo, n, e, v, ve in P.imap_unordered(one, files, chunksize=8):
            g = a.setdefault(f"{mo}|{sym}", [0, 0, 0, 0, 0])
            for i, x in enumerate((n, e, v, ve, 1)):
                g[i] += x
    json.dump(a, open(f"{OUT}/critic/coin.json", "w"))
    print("done")
