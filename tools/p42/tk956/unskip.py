#!/usr/bin/env python3
"""TK-956 P-1 «un-skip» (Fable fable-all § 4.3; amendment PS-1287): give back the lever-rejected K0z candidates that the step-3 P(minus)
model calls safest. ONE engine batch on c0z (the n5 machinery):

  lev            = c0z + xk(L)            the levers as a skip set (n5: reproduces the c5n traded keys exactly) — the BASE of the read
  u10 / u20 / u30 = c0z + xk(L − R_q)     R_q = the members of L with P(minus) ≤ θ_q(month) (rescued: allowed to trade)
  nu<q>_<d>      = c0z + xk(L − N_q,d)    null: the same per-chain rescue patterns of R_q permuted among the L-subchains of the same stratum
Also c0z (gate == TK-957) and c5n (K5N, the key-metric reference; must equal lev).

Candidates / chains / L exactly as `null_c5.py` (owned candidates of the c0z signal-mode run, entry-day month, months 2025-09 …).
Score = `s_minus` of `outcome/res4/scorescand.csv` (step-3 walk-forward P(minus), every candidate scored) of the candidate's owned window.
θ_q(m) = the q-quantile of the scores of all owned scored candidates with entry month < m; a month acts only if ≥ 30 such scores exist.
L-subchain = the L members of one chain in signal order; stratum = (entry month of its first member, its length). Null draw: per stratum the
action's rescue patterns are permuted among the stratum's L-subchains → same count per month, same within-chain pattern. 400 draws.

  python3 unskip.py <cand root> <cand5 root> <cand6 root> <scorescand.csv> <windows.sh> <out dir> [draws=400]
  → <out>/cells.txt, <out>/xe.csv, <out>/counts.json, <out>/rescued.csv, <out>/cand.csv (every owned candidate)
"""
import collections
import csv
import json
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from null_c5 import C0Z, C5N, FIRST, LEV_XK, cands, chains_of, lever_set, wt0  # noqa: E402

QS = (("u10", 0.10, 801, 40000), ("u20", 0.20, 802, 50000), ("u30", 0.30, 803, 60000))
MIN_PRIOR = 30
RNG = 1287


def scores(path, call):
    """owned candidate key -> s_minus (the row of the key's owned window); nan = unscored."""
    out = {}
    for r in csv.DictReader(open(path)):
        k = (r["sym"], int(r["sig_abs"]))
        if k in call and call[k][0] == r["w"]:
            assert k not in out, f"duplicate scored row {k}"
            out[k] = float(r["s_minus"])
    return out


def main(cand, cand5, cand6, scc, winsh, out, draws=400):
    t0 = wt0(winsh)
    call, c5, c6 = cands(cand, "c0z", t0), cands(cand5, "c5n", t0), cands(cand6, "c5f", t0)
    cz = {k: v for k, v in call.items() if v[2][:7] >= FIRST}
    chains = chains_of(cz)
    lset, _, _, _ = lever_set(cz, c5, c6, chains)
    sc = scores(scc, call)
    mo = {k: v[2][:7] for k, v in call.items()}
    scored = sorted((mo[k], s) for k, s in sc.items() if not math.isnan(s))
    months = sorted({mo[k] for k in cz})
    theta = {}
    for m in months:
        prior = np.array([s for mm, s in scored if mm < m])
        theta[m] = {nm: (float(np.quantile(prior, q)) if len(prior) >= MIN_PRIOR else None) for nm, q, _, _ in QS}
        theta[m]["n_prior"] = len(prior)
    unscored_l = sorted(k for k in lset if math.isnan(sc.get(k, math.nan)))
    resc = {nm: {k for k in lset if theta[mo[k]][nm] is not None and not math.isnan(sc.get(k, math.nan)) and sc[k] <= theta[mo[k]][nm]}
            for nm, _, _, _ in QS}
    sub = {c: [k for k in ks if k in lset] for c, ks in chains.items()}
    sub = {c: ks for c, ks in sub.items() if ks}
    strat = collections.defaultdict(list)
    for c, ks in sorted(sub.items()):
        strat[(mo[ks[0]], len(ks))].append(c)
    rng = np.random.default_rng(RNG)
    os.makedirs(out, exist_ok=True)
    cells = [("c0z", C0Z), ("c5n", C5N), ("lev", f"{C0Z} xk={LEV_XK}")]

    def rows_for(xk, skip):
        return [(xk, k[0], k[1], k[1]) for k in sorted(skip, key=lambda k: (k[1], k[0]))]
    rows = rows_for(LEV_XK, lset)
    for nm, _, xk, _ in QS:
        cells.append((nm, f"{C0Z} xk={xk}"))
        rows += rows_for(xk, lset - resc[nm])
    for nm, _, _, base in QS:
        pat = {c: tuple(k in resc[nm] for k in ks) for c, ks in sub.items()}
        for d in range(draws):
            xk = base + d
            cells.append((f"n{nm}_{d:03d}", f"{C0Z} xk={xk}"))
            sel = set()
            for s in sorted(strat):
                cs = strat[s]
                ps = [pat[c] for c in cs]
                for c, i in zip(cs, rng.permutation(len(cs))):
                    sel |= {k for k, f in zip(sub[c], ps[i]) if f}
            rows += rows_for(xk, lset - sel)
    with open(f"{out}/cells.txt", "w") as f:
        for n, c in cells:
            f.write(f"{n} {c}\n")
    with open(f"{out}/xe.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for r in rows:
            f.write("%d,%s,%d,%d\n" % r)
    with open(f"{out}/cand.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "sig_abs", "month"])
        for k in sorted(call, key=lambda k: (k[1], k[0])):
            w.writerow([k[0], k[1], mo[k]])
    with open(f"{out}/rescued.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "sig_abs", "month", "s_minus"] + [nm for nm, _, _, _ in QS])
        for k in sorted(lset, key=lambda k: (k[1], k[0])):
            w.writerow([k[0], k[1], mo[k], sc.get(k, math.nan)] + [int(k in resc[nm]) for nm, _, _, _ in QS])

    def per_month(ks):
        return dict(sorted(collections.Counter(mo[k] for k in ks).items()))
    info = dict(draws=draws, rng=RNG, candidates=len(cz), lever_set=len(lset), l_per_month=per_month(lset), l_unscored=len(unscored_l),
                l_subchains=len(sub), strata=len(strat), theta=theta, rescued={nm: per_month(r) for nm, r in resc.items()},
                rescued_n={nm: len(r) for nm, r in resc.items()}, candidates_scored=sum(1 for k in cz if not math.isnan(sc.get(k, math.nan))))
    json.dump(info, open(f"{out}/counts.json", "w"), indent=1)
    for k, v in info.items():
        print(k, v)
    print("cells", len(cells), "xe rows", len(rows))


if __name__ == "__main__":
    main(*sys.argv[1:7], *(int(a) for a in sys.argv[7:8]))
