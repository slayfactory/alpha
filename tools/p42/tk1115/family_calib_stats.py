#!/usr/bin/env python3
"""TK-1117 part W: the numbers of the re-proof of the family null (`family_calib.sh`) from one family ledger: N pure-noise families (`calib-f1` .. `calib-fN`, K features each) and the planted feature.

What is measured (измерено): per noise family the share of families whose smallest family p is <= 0.05 (the false family rate; 5 % is the claim), the mean pairwise correlation of the features' null statistics
T_f,d, the median and p95 of the max null, the p histogram of the features; over the pooled features the same correlation, and the false rate of random subsets of K features (the families are disjoint, but
5 families give 0 or 1 of 5: the subsets are overlapping resamples of the pool, said so); the planted feature in a family of 56 noise features of `calib-f1` plus itself. The real values are real runs on random
features, so this is not the null compared with itself. With `--legacy` the same numbers of an older ledger (shared stream) for the comparison.
"""
from __future__ import annotations

import argparse
import json
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import family as F  # noqa: E402
from family_proof_stats import ks_uniform  # noqa: E402


def mean_corr(t: np.ndarray) -> float:
    k = t.shape[0]
    c = np.corrcoef(t)
    return float((c.sum() - k) / (k * (k - 1)))


def pool(records, prefix="noise_"):
    """(names, T_real [n], T_matrix [n, D], rep) of the usable features of the records."""
    rep = F.family_null(records, "z", matrix=True)
    if not rep["ok"]:
        raise SystemExit(f"family null not made: {rep['why']}")
    feats = [f for f in rep["features"] if f["T"] is not None and f.get("usable")]
    return [f["col"] for f in feats], rep["T_real"], rep["T_matrix"], rep


def min_p_share(t_real: np.ndarray, t_mat: np.ndarray, k: int, n: int, rng) -> tuple:
    """Random subsets of k features: the share whose smallest family p is <= 0.05, and the standard error of the share."""
    n_f, d = t_mat.shape
    hit = 0
    for _ in range(n):
        s = rng.choice(n_f, size=k, replace=False)
        m = t_mat[s].max(axis=0)
        tmax = t_real[s].max()
        p = (1 + int((m >= tmax).sum())) / (d + 1)  # the smallest family p of the subset is the one of its largest real T
        hit += int(p <= 0.05)
    sh = hit / n
    return sh, math.sqrt(max(sh * (1 - sh), 1e-12) / n)


def pseudo_share(t_mat: np.ndarray, k: int, n: int, rng) -> tuple:
    """The verifier's estimator (simulation, not a measurement of the real runs): k features; every feature's pseudo-real statistic is one of its OWN draws from the first half of the draws, picked
    independently of the other features (two features' real data do not move together); the null is the max over the k features of the second half of the draws. Under a family null that is right the
    share of trials whose smallest family p is <= 0.05 is 5 %; a null whose draws move together (a shared stream) gives more."""
    n_f, d = t_mat.shape
    h = d // 2
    hit = 0
    for _ in range(n):
        s = rng.choice(n_f, size=k, replace=False)
        j = rng.integers(0, h, size=k)
        real = t_mat[s, j]
        m = t_mat[s][:, h:].max(axis=0)
        p = (1 + int((m >= real.max()).sum())) / (d - h + 1)
        hit += int(p <= 0.05)
    sh = hit / n
    return sh, math.sqrt(max(sh * (1 - sh), 1e-12) / n)


def describe(name, recs, prefix):
    names, tr, tm, rep = pool(recs, prefix)
    noise = [i for i, c in enumerate(names) if c.startswith(prefix)]
    pg = [f["p_family"] for f in rep["features"] if f["col"].startswith(prefix) and f.get("p_family") is not None]
    pf = [f["p_feature"] for f in rep["features"] if f["col"].startswith(prefix) and f.get("p_feature") is not None]
    mx = rep["max_null"]
    dep = rep.get("dependence") or {}
    return {
        "family": name, "K": rep["K"], "K_in_max": rep["K_in_max"], "draws": rep["draws"], "unstreamed_runs": rep.get("unstreamed", 0),
        "mean_pairwise_corr_of_T": mean_corr(tm[noise]) if len(noise) > 2 else None, "max_null_median": float(np.median(mx)), "max_null_p95": float(np.quantile(mx, 0.95)),
        "p_feature_hist5": np.histogram(pf, bins=5, range=(0, 1))[0].tolist(), "p_feature_mean": float(np.mean(pf)), "p_feature_ks_D_p": ks_uniform(pf), "p_feature_le_0.05": int(sum(p <= 0.05 for p in pf)),
        "p_family_min": min(pg), "p_family_median": float(np.median(pg)), "false_family_p_le_0.05": bool(min(pg) <= 0.05), "dependence_check_ok": dep.get("ok"),
    }, (names, tr, tm, rep)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--ledger", required=True)
    ap.add_argument("--families", type=int, default=5)
    ap.add_argument("--prefix", default="calib-f")
    ap.add_argument("--planted-family", default="calib-p")
    ap.add_argument("--planted", default="planted")
    ap.add_argument("--subsets", type=int, default=2000)
    ap.add_argument("--legacy", default="")
    ap.add_argument("--legacy-family", default="w-proof")
    a = ap.parse_args()
    rng = np.random.default_rng(1117)
    out = {"families": [], "ledger": a.ledger}
    pools = []
    for f in range(1, a.families + 1):
        recs = F.read_records(a.ledger, f"{a.prefix}{f}")
        if not recs:
            print(f"family {a.prefix}{f}: no records", file=sys.stderr)
            continue
        d, p = describe(f"{a.prefix}{f}", recs, "noise_")
        out["families"].append(d)
        pools.append(p)
    n_fam = len(out["families"])
    hits = sum(1 for d in out["families"] if d["false_family_p_le_0.05"])
    out["disjoint_families"] = {"n": n_fam, "K_each": out["families"][0]["K"] if n_fam else None, "share_with_p_family_le_0.05": hits / n_fam if n_fam else None, "count": hits}
    if pools:
        # the pool of every noise feature of every family (every one has its own code hash, so its own stream): the draws are on the same index d, only the features differ
        d_use = min(p[2].shape[1] for p in pools)
        tr = np.concatenate([p[1] for p in pools])
        tm = np.concatenate([p[2][:, :d_use] for p in pools])
        out["pooled"] = {"features": int(tm.shape[0]), "mean_pairwise_corr_of_T": mean_corr(tm), "draws": int(d_use)}
        out["resampled_subsets"] = {}
        for k in (5, 20, 40, out["families"][0]["K"]):
            if k <= tm.shape[0]:
                sh, se = min_p_share(tr, tm, k, a.subsets, rng)
                out["resampled_subsets"][f"K={k}"] = {"share_p_family_le_0.05": sh, "se": se, "subsets": a.subsets, "note": "overlapping resamples of the pooled noise features (not independent families)"}
                sh2, se2 = pseudo_share(tm, k, a.subsets, rng)
                out.setdefault("pseudo_real_estimator", {})[f"K={k}"] = {"share_p_family_le_0.05": sh2, "se": se2, "trials": a.subsets, "note": "simulation: each feature's own draw as its real value, null from the other half of the draws"}
        # the same pooled features with the null made of OTHER features only: the p of every feature against a null of K-1 others, the share of features at p <= 0.05 (a per-feature calibration of the max-T null)
    recs_p = F.read_records(a.ledger, a.planted_family)
    if recs_p and pools:
        names0, tr0, tm0, rep0 = pools[0]
        runs0 = [r for r in F.dedupe_runs(F.read_records(a.ledger, f"{a.prefix}1"))]
        noise56 = [r for r in runs0 if any(c.startswith("noise_") for c in r.get("columns", []))][:56]
        fam = noise56 + F.dedupe_runs(recs_p)
        repp = F.family_null(fam, "z", matrix=True)
        pl = [f for f in repp["features"] if f["col"] == a.planted]
        item = {k: pl[0][k] for k in ("col", "cells", "usable", "T", "p_feature", "p_family", "bonferroni")} if pl else None
        against = []
        for p in pools:  # the planted T against the max null of each of the other families' 57 noise features
            m = p[2].max(axis=0)
            if item and item.get("T") is not None:
                against.append((1 + int((m >= item["T"]).sum())) / (m.shape[0] + 1))
        out["planted"] = {"family_of": "56 noise features of calib-f1 + planted", "K": repp["K"], "result": item, "p_family_against_each_noise_family_null": against}
        print("\n".join(F.render(repp, [(f["mode"], f["set_key"], f["code"], f["col"]) for f in pl], "calib-p (assembled)")) if pl else "", file=sys.stderr)
    if a.legacy:
        recs_l = F.read_records(a.legacy, a.legacy_family)
        d, p = describe(f"legacy {a.legacy_family}", recs_l, "noise_")
        names_l, tr_l, tm_l, _ = p
        keep = [i for i, c in enumerate(names_l) if c.startswith("noise_")]
        d["resampled_subsets"] = {}
        for k in (5, 20, 40, len(keep)):
            if k <= len(keep):
                sh, se = min_p_share(tr_l[keep], tm_l[keep], k, a.subsets if k < len(keep) else 1, rng)
                d["resampled_subsets"][f"K={k}"] = {"share_p_family_le_0.05": sh, "se": se, "subsets": a.subsets if k < len(keep) else 1}
                sh2, se2 = pseudo_share(tm_l[keep], k, a.subsets, rng)
                d.setdefault("pseudo_real_estimator", {})[f"K={k}"] = {"share_p_family_le_0.05": sh2, "se": se2, "trials": a.subsets}
        out["legacy_shared_stream"] = d
    print(json.dumps(out, indent=1, ensure_ascii=False, default=float))


if __name__ == "__main__":
    main()
