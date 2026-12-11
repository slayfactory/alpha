#!/usr/bin/env python3
"""TK-988 run driver: coin-days of cands.npz → `<out>/<sym>/<day>.pkl` (drv.run_day). Needs P42=<code dir> for lvl (desc).

  python go.py <cands.npz> <out dir> [--stage trig|run] [--days SYM:DAY,SYM:DAY] [--shard i/n] [--limit k] [--store /box/alpha/tk956/store]
`trig` writes <out>/trig/<sym>/<day>.pkl (no outcome); `run` reads it and writes <out>/run/<sym>/<day>.pkl (records).
"""
import os
import pickle
import sys
import time
import traceback

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import drv  # noqa: E402
import lvl  # noqa: E402

STORE = "/box/alpha/tk956/store"


def load_cands(path):
    z = np.load(path)
    C = {k: z[k] for k in z.files}
    key = np.char.add(np.char.add(C["sym"], ":"), C["day"])
    order = np.argsort(key, kind="stable")
    ks = key[order]
    cut = np.flatnonzero(np.r_[True, ks[1:] != ks[:-1]])
    end = np.r_[cut[1:], len(ks)]
    days = {ks[a]: order[a:b] for a, b in zip(cut, end)}
    return C, days


def episodes_of(C, idx):
    return dict(id=C["id"][idx], ask=C["ask"][idx], c=C["c"][idx], t0=C["t0"][idx], tend=C["t_end"][idx], why=C["why"][idx], P=C["P"][idx],
                dirty=C["dirty"][idx], fz=C["first_zone"][idx])


def main():
    a = sys.argv[1:]
    cands, out = a[0], a[1]
    opt = {a[i]: a[i + 1] for i in range(2, len(a), 2)}
    C, days = load_cands(cands)
    names = sorted(days)
    if "--days" in opt:
        names = [n for n in opt["--days"].split(",")]
    if "--shard" in opt:
        i, n = map(int, opt["--shard"].split("/"))
        names = names[i::n]
    if "--limit" in opt:
        names = names[:int(opt["--limit"])]
    store = opt.get("--store", STORE)
    stage = opt.get("--stage", "trig")
    lv_cache = {}
    use_t1 = opt.get("--t1", "0") == "1"      # Amendment 2: the T = 1 s family is run only if the counts clear the 1.5 × rule (critic review 4)
    for nm in names:
        sym, day = nm.split(":")
        fo = f"{out}/{stage}/{sym}/{day}.pkl"
        if os.path.exists(fo):
            continue
        sp = f"{store}/{sym}/{day}.t956"
        t0 = time.time()
        try:
            if not os.path.exists(sp):
                res = dict(error="no store")
            else:
                if sym not in lv_cache:
                    lv_cache.clear()
                    lv_cache[sym] = lvl.load(sym)
                if stage == "trig":
                    res = drv.trig_day(sp, sym, day, episodes_of(C, days[nm]), lv_cache[sym])
                else:
                    ft = f"{out}/trig/{sym}/{day}.pkl"
                    tr = pickle.load(open(ft, "rb")) if os.path.exists(ft) else dict(error="no trig")
                    jb = [] if "error" in tr else [j for j in tr["jobs"] if j["th0"] or j["th1"] or (use_t1 and (j["s0"] or j["s1"]))]
                    res = dict(error="no trig") if "error" in tr else dict(recs=drv.run_jobs(sp, lv_cache[sym], jb))
        except Exception:
            res = dict(error=traceback.format_exc()[-1500:])
        res["secs"] = round(time.time() - t0, 1)
        os.makedirs(os.path.dirname(fo), exist_ok=True)
        pickle.dump(res, open(fo + ".tmp", "wb"))
        os.replace(fo + ".tmp", fo)
        print(nm, res.get("secs"), "err" if "error" in res else len(res.get("jobs", res.get("recs", []))), flush=True)


if __name__ == "__main__":
    main()
