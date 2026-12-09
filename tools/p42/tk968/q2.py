#!/usr/bin/env python3
"""TK-968 Q2 (PS-1267 + PS-1268): does the park predict the eat of the wall at L better than the simple rule SR(k, s)?

Eat frames (all setups): good frames with the wall peak P ≥ the coin's normal at L (P_norm ≥ 1), before the eat (t_eat10) and before the price
went through L, best bid ≥ L − 3 ticks. Label w2 = eat within (0, 2 s] after τ. Cross-year models; AUC with setup-bootstrap CI; precision of the
first fire per setup at an equal fire rate with the SR cell picked on the training year (θ of the model matched on the training year's inner
hold-out). Owner window W (τ ≤ t + 3 min) and the later part W+ (trades, τ > t + 3 min) separately.

  python3 q2.py <feat out dir> <out dir>
Out: q2.md, q2-fires.pkl (per engine trade: first eat fire after the signal per set (q 2 %) and per SR cell, W only / all),
     q2-scores.npz (speed item 3 + FIX 25: the RAW MARGIN (predict(raw_score=True), float64) of every cross-year model on the eat frames `rows` and,
     for the 4 main sets, on the causal frames `rows_causal`; θ q 2 % and θ matched to SR per set × test year — q2b.py reads them and fits only its own
     «rows» variants), q2-models/<set>_<train year>.txt (the 4 main sets, for the cause table of q2b.py).

Fable third pass part 2: FIX 25 (a) every score, θ, pool and count is the raw margin in float64 (float32 probabilities saturate at exactly 1,0 for
most of 2026: ties, then a calendar tie-break); FIX 31 (U7) θ matched to SR is read from the INNER model (75 % of the training rows) on its held-out
25 % — the full model scored rows it had trained on.
"""
import pickle
import sys

import numpy as np

import lib968 as L

POST = 180_000
KS, SS = (1, 2, 3), (0.1, 0.25, 0.5)
MAIN_SETS = ("T", "N", "A", "A-liq")


def first_fires(fire, grp, tau):
    """first fire per group -> {grp: τ}."""
    out = {}
    for i in np.flatnonzero(fire):
        g = int(grp[i])
        if g not in out or tau[i] < out[g]:
            out[g] = int(tau[i])
    return out


def precision(ff, teat):
    """share of first fires followed by the eat within (0, 2 s]; + n."""
    if not ff:
        return np.nan, 0
    h = [teat.get(g) is not None and 0 < teat[g] - t <= 2000 for g, t in ff.items()]
    return float(np.mean(h)), len(h)


def boot_prec(ff, teat, draws=2000, seed=968):
    if len(ff) < 3:
        return np.nan, np.nan
    h = np.array([teat.get(g) is not None and 0 < teat[g] - t <= 2000 for g, t in ff.items()], float)
    rng = np.random.default_rng(seed)
    v = [h[rng.integers(0, len(h), len(h))].mean() for _ in range(draws)]
    return float(np.percentile(v, 2.5)), float(np.percentile(v, 97.5))


def main(d, outd):
    import os
    os.makedirs(outd, exist_ok=True)
    F = L.Frames(d)
    ix = F.ix
    S = F.S
    yr_s = np.array([r["yr"] for r in S])
    t_s = np.array([r["t"] for r in S], np.int64)
    teat = {j: r["t_eat10"] for j, r in enumerate(S) if r.get("t_eat10") is not None}
    thru = np.array([r["t_thru"] if r.get("t_thru") is not None else 2 ** 62 for r in S], np.int64)
    te_arr = np.array([r["t_eat10"] if r.get("t_eat10") is not None else 2 ** 62 for r in S], np.int64)
    Lp = np.array([float(r["L"]) for r in S])
    tick = np.array([float(r["tick"]) for r in S])
    Nn = np.array([float(r["N"]) for r in S])
    s = F.s
    tau = F.tau
    bb = Lp[s] * (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[s] / 1e4)
    dist = (bb - Lp[s]) / tick[s]  # ticks above L
    P_norm = F.X[:, ix["P_norm"]].astype(float)
    sel = (~F.bad) & (P_norm >= 1) & (tau < te_arr[s]) & (tau < thru[s]) & (dist >= -3 - 1e-6)
    y = (te_arr[s] - tau > 0) & (te_arr[s] - tau <= 2000)
    inW = tau <= t_s[s] + POST
    fy = yr_s[s]
    sL3 = np.nan_to_num(F.X[:, ix["sellL3_P"]].astype(float))
    W = ["# TK-968 Q2 — eat of the wall at L: park models vs the simple rule (PS-1267 + PS-1268)\n",
         f"Eat frames {int(sel.sum())} (W {int((sel & inW).sum())}, W+ {int((sel & ~inW).sum())}); positives w2 {int((sel & y).sum())}; setups with an eat "
         f"after a frame: " + " · ".join(f"{yy} {len({int(g) for g in s[sel & y & (fy == yy)]})}" for yy in ("2025", "2026")) + "\n"]
    rows = np.flatnonzero(sel)
    # SR cells
    sr = {}
    for k in KS:
        for s_ in SS:
            sr[(k, s_)] = (dist[rows] <= k + 1e-6) & (sL3[rows] >= s_)
    sr_score = {k: np.where(dist[rows] <= k + 1e-6, sL3[rows], 0.0) for k in KS}
    sets = list(MAIN_SETS) + [f"T+{f}" for f in F.families()]
    yv, gv, tv = y[rows], s[rows], tau[rows]
    wv, fyv = inW[rows], fy[rows]
    # SR pick on the training year (precision of the first fire, W frames)
    pick = {}
    for tr_y in ("2025", "2026"):
        best = None
        for key, f in sr.items():
            ff = first_fires(f & wv & (fyv == tr_y), gv, tv)
            pr, n = precision(ff, teat)
            if n >= 5 and (best is None or pr > best[1]):
                best = (key, pr, n)
        pick[tr_y] = best  # None: no SR cell with >= 5 first fires on the training year -> «SR n/a», no Q2 verdict for that test year (FIX 7)
    W.append("SR picked on the training year (W frames, precision of the first fire): " +
             " · ".join((f"train {k}: k {v[0][0]}, s {v[0][1]} ({100 * v[1]:.1f} %, {v[2]} fires)" if v else f"train {k}: SR n/a (no cell with ≥ 5 fires)")
                        for k, v in pick.items()) + "\n")
    W.append("Fable 968-B: AUC split by the window format (exact = snapshot-anchored, warm = replayed from an empty book; 500 draws).\n")
    W.append("| set | part | AUC 2025 [CI] | AUC 2026 [CI] | precision 2025 [CI] · fires · SR | precision 2026 [CI] · fires · SR | 2025 exact / warm | "
             "2026 exact / warm |\n|---|---|---|---|---|---|---|---|")
    exv = F.exact[gv]
    fires_out = {}
    diag = {}
    gaps = []  # PS amendment 2 item 13: training-year (in-sample) vs test-year AUC per set
    store = {}  # speed item 3: raw scores + θ for q2b
    crow = np.flatnonzero((~F.bad) & (P_norm >= 1) & (dist >= -3 - 1e-6))  # the causal frame set of q2b / cells.py (amendment 7 critic FIX 1)
    fyc = fy[crow]
    os.makedirs(f"{outd}/q2-models", exist_ok=True)
    for st in ["SR"] + sets:
        p = np.full(len(rows), np.nan)
        thq, thm = {}, {}
        if st == "SR":
            for te_y, tr_y in (("2025", "2026"), ("2026", "2025")):
                if pick[tr_y] is None:
                    continue
                k = pick[tr_y][0][0]
                m = fyv == te_y
                p[m] = sr_score[k][m]
        else:
            c = F.cols(st)
            for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
                tr = np.flatnonzero(fyv == tr_y)  # ALL training frames (critic FIX 5: the TK-954 1/4 negative subsample is not in the prereg)
                b, th, inner = L.fit(F.X[rows[tr]][:, c], yv[tr], tv[tr], qs=(2,), child_of="pos", raw=True)  # FIX 25: θ on the raw margin
                te = fyv == te_y
                p[te] = b.predict(F.X[rows[te]][:, c], raw_score=True)  # float64 raw margin, never a probability (FIX 25 a)
                thq[te_y] = th[2]
                gaps.append((st, tr_y, te_y, L.auc(yv[tr], b.predict(F.X[rows[tr]][:, c], raw_score=True)), L.auc(yv[te], p[te])))
                if st in MAIN_SETS:  # speed item 3: causal-frame scores (cells.py reads q2-scores.npz) + the model for the cause table of q2b
                    pc = store.setdefault(f"{st}|causal", np.full(len(crow), np.nan))
                    tc = np.flatnonzero(fyc == te_y)
                    for a0 in range(0, len(tc), 500_000):
                        pc[tc[a0:a0 + 500_000]] = b.predict(F.X[crow[tc[a0:a0 + 500_000]]][:, c], raw_score=True)
                    b.save_model(f"{outd}/q2-models/{st}_{tr_y}.txt")
                if pick[tr_y] is None:
                    thm[te_y] = None
                    continue
                # θ matched to SR's fire rate on the training year's inner hold-out (the last 25 % of training frames by time), FIX 31 (U7): scored by the
                # INNER model (75 % of the training rows), which has not seen these rows — the full model's in-sample scores sit higher
                ho = tr[L.holdout_idx(tv[tr])]
                ph = inner.predict(F.X[rows[ho]][:, c], raw_score=True)
                key = pick[tr_y][0]
                n_sr = len(first_fires(sr[key][ho] & wv[ho], gv[ho], tv[ho]))
                hw = wv[ho]
                gmax = {}
                for g_, v_ in zip(gv[ho][hw].tolist(), ph[hw].tolist()):
                    if v_ > gmax.get(g_, -np.inf):  # raw margins can be negative: the start must be −∞, not −1
                        gmax[g_] = v_
                gs = np.sort(np.array(list(gmax.values())))[::-1]
                nf = max(1, n_sr)
                thm[te_y] = float(gs[min(nf, len(gs)) - 1]) if len(gs) else np.inf  # no scored setup on the hold-out: nothing fires
                diag[(st, te_y)] = dict(sr_fires_ho=n_sr, model_fires_ho=len(first_fires((ph >= thm[te_y]) & hw, gv[ho], tv[ho])))
        for part in ("W", "W+"):
            pm = wv if part == "W" else ~wv
            cells = []
            for yy in ("2025", "2026"):
                m = pm & (fyv == yy)
                a = L.auc(yv[m], p[m])
                lo, hi = L.Boot(yv[m], p[m], gv[m]).ci()  # 2 000 draws for every set (FIX 6)
                cells.append(f"{L.f3(a)} [{L.f3(lo)}; {L.f3(hi)}]")
                pk = pick["2026" if yy == "2025" else "2025"]
                if pk is None:
                    cells.append("SR n/a")
                    continue
                ff = first_fires(sr[pk[0]] & m, gv, tv) if st == "SR" else first_fires(m & (p >= thm[yy]), gv, tv)
                pr, n = precision(ff, teat)
                plo, phi = boot_prec(ff, teat)
                cells.append(f"{100 * pr:.1f} % [{100 * plo:.1f}; {100 * phi:.1f}] · {n}")
            sp = [L.xw(yv, p, gv, pm & (fyv == yy), exv) for yy in ("2025", "2026")]
            W.append(f"| {st} | {part} | {cells[0]} | {cells[2]} | {cells[1]} | {cells[3]} | {sp[0]} | {sp[1]} |")
        if st != "SR":
            store[f"{st}|pos"] = p
            for yy in ("2025", "2026"):
                store[f"thq|{st}|{yy}"] = np.array(thq[yy])
                store[f"thm|{st}|{yy}"] = np.array(np.nan if thm.get(yy) is None else thm[yy])
        # engine fires: trades only, after the signal, q 2 % (θ of the training hold-out) for T / N / A
        if st in ("T", "N", "A"):
            for yy in ("2025", "2026"):
                m = (fyv == yy) & (tv > t_s[gv])
                fires_out[(st, "all", yy)] = first_fires(m & (p >= thq[yy]), gv, tv)
                fires_out[(st, "W", yy)] = first_fires(m & wv & (p >= thq[yy]), gv, tv)
    W.append("\nFires of the engine eat cells 61…66 (first frame after the signal at θ q 2 % of the inner hold-out, raw margin): fired setups of the setups "
             "with an eat frame after the signal — a share far above 2 % = the test-year scores sit above the training-year range (FIX 25):\n")
    W.append("| set | part | 2025 | 2026 |\n|---|---|---|---|")
    for st in ("T", "N", "A"):
        for part in ("W", "all"):
            cc = []
            for yy in ("2025", "2026"):
                mm = (fyv == yy) & (tv > t_s[gv]) & (wv if part == "W" else np.ones(len(gv), bool))
                n_ = len({int(g) for g in gv[mm]})
                f_ = len(fires_out[(st, part, yy)])
                cc.append(f"{f_} of {n_} = {100 * f_ / max(n_, 1):.1f} %")
            W.append(f"| {st} | {part} | {cc[0]} | {cc[1]} |")
    W.append("\nTraining-year vs test-year AUC per set (all eat frames, W ∪ W+; min leaf = max(15, 1 % of positive rows), PS amendment 2 item 13):\n")
    W.append("| set | train → test | AUC train (in-sample) | AUC test | gap |\n|---|---|---|---|---|")
    for st, tr_y, te_y, a_tr, a_te in gaps:
        W.append(f"| {st} | {tr_y} → {te_y} | {L.f3(a_tr)} | {L.f3(a_te)} | {L.f3(a_tr - a_te)} |")
    for key, f in sr.items():
        for yy in ("2025", "2026"):
            m = (fyv == yy) & (tv > t_s[gv])
            fires_out[(("SR",) + key, "all", yy)] = first_fires(f & m, gv, tv)
    # SR fires over ALL good frames after the signal (not only eat frames) for the stall rule: any approach with sells at L
    stall = {}
    allr = np.flatnonzero(~F.bad & (tau > t_s[s]))
    d_all, s_all = dist[allr], sL3[allr]
    for k in KS:
        f = (d_all <= k + 1e-6) & (s_all >= 0.1)
        stall[k] = first_fires(f, s[allr], tau[allr])
    # mid per frame after the signal for the adverse-move cut: first frame with mid ≥ the signal-frame mid + d bps
    sp = F.X[:, ix["spread_bps"]].astype(float)
    mid = bb * (1 + sp / 2e4)
    adverse = {}
    for j, r in enumerate(S):
        if r["ev"] != "trade":
            continue
        k0 = F.at(j, r["t"])
        if k0 < 0 or not np.isfinite(mid[k0]):
            continue
        rr = F.rows(j)
        rr = rr[(tau[rr] > r["t"]) & ~F.bad[rr]]
        for dbps in (10, 20, 30):
            hit = rr[mid[rr] >= mid[k0] * (1 + dbps / 1e4)]
            if len(hit):
                adverse[(j, dbps)] = int(tau[hit[0]])
    np.savez_compressed(f"{outd}/q2-scores.npz", rows=rows, rows_causal=crow, **store)
    open(f"{outd}/q2.md", "w").write("\n".join(W) + "\n")
    res = dict(fires=fires_out, stall=stall, adverse=adverse, pick=pick, diag=diag)
    pickle.dump(res, open(f"{outd}/q2-fires.pkl", "wb"))
    print("q2 done", flush=True)
    return res


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
