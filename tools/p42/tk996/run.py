#!/usr/bin/env python3
"""TK-996 step 1: evaluate the pre-registered book conditions (A, B + components) on every (trade, population) pair.

  /data/tk943/venv/bin/python run.py <pop2.json> <states.json> <out.json> [workers=2]        (srv; stores: setstore + /data/tk996/store)
Pairs: P258 (fire = the end of the zone-exit fire bar, from pop.py), S60 / S300 (fire = tau_S, from states.py). One store read per coin-day, all pairs of that coin-day inside.
"""
import collections
import json
import os
import sys
from multiprocessing import Pool

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bookcond as B  # noqa: E402

STORES = ("/data/tk956/setstore", "/data/tk996/store", "/data/tk996/storeB")


def find(sym, day):
    for s in STORES:
        p = f"{s}/{sym}/{day}.t956"
        if os.path.exists(p):
            return p
    return None


def work(job):
    (sym, day), pairs = job
    p = find(sym, day)
    out = []
    if p is None:
        return [dict(pr, valid=False, why=["nostore"]) for pr in pairs]
    try:
        st = B.Store(p)
        if not st.ok:
            return [dict(pr, valid=False, why=["nobook"]) for pr in pairs]
        for pr in pairs:
            d = B.evaluate(st, pr["fill_ms"], pr["fire_ms"], pr["L"])
            out.append(dict(pr, **d))
    except Exception as e:  # noqa: BLE001
        return [dict(pr, valid=False, why=["error:" + repr(e)[:80]]) for pr in pairs]
    return out


def main(pop, states, outp, workers=2, prior=None):
    pairs = []
    keep = ("id", "sym", "cl", "part", "mo", "L", "fill_ms", "fire_ms", "day")
    for r in json.load(open(pop)):
        pairs.append(dict({k: r[k] for k in keep}, pop="P258", fire_s=r["fire_s"]))
    st = json.load(open(states))
    for nm in ("S60", "S300"):
        for r in st[nm]:
            pairs.append(dict({k: r[k] for k in keep}, pop=nm))
    g = collections.defaultdict(list)
    for pr in pairs:
        g[(pr["sym"], pr["day"])].append(pr)
    old = {}
    if prior and os.path.exists(prior):
        for r in json.load(open(prior)):
            old[(r["id"], r["pop"])] = r
    res = []
    jobs = []
    for k, v in sorted(g.items()):
        if all((pr["id"], pr["pop"]) in old and "nostore" not in old[(pr["id"], pr["pop"])].get("why", []) for pr in v):
            res.extend(old[(pr["id"], pr["pop"])] for pr in v)
        else:
            jobs.append((k, v))
    print(len(pairs), "pairs on", len(jobs), "coin-days", flush=True)
    with Pool(int(workers), maxtasksperchild=1) as pool:
        for i, o in enumerate(pool.imap_unordered(work, jobs)):
            res.extend(o)
            if (i + 1) % 20 == 0:
                print(i + 1, "coin-days", flush=True)
    json.dump(res, open(outp, "w"))
    print("done", len(res))


if __name__ == "__main__":
    main(*sys.argv[1:6])
