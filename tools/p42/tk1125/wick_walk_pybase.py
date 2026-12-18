#!/usr/bin/env python3
"""TK-1125: the Python base of the walker's throughput (В-324): the SAME stored fills, the SAME cell vectors (the cells file of `alpha-wick`), the Python path of P5d (`wick_p5d.coin_job`: tape slice from the tape cache, `grid_filter`, `stack_walk`, `mtm_add`), one process, one core.
Variants = cells x coins walked over every window of the coin; the wall is the loop over the coins (a throw-away first coin warms the numba cache and the tape-cache open, not counted).
Usage: P5_ENGINE=r3 P5_CELL=0.33:0:1:0 P5_PHASE=0 P5_CAPS=<csv> TAPE_CACHE=<dir> python wick_walk_pybase.py <stored run npz> <cells.tsv> <SYM,SYM,..>"""
import sys
import time

import numpy as np

import wick_p5d as p5d


def main():
    run, cells_path, only = sys.argv[1], sys.argv[2], [x for x in sys.argv[3].split(",") if x]
    cells = []
    for ln in open(cells_path, encoding="utf-8"):
        if not ln.strip() or ln.startswith("#"):
            continue
        f = ln.rstrip("\n").split("\t")
        cells.append(dict(name=f[0], par=np.array([float(x) for x in f[3:21]]), tau=float(f[1])))
    p5d.CELLS[:] = cells
    z = np.load(run, allow_pickle=True)                          # `wick_p5d.load_stored` without its FCOLS assertion (the p5c file carries one more column, natf)
    G = p5d.G
    G["fc"] = {str(c): i for i, c in enumerate(z["fcols"])}
    G["cfgs"] = [str(c) for c in z["cfgs"]]
    G["syms"] = [str(s) for s in z["syms"]]
    G["F"], G["W"], G["base"], G["phase"] = z["F"], z["W"], str(z["base"][0]), int(z["phase"][0])
    ids = {s: i for i, s in enumerate(G["syms"])}
    order = [ids[s] for s in only]
    nfill = {i: int(((G["F"][:, G["fc"]["cfg"]] == 0) & (G["F"][:, G["fc"]["coin"]] == i)).sum()) for i in order}
    warm = min(order, key=lambda i: nfill[i])
    p5d.coin_job(warm)
    rest = [i for i in order if i != warm]
    t0 = time.time()
    nf = 0
    for i in rest:
        r = p5d.coin_job(i)
        nf += nfill[i]
    wall = time.time() - t0
    print(f"PYBASE cells {len(cells)} coins {len(rest)} fills {nf} variants {len(cells) * len(rest)} wall {wall:.1f} s cores 1 -> {len(cells) * len(rest) / wall:.3f} variants/s")


if __name__ == "__main__":
    main()
