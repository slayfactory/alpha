#!/usr/bin/env python3
"""TK-956 step-1 read helper (PS-1284 gap-clean subset): the open time t0 of every episode of walls/episodes.jsonl in a compact npz, keyed
like the pool rows (sym index of pool.npz `syms`, day number, episode id) — so read_s1.py can mark each pooled frame clean / not clean by its
episode's t0 (the gapexp.py definition) without re-parsing the 5,8 GB jsonl. No outcome is read.

  python3 eps_t0.py <walls/episodes.jsonl> <model dir with pool.npz> <out.npz>
"""
import json
import sys

import numpy as np


def key(sym, day, ep):
    return (sym.astype(np.int64) * 32768 + day.astype(np.int64)) * (1 << 23) + ep.astype(np.int64)


def main(eps, mdir, out):
    syms = [str(s) for s in np.load(f"{mdir}/pool.npz")["syms"]]
    si = {s: i for i, s in enumerate(syms)}
    S, D, E, T = [], [], [], []
    miss = 0
    for n, line in enumerate(open(eps)):
        e = json.loads(line)
        i = si.get(e["sym"])
        if i is None:
            miss += 1
            continue
        S.append(i)
        D.append(int(np.datetime64(e["day"], "D").astype(np.int64)))
        E.append(e["id"])
        T.append(e["t0"])
        if (n + 1) % 2_000_000 == 0:
            print(n + 1, flush=True)
    S, D, E, T = (np.array(a, np.int64) for a in (S, D, E, T))
    assert E.max() < (1 << 23) and D.max() < 32768
    k = key(S, D, E)
    o = np.argsort(k, kind="stable")
    k, T = k[o], T[o]
    assert (np.diff(k) > 0).all(), "duplicate (sym, day, id)"
    np.savez(out, key=k, t0=T, syms=np.array(syms))
    print(f"episodes {len(k)}, symbols not in the pool {miss}", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:4])
