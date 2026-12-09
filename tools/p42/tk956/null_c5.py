#!/usr/bin/env python3
"""TK-956 C5 null cells, v2 (amendment 7 = Fable re-review D2 / D3 + critic review 7): chain-pattern permutation.

Candidates = the c0z signal-mode run (`run_cand.sh … c0z`, `<cand>/run/<w>/c0z/short-trades.csv`), each kept in the ONE window whose owned
range (tools/p42/tk906/causes.py W25 / W26, as affected.py) holds its entry day; month = the entry-day month (the same definition for
counts, pools and reads); months 2025-09 … only. Chain = window + sym + `level` of the candidate run (one level object per window), its
candidates in signal order.

Actions (skip by `xk` at the signal, as xk0all):
  n623_<d>  the model's P(minus) q_lev flags (xk0all.csv cell 23 = engine xk623)
  n613_<d>  the model's P(stop)  q_lev flags (cell 13 = xk613)
  nlev_<d>  the lever-equivalent skip set L (below)
  lev       (one cell, validation) = c0z + xk(L); must reproduce the traded keys of c5n (K5N, fu=1) of the same batch
Null draw: per stratum (chain month = month of the chain's first candidate, chain length), the action's per-chain flag patterns are permuted
at random among the stratum's chains → same flag count, same within-chain pattern, random chains. 400 draws, rng 1274.

L (levers as a skip): direct rejections = cand(c0z) − cand(c5n) (`run_cand.sh … c5n`: the K5N filters, fu dropped — no object at reentry=2),
plus every later candidate of a chain after its first fa-rejected candidate (fa-rejected = cand(c5f) − cand(c5n), c5f = c5n without fa;
with fu=1 an fa-dropped candidate uses up its level in the real K5N).

  python3 null_c5.py <cand root> <cand5 root (c5n)> <cand6 root (c5f)> <xk0all.csv> <windows.sh> <out dir> [draws=400]
  → <out>/cells.txt, <out>/xe.csv, <out>/counts.json
"""
import collections
import csv
import datetime as dt
import json
import os
import subprocess
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
sys.path.insert(0, os.path.join(HERE, "..", "tk906"))
from affected import day_of  # noqa: E402
from causes import W25, W26  # noqa: E402

C0Z = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0 t24=0 fw=30 fx=240 nc24=0 s=2.5"  # = build_x.py C0Z
C5N = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1"  # = build_x.py C5N
FIRST = "2025-09"
WINS = [w for w in W25 if w[3] >= "2025-09-01"] + [w for w in W26 if w[0] != "fwd"]
NULLS = (("n623", 10000), ("n613", 20000), ("nlev", 30000))
LEV_XK = 700


def wt0(path):
    o = subprocess.run(["bash", "-c", f'. {path}; for w in "${{!P42_WT0[@]}}"; do echo "$w ${{P42_WT0[$w]}}"; done'],
                       capture_output=True, text=True, check=True).stdout
    return {w: int(dt.datetime.fromisoformat(d).replace(tzinfo=dt.timezone.utc).timestamp() * 1000) for w, d in (l.split() for l in o.splitlines())}


def cands(root, cell, t0):
    """owned candidates: key (sym, abs sig) -> (w, level, entry day); one window per key."""
    out = {}
    for w, _, lo, hi in WINS:
        b = t0[w]
        for r in csv.DictReader(open(f"{root}/run/{w}/{cell}/short-trades.csv")):
            d = day_of(b + int(r["entry_ms"]))
            if lo <= d <= hi:
                k = (r["sym"], b + int(r["sig_ms"]))
                assert k not in out, f"duplicate owned candidate {k}"
                out[k] = (w, r["level"], d)
    return out


def chains_of(cz):
    """chain = window + sym + level of the candidate run; its candidates in signal order."""
    chains = collections.defaultdict(list)
    for k in sorted(cz, key=lambda k: (k[1], k[0])):
        w, lv, _ = cz[k]
        chains[(w, k[0], lv)].append(k)
    return chains


def lever_set(cz, c5, c6, chains):
    """L = direct rejections (cz − c5n) ∪ the later candidates of a chain after its first fa-rejected one (fa-rejected = c5f − c5n)."""
    direct = set(cz) - set(c5)
    fa_rej = (set(c6) - set(c5)) & set(cz)
    lset = set(direct)
    dead_after = 0
    for c, ks in chains.items():
        hit = False
        for k in ks:
            if hit and k not in lset:
                lset.add(k)
                dead_after += 1
            hit = hit or k in fa_rej
    return lset, direct, fa_rej, dead_after


def main(cand, cand5, cand6, xk0all, winsh, out, draws=400):
    t0 = wt0(winsh)
    call, c5, c6 = cands(cand, "c0z", t0), cands(cand5, "c5n", t0), cands(cand6, "c5f", t0)
    cz = {k: v for k, v in call.items() if v[2][:7] >= FIRST}
    chains = chains_of(cz)
    strat = collections.defaultdict(list)  # (month of the first candidate, length) -> chain ids
    for c, ks in sorted(chains.items()):
        strat[(cz[ks[0]][2][:7], len(ks))].append(c)
    flags = {"n623": set(), "n613": set()}
    for r in csv.DictReader(open(xk0all)):
        nm = {"23": "n623", "13": "n613"}.get(r["cell"])
        if nm:
            flags[nm].add((r["sym"], int(r["sig_ms"])))
    outside = {nm: len([k for k in f if k not in cz and day_of(k[1])[:7] >= FIRST]) for nm, f in flags.items()}
    lset, direct, fa_rej, dead_after = lever_set(cz, c5, c6, chains)
    flags["nlev"] = lset
    pat = {nm: {c: tuple(k in f for k in ks) for c, ks in chains.items()} for nm, f in flags.items()}
    rng = np.random.default_rng(1274)
    os.makedirs(out, exist_ok=True)
    cells = [("c0z", C0Z), ("c5n", C5N), ("lev", f"{C0Z} xk={LEV_XK}")]
    rows = [(LEV_XK, k[0], k[1], k[1]) for k in sorted(lset, key=lambda k: (k[1], k[0]))]
    for nm, base in NULLS:
        for d in range(draws):
            xk = base + d
            cells.append((f"{nm}_{d:03d}", f"{C0Z} xk={xk}"))
            sel = []
            for s in sorted(strat):
                cs = strat[s]
                ps = [pat[nm][c] for c in cs]
                for c, i in zip(cs, rng.permutation(len(cs))):
                    sel += [k for k, f in zip(chains[c], ps[i]) if f]
            rows += [(xk, k[0], k[1], k[1]) for k in sorted(sel, key=lambda k: (k[1], k[0]))]
    with open(f"{out}/cells.txt", "w") as f:
        for n, c in cells:
            f.write(f"{n} {c}\n")
    with open(f"{out}/xe.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for r in rows:
            f.write("%d,%s,%d,%d\n" % r)

    def per_month(ks):
        return dict(sorted(collections.Counter(cz[k][2][:7] for k in ks if k in cz).items()))
    info = dict(draws=draws, rng=1274, candidates=len(cz), chains=len(chains), strata=len(strat),
                chain_len=dict(sorted(collections.Counter(len(v) for v in chains.values()).items())),
                pool=per_month(cz), counts={nm: per_month(f & set(cz)) for nm, f in flags.items()},
                flags_outside_owned_candidates=outside, lev_direct=per_month(direct), lev_fa_rejected=per_month(fa_rej), lev_dead_after_fa=dead_after,
                c5n_outside_c0z=len(set(c5) - set(call)), c5f_outside_c0z=len(set(c6) - set(call)))
    json.dump(info, open(f"{out}/counts.json", "w"), indent=1)
    for k, v in info.items():
        print(k, v)
    print("cells", len(cells), "xe rows", len(rows))


if __name__ == "__main__":
    main(*sys.argv[1:7], *(int(a) for a in sys.argv[7:8]))
