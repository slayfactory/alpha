"""TK-965 pipeline checks of the market models (critic 08.12): in-sample fit, alignment of rows / fits / files, sigma5 units
(independent recomputation from the raw trade parquet), censoring of the swing labels, placebo coverage with gains and
feature shift. Markdown on stdout. Single process, one LightGBM thread.
Usage: python tk965_mcheck.py <dir of the 19-model FIGHT fit> [--stream <dir with hourly parquet>] [--seed 7]"""
import csv
import datetime as dt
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


def ks(a, b):
    a, b = np.sort(a[np.isfinite(a)]), np.sort(b[np.isfinite(b)])
    if len(a) == 0 or len(b) == 0:
        return float("nan")
    u = np.concatenate([a, b])
    return float(np.max(np.abs(np.searchsorted(a, u, "right") / len(a) - np.searchsorted(b, u, "right") / len(b))))


def last_trained(t, y, close, k0=M.K0, gap=M.GAP_NS):
    order, close_t = M.closed_order(close, y)
    sched = M.schedule(close_t, k0, gap)
    best = None
    for i, (T, m) in enumerate(sched):
        Tn = sched[i + 1][0] if i + 1 < len(sched) else M.I64MAX
        if np.searchsorted(t, Tn, "right") > np.searchsorted(t, T, "right"):
            best = i
    return order, sched, best


def main():
    d = sys.argv[1]
    stream = sys.argv[sys.argv.index("--stream") + 1] if "--stream" in sys.argv else "/data/tk965/stream"
    seed = int(sys.argv[sys.argv.index("--seed") + 1]) if "--seed" in sys.argv else 7
    t, et, sg, X = F.read_dec(d)
    n, close, val, flags = M.read_mlab(d)
    P = np.fromfile(os.path.join(d, "mpreds.bin"), "<f4").reshape(n, M.NM)
    Q = np.fromfile(os.path.join(d, "mpreds_placebo.bin"), "<f4").reshape(n, M.NM)
    R = np.fromfile(os.path.join(d, "mpreds_r60.bin"), "<f4").reshape(n, 1)
    Rq = np.fromfile(os.path.join(d, "mpreds_r60_placebo.bin"), "<f4").reshape(n, 1)
    fits = {}
    for fn in ("mfits.csv", "mfits_r60.csv"):
        for r in csv.DictReader(open(os.path.join(d, fn))):
            fits.setdefault((r["name"], r["twin"]), []).append(r)
    idx = {nm: k for k, nm in enumerate(M.NAMES)}
    spec = {nm: M.SPEC[k] for nm, k in idx.items()}
    spec["R_60m_q50"] = ("R_60m", 0.5)
    k_of = dict(idx, R_60m_q50=19)
    pred_of = lambda nm, plac=False: (Rq if plac else R)[:, 0] if nm == "R_60m_q50" else (Q if plac else P)[:, idx[nm]]  # noqa: E731

    def lab(nm):
        li = M.ML_NAMES.index(spec[nm][0])
        return val[li].astype(np.float64), close[li]

    # ---------------------------------------------------------------- 1
    print("### 1. In-sample on the last fit set (own training rows, true labels)\n")
    print("| model | last fit | rows | pinball real | pinball placebo | marginal quantile | real / placebo | coverage real | coverage placebo | verdict |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    boosters = {}
    for nm in ("D_60m_q10", "U_60m_q50", "R_60m_q50"):
        lb, q = spec[nm]
        y, c = lab(nm)
        order, sched, il = last_trained(t, y.astype(np.float32), c)
        _, fr = M.fit_arrays(t, X, y.astype(np.float32), c, q, k_of[nm], False, only=il, keep=True)
        _, fp = M.fit_arrays(t, X, y.astype(np.float32), c, q, k_of[nm], True, only=il, keep=True)
        rows, ytr = fr[0]["rows_idx"], fr[0]["y_true"].astype(np.float64)
        pr, pp = fr[0]["bst"].predict(X[rows]), fp[0]["bst"].predict(X[rows])
        a, b, base = pinball(ytr, pr, q), pinball(ytr, pp, q), pinball(ytr, np.full(len(ytr), np.quantile(ytr, q)), q)
        print(f"| {nm} | #{il} (T {sched[il][0]}) | {len(rows)} | {a:.4f} | {b:.4f} | {base:.4f} | {a / b:.3f} | {(ytr <= pr).mean():.3f} | {(ytr <= pp).mean():.3f} | "
              f"{'PASS' if a / b < 0.9 else 'FAIL'} |")
        boosters[nm] = (fr[0], sched[il])
    # ---------------------------------------------------------------- 3 + 5
    rng = np.random.default_rng(seed)
    nm = "D_60m_q10"
    y, c = lab(nm)
    lb, q = spec[nm]
    k = idx[nm]
    fl = fits[(nm, "real")]
    ok = np.where(np.isfinite(P[:, k]))[0]
    ds = np.sort(rng.choice(ok, 20, replace=False))
    print("\n### 3. Alignment: 20 random decisions of D_60m_q10\n")
    print("| d | t_d | fit | T_r | T_r < t_d <= T_next | rows in fit set | max label close in fit set | T_r − max close (s) | file pred | refit pred | equal | interval [a, b) served by this fit = booster | label y_d | y_d close − t_d (min) |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    cache = {}
    n_eq = n_int = 0
    rowsig = []
    for dd in ds:
        rec = [r for r in fl if int(r["pred_from"]) <= dd < int(r["pred_to"]) and r["trained"] == "1"]
        assert len(rec) == 1, f"decision {dd}: {len(rec)} serving fits"
        r = rec[0]
        i, T, a, b = int(r["fit"]), int(r["T_ns"]), int(r["pred_from"]), int(r["pred_to"])
        if i not in cache:
            _, fr = M.fit_arrays(t, X, y.astype(np.float32), c, q, k, False, only=i, keep=True)
            cache[i] = fr[0]
        f = cache[i]
        mx = int(c[f["rows_idx"]].max())
        pred_d = float(f["bst"].predict(X[dd:dd + 1])[0])
        eq = np.float32(pred_d) == P[dd, k]
        bi = np.array_equal(f["bst"].predict(np.ascontiguousarray(X[a:b])).astype(np.float32), P[a:b, k])
        edge = (a == 0 or t[a - 1] <= T) and t[a] > T and t[b - 1] <= (int(fl[i + 1]["T_ns"]) if i + 1 < len(fl) else M.I64MAX)
        n_eq += int(eq)
        n_int += int(bi)
        t_next = int(fl[i + 1]["T_ns"]) if i + 1 < len(fl) else M.I64MAX
        print(f"| {dd} | {t[dd]} | {i} | {T} | {'yes' if T < t[dd] <= t_next else 'NO'} | {len(f['rows_idx'])} | {mx} | {(T - mx) / 1e9:.0f} | {P[dd, k]:.4f} | {pred_d:.4f} | "
              f"{'yes' if eq else 'NO'} | {'yes' if bi else 'NO'}{'' if edge else ' (edge?)'} | {y[dd]:.4f} | {(c[dd] - t[dd]) / NS_MIN:.1f} |")
        assert mx < T
    print(f"\nPrediction equals the refit booster on row d: {n_eq}/20; the whole interval [a, b) equals the booster on rows a..b-1: {n_int}/20; "
          f"max label close < T_r in all 20 fit sets (asserted).")
    print("\n### 5. sigma5 units: the label at d is divided by sigma5 of d\n")
    sg64 = sg.astype(np.float64)
    sg_at = lambda tt: sg64[max(int(np.searchsorted(t, tt, "right")) - 1, 0)]  # noqa: E731  sigma5 of the last decision with t <= tt
    import pyarrow.parquet as pq
    tc = {}

    def trades(ts0):
        h = dt.datetime.fromtimestamp(ts0 / 1e9, dt.timezone.utc).replace(minute=0, second=0, microsecond=0)
        out = []
        for hh in range(-1, 3):
            p = os.path.join(stream, (h + dt.timedelta(hours=hh)).strftime("%Y-%m-%d-%H") + ".parquet")
            if p not in tc and os.path.exists(p):
                tb = pq.read_table(p, columns=["ts_ns", "ex_ns", "kind", "px_e8", "qty_e8"])
                col = {c_: tb.column(c_).to_numpy() for c_ in tb.column_names}
                mk = (col["kind"] == 2) & (col["px_e8"] > 0) & (col["qty_e8"] > 0)
                tc[p] = (col["ts_ns"][mk], col["ex_ns"][mk], col["px_e8"][mk].astype(np.float64))
            if p in tc:
                out.append(tc[p])
        if len(tc) > 6:
            for kk in list(tc)[:-6]:
                del tc[kk]
        return out

    print("| d | t_d | sigma5 at d | sigma5 at the last decision <= T_r | sigma5 at the last decision <= close | implied sigma (5 m) / sigma5(d) | / sigma5(T_r) | / sigma5(close) | implied sigma (60 m) / sigma5(d) | p0 implied / last trade before t | col |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    rat = []
    for dd in ds:
        r = [r for r in fl if int(r["pred_from"]) <= dd < int(r["pred_to"]) and r["trained"] == "1"][0]
        T, td = int(r["T_ns"]), int(t[dd])
        s_d, s_T, s_c = max(sg64[dd], 0.002), max(sg_at(T), 0.002), max(sg_at(int(c[dd]) if c[dd] != M.I64MAX else td), 0.002)
        tabs = trades(td)
        out = []
        for colname, ci in (("ex_ns", 1),):  # the engine clock is the exchange time (the receive-time column gives 1.0045 at d = 75712)
            tsx = np.concatenate([x[ci] for x in tabs])
            pxx = np.concatenate([x[2] for x in tabs])
            o = np.argsort(tsx, kind="stable")
            tsx, pxx = tsx[o], pxx[o]
            res = []
            for h, (iu, id_, ir) in ((5, (0, 1, 6)), (60, (2, 3, 7))):
                w = (tsx > td) & (tsx <= td + h * NS_MIN)
                if not w.any():
                    res.append((np.nan, np.nan))
                    continue
                hi, lo, last = pxx[w].max(), pxx[w].min(), pxx[np.searchsorted(tsx, td + h * NS_MIN, "right") - 1]
                U, D, Rr = float(val[iu][dd]), float(val[id_][dd]), float(val[ir][dd])
                if not np.isfinite(U):
                    res.append((np.nan, np.nan))
                    continue
                p0s = (hi - lo) / (U + D)  # = p0 * sigma
                p0 = hi - U * p0s
                res.append((p0s / p0, p0))
            last_before = pxx[np.searchsorted(tsx, td, "left") - 1]
            out.append((colname, res, last_before))
        # the column whose 5-min implied sigma is closest to sigma5(d)
        colname, res, lb4 = min(out, key=lambda o: abs(np.log(o[1][0][0] / s_d)) if np.isfinite(o[1][0][0]) else 9)
        sg5, p05 = res[0]
        sg60 = res[1][0]
        rat.append((sg5 / s_d, sg5 / s_T, sg5 / s_c))
        print(f"| {dd} | {td} | {s_d:.5f} | {s_T:.5f} | {s_c:.5f} | {sg5 / s_d:.6f} | {sg5 / s_T:.3f} | {sg5 / s_c:.3f} | {sg60 / s_d:.6f} | {p05 / lb4:.5f} | {colname} |")
    rat = np.array(rat)
    print(f"\nImplied sigma / sigma5(d): median {np.nanmedian(rat[:, 0]):.6f}, range {np.nanmin(rat[:, 0]):.6f}–{np.nanmax(rat[:, 0]):.6f}; "
          f"/ sigma5(T_r): median {np.nanmedian(rat[:, 1]):.3f}, range {np.nanmin(rat[:, 1]):.2f}–{np.nanmax(rat[:, 1]):.2f}; "
          f"/ sigma5(close): median {np.nanmedian(rat[:, 2]):.3f}, range {np.nanmin(rat[:, 2]):.2f}–{np.nanmax(rat[:, 2]):.2f}. "
          f"(implied sigma = (max − min) / (p0 (U + D)) solved from the raw trades of the window and the stored U, D with p0 from U = max / p0 − 1.)")
    # ---------------------------------------------------------------- 4
    print("\n### 4. Placebo coverage of the q10 / q90 models; gains and feature shift of the real ones\n")
    print("| model | q | coverage real | coverage placebo | top-5 features by gain (share of total gain) | KS fit set vs next interval of those features (median over fits / last third) | KS of the label (median / last third) |")
    print("|---|---|---|---|---|---|---|")
    for nm in [m for m in M.NAMES if m.endswith("q10") or m.endswith("q90")]:
        lb, q = spec[nm]
        y, c = lab(nm)
        mm = np.isfinite(pred_of(nm)) & np.isfinite(y)
        cr, cp = float((y[mm] <= pred_of(nm)[mm]).mean()), float((y[mm] <= pred_of(nm, True)[mm]).mean())
        if nm not in boosters and lb in ("U_5m", "D_5m", "U_60m", "D_60m"):
            order, sched, il = last_trained(t, y.astype(np.float32), c)
            _, fr = M.fit_arrays(t, X, y.astype(np.float32), c, q, idx[nm], False, only=il, keep=True)
            boosters[nm] = (fr[0], sched[il])
        if nm not in boosters:
            print(f"| {nm} | {q} | {cr:.3f} | {cp:.3f} | (not a 5 m / 60 m model) | | |")
            continue
        g = boosters[nm][0]["bst"].feature_importance("gain")
        top = np.argsort(-g)[:5]
        order, close_t = M.closed_order(c, y.astype(np.float32))
        ksf = {j: [] for j in top}
        ksy = []
        recs = fits[(nm, "real")]
        for r in recs[::4]:
            if r["trained"] != "1":
                continue
            m, a, b = int(r["rows"]), int(r["pred_from"]), int(r["pred_to"])
            rows = order[:m]
            for j in top:
                ksf[j].append(ks(X[rows, j].astype(np.float64), X[a:b, j].astype(np.float64)))
            yy = y[a:b]
            ksy.append(ks(y[rows], yy[np.isfinite(yy)]))
        third = lambda v: np.nanmean(v[len(v) * 2 // 3:])  # noqa: E731
        feats = ", ".join(f"f{j} ({100 * g[j] / g.sum():.0f} %)" for j in top)
        kss = ", ".join(f"f{j} {np.nanmedian(ksf[j]):.2f} / {third(ksf[j]):.2f}" for j in top)
        print(f"| {nm} | {q} | {cr:.3f} | {cp:.3f} | {feats} | {kss} | {np.nanmedian(ksy):.2f} / {third(ksy):.2f} |")
    # ---------------------------------------------------------------- 6
    print("\n### 6. Swing rows: closed by T_r, and the swings scored separately\n")
    print("| model | refits | share of decisions with t < T_r that are closed by T_r: median / first fit / last fit | share of the rows < T_r that EVER close | median abs(label) of the fit set / of all rows < T_r that ever close | 60-min model U_60m for comparison (closed share median) |")
    print("|---|---|---|---|---|---|")
    u60, c60 = lab("U_60m_q50")
    for nm in ("S_1_q50", "S_2_q50", "S_4_q50"):
        y, c = lab(nm)
        order, close_t = M.closed_order(c, y.astype(np.float32))
        recs = [r for r in fits[(nm, "real")]]
        sh, shall, medfit, medall = [], [], [], []
        o60, _ = M.closed_order(c60, u60.astype(np.float32))
        sh60 = []
        for r in recs:
            m, T = int(r["rows"]), int(r["T_ns"])
            nt = int(np.searchsorted(t, T, "left"))
            ever = int(np.isfinite(y[:nt]).sum())
            sh.append(m / max(nt, 1))
            shall.append(m / max(ever, 1))
            medfit.append(np.median(np.abs(y[order[:m]])))
            medall.append(np.median(np.abs(y[:nt][np.isfinite(y[:nt])])))
            sh60.append(int(np.searchsorted(c60[o60], T, "left")) / max(nt, 1))
        i = [0, len(sh) // 4, len(sh) // 2, 3 * len(sh) // 4, len(sh) - 1]
        print(f"| {nm} | {len(sh)} | {np.median(sh):.3f} / {sh[0]:.3f} / {sh[-1]:.3f} | {np.median(shall):.3f} (first {shall[0]:.3f}, last {shall[-1]:.3f}) | "
              f"{np.median(medfit):.2f} / {np.median(medall):.2f} | {np.median(sh60):.3f} |")
    print("\nSwing models scored on their own (pinball real / placebo; rows = decisions the model predicted whose label ever closed, and the subset that closed by the end of its own prediction interval = what the next refit would see):\n")
    print("| model | n all | coverage | placebo coverage | pinball real / placebo | n closed by T_next | coverage | placebo coverage | pinball real / placebo |")
    print("|---|---|---|---|---|---|---|---|---|")
    for nm in ("S_1_q50", "S_2_q50", "S_4_q50"):
        y, c = lab(nm)
        p, pq_ = pred_of(nm), pred_of(nm, True)
        mm = np.isfinite(p) & np.isfinite(y)
        tn = np.full(n, M.I64MAX, np.int64)
        for r in fits[(nm, "real")]:
            a, b = int(r["pred_from"]), int(r["pred_to"])
            if b > a:
                tn[a:b] = int(fits[(nm, "real")][int(r["fit"]) + 1]["T_ns"]) if int(r["fit"]) + 1 < len(fits[(nm, "real")]) else M.I64MAX
        m2 = mm & (c < tn)
        q = 0.5
        print(f"| {nm} | {int(mm.sum())} | {(y[mm] <= p[mm]).mean():.3f} | {(y[mm] <= pq_[mm]).mean():.3f} | {pinball(y[mm], p[mm], q) / pinball(y[mm], pq_[mm], q):.3f} | "
              f"{int(m2.sum())} | {(y[m2] <= p[m2]).mean():.3f} | {(y[m2] <= pq_[m2]).mean():.3f} | {pinball(y[m2], p[m2], q) / pinball(y[m2], pq_[m2], q):.3f} |")
    # ---------------------------------------------------------------- 7
    print("\n### 7. Placebo twin = same rows, same schedule, labels permuted inside the fit set (post-hoc on the FIGHT files)\n")
    bad = 0
    for nm in list(M.NAMES) + ["R_60m_q50"]:
        for a_, b_ in zip(fits[(nm, "real")], fits[(nm, "placebo")]):
            for key in ("fit", "T_ns", "rows", "pred_from", "pred_to", "trained"):
                bad += a_[key] != b_[key]
        assert len(fits[(nm, "real")]) == len(fits[(nm, "placebo")])
    print(f"Real vs placebo fit records (fit, T, rows, pred_from, pred_to, trained) of the 20 models: {bad} differences "
          f"over {sum(len(fits[(nm, 'real')]) for nm in list(M.NAMES) + ['R_60m_q50'])} fits.")


if __name__ == "__main__":
    sys.exit(main())
