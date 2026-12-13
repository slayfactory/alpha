#!/usr/bin/env python3
"""TK-1045 (PS-1385 section 5.3) null rows for H-418: N2 (exposure-weighted, exact (setup, second) pairs) and N1 (the same BTC rule on the BTC clock shifted back by 1..30 days).
N2, per cell B1..B4 and draw: the same number of distinct setups per entry month as the cell's fires; inside a month the draw is over (setup, second) PAIRS, every second of [the end of the entry minute,
base exit - 4 ms) of every pool setup is one pair, pairs are drawn uniformly, a pair whose setup is already drawn is redrawn (= drawing a setup with probability proportional to its eligible seconds).
N1: the cell's rule on BTC minute closes of the same time of day, `s` days EARLIER (s uniform 1..30 per draw, one shift for all setups; the isolation line forbids a forward shift for the latest setups).
ids: N2 1001-1400 B1, 1401-1800 B2, 1801-2200 B3, 2201-2600 B4; N1 3001-3400 B1, 3401-3800 B2, 3801-3900 B3, 3901-4000 B4. Batches of <= 200 draws: xe_<batch>.csv + cells_<batch>.txt + batch.json.

  srv: PYTHONPATH=/data/tk985/code-s1b-a3:/data/tk1045/code /data/tk592/venv/bin/python nulls45.py <h418 out dir> <nulls out dir>
"""
import json
import os
import sys

import numpy as np

import btc_xx as B
import common45 as K

HEAD = {"b1": (0, 10), "b2": (0, 20), "b3": (30, 10), "b4": (30, 20)}        # D, X
XCELL = {"b1": 2, "b2": 3, "b3": 6, "b4": 7}                                  # the xx cell of the fires file
N2_ID0 = {"b1": 1001, "b2": 1401, "b3": 1801, "b4": 2201}
N1_ID0 = {"b1": 3001, "b2": 3401, "b3": 3801, "b4": 3901}
N1_DRAWS = {"b1": 400, "b2": 400, "b3": 100, "b4": 100}
BATCH = 200


def n2_draw(rng, pool, elig, counts):
    """one N2 draw: {pool index: decision ms}. elig[mo] = list of (index, first second ms, n seconds); counts[mo] = n distinct setups to draw."""
    out = {}
    for mo, n in counts.items():
        el = elig.get(mo, [])
        if not el:
            continue
        n = min(n, len(el))
        cum = np.cumsum([e[2] for e in el])
        tot = int(cum[-1])
        chosen = {}
        while len(chosen) < n:
            u = int(rng.integers(0, tot))
            j = int(np.searchsorted(cum, u, "right"))
            if el[j][0] in chosen:
                continue
            sec = u - (int(cum[j - 1]) if j else 0)
            chosen[el[j][0]] = el[j][1] + sec * 1000
        out.update(chosen)
    return out


def eligible(pool):
    el = {}
    for i, r in enumerate(pool):
        t0 = (r["ent"] // K.MIN + 1) * K.MIN
        ns = (r["ext"] - K.LAT - 1 - t0) // 1000 + 1
        if ns > 0:
            el.setdefault(r["mo"], []).append((i, t0, int(ns)))
    return el


def write_batch(outdir, name, rows, draws):
    """rows = [(cell id, pool row, t ms)], draws = [(cell id, cell name)]."""
    with open(f"{outdir}/xe_{name}.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for c, r, t in rows:
            f.write(f"{c},{r['sym']},{r['sig']},{t}\n")
    bl = B.base_line()
    lines = [f"x_e25_cn {bl}"] + [f"{nm} {bl} xx={c}" for c, nm in draws]
    open(f"{outdir}/cells_{name}.txt", "w").write("\n".join(lines) + "\n")


def main(h418, outdir):
    os.makedirs(outdir, exist_ok=True)
    pool = K.pool()
    fires = {int(k): v for k, v in json.load(open(f"{h418}/fires_h418.json")).items()}
    m0, btc = K.btc_minute_array(f"{h418}/btc_min.npz")
    el = eligible(pool)
    batches = []
    for hd in HEAD:
        counts = {}
        for i, t in enumerate(fires[XCELL[hd]]):
            if t is not None:
                counts[pool[i]["mo"]] = counts.get(pool[i]["mo"], 0) + 1
        rng = np.random.default_rng(4500 + XCELL[hd])
        for part in range(2):
            ids = range(N2_ID0[hd] + part * BATCH, N2_ID0[hd] + (part + 1) * BATCH)
            rows, draws = [], []
            for c in ids:
                dr = n2_draw(rng, pool, el, counts)
                rows += [(c, pool[i], t) for i, t in dr.items()]
                draws.append((c, f"n2{hd}_{c}"))
            nm = f"n2_{hd}_{part}"
            write_batch(outdir, nm, rows, draws)
            batches.append(dict(batch=nm, kind="n2", head=hd, ids=[c for c, _ in draws], names=[n for _, n in draws], rows=len(rows)))
    for hd, (D, X) in HEAD.items():
        rng = np.random.default_rng(5500 + XCELL[hd])
        nd = N1_DRAWS[hd]
        for part in range(-(-nd // BATCH)):
            ids = range(N1_ID0[hd] + part * BATCH, N1_ID0[hd] + min(nd, (part + 1) * BATCH))
            rows, draws = [], []
            for c in ids:
                s = int(rng.integers(1, 31))
                for r in pool:
                    t = B.btc_fire(btc, m0, r, D, X, shift_days=s)
                    if t is not None:
                        rows.append((c, r, t))
                draws.append((c, f"n1{hd}_{c}"))
            nm = f"n1_{hd}_{part}"
            write_batch(outdir, nm, rows, draws)
            batches.append(dict(batch=nm, kind="n1", head=hd, ids=[c for c, _ in draws], names=[n for _, n in draws], rows=len(rows)))
    json.dump(batches, open(f"{outdir}/batches.json", "w"))
    print(len(batches), "batches;", sum(len(b["ids"]) for b in batches), "draws;", "rows", sum(b["rows"] for b in batches))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
