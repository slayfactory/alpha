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
stratum's chains; 400 draws, rng 1288; cells n<line>_<d>, xk = 11000 + 1000·i + d (i = line index 0 … 7; was 71000 + …, above the engine xk limit 65535 — fixed 09.12).
Base / gate cell c5n first (run_x.sh: byte-equal to /data/tk951).
Amendment (Fable 3rd pass T2 / critic review 17): with <model dir> the wf θ(m) is the quantile of MODEL m's scores on the earlier months'
candidate frames (<sigscores dir>/sigX.npz) — one score scale per month, not pooled scores of other monthly models; the rule θ is unchanged.
Rule lines xk731 … 742 (and their nulls) are dropped when the tie share of s_rule at the signal (the most frequent value / scored) > 90 %.
Amendment 12 (Fable 3rd pass part 2 U3 / U6): null strata with < 4 chains merge to (quarter, length[, mask]), then (year, length[, mask]);
counts.json: share of FLAGGED candidates in one-chain strata per line × year (> 15 % → «null pulled to the action»). Flat θ on the pooled
share per year (Σ flagged / Σ scored); a wf line degenerate by it gets a fallback rank line xk8xx (the same q by rank of s_wf inside the
month among the scored candidates, «ranking only, θ not causal») with its own null (same strata, xk = 11000 + 1000·i + d, i = 8 … 11).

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
NULL_XK = 11000  # null cells xk = NULL_XK + 1000·i + d ≤ 22 999 (engine key xk: 1 … 65535; 71000 failed run_x y08 on 09.12)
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


def clean_inputs(scores):
    """amendment 17 (step 2b): a signal frame with no resting size at L (P = 0 → P-normalised features inf / nan; the forced level was never
    inside the stored book ±1,5 % or empty for the whole 30 min) or any non-finite feature is not a model input → status «no wall at L (P=0)»,
    scores blanked, its row dropped from sigX.npz (θ priors). Originals kept as sigscores.raw.csv / sigX.raw.npz. No-op on step 2a (checked:
    289 rows, all finite, P_norm ≥ 1,45). Idempotent."""
    from walls import FI
    d = os.path.dirname(os.path.abspath(scores))
    sx = os.path.join(d, "sigX.npz")
    z = dict(np.load(sx))
    X = z["X"]
    bad = ~np.isfinite(X).all(axis=1) | ~(X[:, FI["P_norm"]] > 0)
    print("clean_inputs: invalid signal frames (P = 0 or non-finite):", int(bad.sum()), "of", len(X), flush=True)
    if not bad.any():
        return
    badk = {(str(a), int(b)) for a, b in zip(z["sym"][bad], z["sig"][bad])}
    rows = list(csv.DictReader(open(scores)))
    fields = list(rows[0])
    if not os.path.exists(os.path.join(d, "sigscores.raw.csv")):
        os.replace(scores, os.path.join(d, "sigscores.raw.csv"))
        os.replace(sx, os.path.join(d, "sigX.raw.npz"))
    for r in rows:
        if (r["sym"], int(r["sig_abs"])) in badk:
            r["status"] = "no wall at L (P=0)"
            r["s_wf"] = r["s_rule"] = ""
    with open(scores, "w", newline="") as f:
        w = csv.DictWriter(f, fields)
        w.writeheader()
        w.writerows(rows)
    np.savez_compressed(sx, **{k: v[~bad] for k, v in z.items()})


def main(cands, scores, out, draws=400, mdir=None):
    clean_inputs(scores)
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
    def skey(c, ks, lvl):
        m = mo[ks[0]]
        t = m if lvl == 0 else (f"{m[:4]}Q{(int(m[5:7]) - 1) // 3 + 1}" if lvl == 1 else m[:4])
        return (t, len(ks)) + ((tuple(k in scored for k in ks),) if by_mask else ())
    lvl = {c: 0 for c in chains}  # amendment 12 (U3): strata with < 4 chains merge to quarter, then year
    for step in (1, 2):
        cnt = collections.Counter(skey(c, ks, lvl[c]) for c, ks in chains.items())
        for c, ks in chains.items():
            if cnt[skey(c, ks, lvl[c])] < 4:
                lvl[c] = step
    strat = collections.defaultdict(list)
    for c, ks in sorted(chains.items()):
        strat[skey(c, ks, lvl[c])].append(c)
    # U6: flat θ on the pooled share per year; a degenerate wf line gets the fallback rank line
    def pooled_share(fl):
        o = {}
        for y in ("2025", "2026"):
            ks = [k for k in scored if mo[k][:4] == y and theta_ok(k)]
            o[y] = (sum(k in fl for k in ks) / len(ks), len(ks)) if ks else (None, 0)
        return o
    flat = {}
    for nm, col, tail, q in LINES:
        theta_ok = lambda k, nm=nm: theta[nm].get(mo[k]) is not None  # noqa: E731
        ps = pooled_share(flags[nm])
        flat[nm] = dict(pooled=ps, degenerate={y: v[0] is not None and abs(v[0] - q) > 0.10 for y, v in ps.items()})
    rank_lines = []
    for nm, col, tail, q in LINES:
        if col != "s_wf" or not any(flat[nm]["degenerate"].values()):
            continue
        rn = "xk8" + nm[3:]
        fl = set()
        for m in months:
            ks = sorted((k for k in scored if mo[k] == m), key=lambda k: (fnum(S[k]["s_wf"]), k[1], k[0]))
            n = int(round(q * len(ks)))
            fl |= set(ks[:n] if tail == "low" else ks[len(ks) - n:]) if n else set()
        flags[rn] = fl
        rank_lines.append((rn, col, tail, q))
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
    for nm, _, _, _ in rank_lines:
        cells.append((nm, f"{C5N} xk={nm[2:]}"))
        add(int(nm[2:]), flags[nm])
    wf_names = [nm for nm, col, _, _ in LINES if col == "s_wf"]
    null_lines = [(i, nm) for i, (nm, _, _, _) in enumerate(LINES) if nm not in dropped] + \
        [(8 + wf_names.index("xk7" + rn[3:]), rn) for rn, _, _, _ in rank_lines]  # rank lines: i = 8 … 11
    for i, nm in null_lines:
        pat = {c: tuple(k in flags[nm] for k in ks) for c, ks in chains.items()}
        for d in range(draws):
            xk = NULL_XK + 1000 * i + d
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
        allc = [nm for nm, _, _, _ in LINES] + [nm for nm, _, _, _ in rank_lines]
        w.writerow(["sym", "sig_abs", "month"] + allc)
        for k in sorted(C, key=lambda k: (k[1], k[0])):
            w.writerow([k[0], k[1], mo[k]] + [int(k in flags[nm]) for nm in allc])

    one = {c for s, cs in strat.items() if len(cs) == 1 for c in cs}
    cand_one = {k for c in one for k in chains[c]}
    one_chain = {}
    for nm in [nm for nm, _, _, _ in LINES if nm not in dropped] + [nm for nm, _, _, _ in rank_lines]:
        one_chain[nm] = {}
        for y in ("2025", "2026"):
            fy = [k for k in flags[nm] if mo[k][:4] == y]
            one_chain[nm][y] = sum(k in cand_one for k in fy) / len(fy) if fy else None

    def per_month(ks):
        return dict(sorted(collections.Counter(mo[k] for k in ks).items()))
    st = collections.Counter(S[k]["status"] if k in S else "missing" for k in C)
    stm = collections.defaultdict(collections.Counter)
    for k in C:
        stm[mo[k]][S[k]["status"] if k in S else "missing"] += 1
    null_unscored = 0  # null flags on unscored positions, summed over all draws (0 when the mask is in the stratum key)
    for r in rows:
        if r[0] >= NULL_XK and (r[1], r[2]) not in scored:
            null_unscored += 1
    info = dict(draws=draws, rng=RNG, candidates=len(C), status=dict(st), status_month={m: dict(v) for m, v in sorted(stm.items())},
                unscored_share=unscored_share, strata_by_scored_mask=by_mask, null_flags_on_unscored=null_unscored,
                chains=len(chains), strata=len(strat), theta=theta, theta_scale="model m on earlier frames" if mps is not None else "pooled",
                rule_tie_share=rule_tie, dropped_lines=dropped, theta_prior_insample_share=insample,
                strata_levels=dict(collections.Counter(lvl.values())), flat=flat, rank_lines=[nm for nm, _, _, _ in rank_lines],
                one_chain_flagged=one_chain, null_pulled={nm: {y: v is not None and v > 0.15 for y, v in d.items()} for nm, d in one_chain.items()},
                flags={nm: per_month(f) for nm, f in flags.items()}, flags_n={nm: len(f) for nm, f in flags.items()})
    json.dump(info, open(f"{out}/counts.json", "w"), indent=1)
    print({k: v for k, v in info.items() if k != "theta"})
    print("cells", len(cells), "xe rows", len(rows))


if __name__ == "__main__":
    main(*sys.argv[1:4], *(int(a) for a in sys.argv[4:5]), *sys.argv[5:6])
