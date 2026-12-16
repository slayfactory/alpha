#!/usr/bin/env python3
"""TK-1117 proof v4: the false family rate for noise that clusters by COIN or by DAY, and the power of the family null against planted signals of corr 0.10 / 0.20 (the critic's next run after proof v3).

Input: the family ledger of `family_calib.sh NOISE=coin,day PLANTS="..."`:
  family `calib-cw1`   K features, each ONE random value per coin (constant over all days and windows)
  family `calib-cd1`   K features, each ONE random value per UTC day (constant over all coins)
  families `calib-pl-planted_c<corr x 100>s<seed>`   one planted feature each (`examples/planted_corr.py`), the realised corr per window in `--plant-log`
  `--companion-ledger` (the v3 ledger, family `calib-c1`: 57 coin-day noise features, 2000 draws, the same lane) gives the companions of a planted feature: its family of K = (K - 1 companions) + itself, the family p by the
  engine's rule (the null draws of one index d together; p = (1 + #{d: max over the family of T_d >= T real of the feature}) / (D + 1)); `--iid-ledger` (the v2 ledger) and the companion's own noise go into the pooled rows.

What is measured (измерено): per noise type the p of each feature against its own draws (5-bin histogram, KS, the share at p <= 0.05 with an exact Clopper-Pearson CI), the false family rate at K = 5 / 20 by the same three
estimators as proof v3 (disjoint families; the tail of the max of K null draws; the one-parameter spread model, labelled модель). For a planted feature: the realised corr (pooled over the windows), the z (best z of the feature),
its p, and the family p at K = 5 / 20 / 57 over many random companion sets (K = 57: every leave-one-out set of 56), the share of the sets with p <= 0.05 (the power of the family test for that realisation)."""
from __future__ import annotations

import argparse
import glob
import json
import math
import os
import sys
import zlib

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import family as F  # noqa: E402
from family_calib_stats import pool  # noqa: E402
from family_cluster_stats import cp_ci, describe_pool, family_rate, fmt_row, null_max_cutoff  # noqa: E402


SEED = 1117
BLOCK_POOLED_ALL, BLOCK_POOLED_CLUSTERED, BLOCK_PLANTED = 1, 2, 3  # `np.random.default_rng([SEED, block, ...])` per block


def families_in(ledger: str) -> list:
    out = []
    with open(ledger, encoding="utf-8") as fh:
        for ln in fh:
            try:
                f = json.loads(ln).get("family")
            except ValueError:
                continue
            if f and f not in out:
                out.append(f)
    return out


def pooled_rows(label_pools: list, ks: list, rng) -> list:
    """The same estimators over all the noise features of the listed pools (own null matrices; the cut c_K from the pooled null values, the draws of a pool are independent across features)."""
    tr_all = np.concatenate([p["tr"] for p in label_pools])
    flat = np.concatenate([p["tm"].ravel() for p in label_pools])
    n = len(tr_all)
    pf = [x for p in label_pools for x in p["pf"]]
    k05 = int(sum(x <= 0.05 for x in pf))
    lo, hi = cp_ci(k05, len(pf))
    rows = [f"pooled over {len(label_pools)} families, {n} features: p per feature <= 0.05: {k05} of {len(pf)} = {100 * k05 / len(pf):.1f} % (95 % CI {100 * lo:.1f}-{100 * hi:.1f} %)"]
    res = {"features": n, "p_le_0.05": {"count": k05, "of": len(pf), "share": k05 / len(pf), "ci95": [lo, hi]}, "K": {}}
    for k in ks:
        m = flat[rng.integers(0, len(flat), size=(40000, k))].max(axis=1)
        c = float(np.quantile(m, 0.95))
        kk = int((tr_all > c).sum())
        elo, ehi = cp_ci(kk, n)
        hits = sum(p["K"][str(k)]["disjoint"]["hits_one_cut"] for p in label_pools if str(k) in p["K"])
        fams = sum(p["K"][str(k)]["disjoint"]["families"] for p in label_pools if str(k) in p["K"])
        dlo, dhi = cp_ci(hits, fams) if fams else (float("nan"), float("nan"))
        res["K"][str(k)] = {"c_K": c, "real_above": kk, "of": n, "false_family_rate": family_rate(kk / n, k), "ci95": [family_rate(elo, k), family_rate(ehi, k)], "disjoint_hits": hits, "disjoint_families": fams, "disjoint_ci95": [dlo, dhi]}
        rows.append(f"  K = {k:>2}: tail c_K {c:.2f}, {kk} of {n} real z above it, false family rate {100 * family_rate(kk / n, k):.1f} % (95 % CI {100 * family_rate(elo, k):.1f}-{100 * family_rate(ehi, k):.1f} %); "
                    f"disjoint families of all pools: {hits} of {fams} at p <= 0.05" + (f" = {100 * hits / fams:.1f} % (95 % CI {100 * dlo:.1f}-{100 * dhi:.1f} %)" if fams else ""))
    return rows, res


def noise_pool(ledger: str, family: str, prefix: str, label: str, ks: list, seed: int = 1117):
    recs = F.read_records(ledger, family)
    if not recs:
        return None
    names, tr, tm, rep = pool(recs, prefix)
    d = describe_pool(label, rep, tr, tm, prefix, ks, seed)
    pf = [f["p_feature"] for f in rep["features"] if f["col"].startswith(prefix) and f.get("p_feature") is not None]
    d.update({"tr": tr, "tm": tm, "pf": pf})
    return d


def realised_corr(log_dir: str, name: str):
    """(corr, rows with a net, rows handed over) pooled over the windows of the planted feature; per window the record with the largest n (a window may be handed over cut)."""
    path = os.path.join(log_dir, name + ".jsonl")
    if not os.path.exists(path):
        return None, 0, 0
    by = {}
    for ln in open(path, encoding="utf-8"):
        r = json.loads(ln)
        if r["window"] not in by or r["n"] > by[r["window"]]["n"]:
            by[r["window"]] = r
    n = sum(r["n"] for r in by.values())
    handed = sum(r.get("rows", r["n"]) for r in by.values())
    sx, sy, sxx, syy, sxy = (sum(r[k] for r in by.values()) for k in ("sx", "sy", "sxx", "syy", "sxy"))
    den = math.sqrt(max(n * sxx - sx * sx, 0.0) * max(n * syy - sy * sy, 0.0))
    return ((n * sxy - sx * sy) / den if den > 0 else float("nan")), n, handed


def family_p(t_p: float, null_p: np.ndarray, comp_null: np.ndarray, idx: np.ndarray) -> float:
    mx = np.maximum(comp_null[idx].max(axis=0), null_p)
    return (1 + int((mx >= t_p).sum())) / (len(null_p) + 1)


def planted_rows(a, ks: list, rng):
    comp_recs = F.read_records(a.companion_ledger, a.companion_family)
    cn, ctr, ctm, crep = pool(comp_recs, "noise_")
    fams = [f for f in families_in(a.ledger) if f.startswith("calib-pl-")]
    out, lines = [], []
    cuts = {k: null_max_cutoff(ctm, k, np.random.default_rng([SEED, BLOCK_PLANTED, 0])) for k in ks}  # every block and every planted feature has its own generator: the order of the blocks cannot shift a number
    lines.append(f"planted signals in the family of K - 1 coin-day noise companions (v3 ledger, {ctm.shape[0]} companions, {ctm.shape[1]} draws); the cut c_K of the max of K noise z (95 %): " + ", ".join(f"K = {k}: {cuts[k]:.2f}" for k in ks))
    hdr = "corr   seed  realised corr (rows with a net of rows)  z (best z of the feature)  p feature  r*sqrt(rows) (модель)  | " + " | ".join(f"K = {k}: p family median [share of sets at <= 0.05]" for k in ks)
    lines.append(hdr)
    checked = False
    for fam in sorted(fams):
        name = fam[len("calib-pl-"):]
        recs = F.read_records(a.ledger, fam)
        try:
            names, tr, tm, rep = pool(recs, name)
        except SystemExit as e:
            lines.append(f"{name}: no usable judged cell ({e})")
            out.append({"name": name, "usable": False})
            continue
        if not names or name not in names:
            lines.append(f"{name}: no usable judged cell")
            out.append({"name": name, "usable": False})
            continue
        j = names.index(name)
        rng = np.random.default_rng([SEED, BLOCK_PLANTED, zlib.crc32(name.encode())])
        t_p, null_p = float(tr[j]), tm[j]
        d_use = min(len(null_p), ctm.shape[1])
        if len(null_p) != ctm.shape[1]:
            lines.append(f"WARNING {name}: {len(null_p)} draws against {ctm.shape[1]} of the companions: the z of a cell is standardised by its own draws, so the engine's family rule would standardise the companions again on {d_use}; the fast p differs from it a little")
        null_p, cm = null_p[:d_use], ctm[:, :d_use]
        feat = [f for f in rep["features"] if f["col"] == name][0]
        r, n_rows, handed = realised_corr(a.plant_log, name)
        corr_nom = int(name.split("_c")[1][:3]) / 100.0
        seed = int(name.split("s")[-1])
        row = {"name": name, "nominal_corr": corr_nom, "seed": seed, "realised_corr": r, "rows_with_net": n_rows, "rows_handed_over": handed, "z": t_p, "p_feature": feat["p_feature"], "model_z_corr_sqrt_n": (r * math.sqrt(n_rows) if n_rows else None), "K": {}}
        cells = []
        for k in ks:
            if k - 1 > cm.shape[0]:
                continue
            if k - 1 >= cm.shape[0] - 1:  # K = 57 of 57 companions: every leave-one-out set
                sets = [np.array([i for i in range(cm.shape[0]) if i != o]) for o in range(cm.shape[0])]
            else:
                sets = [rng.choice(cm.shape[0], size=k - 1, replace=False) for _ in range(300)]
            ps = np.array([family_p(t_p, null_p, cm, s) for s in sets])
            first = family_p(t_p, null_p, cm, np.arange(k - 1))
            row["K"][str(k)] = {"p_family_median": float(np.median(ps)), "p_family_min": float(ps.min()), "p_family_max": float(ps.max()), "share_sets_le_0.05": float((ps <= 0.05).mean()), "sets": len(sets), "p_family_first_companions": first, "c_K": cuts[k]}
            cells.append(f"{np.median(ps):.4f} [{100 * (ps <= 0.05).mean():.0f} %]")
            if k == max(ks) and not checked:  # the engine's own family rule on the same family (first K - 1 companions + the planted feature): the fast formula must equal it
                sel = set(cn[:k - 1])  # the same companions as the fast formula (the first K - 1 of the pool's feature order)
                fam_runs = [r_ for r_ in F.dedupe_runs(comp_recs) if any(c in sel for c in r_.get("columns", []))] + F.dedupe_runs(recs)
                rp = F.family_null(fam_runs, "z", matrix=True)
                e = [f for f in rp["features"] if f["col"] == name][0]
                row["check_engine_p_family_first"] = e["p_family"]
                checked = True
        out.append(row)
        lines.append(f"{corr_nom:.2f}   {seed:>4}  {r:+.3f} ({n_rows} of {handed} rows)  {t_p:5.2f}  {feat['p_feature']:.4f}  {r * math.sqrt(n_rows):.2f}  | " + " | ".join(cells))
    for corr in sorted({o["nominal_corr"] for o in out if o.get("usable", True) and "nominal_corr" in o}):
        grp = [o for o in out if o.get("nominal_corr") == corr]
        cells = []
        k1 = sum(o["p_feature"] <= 0.05 for o in grp)
        lo, hi = cp_ci(k1, len(grp))
        cells.append(f"p of the feature <= 0.05: {k1} of {len(grp)} (95 % CI {100 * lo:.0f}-{100 * hi:.0f} %)")
        for k in ks:
            kk = sum(o["K"][str(k)]["share_sets_le_0.05"] >= 0.5 for o in grp if str(k) in o["K"])
            lo, hi = cp_ci(kk, len(grp))
            cells.append(f"K = {k}: family p <= 0.05 in {kk} of {len(grp)} (CI {100 * lo:.0f}-{100 * hi:.0f} %)")
        lines.append(f"nominal corr {corr:.2f}: realised {np.mean([o['realised_corr'] for o in grp]):+.3f} mean (range {min(o['realised_corr'] for o in grp):+.3f} to {max(o['realised_corr'] for o in grp):+.3f}), z mean {np.mean([o['z'] for o in grp]):.2f} (range {min(o['z'] for o in grp):.2f}-{max(o['z'] for o in grp):.2f}); " + "; ".join(cells))
    return lines, out, cuts


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--ledger", required=True)
    ap.add_argument("--plant-log", default="")
    ap.add_argument("--companion-ledger", default="")
    ap.add_argument("--companion-family", default="calib-c1")
    ap.add_argument("--iid-ledger", default="")
    ap.add_argument("--iid-families", type=int, default=5)
    ap.add_argument("--ks", default="5,20,57")
    ap.add_argument("--out", default="")
    a = ap.parse_args()
    ks = [int(x) for x in a.ks.split(",")]
    res: dict = {"ledger": a.ledger, "ks": ks}
    lines: list = []
    pools = []
    for label, fam, prefix, key in (("coin-wide constants (one value per coin)", "calib-cw1", "noise_cw", "coin"), ("day-wide constants (one value per UTC day)", "calib-cd1", "noise_cd", "day")):
        d = noise_pool(a.ledger, fam, prefix, label, [k for k in ks if k <= 20])
        if d is None:
            continue
        pools.append(d)
        res[key] = {k: v for k, v in d.items() if k not in ("tr", "tm", "pf")}
        lines += fmt_row(label, d)
    if a.companion_ledger:
        d = noise_pool(a.companion_ledger, a.companion_family, "noise_", "coin-day constants (v3)", [k for k in ks if k <= 20])
        if d is not None:
            pools.append(d)
            res["coin_day_v3"] = {k: v for k, v in d.items() if k not in ("tr", "tm", "pf")}
            lines += fmt_row("coin-day constants (v3 ledger, for the pool)", d)
    if a.iid_ledger:
        tr_l, tm_l, pf_l, kd = [], [], [], {}
        for f in range(1, a.iid_families + 1):
            r = F.read_records(a.iid_ledger, f"calib-f{f}")
            if r:
                n_, tr_, tm_, rep_ = pool(r, "noise_")
                d = describe_pool(f"v2 family {f}", rep_, tr_, tm_, "noise_", [k for k in ks if k <= 20])
                d.update({"tr": tr_, "tm": tm_, "pf": [x["p_feature"] for x in rep_["features"] if x.get("p_feature") is not None]})
                pools.append(d)
    if pools:
        rows, pres = pooled_rows(pools, [k for k in ks if k <= 20], np.random.default_rng([SEED, BLOCK_POOLED_ALL]))
        res["pooled"] = pres
        lines.append("")
        lines += rows
        cl = [p_ for p_ in pools if not p_["name"].startswith("v2 family")]
        if 0 < len(cl) < len(pools):
            rows, pres = pooled_rows(cl, [k for k in ks if k <= 20], np.random.default_rng([SEED, BLOCK_POOLED_CLUSTERED]))
            res["pooled_clustered_only"] = pres
            lines.append("clustered noise only (coin-wide, day-wide, coin-day; the independent v2 features left out):")
            lines += [x.replace("pooled over", "pooled over", 1) for x in rows]
    if a.companion_ledger and a.plant_log:
        lines.append("")
        pl, pout, cuts = planted_rows(a, ks, None)
        res["planted"] = pout
        res["cuts"] = cuts
        lines += pl
        chk = [p for p in pout if p.get("check_engine_p_family_first") is not None]
        if chk:
            c = chk[0]
            e_, f_ = c["check_engine_p_family_first"], c["K"][str(max(ks))]["p_family_first_companions"]
            lines.append(f"check of the fast family p against the engine's rule (the first {max(ks) - 1} companions + {c['name']}): engine {e_:.4f}, fast {f_:.4f}: " + ("equal" if abs(e_ - f_) < 1e-9 else "NOT EQUAL"))
    if a.out:
        with open(a.out, "w", encoding="utf-8") as fh:
            json.dump(res, fh, indent=1, ensure_ascii=False, default=float)
    print("\n".join(lines))


if __name__ == "__main__":
    main()
