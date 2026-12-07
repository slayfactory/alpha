#!/usr/bin/env python3
"""TK-953 critic: the w2 model fires (TK-950 a·w2, W, q 2 %) re-scored WITHOUT the post-eat test mask (test rows not filtered by
`use = ~has | (tau < T_eat)`; training, thresholds unchanged), and the coverage-fair subset (fires at tau <= sig + 59.5 s, the base-trade
window every setup has frames in). Writes <out>/xe.csv = TK-951 xe.csv + cells 7 (no mask), 8 (mask, covered), 9 (no mask, covered), 10 (replicated
masked fires = cell 3 check).

  python3 nomask.py <frames prefix> <join.csv> <fires.pkl> <xe.csv> <outdir>
"""
import csv
import os
import pickle
import sys

import numpy as np

sys.path.insert(0, "/data/tk950/code")
import model3 as M3  # noqa: E402

G = M3.G
COVER = 60_000 - 500


def fires(var, lab, mask):
    tau, dec = G["tau"], G["dec"]
    y, use = M3.label(var, lab)
    key = "t_eat01" if var == "b" else "t_eat10"
    info = G["info"]
    eaten_t = np.array([M3.ms(i["day"]) for i in info if "err" not in i and i[key] is not None])
    months = sorted({s["mo"] for s in G["S"]})
    out = {}
    for m in months:
        lim = M3.month_start(m) - M3.DAY
        if (eaten_t < lim).sum() < 20:
            continue
        sel = np.array([si for si, s in enumerate(G["S"]) if s["mo"] == m])
        tm = np.isin(dec, sel) & G["hasP"]
        if mask:
            tm &= use
        test_rows = np.where(tm)[0]
        if not len(test_rows):
            continue
        th, p, _, _ = M3.fit_predict(var, lab, G["wday"] < lim, test_rows)
        o = np.lexsort((tau[test_rows], dec[test_rows]))
        seen = set()
        for r, pv in zip(test_rows[o], p[o]):
            si = int(dec[r])
            if si in seen or pv < th[2]:
                continue
            seen.add(si)
            out[si] = int(r)
    return out, use


def main(prefix, join, fires_pkl, xe, outdir):
    os.makedirs(outdir, exist_ok=True)
    M3.load(prefix, join)
    S, tau, info, ev = G["S"], G["tau"], G["info"], G["ev"]
    J = list(csv.DictReader(open(join)))
    sig = [int(r["t"]) for r in J]
    F = dict(pickle.load(open(fires_pkl, "rb")))[("a", "w2")]["W"][2]
    fm, use = fires("a", "w2", True)
    fn, _ = fires("a", "w2", False)
    rep = [f"replicated masked fires == fires.pkl: {fm == F} (pkl {len(F)}, rep {len(fm)}, same keys {len(set(fm) & set(F))}, same rows {sum(1 for k in fm if F.get(k) == fm[k])})",
           f"no-mask fires {len(fn)}; same first fire as masked {sum(1 for k in fm if fn.get(k) == fm[k])}; new setups {len(set(fn) - set(fm))}; lost {len(set(fm) - set(fn))}"]
    T10 = np.array([i.get("t_eat10") if i.get("t_eat10") is not None else -1 for i in info], np.int64)
    post = [si for si, r in fn.items() if T10[ev[r]] >= 0 and tau[r] >= T10[ev[r]]]
    rep.append(f"no-mask fires at/after the 10 % eat: {len(post)} (by year {dict((y, sum(1 for si in post if S[si]['yr'] == y)) for y in ('2025', '2026'))})")
    nojt = sum(1 for s in S if s["jt"] is None)
    rep.append(f"setups without a base-trade window (jt): {nojt} of {len(S)}; touch setups {sum(s['tf'] for s in S)}")
    for nm, ff in (("masked", fm), ("no-mask", fn)):
        late = [si for si, r in ff.items() if tau[r] > sig[si] + COVER]
        rep.append(f"{nm}: fires after sig + 59.5 s (only touch-window frames exist there) {len(late)} of {len(ff)}; of them touch setups {sum(S[si]['tf'] for si in late)}")
    rows = [r for r in csv.DictReader(open(xe))]
    with open(f"{outdir}/xe.csv", "w") as fo:
        fo.write("cell,sym,sig_ms,t_ms\n")
        for r in rows:
            fo.write(f"{r['cell']},{r['sym']},{r['sig_ms']},{r['t_ms']}\n")
        for cell, ff, cov in ((7, fn, False), (8, fm, True), (9, fn, True), (10, fm, False)):
            for si, r in sorted(ff.items()):
                if cov and tau[r] > sig[si] + COVER:
                    continue
                fo.write(f"{cell},{S[si]['sym']},{sig[si]},{int(tau[r])}\n")
    open(f"{outdir}/nomask.txt", "w").write("\n".join(rep) + "\n")
    print("\n".join(rep))


if __name__ == "__main__":
    main(*sys.argv[1:6])
