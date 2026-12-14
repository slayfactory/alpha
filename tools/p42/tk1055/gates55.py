#!/usr/bin/env python3
"""TK-1055 gates (protocol v2): G1-d producer, G1-b share dial (engine Δ at fp 5 / 20 against the linear model, per-trade deviation, main ladder = base sizes), G1-c maker take + pre-emption row together.
G1-a (base, p10k6, p10h0 byte-equal to the stored TK-1053 cells in 14 of 14 windows) is inside `run55.sh` (a diff stops the run).

  srv, before the engine:  python gates55.py d <xe53.csv> <xe55.csv> <pass55.json>
  srv, after the m02 smoke (--keep-orders) and the batches:  python gates55.py bc <smoke root (m02/<cell>)> <batch root (<window>/<cell>)>
  PYTHONPATH=/data/tk1055/code:/data/tk1053/code:/data/tk1045/code:/data/tk1036/code:/data/tk1024/code:/data/tk985/code-s1b-a3 /data/tk592/venv/bin/python gates55.py ...
"""
import csv
import json
import sys

import numpy as np

import gates53 as G
import lib as L
import lib53 as Z
import lib55 as Q

KMODEL = {5: 0.50, 20: 2.33}


def g1d(xe53, xe55, pj):
    def rows(path, ids):
        s = {}
        for r in csv.DictReader(open(path)):
            if int(r["cell"]) in ids:
                s.setdefault(int(r["cell"]), set()).add((r["sym"], r["sig_ms"], r["t_ms"]))
        return s
    a, b = rows(xe53, (41, 42)), rows(xe55, (41, 42, 43, 44, 45))
    eq = {i: a[i] == b[i] for i in (41, 42)}
    print(f"G1-d rows 41 / 42 of xe55 equal the stored xe53: {eq} (n {len(a[41])} / {len(a[42])})")
    px = {(y["sym"], str(y["sig"])): y["x"] for y in json.load(open(pj))}
    import common45 as K
    pool = K.pool()
    nx = {}
    ents = sorted(r["ent"] for r in pool if r["fc"])
    rng = np.random.default_rng(1055)
    pick = rng.choice(len(pool), size=60, replace=False)
    ok = n = 0
    ids = {4: 43, 8: 44, 10: 45}
    bt = {(i, s, g): int(t) for i in (43, 44, 45) for (s, g, t) in b[i]}
    for i in pick:
        r = pool[int(i)]
        a0, e = r["ent"], r["ent_px"]
        tt, pp, _v, _b, _o = K.STORES[r["per"]].span(r["sym"], a0, a0 + Q.H24)
        if len(tt) == 0:
            continue
        j = int(np.searchsorted(ents, a0, "right"))
        t_n = ents[j] if j < len(ents) and ents[j] < a0 + Q.H24 else None
        for k, cid in ids.items():
            t_t = None
            thr = e * (1 - k * 2.5 / 100.0)
            for t, p in zip(tt, pp):                                  # brute force, no numpy search
                if p <= thr:
                    t_t = int(t)
                    break
            exp = min([t for t in (t_t, t_n) if t is not None], default=None)
            got = bt.get((cid, r["sym"], str(r["sig"])))
            n += 1
            ok += int(exp == got)
    print(f"G1-d ids 43 / 44 / 45: row time = min(first print <= fill x (1 - k x 2,5 %), next first-come entry): brute force on {len(pick)} setups x 3 ids: {ok} of {n} equal")


def g1b(smoke, bb):
    base_all = Z.all_rows(bb, Q.BASE)
    base_fc = Z.reading_a(base_all)
    res = {}
    for c in ("p05k6", "p10k6", "p20k6"):
        al = Z.all_rows(bb, c)
        a, lost, ov = Z.reading_apre(al, base_all)
        res[c] = (Q.pair_d(a, base_fc), len(lost))
    d10 = res["p10k6"][0]
    for c, fp in (("p05k6", 5), ("p20k6", 20)):
        d = res[c][0]
        dev = np.array([d[k] - fp / 10.0 * d10[k] for k in d10])
        pooled = sum(d.values()) / Q.M
        print(f"G1-b {c}: engine Δ pooled {pooled:+.2f} pp a month vs model {KMODEL[fp]:+.2f}: |diff| {abs(pooled - KMODEL[fp]):.3f} (bar 0.10); per-trade |Δ_{fp} - {fp / 10:g} Δ_10| mean {np.mean(np.abs(dev)):.4f} pp, max {np.max(np.abs(dev)):.3f} (bar mean 0.01); lost keys {res[c][1]} (p10k6 {res['p10k6'][1]})")
    for c, fp in (("p05k6", 5), ("p20k6", 20)):
        G.g0f(smoke, "m02", c, fp)


def g1c(smoke, bb):
    G.g0e(smoke, "m02", "p10n30", 10)
    same = diff = 0
    th, tc = G.trades(smoke, "m02", "p10h0"), G.trades(smoke, "m02", "p10n30")
    for key, c in tc.items():
        h = th.get(key)
        if h is None:
            continue
        eq = all(c[f] == h[f] for f in ("entry_ms", "exit_ms", "kind", "net"))
        same += eq
        diff += not eq
    print(f"G1-c p10n30 vs p10h0 on m02: setups with identical trade rows {same}, differing {diff} (the differing ones are the keys where the maker take filled or its order changed fees; the rest close at the pre-emption row as in p10h0)")


if __name__ == "__main__":
    if sys.argv[1] == "d":
        g1d(*sys.argv[2:5])
    else:
        g1b(sys.argv[2], sys.argv[3])
        g1c(sys.argv[2], sys.argv[3])
