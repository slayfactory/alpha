#!/usr/bin/env python3
"""TK-1117 proof v3: is the false family rate <= 5 % when the features CLUSTER by coin and day (the critic's point on the re-proof: v2's noise was uniform and independent per signal, a real feature is not)?

Input: the family ledger of `family_calib.sh NOISE=cluster` (family `calib-c1`: K features, each ONE random value per (coin, day)) and, for the weak planted feature, `calib-w` (`WEAK=1`).
`--iid-ledger` (the v2 ledger, families `calib-f1`..`calib-f5`) gives the SAME estimators on the independent-per-signal noise, for contrast.

What is measured (измерено), real runs of random features against the engine's null of random same-count signals:
  per feature   the p of the feature (the real best z against its own draws): 5-bin histogram, mean (0.5 expected), KS against uniform, the share at p <= 0.05 with a Clopper-Pearson 95 % CI;
  per K         the false family rate at K = 5 / 20 / 57, two ways:
    disjoint    the n features cut at random into n // K disjoint families of K, each judged against its own max-T null (the engine's family p, the draws of one index d together): hits / families, exact CI
                (K = 5: 11 families, K = 20: 2, K = 57: 1: the CI is wide at the large K; that is the data, not a choice);
    tail        c_K = the 95th percentile of the max of K independent draws of the null (pooled over all features' draws); e_K = the share of the n real best-z above c_K (exact CI); the false family rate
                1 - (1 - e_K)^K (features are independent by construction: independent seeds, independent streams): the CI of e_K carries over by the monotone map. It uses all n real values at every K.
    model       (labelled модель) real best-z = null best-z with its spread widened by lambda (lambda = sd real / sd null, resampling CI; a mean-matched line beside it); the rate at K from that single parameter:
                narrow CI, only as true as the one-parameter law;
  planted weak  the weak planted feature in the family of the 56 first clustered features + itself: its z, p of the feature, p of the family (power), the rank of its z among the real z of the noise.
The rate is for THIS signal set (a fixed table): the real best-z of the features move together through the common outcomes of the signals; the features' own random values are independent.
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
from family_calib_stats import mean_corr, pool  # noqa: E402
from family_proof_stats import ks_uniform  # noqa: E402


def _binom_cdf(k: int, n: int, p: float) -> float:
    """P(X <= k), X ~ Binomial(n, p), by the log pmf sum (n is a few hundred at most here)."""
    if p <= 0.0:
        return 1.0
    if p >= 1.0:
        return 1.0 if k >= n else 0.0
    lp, lq = math.log(p), math.log1p(-p)
    s = 0.0
    for i in range(0, k + 1):
        s += math.exp(math.lgamma(n + 1) - math.lgamma(i + 1) - math.lgamma(n - i + 1) + i * lp + (n - i) * lq)
    return min(1.0, s)


def cp_ci(k: int, n: int, alpha: float = 0.05) -> tuple:
    """Clopper-Pearson (1 - alpha) interval of a binomial share k / n, by bisection on the exact tails."""
    if n <= 0:
        return (float("nan"), float("nan"))
    lo = 0.0
    if k > 0:  # the smallest p with P(X >= k) >= alpha / 2
        a, b = 0.0, 1.0
        for _ in range(60):
            m = (a + b) / 2
            if 1.0 - _binom_cdf(k - 1, n, m) >= alpha / 2:
                b = m
            else:
                a = m
        lo = b
    hi = 1.0
    if k < n:  # the largest p with P(X <= k) >= alpha / 2
        a, b = 0.0, 1.0
        for _ in range(60):
            m = (a + b) / 2
            if _binom_cdf(k, n, m) >= alpha / 2:
                a = m
            else:
                b = m
        hi = a
    return (lo, hi)


def family_rate(e: float, k: int) -> float:
    return 1.0 - (1.0 - e) ** k


def null_max_samples(t_mat: np.ndarray, k: int, rng, reps: int = 20000) -> np.ndarray:
    """Samples of the max over K features of the null statistic, each feature at its own random draw (independent across features: checked by `mean_corr`); K <= the number of features (subsets without replacement)."""
    n, d = t_mat.shape
    idx = np.argsort(rng.random((reps, n)), axis=1)[:, :k]  # K distinct features per replicate
    dr = rng.integers(0, d, size=(reps, k))
    return t_mat[idx, dr].max(axis=1)


def null_max_cutoff(t_mat: np.ndarray, k: int, rng, reps: int = 20000, q: float = 0.95) -> float:
    """c_K: the q quantile of the max of K null statistics: the cut a real best-z of K noise features must exceed to get a family p <= 0.05."""
    return float(np.quantile(null_max_samples(t_mat, k, rng, reps), q))


def disjoint_rate(t_real: np.ndarray, t_mat: np.ndarray, k: int, rng) -> dict:
    """The n features cut into n // k disjoint families of k (one random cut; the mean over 500 more cuts is the point estimate without the cut's luck); the family p of each = the engine's (the draws of one index d together)."""
    n, d = t_mat.shape
    m_fam = n // k
    if m_fam < 1:
        return {"families": 0}

    def hits_of(perm):
        h = 0
        for j in range(m_fam):
            s = perm[j * k:(j + 1) * k]
            mx = t_mat[s].max(axis=0)
            p = (1 + int((mx >= t_real[s].max()).sum())) / (d + 1)
            h += int(p <= 0.05)
        return h

    h0 = hits_of(rng.permutation(n))
    avg = float(np.mean([hits_of(rng.permutation(n)) / m_fam for _ in range(500)]))
    lo, hi = cp_ci(h0, m_fam)
    return {"families": m_fam, "hits_one_cut": h0, "share_one_cut": h0 / m_fam, "ci95": [lo, hi], "share_mean_over_500_cuts": avg}


def tail_rate(t_real: np.ndarray, t_mat: np.ndarray, k: int, rng) -> dict:
    n = len(t_real)
    c = null_max_cutoff(t_mat, k, rng)
    kk = int((t_real > c).sum())
    lo, hi = cp_ci(kk, n)
    return {"c_K": c, "real_above": kk, "of": n, "e_K": kk / n, "e_ci95": [lo, hi],
            "false_family_rate": family_rate(kk / n, k), "false_family_rate_ci95": [family_rate(lo, k), family_rate(hi, k)]}


def scale_model(t_real: np.ndarray, t_mat: np.ndarray, k: int, rng, boot: int = 2000) -> dict:
    """МОДЕЛЬ (not a count): the real best-z of a noise feature follows the null law of the best-z with its spread widened by lambda around the null mean, T_real = mu0 + lambda x (T0 - mu0) (clustering widens the spread,
    it does not move the centre much). lambda = sd(real T) / sd(null T), its 95 % CI by resampling the features; the false family rate = the share of K-feature null maxima above mu0 + (c_K - mu0) / lambda.
    A second line matches the MEAN instead (T_real = lambda x T0, lambda = mean real / mean null): the two differ when the clustering changes the spread and not the level. A single parameter, so the CI is far
    narrower than the exceedance counts at K = 20 / 57; it holds only if the one-parameter law holds."""
    n = len(t_real)
    m = null_max_samples(t_mat, k, rng)
    c = float(np.quantile(m, 0.95))
    mu0, sd0 = float(t_mat.mean()), float(t_mat.std(ddof=1))

    def out_of(lams, rate):
        lam = lams[0]
        lo, hi = float(np.quantile(lams[1:], 0.025)), float(np.quantile(lams[1:], 0.975))
        return {"lambda": float(lam), "lambda_ci95": [lo, hi], "false_family_rate": rate(lam), "false_family_rate_ci95": [rate(lo), rate(hi)]}

    def rate_spread(lam: float) -> float:
        return float((m > mu0 + (c - mu0) / lam).mean())

    def rate_mean(lam: float) -> float:
        return float((m > c / lam).mean())

    bs = [t_real[rng.integers(0, n, n)] for _ in range(boot)]
    sp = out_of([float(t_real.std(ddof=1)) / sd0] + [float(x.std(ddof=1)) / sd0 for x in bs], rate_spread)
    mn = out_of([float(t_real.mean()) / mu0] + [float(x.mean()) / mu0 for x in bs], rate_mean)
    return {"spread_matched": sp, "mean_matched": mn, "label": "модель"}


def describe_pool(name: str, rep: dict, tr: np.ndarray, tm: np.ndarray, prefix: str, ks_list: list, seed: int = 1117) -> dict:
    rng = np.random.default_rng(seed)
    pf = [f["p_feature"] for f in rep["features"] if f["col"].startswith(prefix) and f.get("p_feature") is not None]
    n_le = int(sum(p <= 0.05 for p in pf))
    lo, hi = cp_ci(n_le, len(pf))
    # T_real in `pool` order = features with a T; the noise rows are all of them here (the ledger of one family holds noise only)
    out = {
        "name": name, "features": int(tm.shape[0]), "draws": int(tm.shape[1]), "mean_pairwise_corr_of_T_draws": mean_corr(tm) if tm.shape[0] > 2 else None,
        "real_T_mean": float(np.mean(tr)), "real_T_sd": float(np.std(tr, ddof=1)), "null_T_mean": float(tm.mean()), "null_T_sd": float(tm.std(ddof=1)),
        "real_T_median": float(np.median(tr)), "null_T_median": float(np.median(tm)), "real_T_p90": float(np.quantile(tr, 0.9)), "null_T_p90": float(np.quantile(tm, 0.9)),
        "p_feature_hist5": np.histogram(pf, bins=5, range=(0, 1))[0].tolist(), "p_feature_mean": float(np.mean(pf)), "p_feature_ks_p": ks_uniform(pf)[1],
        "p_feature_le_0.05": {"count": n_le, "of": len(pf), "share": n_le / len(pf), "ci95": [lo, hi]},
        "p_feature_le_0.10": int(sum(p <= 0.10 for p in pf)), "p_feature_le_0.25": int(sum(p <= 0.25 for p in pf)),
        "K": {},
    }
    for k in ks_list:
        if k <= tm.shape[0]:
            out["K"][str(k)] = {"disjoint": disjoint_rate(tr, tm, k, rng), "tail": tail_rate(tr, tm, k, rng), "scale_model": scale_model(tr, tm, k, rng)}
    return out


def fmt_row(label: str, d: dict) -> list:
    rows = [f"{label}: {d['features']} features, {d['draws']} draws; mean pairwise corr of the null T {d['mean_pairwise_corr_of_T_draws']:+.4f}",
            f"  real T mean / sd / median / p90: {d['real_T_mean']:.2f} / {d['real_T_sd']:.2f} / {d['real_T_median']:.2f} / {d['real_T_p90']:.2f}   null T (all draws of all features): {d['null_T_mean']:.2f} / {d['null_T_sd']:.2f} / {d['null_T_median']:.2f} / {d['null_T_p90']:.2f}",
            f"  p per feature 5-bin histogram {d['p_feature_hist5']}, mean {d['p_feature_mean']:.3f} (0.5 expected), KS p {d['p_feature_ks_p']:.3g}; at p <= 0.05: {d['p_feature_le_0.05']['count']} of {d['p_feature_le_0.05']['of']} = "
            f"{100 * d['p_feature_le_0.05']['share']:.1f} % (95 % CI {100 * d['p_feature_le_0.05']['ci95'][0]:.1f}-{100 * d['p_feature_le_0.05']['ci95'][1]:.1f} %), at <= 0.10: {d['p_feature_le_0.10']}, <= 0.25: {d['p_feature_le_0.25']}"]
    for k, v in d["K"].items():
        dj, tl, sm = v["disjoint"], v["tail"], v["scale_model"]
        rows.append(f"  K = {k:>2}: disjoint families {dj['hits_one_cut']} of {dj['families']} at p <= 0.05 = {100 * dj['share_one_cut']:.1f} % (95 % CI {100 * dj['ci95'][0]:.1f}-{100 * dj['ci95'][1]:.1f} %; mean over 500 cuts {100 * dj['share_mean_over_500_cuts']:.1f} %); "
                    f"tail: c_K {tl['c_K']:.2f}, {tl['real_above']} of {tl['of']} real z above it, false family rate {100 * tl['false_family_rate']:.1f} % (95 % CI {100 * tl['false_family_rate_ci95'][0]:.1f}-{100 * tl['false_family_rate_ci95'][1]:.1f} %); "
                    f"model (spread x {sm['spread_matched']['lambda']:.2f}, CI {sm['spread_matched']['lambda_ci95'][0]:.2f}-{sm['spread_matched']['lambda_ci95'][1]:.2f}): {100 * sm['spread_matched']['false_family_rate']:.1f} % "
                    f"({100 * sm['spread_matched']['false_family_rate_ci95'][0]:.1f}-{100 * sm['spread_matched']['false_family_rate_ci95'][1]:.1f} %); level-matched (x {sm['mean_matched']['lambda']:.2f}): {100 * sm['mean_matched']['false_family_rate']:.1f} %")
    return rows


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--ledger", required=True)
    ap.add_argument("--family", default="calib-c1")
    ap.add_argument("--prefix", default="noise_")
    ap.add_argument("--planted-family", default="calib-w")
    ap.add_argument("--planted", default="planted_weak")
    ap.add_argument("--iid-ledger", default="")
    ap.add_argument("--iid-families", type=int, default=5)
    ap.add_argument("--ks", default="5,20,57")
    ap.add_argument("--out", default="")
    a = ap.parse_args()
    ks = [int(x) for x in a.ks.split(",")]
    res: dict = {"ledger": a.ledger, "ks": ks}
    lines = []
    recs = F.read_records(a.ledger, a.family)
    names, tr, tm, rep = pool(recs, a.prefix)
    res["cluster"] = describe_pool(f"clustered noise {a.family}", rep, tr, tm, a.prefix, ks)
    lines += fmt_row("clustered noise (one value per coin-day)", res["cluster"])
    if a.iid_ledger:
        pools = []
        for f in range(1, a.iid_families + 1):
            r = F.read_records(a.iid_ledger, f"calib-f{f}")
            if r:
                n_, tr_, tm_, rep_ = pool(r, a.prefix)
                pools.append((tr_, tm_, rep_))
        d_use = min(p[1].shape[1] for p in pools)
        tr_i = np.concatenate([p[0] for p in pools])
        tm_i = np.concatenate([p[1][:, :d_use] for p in pools])
        rep_i = {"features": [f for p in pools for f in p[2]["features"]]}
        res["iid"] = describe_pool(f"independent-per-signal noise (v2 ledger, {len(pools)} families pooled)", rep_i, tr_i, tm_i, a.prefix, ks)
        lines += fmt_row("independent-per-signal noise (v2, contrast)", res["iid"])
    recs_p = F.read_records(a.ledger, a.planted_family)
    if recs_p:
        runs0 = F.dedupe_runs(recs)
        noise56 = [r for r in runs0 if any(c.startswith(a.prefix) for c in r.get("columns", []))][:56]
        fam = noise56 + F.dedupe_runs(recs_p)
        repp = F.family_null(fam, "z", matrix=True)
        pl = [f for f in repp["features"] if f["col"] == a.planted]
        if pl and pl[0].get("T") is not None:
            it = pl[0]
            rank = int((tr > it["T"]).sum()) + 1
            mx = repp["max_null"]
            res["planted_weak"] = {"K": repp["K"], "T": it["T"], "p_feature": it["p_feature"], "p_family": it["p_family"], "bonferroni": it["bonferroni"], "draws": repp["draws"],
                                   "rank_among_noise_T": rank, "of": int(len(tr)), "max_null_median": float(np.median(mx)), "max_null_p95": float(np.quantile(mx, 0.95)),
                                   "p_family_floor": 1.0 / (repp["draws"] + 1), "noise_T_max": float(tr.max())}
            w = res["planted_weak"]
            lines.append(f"weak planted (corr 0.05 with the net) in the family of {repp['K'] - 1} clustered noise + itself: z {w['T']:.2f} (best noise z {w['noise_T_max']:.2f}, rank {w['rank_among_noise_T']} of {w['of'] + 1}), "
                         f"p feature {w['p_feature']:.4f}, p family {w['p_family']:.4f} (floor {w['p_family_floor']:.4f}), Bonferroni {w['bonferroni']:.3f}; max-T null median {w['max_null_median']:.2f}, p95 {w['max_null_p95']:.2f}")
        else:
            res["planted_weak"] = None
            lines.append("weak planted: no usable judged cell (the blind sample missed it or the feature has no spread)")
    if a.out:
        with open(a.out, "w", encoding="utf-8") as fh:
            json.dump(res, fh, indent=1, ensure_ascii=False, default=float)
    print("\n".join(lines))


if __name__ == "__main__":
    main()
