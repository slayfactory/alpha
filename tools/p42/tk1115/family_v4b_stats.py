#!/usr/bin/env python3
"""TK-1117 proof v4b: does the day-wide noise lean (real T 1.90 against null 1.72, +1.8 SE in proof v4) persist, and how much of it the intra-day correlation of the net explains.

Input: the family ledger of `family_calib.sh NOISE=day FAM_FROM=2 FAMILIES=2 SEED_SHIFT=30000 DUMPREF=1` (families `calib-cd2`, `calib-cd3`: 30 day-wide features each, new seeds), `--prior-ledger` (the v4 ledger, family `calib-cd1`:
the first 30 day-wide features) and `--ref-dump` (`examples/ref_dump.py`: per window the rows handed over with their UTC day, coin, signal ms and `ref_net`).

Measured (измерено): (1) the intra-day correlation of `ref_net`: the ANOVA intraclass correlation by UTC day over all rows with a net, with a 95 % CI (cluster bootstrap over days) and the permutation p against no day effect;
the same for one signal per (day, coin) (different coins only) and by coin for contrast; (2) how much wider a day-wide feature's chance statistic is than the iid null of the lane: the root mean square of the standardised mean-net of a
random day mask (keep share q of the days) and of the correlation of a random day-wide value with the net, times 1 for the iid null (simulation on the real net: модель of the lane's z, a count of the net's clustering);
(3) the per-feature rate at p <= 0.05, the lean of the real T over the null T (in SE of the real mean over features), the mean p, and the false family rate at K = 5 / 20 of the day-wide features: the first 30, the new 60, all 90."""
from __future__ import annotations

import argparse
import json
import math
import os
import re
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import family as F  # noqa: E402
from family_calib_stats import pool  # noqa: E402
from family_cluster_stats import cp_ci, describe_pool, fmt_row  # noqa: E402

# ───────────────────────────── the intra-day correlation of the net ─────────────────────────────


def read_dump(path: str) -> dict:
    """Per window the record with the most rows (a window may be handed over cut); the rows with a finite net: arrays day, sym, ms, ref."""
    by: dict = {}
    with open(path, encoding="utf-8") as fh:
        for ln in fh:
            r = json.loads(ln)
            if r["window"] not in by or r["rows"] > by[r["window"]]["rows"]:
                by[r["window"]] = r
    day, sym, ms, ref, win = [], [], [], [], []
    for w, r in sorted(by.items()):
        for d, s, t, y in zip(r["day"], r["sym"], r["ms"], r["ref"]):
            if y is not None and math.isfinite(y):
                day.append(d), sym.append(s), ms.append(t), ref.append(y), win.append(w)
    return {"day": np.array(day, dtype=np.int64), "sym": np.array(sym), "ms": np.array(ms, dtype=np.int64), "ref": np.array(ref, dtype=np.float64), "win": np.array(win),
            "rows_handed": int(sum(r["rows"] for r in by.values())), "windows": len(by)}


def cluster_sums(key: np.ndarray, y: np.ndarray):
    """(n_c, S_c, Q_c) per cluster: rows, sum of y, sum of y^2."""
    _, inv = np.unique(key, return_inverse=True)
    n = np.bincount(inv).astype(np.float64)
    return n, np.bincount(inv, weights=y), np.bincount(inv, weights=y * y)


def icc_from(n: np.ndarray, s: np.ndarray, q: np.ndarray) -> float:
    """One-way ANOVA intraclass correlation (the mean correlation of two rows of the same cluster) from the per-cluster rows / sums."""
    d, tot = len(n), n.sum()
    if d < 2 or tot - d < 1:
        return float("nan")
    ybar = s.sum() / tot
    ssb = float((s * s / n).sum() - tot * ybar * ybar)
    ssw = float(q.sum() - (s * s / n).sum())
    msb, msw = ssb / (d - 1), ssw / (tot - d)
    n0 = (tot - float((n * n).sum()) / tot) / (d - 1)
    den = msb + (n0 - 1.0) * msw
    return float((msb - msw) / den) if den > 0 else float("nan")


def icc_block(key: np.ndarray, y: np.ndarray, rng, boot: int = 2000, perms: int = 2000) -> dict:
    """ICC with the percentile CI of a cluster bootstrap (clusters resampled with their rows) and the permutation p (y shuffled over the rows, the cluster sizes kept) against ICC = 0."""
    n, s, q = cluster_sums(key, y)
    est = icc_from(n, s, q)
    big_d = len(n)
    bs = []
    for _ in range(boot):
        i = rng.integers(0, big_d, big_d)
        bs.append(icc_from(n[i], s[i], q[i]))
    bs = np.array([b for b in bs if math.isfinite(b)])
    order = np.argsort(key, kind="stable")
    ks = key[order]
    starts = np.flatnonzero(np.r_[True, ks[1:] != ks[:-1]])
    ys = y[order]
    hit = 0
    for _ in range(perms):
        yp = rng.permutation(ys)
        sp, qp = np.add.reduceat(yp, starts), np.add.reduceat(yp * yp, starts)
        hit += int(icc_from(n, sp, qp) >= est)
    tot = float(n.sum())
    m_w = float((n * n).sum()) / tot
    return {"icc": est, "ci95": [float(np.quantile(bs, 0.025)), float(np.quantile(bs, 0.975))], "perm_p": (1 + hit) / (perms + 1), "clusters": int(big_d), "rows": int(tot),
            "clusters_ge2": int((n >= 2).sum()), "rows_in_ge2": int(n[n >= 2].sum()), "median_size": float(np.median(n)), "max_size": int(n.max()), "m_w": m_w, "design_effect": 1.0 + (m_w - 1.0) * est}


def one_per_coin_day(day: np.ndarray, sym: np.ndarray, ms: np.ndarray) -> np.ndarray:
    """Index of the earliest signal of each (day, coin): rows of different coins only inside a day."""
    order = np.lexsort((ms, sym, day))
    d, s = day[order], sym[order]
    first = np.r_[True, (d[1:] != d[:-1]) | (s[1:] != s[:-1])]
    return order[first]


def day_mask_inflation(n: np.ndarray, s: np.ndarray, q: np.ndarray, rng, share: float, reps: int):
    """rms of the standardised mean-net of a random mask of whole days (each day kept with probability `share`) against a random SAME-COUNT row subset (whose standardised mean has rms 1): the factor by which a
    day-wide feature's z is wider than the lane's null draws."""
    tot = n.sum()
    ybar = s.sum() / tot
    var = float((q.sum() - tot * ybar * ybar) / (tot - 1))
    m = rng.random((reps, len(n))) < share
    nk = m @ n
    sk = m @ s
    ok = (nk >= 10) & (nk <= tot - 10)
    z = (sk[ok] / nk[ok] - ybar) / np.sqrt(var * (tot - nk[ok]) / (tot * nk[ok]))
    return float(np.sqrt(np.mean(z * z)))


def day_corr_inflation(n: np.ndarray, s: np.ndarray, q: np.ndarray, rng, reps: int):
    """(rms of corr(random day-wide value, net) x sqrt(rows), 95th percentile of its square x rows): 1 and 3.84 for an iid feature."""
    tot = n.sum()
    sy, syy = s.sum(), q.sum()
    u = rng.random((reps, len(n)))
    sx, sxx, sxy = u @ n, (u * u) @ n, u @ s
    r = (tot * sxy - sx * sy) / np.sqrt(np.maximum((tot * sxx - sx * sx) * (tot * syy - sy * sy), 1e-300))
    return float(np.sqrt(np.mean(r * r)) * math.sqrt(tot)), float(np.quantile(r * r, 0.95) * tot)


def inflation_block(day: np.ndarray, y: np.ndarray, rng, shares=(0.5, 0.25, 0.10), reps: int = 6000, boot: int = 300, boot_reps: int = 600) -> dict:
    n, s, q = cluster_sums(day, y)
    out = {"mask": {}, "corr": {}}
    big_d = len(n)
    for sh in shares:
        est = day_mask_inflation(n, s, q, rng, sh, reps)
        bs = []
        for _ in range(boot):
            i = rng.integers(0, big_d, big_d)
            bs.append(day_mask_inflation(n[i], s[i], q[i], rng, sh, boot_reps))
        out["mask"][str(sh)] = {"rms_z": est, "ci95": [float(np.quantile(bs, 0.025)), float(np.quantile(bs, 0.975))]}
    est, q95 = day_corr_inflation(n, s, q, rng, reps)
    bs = []
    for _ in range(boot):
        i = rng.integers(0, big_d, big_d)
        bs.append(day_corr_inflation(n[i], s[i], q[i], rng, boot_reps)[0])
    out["corr"] = {"rms_r_sqrt_n": est, "ci95": [float(np.quantile(bs, 0.025)), float(np.quantile(bs, 0.975))], "q95_r2_n": q95, "iid_q95_r2_n": 3.84}
    return out


def intraday_lines(dump: dict, rng) -> tuple:
    day, sym, ms, y = dump["day"], dump["sym"], dump["ms"], dump["ref"]
    a = icc_block(day, y, rng)
    keep = one_per_coin_day(day, sym, ms)
    b = icc_block(day[keep], y[keep], rng)
    c = icc_block(sym, y, rng)
    inf = inflation_block(day, y, rng)
    res = {"rows_with_net": int(len(y)), "rows_handed": dump["rows_handed"], "windows": dump["windows"], "by_day": a, "by_day_one_per_coin_day": b, "by_coin": c, "inflation": inf}

    def f(x):
        return f"ICC {x['icc']:+.3f} (95 % CI {x['ci95'][0]:+.3f} to {x['ci95'][1]:+.3f}; permutation p {x['perm_p']:.4f}); {x['clusters']} clusters, {x['rows']} rows, {x['clusters_ge2']} clusters with >= 2 rows ({x['rows_in_ge2']} rows), median size {x['median_size']:.0f}, max {x['max_size']}"
    lines = [f"intra-day correlation of ref_net ({len(y)} rows with a net of {dump['rows_handed']} handed over, {dump['windows']} windows):",
             f"  by UTC day, all signals:           {f(a)}; design effect 1 + (m_w - 1) ICC = {a['design_effect']:.2f} at size-weighted mean cluster m_w {a['m_w']:.2f}",
             f"  by UTC day, one signal per coin:   {f(b)}",
             f"  by coin (contrast):                {f(c)}"]
    for sh, v in inf["mask"].items():
        lines.append(f"  day mask keeping {float(sh) * 100:.0f} % of the days: rms of the standardised mean-net {v['rms_z']:.2f} (95 % CI {v['ci95'][0]:.2f}-{v['ci95'][1]:.2f}) against 1.00 for a same-count random row subset (модель of the lane's z)")
    v = inf["corr"]
    lines.append(f"  random day-wide value: rms corr x sqrt(rows) {v['rms_r_sqrt_n']:.2f} (95 % CI {v['ci95'][0]:.2f}-{v['ci95'][1]:.2f}) against 1.00; 95th percentile of r^2 x rows {v['q95_r2_n']:.1f} against 3.84 "
                 f"(a day-wide feature can 'explain' up to {100 * v['q95_r2_n'] / len(y):.2f} % of the variance of the net by chance, an iid one {100 * 3.84 / len(y):.2f} %)")
    return lines, res


# ───────────────────────────── the day-wide noise pools ─────────────────────────────


def day_pool(label: str, sources: list, ks: list, seed: int = 1117) -> dict | None:
    """One pool of the day-wide noise features of the listed (ledger, family) pairs: p per feature against its own draws, the family rates at K."""
    recs: list = []
    for led, fam in sources:
        recs += F.read_records(led, fam)
    if not recs:
        return None
    names, tr, tm, rep = pool(recs, "noise_cd")
    d = describe_pool(label, rep, tr, tm, "noise_cd", ks, seed)
    pf = [f["p_feature"] for f in rep["features"] if f["col"].startswith("noise_cd") and f.get("p_feature") is not None]
    d.update({"names": names, "tr": tr, "tm": tm, "pf": pf})
    return d


def lean_block(d: dict, rng, boot: int = 5000) -> dict:
    """The real T over the null T in SE of the real mean over features (the SE proof v4 used: sd of the real T / sqrt(features)), the bootstrap CI of the difference, the mean p in SE of a uniform p."""
    tr, tm, pf = d["tr"], d["tm"], np.array(d["pf"])
    n = len(tr)
    diff = float(tr.mean() - tm.mean())
    se = float(tr.std(ddof=1) / math.sqrt(n))
    bs = np.array([tr[rng.integers(0, n, n)].mean() - tm.mean() for _ in range(boot)])
    se_p = math.sqrt(1.0 / 12.0 / len(pf))
    return {"features": n, "real_T_mean": float(tr.mean()), "null_T_mean": float(tm.mean()), "diff": diff, "se": se, "diff_in_se": diff / se, "diff_ci95": [float(np.quantile(bs, 0.025)), float(np.quantile(bs, 0.975))],
            "p_mean": float(pf.mean()), "p_mean_se_below_half": float((0.5 - pf.mean()) / se_p)}


def lean_line(label: str, L: dict) -> str:
    return (f"  {label}: {L['features']} features, real T mean {L['real_T_mean']:.2f} against null {L['null_T_mean']:.2f}: {L['diff']:+.2f} = {L['diff_in_se']:+.1f} SE (SE {L['se']:.2f}; 95 % CI of the difference "
            f"{L['diff_ci95'][0]:+.2f} to {L['diff_ci95'][1]:+.2f}); mean p {L['p_mean']:.3f} ({L['p_mean_se_below_half']:+.1f} SE under 0.5)")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--ledger", required=True, help="the v4b ledger (families calib-cd<f>, f >= 2)")
    ap.add_argument("--prior-ledger", default="", help="the v4 ledger (family calib-cd1)")
    ap.add_argument("--prior-family", default="calib-cd1")
    ap.add_argument("--ref-dump", default="")
    ap.add_argument("--ks", default="5,20")
    ap.add_argument("--out", default="")
    a = ap.parse_args()
    ks = [int(x) for x in a.ks.split(",")]
    rng = np.random.default_rng(1117)
    res: dict = {"ledger": a.ledger, "prior_ledger": a.prior_ledger, "ks": ks}
    lines: list = []
    if a.ref_dump and os.path.exists(a.ref_dump):
        ln, r = intraday_lines(read_dump(a.ref_dump), np.random.default_rng(1118))
        lines += ln + [""]
        res["intraday"] = r
    else:
        lines += [f"intra-day correlation of ref_net: not measured (no dump at {a.ref_dump!r})", ""]
    fams = sorted((f for f in _families(a.ledger) if re.fullmatch(r"calib-cd\d+", f)), key=lambda x: int(x[8:]))
    new = [(a.ledger, f) for f in fams]
    old = [(a.prior_ledger, a.prior_family)] if a.prior_ledger else []
    views = []
    if old:
        views.append(("v4: day-wide, first 30 (calib-cd1)", old, "first30"))
    if new:
        views.append((f"v4b: day-wide, new {len(new) * 30} ({', '.join(fams)})", new, "new"))
    if old and new:
        views.append((f"day-wide, all {len(new) * 30 + 30}", old + new, "all"))
    pools = {}
    for label, src, key in views:
        d = day_pool(label, src, ks)
        if d is None:
            continue
        pools[key] = d
        res[key] = {k: v for k, v in d.items() if k not in ("tr", "tm", "pf", "names")}
        lines += fmt_row(label, d)
    lines += ["", "lean of the real T over the null T (the proof v4 critic's point):"]
    res["lean"] = {}
    for key, d in pools.items():
        res["lean"][key] = lean_block(d, rng)
        lines.append(lean_line(d["name"], res["lean"][key]))
    if "first30" in pools and "new" in pools:
        t1, t2 = pools["first30"]["tr"], pools["new"]["tr"]
        diff = float(t2.mean() - t1.mean())
        se = math.sqrt(t1.var(ddof=1) / len(t1) + t2.var(ddof=1) / len(t2))
        res["new_minus_first30"] = {"diff": diff, "se": se, "in_se": diff / se}
        lines.append(f"  real T mean, new minus first 30: {diff:+.2f} (SE {se:.2f}, {diff / se:+.1f} SE)")
    if "all" in pools:
        d = pools["all"]
        sm = {k: v["scale_model"] for k, v in d["K"].items()}
        lines.append("")
        lines.append("day-wide family rates over all features (the model rows are модель):")
        for k, v in d["K"].items():
            dj, tl = v["disjoint"], v["tail"]
            lines.append(f"  K = {k}: disjoint families {dj['hits_one_cut']} of {dj['families']} = {100 * dj['share_one_cut']:.1f} % (95 % CI {100 * dj['ci95'][0]:.1f}-{100 * dj['ci95'][1]:.1f} %; mean over 500 cuts {100 * dj['share_mean_over_500_cuts']:.1f} %); "
                         f"tail {tl['real_above']} of {tl['of']} above c_K {tl['c_K']:.2f}: {100 * tl['false_family_rate']:.1f} % (95 % CI {100 * tl['false_family_rate_ci95'][0]:.1f}-{100 * tl['false_family_rate_ci95'][1]:.1f} %); "
                         f"spread-matched {100 * sm[k]['spread_matched']['false_family_rate']:.1f} %, level-matched x {sm[k]['mean_matched']['lambda']:.2f}: {100 * sm[k]['mean_matched']['false_family_rate']:.1f} %")
        if "intraday" in res:
            inf = res["intraday"]["inflation"]["mask"]["0.5"]
            lm = sm[str(ks[0])]["mean_matched"]
            lines.append(f"  the level the lean asks for: x {lm['lambda']:.2f} (CI {lm['lambda_ci95'][0]:.2f}-{lm['lambda_ci95'][1]:.2f}); the intra-day clustering gives x {inf['rms_z']:.2f} (CI {inf['ci95'][0]:.2f}-{inf['ci95'][1]:.2f}) on the z of a half-of-the-days mask (модель)")
    if a.out:
        with open(a.out, "w", encoding="utf-8") as fh:
            json.dump(res, fh, indent=1, ensure_ascii=False, default=float)
    print("\n".join(lines))


def _families(ledger: str) -> list:
    out: list = []
    with open(ledger, encoding="utf-8") as fh:
        for ln in fh:
            m = re.match(r'\{"family": ?"([^"]+)"', ln)
            if m and m.group(1) not in out:
                out.append(m.group(1))
    return out


if __name__ == "__main__":
    main()
