#!/usr/bin/env python3
"""TK-956 step 2 (amendments 9 / 9b PS-1286 / PS-1288): the ONE engine batch on K5N for the score at the signal — cells + P42_XE.

Lines (skip by `xk` at the signal, every owned K5N candidate of cand5 scored by `apply.py sig`):
  xk711 / 712  wf   low tail  q 20 / 30 %   (s ≤ θ_q(m))           xk731 / 732  rule low tail  (beside, not a look)
  xk721 / 722  wf   high tail q 20 / 30 %   (s ≥ θ_{1−q}(m))       xk741 / 742  rule high tail (beside)
θ(m) = the quantile of the scorer's scores over all scored candidates with entry month < m; a month acts only with ≥ 30 such scores.
Unscored candidates (no store / no frame / no model) are never flagged.
Null per line: chain-pattern permutation as n5 — chain = window + sym + level of the cand5 run (cands.csv), candidates in signal order;
stratum = (entry month of the chain's first candidate, chain length[, the chain's scored mask when > 5 % of the candidates are unscored —
critic review 13]); per draw the line's per-chain flag patterns are permuted among the
stratum's chains; 400 draws, rng 1288; cells n<line>_<d>, xk = 71000 + 1000·i + d (i = line index 0 … 7).
Base / gate cell c5n first (run_x.sh: byte-equal to /data/tk951).
Amendment (Fable 3rd pass T2 / critic review 17): with <model dir> the wf θ(m) is the quantile of MODEL m's scores on the earlier months'
candidate frames (<sigscores dir>/sigX.npz) — one score scale per month, not pooled scores of other monthly models; the rule θ is unchanged.
Rule lines xk731 … 742 (and their nulls) are dropped when the tie share of s_rule at the signal (the most frequent value / scored) > 90 %.

  python3 build_sig.py <sig/cands.csv> <sigscores.csv> <out dir> [draws=400] [model dir]   → <out>/cells.txt, xe.csv, counts.json, flags.csv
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
from build_x import C5N  # noqa: E402

MIN_PRIOR = 30
RNG = 1288
LINES = (("xk711", "s_wf", "low", 0.20), ("xk712", "s_wf", "low", 0.30), ("xk721", "s_wf", "high", 0.20), ("xk722", "s_wf", "high", 0.30),
         ("xk731", "s_rule", "low", 0.20), ("xk732", "s_rule", "low", 0.30), ("xk741", "s_rule", "high", 0.20), ("xk742", "s_rule", "high", 0.30))


def fnum(x):
    try:
        v = float(x)
    except (TypeError, ValueError):
        return math.nan
    return v


RULE_TIE_MAX = 0.90


def model_prior_scores(mdir, sigx, mo, months):
    """per month m: model m's scores on the frames of the candidates with entry month < m (None: < MIN_PRIOR frames or no model)."""
    import lightgbm as lgb
    from model import FAMILY, FEATS
    fit = json.load(open(f"{mdir}/fit.json"))
    cols = [i for i, c in enumerate(FEATS) if FAMILY[c] in fit["selection"]["keep"]]
    z = np.load(sigx)
    X = z["X"]
    km = np.array([mo.get((str(s), int(g)), "") for s, g in zip(z["sym"], z["sig"])])
    assert (km != "").all(), "sigX rows outside the candidate set"
    # critic review 18 (minor): share of the prior frames whose coin-day is in the step-1 pool jobs (jobs3000) and before model m's
    # train cut (month start − 1 day) → in-sample scores for θ(m)
    pj = os.path.join(os.path.dirname(os.path.abspath(mdir)), "jobs3000.csv")
    pool_cd = {tuple(x.strip().split(",")[:2]) for x in list(open(pj))[1:]} if os.path.exists(pj) else set()
    cd = [(str(s), str(np.datetime64(int(g), "ms").astype("datetime64[D]"))) for s, g in zip(z["sym"], z["sig"])]
    out, ins = {}, {}
    for m in months:
        prior = np.flatnonzero(km < m)
        f = f"{mdir}/model-w2-{m}.txt"
        out[m] = None if len(prior) < MIN_PRIOR or not os.path.exists(f) else lgb.Booster(model_file=f).predict(X[prior][:, cols])
        cut = str(np.datetime64(m + "-01") - np.timedelta64(1, "D"))
        ins[m] = float(np.mean([cd[i] in pool_cd and cd[i][1] < cut for i in prior])) if len(prior) and pool_cd else None
    return out, ins


def main(cands, scores, out, draws=400, mdir=None):
    C = {(r["sym"], int(r["sig_abs"])): r for r in csv.DictReader(open(cands))}
    S = {(r["sym"], int(r["sig_abs"])): r for r in csv.DictReader(open(scores))}
    assert set(S) <= set(C), "scores outside the candidate set"
    mo = {k: r["month"] for k, r in C.items()}
    months = sorted(set(mo.values()))
    flags, theta = {}, {}
    mps, insample = model_prior_scores(mdir, os.path.join(os.path.dirname(os.path.abspath(scores)), "sigX.npz"), mo, months) if mdir else (None, None)
    sr = [fnum(S[k]["s_rule"]) for k in S if not math.isnan(fnum(S[k]["s_rule"]))]
    rule_tie = collections.Counter(sr).most_common(1)[0][1] / len(sr) if sr else 1.0
    dropped = [nm for nm, col, _, _ in LINES if col == "s_rule"] if rule_tie > RULE_TIE_MAX else []
    for nm, col, tail, q in LINES:
        sc = {k: fnum(S[k][col]) if k in S else math.nan for k in C}
        th = {}
        for m in months:
            if nm in dropped:
                th[m] = None
                continue
            if col == "s_wf" and mps is not None:  # amendment: model m's own score scale
                prior = mps[m] if mps[m] is not None else np.zeros(0)
            else:
                prior = np.array([v for k, v in sc.items() if mo[k] < m and not math.isnan(v)])
            th[m] = None if len(prior) < MIN_PRIOR else float(np.quantile(prior, q if tail == "low" else 1 - q))
        theta[nm] = th
        flags[nm] = {k for k, v in sc.items() if th[mo[k]] is not None and not math.isnan(v) and (v <= th[mo[k]] if tail == "low" else v >= th[mo[k]])}
    chains = collections.defaultdict(list)
    for k in sorted(C, key=lambda k: (k[1], k[0])):
        chains[(C[k]["w"], k[0], C[k]["level"])].append(k)
    # critic review 13 (1): «no frame» is not random — with > 5 % unscored read-month candidates the stratum key adds the chain's scored mask
    # (the null then never flags an unscored position)
    scored = {k for k in C if k in S and not math.isnan(fnum(S[k]["s_wf"]))}
    unscored_share = 1 - len(scored) / len(C)
    by_mask = unscored_share > 0.05
    strat = collections.defaultdict(list)
    for c, ks in sorted(chains.items()):
        strat[(mo[ks[0]], len(ks)) + ((tuple(k in scored for k in ks),) if by_mask else ())].append(c)
    rng = np.random.default_rng(RNG)
    os.makedirs(out, exist_ok=True)
    cells = [("c5n", C5N)]
    rows = []

    def add(xk, ks):
        rows.extend((xk, k[0], k[1], k[1]) for k in sorted(ks, key=lambda k: (k[1], k[0])))
    for nm, _, _, _ in LINES:
        if nm in dropped:
            continue
        cells.append((nm, f"{C5N} xk={nm[2:]}"))
        add(int(nm[2:]), flags[nm])
    for i, (nm, _, _, _) in enumerate(LINES):
        if nm in dropped:
            continue
        pat = {c: tuple(k in flags[nm] for k in ks) for c, ks in chains.items()}
        for d in range(draws):
            xk = 71000 + 1000 * i + d
            cells.append((f"n{nm[2:]}_{d:03d}", f"{C5N} xk={xk}"))
            sel = []
            for s in sorted(strat):
                cs = strat[s]
                ps = [pat[c] for c in cs]
                for c, j in zip(cs, rng.permutation(len(cs))):
                    sel += [k for k, f in zip(chains[c], ps[j]) if f]
            add(xk, sel)
    with open(f"{out}/cells.txt", "w") as f:
        for n, c in cells:
            f.write(f"{n} {c}\n")
    with open(f"{out}/xe.csv", "w") as f:
        f.write("cell,sym,sig_ms,t_ms\n")
        for r in rows:
            f.write("%d,%s,%d,%d\n" % r)
    with open(f"{out}/flags.csv", "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["sym", "sig_abs", "month"] + [nm for nm, _, _, _ in LINES])
        for k in sorted(C, key=lambda k: (k[1], k[0])):
            w.writerow([k[0], k[1], mo[k]] + [int(k in flags[nm]) for nm, _, _, _ in LINES])

    def per_month(ks):
        return dict(sorted(collections.Counter(mo[k] for k in ks).items()))
    st = collections.Counter(S[k]["status"] if k in S else "missing" for k in C)
    stm = collections.defaultdict(collections.Counter)
    for k in C:
        stm[mo[k]][S[k]["status"] if k in S else "missing"] += 1
    null_unscored = 0  # null flags on unscored positions, summed over all draws (0 when the mask is in the stratum key)
    for r in rows:
        if r[0] >= 71000 and (r[1], r[2]) not in scored:
            null_unscored += 1
    info = dict(draws=draws, rng=RNG, candidates=len(C), status=dict(st), status_month={m: dict(v) for m, v in sorted(stm.items())},
                unscored_share=unscored_share, strata_by_scored_mask=by_mask, null_flags_on_unscored=null_unscored,
                chains=len(chains), strata=len(strat), theta=theta, theta_scale="model m on earlier frames" if mps is not None else "pooled",
                rule_tie_share=rule_tie, dropped_lines=dropped, theta_prior_insample_share=insample,
                flags={nm: per_month(f) for nm, f in flags.items()}, flags_n={nm: len(f) for nm, f in flags.items()})
    json.dump(info, open(f"{out}/counts.json", "w"), indent=1)
    print({k: v for k, v in info.items() if k != "theta"})
    print("cells", len(cells), "xe rows", len(rows))


if __name__ == "__main__":
    main(*sys.argv[1:4], *(int(a) for a in sys.argv[4:5]), *sys.argv[5:6])
