#!/usr/bin/env python3
"""TK-990 § 5 (prereg + amendments PS-1362 / PS-1363): what the fat ones share. Fat = MFE_b60 >= T_bps (primary) / >= T_natr NATR (second line), on CONFIRMED breaks of block T;
denominator = the other confirmed breaks; class D (never broke) is its own descriptive column. E block (features known before the entry), K block (first 10 s after the break,
label = continuation MFE_k >= fat_K). Permutation band = 5000 circular shifts of the fat-label vector ordered by signal time (days stay intact); max |diff| over the E block (E1 = 2
contrasts, E2-E13, E15). Visible = |diff| > band95 AND same sign in T25 and T26 AND still outside the band with the top fat day removed AND (scale features) the same sign under the NATR label.
  python3 features.py <out dir> <T_bps> <T_natr> <fat_K>   -> features.md (+ print)"""
import glob
import json
import sys

import numpy as np

RNG = np.random.default_rng(990)
SCALE = {"E4", "E5", "E8", "E11", "E12", "E13"}
EF = [("E1a", "hour 04-12 vs rest", lambda r: float(4 <= r["e_hour"] < 12)), ("E1b", "hour 20-24 vs rest", lambda r: float(20 <= r["e_hour"] < 24)),
      ("E2", "h3 = 1", lambda r: r["e_h3"]), ("E3", "nc24 >= med", lambda r: r["e_nc24"]), ("E4", "NATR >= med", lambda r: r["e_natr_pct"]),
      ("E5", "entry gap bps >= med", lambda r: r["e_gap_e_bps"]), ("E6", "setup age >= med", lambda r: r["e_setup_age"]), ("E7", "members >= 3", lambda r: None if r["e_members"] is None else float(r["e_members"] >= 3)),
      ("E8", "cascade width >= med", lambda r: r["e_casc"]), ("E9", "max pivot gap >= med", lambda r: r["e_gap"]), ("E10", "consol share >= med", lambda r: r["e_share"]),
      ("E11", "coin 24h move (short dir) >= med", lambda r: r["e_mv24h_bps"]), ("E12", "coin 15m move (short dir) >= med", lambda r: r["e_mv15m_bps"]),
      ("E13", "BTC 60m move (short dir) >= med", lambda r: r["e_btc60_bps"]), ("E15", "breadth (other coins +-5 min) >= med", lambda r: float(r["e_breadth"]))]
BINARY = {"E1a", "E1b", "E2", "E7"}
KF = [("K1", "depth at tc+10s >= med", lambda r: r["k"]["k_depth"]), ("K2", "ticks in 10 s >= med", lambda r: float(r["k"]["k_ticks"])), ("K3", "taker-sell share >= 0.6", lambda r: None if r["k"]["k_sell"] != r["k"]["k_sell"] else float(r["k"]["k_sell"] >= 0.6))]
KBIN = {"K3"}


def wilson(k, n, z=1.96):
    if n == 0:
        return (float("nan"),) * 2
    p = k / n
    d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d
    h = z * np.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return c - h, c + h


def matrix(rows, feats, binary):
    raw = np.array([[np.nan if (v := f(r)) is None or v != v else float(v) for _, _, f in feats] for r in rows])
    med = {}
    X = np.zeros_like(raw)
    for j, (k, _, _) in enumerate(feats):
        col = raw[:, j]
        if k in binary:
            X[:, j] = col
        else:
            m = np.nanmedian(col)
            med[k] = float(m)
            X[:, j] = np.where(np.isnan(col), np.nan, (col >= m).astype(float))
    return X, med


def diffs(X, y):
    """per feature: (rate in fat, rate in not-fat, n fat defined, n not defined)"""
    D = ~np.isnan(X)
    X0 = np.nan_to_num(X)
    nf, nn = y @ D, (1 - y) @ D
    return (y @ X0) / np.maximum(nf, 1), ((1 - y) @ X0) / np.maximum(nn, 1), nf, nn


def band(X, y, keep, shifts=5000):
    """max |diff| over the selected columns under circular shifts of y (rows ordered by signal time)."""
    n = len(y)
    out = np.empty(shifts)
    ss = RNG.integers(1, n, shifts)
    for i, s in enumerate(ss):
        a, b, nf, nn = diffs(X[:, keep], np.roll(y, s))
        out[i] = np.nanmax(np.abs(a - b))
    return np.percentile(out, 95), np.percentile(out, 99)


def block(rows, y, y2, feats, binary, scale, title, top_day=None):
    rows_sig = rows
    X, med = matrix(rows_sig, feats, binary)
    keep = list(range(len(feats)))
    a, b, nf, nn = diffs(X, y)
    b95, b99 = band(X, y, keep)
    t25 = np.array([r["day"] < "2026-01-01" for r in rows])
    d25 = diffs(X[t25], y[t25]); d26 = diffs(X[~t25], y[~t25])
    nt = np.array([r["day"] != top_day for r in rows]) if top_day else np.ones(len(rows), bool)
    dtop = diffs(X[nt], y[nt])
    d2 = diffs(X, y2) if y2 is not None else None
    lines = [f"### {title}: fat n = {int(y.sum())}, not fat n = {int((1 - y).sum())}; band95 = {b95 * 100:.1f} pp, band99 = {b99 * 100:.1f} pp (max |diff| over {len(feats)} contrasts, 5000 day-intact shifts)",
             "| feature | cut (median) | of 100 fat | of 100 not fat | diff pp | Wilson fat | Wilson not | T25 / T26 diff | top-day-removed diff | NATR-label diff | verdict |", "|---|---|---|---|---|---|---|---|---|---|---|"]
    res = {}
    for j, (k, name, _) in enumerate(feats):
        df = (a[j] - b[j])
        lo, hi = wilson(round(a[j] * nf[j]), int(nf[j])); lo2, hi2 = wilson(round(b[j] * nn[j]), int(nn[j]))
        s25, s26, st = d25[0][j] - d25[1][j], d26[0][j] - d26[1][j], dtop[0][j] - dtop[1][j]
        sn = (d2[0][j] - d2[1][j]) if d2 is not None else None
        ok = abs(df) > b95 and np.sign(s25) == np.sign(s26) == np.sign(df) and abs(st) > b95 and np.sign(st) == np.sign(df) and (k not in scale or sn is None or np.sign(sn) == np.sign(df))
        verdict = "visible" if ok else ("outside band, not stable" if abs(df) > b95 else "not separated")
        res[k] = dict(diff=round(df * 100, 1), verdict=verdict)
        lines.append(f"| {k} {name} | {med.get(k, '')if not k in med else round(med[k], 2)} | {a[j] * 100:.0f} | {b[j] * 100:.0f} | {df * 100:+.1f} | {lo * 100:.0f}-{hi * 100:.0f} | {lo2 * 100:.0f}-{hi2 * 100:.0f} | {s25 * 100:+.0f} / {s26 * 100:+.0f} | {st * 100:+.1f} | {'' if sn is None else f'{sn * 100:+.1f}'} | {verdict} |")
    return "\n".join(lines), res


def main(d, tb, tn, tk):
    rs = [json.loads(l) for f in sorted(glob.glob(f"{d}/paths-*.jsonl")) for l in open(f)]
    R = [r for r in rs if r.get("block") == "T" and not r.get("unread") and not r.get("cut")]
    B = sorted((r for r in R if r.get("tc") is not None and r.get("mfe_b")), key=lambda r: r["sig"])
    y = np.array([float(r["mfe_b"]["60"] >= tb) for r in B])
    y2 = np.array([float(r["mfe_b_natr"]["60"] >= tn) for r in B])
    fatdays = {}
    for r, f in zip(B, y):
        if f:
            fatdays[r["day"]] = fatdays.get(r["day"], 0) + 1
    top = max(fatdays, key=fatdays.get)
    txt, res = block(B, y, y2, EF, BINARY, SCALE, "E block (primary label MFE_b60 >= %d bps)" % tb, top)
    # hour block 3 rates incl. the P_O night level
    hr = {k: (sum(1 for r, f in zip(B, y) if f and lo <= r["e_hour"] < hi), sum(1 for r in B if lo <= r["e_hour"] < hi)) for k, (lo, hi) in {"00-04": (0, 4), "04-12": (4, 12), "12-20": (12, 20), "20-24": (20, 24)}.items()}
    txt += "\n\nE1 fat rate by hour block (GMT+4): " + "; ".join(f"{k}: {a}/{b} = {a / max(1, b) * 100:.0f}%" for k, (a, b) in hr.items()) + f"; top fat day removed in the test = {top} ({fatdays[top]} fat)"
    Bk = [r for r in B if r.get("k")]
    yk = np.array([float(r["k"]["k_mfe"] >= tk) for r in Bk])
    txt2, res2 = block(Bk, yk, None, KF, KBIN, set(), "K block (label continuation MFE_k >= %d bps; they describe, they do not select)" % tk, None)
    # D row (never broke): descriptive rates of the binary cuts with the pooled medians
    D = [r for r in R if r.get("tc") is None]
    X, med = matrix(B, EF, BINARY)
    XD = np.array([[np.nan if (v := f(r)) is None or v != v else float(v) for _, _, f in EF] for r in D])
    rate = []
    for j, (k, _, _) in enumerate(EF):
        col = XD[:, j]
        v = (col if k in BINARY else (col >= med[k]).astype(float)) if len(col) else col
        rate.append(f"{k} {np.nanmean(np.where(np.isnan(col), np.nan, v)) * 100:.0f}")
    txt3 = f"D row (never broke, n = {len(D)}), share with the cut (of 100): " + "; ".join(rate)
    out = "\n\n".join([txt, txt2, txt3])
    open(f"{d}/features.md", "w").write(out + "\n")
    json.dump(dict(E=res, K=res2), open(f"{d}/features.json", "w"), indent=1)
    print(out)


if __name__ == "__main__":
    main(sys.argv[1], float(sys.argv[2]), float(sys.argv[3]), float(sys.argv[4]))
