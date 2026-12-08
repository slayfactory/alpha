"""TK-965 amendment 8 §9 sanity table of the market labels and market models (markdown on stdout).
Usage: python tk965_msanity.py <dir with decisions.bin, mlabels.bin, mpreds.bin, mpreds_placebo.bin, mpreds.json, mfits.csv>
Per label: count, censored, NaN, p5 / p50 / p95, mean, plus close-time checks (close > t, window labels close at t + h, swing
|S_k| >= k). Per model: fits, seconds per fit, empirical coverage of q (share of realised labels <= the prediction) over the
decisions the model predicted, in the first and the second half of the predicted decisions, the same for the PLACEBO twin,
and the pinball loss of the real model relative to the placebo twin."""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tk965_fit as F  # noqa: E402
import tk965_mfit as M  # noqa: E402

NS_MIN = 60 * 10**9


def pinball(y, p, q):
    d = y - p
    return float(np.mean(np.maximum(q * d, (q - 1) * d)))


def extra_table(d, tag):
    """Model rows (same columns as the main table) of an extra fit: <dir>/mpreds_<tag>.bin, _placebo.bin, .json (tk965_mfit.py --extra --tag)."""
    t, et, sg, X = F.read_dec(d)
    n, close, val, flags = M.read_mlab(d)
    side = json.load(open(os.path.join(d, f"mpreds_{tag}.json")))
    nc = side["n_models"]
    P = np.fromfile(os.path.join(d, f"mpreds_{tag}.bin"), "<f4").reshape(n, nc)
    Q = np.fromfile(os.path.join(d, f"mpreds_{tag}_placebo.bin"), "<f4").reshape(n, nc)
    print("| model | fits | s / fit (real) | s / fit (placebo) | predicted n | coverage | cov 1st half | cov 2nd half | placebo coverage | pinball real / placebo |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for j, (nm, lb, q) in enumerate(zip(side["names"], side["labels"], side["q"])):
        y = val[M.ML_NAMES.index(lb)].astype(np.float64)
        idx = np.where(np.isfinite(P[:, j]) & np.isfinite(y))[0]
        h = len(idx) // 2
        cov = lambda ii, PP: float((y[ii] <= PP[ii, j]).mean())  # noqa: E731
        mod = side["models"][nm]
        print(f"| {nm} (q {q}) | {mod['real']['n_trained']} | {mod['real']['fit_s_mean']} | {mod['placebo']['fit_s_mean']} | {len(idx)} | {cov(idx, P):.3f} | "
              f"{cov(idx[:h], P):.3f} | {cov(idx[h:], P):.3f} | {cov(idx, Q):.3f} | {pinball(y[idx], P[idx, j], q) / pinball(y[idx], Q[idx, j], q):.3f} |")


def main():
    d = sys.argv[1]
    if len(sys.argv) > 2:
        return extra_table(d, sys.argv[2])
    t, et, sg, X = F.read_dec(d)
    n, close, val, flags = M.read_mlab(d)
    assert n == len(t)
    side = json.load(open(os.path.join(d, "mpreds.json"))) if os.path.exists(os.path.join(d, "mpreds.json")) else None
    print(f"Decisions {n}; first {t[0]} last {t[-1]} (ns); flags: p0 from last trade {int((flags & 1).sum())}, "
          f"no trade before the next decision {int((flags & 2).sum())}, no price {int((flags & 4).sum())}.\n")
    print("### Labels (sigma5 units)\n")
    print("| label | n | censored | censored % | p5 | p50 | p95 | mean | min | max | close checks |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for li, nm in enumerate(M.ML_NAMES):
        c, v = close[li], val[li]
        ok = c != M.I64MAX
        assert (ok == np.isfinite(v)).all(), nm
        vv = v[ok]
        chk = []
        assert (c[ok] > t[ok]).all(), f"{nm}: close not after t"
        chk.append("close > t")
        if nm.endswith("_5m"):
            assert (c[ok] - t[ok] == 5 * NS_MIN).all()
            chk.append("close = t + 5 min")
        if nm.endswith("_60m"):
            assert (c[ok] - t[ok] == 60 * NS_MIN).all()
            chk.append("close = t + 60 min")
        if nm.endswith("_nd"):
            nxt = np.append(t[1:], M.I64MAX)
            sel = ok & (np.arange(n) + 1 < n)
            assert (c[sel] == nxt[sel]).all()
            chk.append("close = t_next")
        if nm.startswith("S_"):
            k = int(nm[2:])
            mn = float(np.abs(vv).min()) if len(vv) else float("nan")
            assert len(vv) == 0 or mn >= k * (1 - 1e-3), f"{nm}: |S| {mn} < {k}"
            chk.append(f"min |S| {mn:.2f} >= {k}")
            chk.append(f"up {int((vv > 0).sum())} / down {int((vv < 0).sum())}")
        if nm.startswith("D_"):
            pass
        pc = np.percentile(vv, [5, 50, 95]) if len(vv) else [np.nan] * 3
        print(f"| {nm} | {n} | {int((~ok).sum())} | {100 * (~ok).mean():.1f} | {pc[0]:.2f} | {pc[1]:.2f} | {pc[2]:.2f} | "
              f"{vv.mean() if len(vv) else float('nan'):.3f} | {vv.min() if len(vv) else float('nan'):.2f} | "
              f"{vv.max() if len(vv) else float('nan'):.2f} | {'; '.join(chk)} |")
    pf = os.path.join(d, "mpreds.bin")
    if not os.path.exists(pf):
        return
    P = np.fromfile(pf, "<f4").reshape(n, M.NM)
    Q = np.fromfile(os.path.join(d, "mpreds_placebo.bin"), "<f4").reshape(n, M.NM) if os.path.exists(os.path.join(d, "mpreds_placebo.bin")) else None
    print("\n### Market models (quantile LightGBM; coverage = share of realised labels <= prediction, target = q)\n")
    print("| model | fits | s / fit (real) | s / fit (placebo) | predicted n | coverage | cov 1st half | cov 2nd half | placebo coverage | pinball real / placebo |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for k, (lb, q) in enumerate(M.SPEC):
        li = M.ML_NAMES.index(lb)
        y = val[li].astype(np.float64)
        m = np.isfinite(P[:, k]) & np.isfinite(y)
        idx = np.where(m)[0]
        h = len(idx) // 2
        cov = lambda mm, PP: float((y[mm] <= PP[mm, k]).mean()) if mm.sum() else float("nan")  # noqa: E731
        m1, m2 = np.zeros(n, bool), np.zeros(n, bool)
        m1[idx[:h]], m2[idx[h:]] = True, True
        cp = cov(m, Q) if Q is not None else float("nan")
        pr = (pinball(y[m], P[m, k], q) / pinball(y[m], Q[m, k], q)) if Q is not None and m.sum() else float("nan")
        mod = side["models"][M.NAMES[k]] if side else {}
        nf = mod.get("real", {}).get("n_trained", "")
        sf = mod.get("real", {}).get("fit_s_mean", "")
        sp = mod.get("placebo", {}).get("fit_s_mean", "")
        print(f"| {M.NAMES[k]} (q {q}) | {nf} | {sf} | {sp} | {int(m.sum())} | {cov(m, P):.3f} | {cov(m1, P):.3f} | {cov(m2, P):.3f} | {cp:.3f} | {pr:.3f} |")
    # quantile crossings inside the three-quantile groups (reported, not repaired)
    for lb in ("U_5m", "D_5m", "U_60m", "D_60m"):
        ks = [M.NAMES.index(f"{lb}_q{q}") for q in (10, 50, 90)]
        ok = np.isfinite(P[:, ks]).all(1)
        cr = ((P[ok, ks[0]] > P[ok, ks[1]]) | (P[ok, ks[1]] > P[ok, ks[2]])).mean() if ok.any() else float("nan")
        print(f"\nQuantile crossings {lb} (q10 > q50 or q50 > q90): {100 * cr:.1f} % of {int(ok.sum())} decisions.")
    for lb in ("U_nd", "D_nd"):
        ks = [M.NAMES.index(f"{lb}_q{q}") for q in (50, 90)]
        ok = np.isfinite(P[:, ks]).all(1)
        cr = (P[ok, ks[0]] > P[ok, ks[1]]).mean() if ok.any() else float("nan")
        print(f"\nQuantile crossings {lb} (q50 > q90): {100 * cr:.1f} % of {int(ok.sum())} decisions.")
    print("\nFinite check: every model has finite predictions from its first fit on and none before (asserted at write time in tk965_mfit.py).")


if __name__ == "__main__":
    sys.exit(main())
