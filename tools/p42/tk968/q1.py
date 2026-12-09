#!/usr/bin/env python3
"""TK-968 Q1 (PS-1267 + PS-1268): do pressure families / the 24 TK-935 shapes separate stops, small minuses and wins — before the signal, at
the signal (= the entry: entry − signal is milliseconds), after the entry? Trades only for outcomes; the shapes table counts every setup.

  python3 q1.py <feat out dir> <out dir>

Out: q1.md (tables), q1-fires.pkl (per trade: skip scores at the signal per set × label with θ; stop-coming first fires per set × range × q).

Two passes (re-validation R1, live critic ruling): env TK968_Q1_PASS
  fires  the decision fits only — Q1c signal fits for sets N, A (labels stop / loss, no wu_min), Q1d fits for sets T, N, A (stop / small × W / WW);
         no CIs, no single(), no shapes, no wu control -> q1-scores.npz (the frame-level scores, the in-sample scores and the θ of every Q1d fit, with
         a frame-set hash and an array digest each) and then q1-fires.pkl (both written atomically, the pickle last). The pickle is what the engine
         cells (cells.py, adv_eq.py, ...) read.
  desc   everything else (all sets, CIs, single features, shapes, wu control + the paired AUC difference) -> q1.md. The N / A trade scores come from
         the pickle and the Q1d scores / θ of sets T, N, A from q1-scores.npz — LOADED, never refitted (a multi-thread LightGBM fit of ≥ 200 k frames is
         not bit-reproducible: two identical 4-thread fits differ by 5e-14 on 57 % of the frames, detcheck.py); the CIs and tables run on them. The
         files are verified (frame-set hash of the trade list + frame indices, a digest of every array) and the fires re-derived from the stored
         scores must equal the pickle's; not equal / hash mismatch / no sidecar (refit) -> a label on the tables, the fires pass decides, the files
         are never rewritten by this pass.
  unset  both in one process (fires first, then desc).
  path   amendment 14 (R6, q1path.py): the 3 minutes before the signal as a path (mean · slope · share above the own median per feature), sets N / A, trade
         level, cross-year and warm → warm, beside the current features -> q1-path.md. Touches no pickle and no sidecar.
  price  the trade-level price baseline (the trade's own adverse move at + 60 s and + 3 min, the 14b definition) beside the Q1c e60 / e180 models per label and test
         year with setup-bootstrap CIs and the paired model − price CI -> q1-price.md (q1path.run_price); nothing else is refitted, no pickle / sidecar is touched.
TK968_Q1D_ONLY=<tag> (Q1d alone -> q1d-<tag>.md) and TK968_Q1C_ONLY are unchanged.
"""
import collections
import hashlib
import json
import os
import pickle
import sys

import numpy as np

import lib968 as L

PRE, POST = 180_000, 180_000
CONTR = (("stop vs rest", lambda o: o == "stop", lambda o: True), ("small vs win", lambda o: o == "loss", lambda o: o != "stop"),
         ("stop vs small", lambda o: o == "stop", lambda o: o != "win"))
MAIN_SETS = ("T", "N", "A", "A-liq")
FIRE_SETS = ("T", "N", "A")  # Q1d fires read by cells.py (N, A), adv_eq.py (T, N, A), cells3.py / tight_stop.py (N, A)
SKIP_SETS = ("N", "A")  # Q1c signal scores read by cells.py / money.py / q3b.py


def moments(F, T):
    """per trade the feature rows: sig (value at the signal), pre / pre_min (max / min over [t − 3 min, t)), e60, e180 (NaN when closed by
    then), post_max / post_min (max / min over (t, t + 3 min], trades still open at t + 3 min only — no stop move inside by construction;
    critic FIX 4, PS amendment 2)."""
    nF = F.X.shape[1]
    M = {k: np.full((len(T), nF), np.nan, np.float32) for k in ("sig", "pre", "pre_min", "e60", "e180", "post_max", "post_min")}
    for a, j in enumerate(T):
        r = F.S[j]
        t = r["t"]
        k = F.at(j, t)
        if k >= 0:
            M["sig"][a] = F.X[k]
        rr = F.rows(j)
        pm = rr[(F.tau[rr] >= t - PRE) & (F.tau[rr] < t) & ~F.bad[rr]]
        if len(pm):
            with np.errstate(all="ignore"):
                M["pre"][a] = np.nanmax(F.X[pm], 0)
                M["pre_min"][a] = np.nanmin(F.X[pm], 0)
        if r["exit"] and r["exit"] > t + POST:
            po = rr[(F.tau[rr] > t) & (F.tau[rr] <= t + POST) & ~F.bad[rr]]
            if len(po):
                with np.errstate(all="ignore"):
                    M["post_max"][a] = np.nanmax(F.X[po], 0)
                    M["post_min"][a] = np.nanmin(F.X[po], 0)
        for nm, dt in (("e60", 60_000), ("e180", 180_000)):
            if r["exit"] and r["exit"] > t + dt:
                k = F.at(j, t + dt)
                if k >= 0:
                    M[nm][a] = F.X[k]
    return M


def rank_auc_matrix(Y, Xm):
    """AUC of every column of Xm against EACH row of the label matrix Y (D × n, 0 / 1 floats) = `lib968.auc(Y[d], Xm[:, c])` for all d, c, bit for bit
    (speed item 2): the column is ranked once (np.unique, average ranks), then U = Σ_pos rank − n1 (n1 + 1) / 2 for all D labelings in one matrix product.
    Every number is an integer or a half-integer far below 2^53 (n ≤ a few thousand trades), so the sums are exact in any order (BLAS included) and the
    quotient U / (n1 · n0) is the same IEEE division as in `auc`. Non-finite values drop out per column, as in `auc`; no positive or no negative -> NaN."""
    D = Y.shape[0]
    out = np.full((D, Xm.shape[1]), np.nan)
    for c in range(Xm.shape[1]):
        col = Xm[:, c]
        ok = np.isfinite(col)
        if not ok.any():
            continue
        Yc, pc = (Y, col) if ok.all() else (Y[:, ok], col[ok])
        u, inv = np.unique(pc, return_inverse=True)
        cnt = np.bincount(inv)
        avg = (np.cumsum(cnt) - (cnt - 1) / 2.0)[inv]  # average rank (1-based), ties share it
        n1 = Yc.sum(1)
        n0 = len(pc) - n1
        U = Yc @ avg - n1 * (n1 + 1) / 2.0
        with np.errstate(invalid="ignore", divide="ignore"):
            a = U / (n1 * n0)
        a[(n1 == 0) | (n0 == 0)] = np.nan
        out[:, c] = a
    return out


def null_counts(A, X, rng, draws=200):
    """per draw (outcomes shuffled within year, the same RNG calls in the same order as the loop of the first version: draws outer, years inner) the
    number of features that «separate» in both years (|AUC − 0,5| ≥ 0,10 in both, same sign) -> list of ints."""
    Ysh = {y: np.empty((draws, len(A[y][1]))) for y in ("2025", "2026")}
    for d in range(draws):
        for y in ("2025", "2026"):
            Ysh[y][d] = rng.permutation(A[y][1])
    aa = {y: rank_auc_matrix(Ysh[y], X[A[y][0]]) for y in ("2025", "2026")}
    sep = (np.abs(aa["2025"] - 0.5) >= 0.1) & (np.abs(aa["2026"] - 0.5) >= 0.1) & (np.sign(aa["2025"] - 0.5) == np.sign(aa["2026"] - 0.5))
    return [int(v) for v in sep.sum(1)]


def single(F, T, M, W):
    exT = F.exact[T]
    out = [o for o in (F.S[j]["out"] for j in T)]
    out = np.array(out)
    yr = np.array([F.S[j]["yr"] for j in T])
    rng = np.random.default_rng(968)
    res = {}
    for mom, X in M.items():
        for cn, pos, keep in CONTR:
            A = {}
            for y in ("2025", "2026"):
                m = (yr == y) & np.array([keep(o) for o in out]) & np.isfinite(X).any(1)
                yy = np.array([pos(o) for o in out[m]])
                A[y] = (m, yy, np.array([L.auc(yy, X[m, c]) for c in range(X.shape[1])]))
            sep = (np.abs(A["2025"][2] - 0.5) >= 0.1) & (np.abs(A["2026"][2] - 0.5) >= 0.1) & (np.sign(A["2025"][2] - 0.5) == np.sign(A["2026"][2] - 0.5))
            # null: outcomes shuffled within year (200 draws) -> separating features by chance (rank once per column, speed item 2)
            nul = null_counts(A, X, rng)
            res[(mom, cn)] = dict(A={y: A[y][2] for y in A}, n={y: (int(A[y][0].sum()), int(A[y][1].sum())) for y in A}, sep=np.flatnonzero(sep),
                                  null=(float(np.mean(nul)), float(np.percentile(nul, 95))))
    # CIs for the 12 strongest (by min |AUC − 0,5| over years) per moment × contrast
    W.append("\n## Q1a — single features (trades; AUC per year with setup-bootstrap 95 % CI; separating = |AUC − 0,5| ≥ 0,10 both years, same sign)\n")
    W.append("Moments: sig = value at the signal (= the entry), pre / pre_min = max / min over [signal − 3 min, signal), e60 / e180 = value at entry "
             "+ 60 s / + 3 min, post_max / post_min = max / min over (signal, signal + 3 min] (e60 / e180 / post: trades still open then). "
             "Null = outcomes shuffled within year, 200 draws.\n")
    W.append("| moment | contrast | n 2025 (pos) | n 2026 (pos) | separating | null mean · p95 |\n|---|---|---|---|---|---|")
    for (mom, cn), r in res.items():
        W.append(f"| {mom} | {cn} | {r['n']['2025'][0]} ({r['n']['2025'][1]}) | {r['n']['2026'][0]} ({r['n']['2026'][1]}) | {len(r['sep'])} | "
                 f"{r['null'][0]:.1f} · {r['null'][1]:.0f} |")
    for (mom, cn), r in res.items():
        a25, a26 = r["A"]["2025"], r["A"]["2026"]
        strength = np.minimum(np.abs(a25 - 0.5), np.abs(a26 - 0.5)) * (np.sign(a25 - 0.5) == np.sign(a26 - 0.5))
        top = [c for c in np.argsort(-np.nan_to_num(strength)) if np.isfinite(strength[c])][:8]
        W.append(f"\n### {mom} · {cn} — top 8 by the weaker year\n\n| feature | family | AUC 2025 [CI] | AUC 2026 [CI] | 2025 exact / warm | "
                 f"2026 exact / warm |\n|---|---|---|---|---|---|")
        X = M[mom]
        for c in top:
            cis = []
            for y in ("2025", "2026"):
                m = (yr == y) & np.array([dict((n, k) for n, _, k in CONTR)[cn](o) for o in out]) & np.isfinite(X).any(1)
                yy = np.array([dict((n, p) for n, p, _ in CONTR)[cn](o) for o in out[m]])
                lo, hi = L.Boot(yy, X[m, c], np.arange(m.sum())).ci()
                cis.append(f"{L.f3(r['A'][y][c])} [{L.f3(lo)}; {L.f3(hi)}]")
            sp = []
            for y in ("2025", "2026"):  # Fable 968-B: exact vs warm
                m = (yr == y) & np.array([dict((n, k) for n, _, k in CONTR)[cn](o) for o in out]) & np.isfinite(X).any(1)
                yy = np.array([dict((n, p) for n, p, _ in CONTR)[cn](o) for o in out])
                sp.append(L.xw(yy & m, np.where(m, X[:, c], np.nan), np.arange(len(T)), m, exT))
            W.append(f"| {F.names[c]} | {F.fam[F.names[c]]} | {cis[0]} | {cis[1]} | {sp[0]} | {sp[1]} |")
    return res


def shapes_table(F, W):
    cls = lambda r: {"win": "win", "loss": "small", "stop": "stop"}.get(r["out"], r["ev"])  # noqa: E731
    order = ["win", "small", "stop", "touch", "nofill"]
    W.append("\n## Q1b — the 24 TK-935 shapes at the signal and seen in [signal − 3 min, signal) (all setups; n (expected) by class; stops % vs trades %)\n")
    cu = F.cuts
    nsh = len(L.SHAPES)
    ks = [k for k in (F.at(j, r["t"]) for j, r in enumerate(F.S)) if k >= 0]
    fix = L.Frames._flags(F.X[ks, :-nsh], F.names[:-nsh], None)
    line = []
    for nm in ("S9", "S10", "S18"):
        c_ = L.SHAPES.index(nm)
        line.append(f"{nm} at the signal {int(np.nansum(F.X[ks, -nsh + c_] >= 0.5))} (TK-935 fixed cuts {int(np.nansum(fix[:, c_] >= 0.5))})")
    W.append(f"Cuts (TK-935 rule recomputed on these setups, PS amendment 2): blinking bids ≥ {cu['blink_bids']:.4f} (TK-935 0,0357), blinking asks ≥ "
             f"{cu['blink_asks']:.4f} (0,0440), quiet tape ≤ {cu['quiet']:.1f} (36,2). " + " · ".join(line) + f" of {len(ks)} setups.\n")
    for when in ("at", "seen"):
        for y in ("2025", "2026"):
            J = [j for j, r in enumerate(F.S) if r["yr"] == y]
            flags = np.full((len(J), len(L.SHAPES)), np.nan)
            for a, j in enumerate(J):
                r = F.S[j]
                if when == "at":
                    k = F.at(j, r["t"])
                    if k >= 0:
                        flags[a] = F.X[k, -len(L.SHAPES):]
                else:
                    rr = F.rows(j)
                    pm = rr[(F.tau[rr] >= r["t"] - PRE) & (F.tau[rr] < r["t"]) & ~F.bad[rr]]
                    if len(pm):
                        with np.errstate(all="ignore"):
                            flags[a] = np.nanmax(F.X[pm, -len(L.SHAPES):], 0)
            c = np.array([cls(F.S[j]) for j in J])
            pnl = np.array([float(F.S[j]["pnl"]) * 5 if F.S[j]["pnl"] not in (None, "") else 0.0 for j in J])
            W.append(f"\n### {'at the signal' if when == 'at' else 'seen before the signal'} · {y} — classes: " +
                     " · ".join(f"{k} {int((c == k).sum())}" for k in order) + "\n")
            W.append("| shape | n | " + " | ".join(order) + " | stops % vs trades % | stops $ cut |\n|---|---|" + "---|" * len(order) + "---|---|")
            trades = np.isin(c, ["win", "small", "stop"])
            for s, nm in enumerate(L.SHAPES):
                f = flags[:, s] >= 0.5
                ok = np.isfinite(flags[:, s])
                n = int(f.sum())
                cells = []
                for k in order:
                    sh = (c[ok] == k).mean() if ok.any() else 0
                    cells.append(f"{int((f & (c == k)).sum())} ({n * sh:.1f})")
                st = (c == "stop") & ok
                stp = 100 * (f & st).sum() / max(st.sum(), 1)
                trp = 100 * (f & trades & ok).sum() / max((trades & ok).sum(), 1)
                W.append(f"| {nm} {L.SHAPE_NAMES[nm]} | {n} | " + " | ".join(cells) + f" | {stp:.0f} vs {trp:.0f} | {pnl[f & (c == 'stop')].sum():+.0f} |")


def xmom(F, T, M, mom):
    if mom == "sig":
        return np.hstack([M["sig"], M["pre"]])
    return M[mom]


def cross_fit(Xs, y, t, yr, have):
    """cross-year trade fit WITHOUT the warm-up age (T4: the decision scores): train one year -> predict the other. -> (p, {test year: {q: θ}}).
    One code path for the fires pass and the descriptive pass (the bit-equal assert compares their outputs)."""
    p = np.full(len(y), np.nan)
    th = {}
    for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
        tr = have & (yr == tr_y)
        te = have & (yr == te_y)
        if y[tr].sum() < 5:
            continue
        b, thq, _ = L.fit(Xs[tr], y[tr], t[tr], qs=(5, 10, 20))
        p[te] = b.predict(Xs[te])
        th[te_y] = thq
    return p, th


def trade_labels(F, T):
    return (np.array([F.S[j]["out"] for j in T]), np.array([F.S[j]["yr"] for j in T]), np.array([F.S[j]["t"] for j in T], np.int64),
            np.array([F.S[j]["mo"] for j in T]))


def skip_scores(F, T, M):
    """the fires pass, Q1c: signal-moment scores of the sets N / A for the labels stop / loss (cells 1–12): {(lab, st): dict(p, th)}."""
    out, yr, t, _ = trade_labels(F, T)
    X = xmom(F, T, M, "sig")
    have = np.isfinite(X).any(1)
    nF = F.X.shape[1]
    scores = {}
    for lab in ("stop", "loss"):
        y = (out == "stop") if lab == "stop" else (out != "win")
        for st in SKIP_SETS:
            c = F.cols(st)
            p, th = cross_fit(X[:, c + [nF + i for i in c]], y, t, yr, have)
            scores[(lab, st)] = dict(p=p, th=th)
    return scores


def wu_rule(y, p, pw, yr, have):
    """critic amendment-12 PASS, Fable T4: the paired setup-level bootstrap CI of AUC(with wu_min) − AUC(without) on the SAME setups, per test year;
    «the AUC falls without wu» = the difference > 0 and its CI excludes 0 in a year -> the set reads «не ясно: данные». -> ([cell text per year], flag)."""
    cells, flag = [], False
    for yy in ("2025", "2026"):
        m = have & (yr == yy) & np.isfinite(p) & np.isfinite(pw)
        d, lo, hi, n = L.paired_diff_ci(y[m], p[m], pw[m], np.arange(int(m.sum())))
        cells.append(f"{L.f3(d)} [{L.f3(lo)}; {L.f3(hi)}] · {n}")
        flag |= bool(np.isfinite(d) and d > 0 and np.isfinite(lo) and lo > 0)
    return cells, flag


def models(F, T, M, W, skip_ref=None):
    """cross-year trade models at the signal (value + pre max) and at e60; labels stop / loss; sets: main + T + each family.
    skip_ref = the `skip` scores of the fires pass (q1-fires.pkl): the sig · N / A models are LOADED from it, not refitted (R1)."""
    out, yr, t, mo = trade_labels(F, T)
    sets = list(MAIN_SETS) + [f"T+{f}" for f in F.families()]
    nF = F.X.shape[1]
    res, scores = {}, {}
    W.append("\n## Q1c — trade models, cross-year (train one year → predict the other); AUC with setup-bootstrap 95 % CI; beside: pooled month-blocked CV\n")
    W.append("Decision models (the scores of the skip / boost cells) are fitted WITHOUT the warm-up age (Fable third pass T4, critic: the live book is "
             "snapshot-anchored, the age is not deployable). Beside (Fable 968-B control): the same fit WITH the warm-up age at the signal (minutes since "
             "the replay start / last chain break) — its AUC and «wu gain %» = the age's share of the total split gain (mean of the two cross-year fits; "
             "high = the model reads the data format). AUC split by the window format of the decision model: exact = snapshot-anchored, warm = "
             "replayed from an empty book.\n")
    W.append("The decision rule of the control (critic amendment-12 PASS, T4): per set · moment · label the paired setup-level bootstrap (2 000 draws, the same "
             "setups in both fits) of AUC(with wu) − AUC(without wu), per test year; if the AUC falls without wu (difference > 0) and its CI excludes 0 in a year, "
             "the set reads «не ясно: данные» — applied by the code in the «reading» column.\n")
    W.append("| moment | label | set | AUC 2025 [CI] (model on 2026) | AUC 2026 [CI] (model on 2025) | pooled CV AUC [CI] | with wu: AUC 2025 / 2026 · "
             "wu gain % | wu − no wu 2025 [CI] · n / 2026 [CI] · n | reading | 2025 exact / warm | 2026 exact / warm |\n|---|---|---|---|---|---|---|---|---|---|---|")
    exT = F.exact[T]
    wuT = F.wu[T].reshape(-1, 1).astype(np.float32)
    for mom in ("sig", "e60"):
        X = xmom(F, T, M, mom)
        have = np.isfinite(X).any(1)
        for lab in ("stop", "loss"):
            y = (out == "stop") if lab == "stop" else (out != "win")
            for st in sets:
                c = F.cols(st)
                cc = c + [nF + i for i in c] if mom == "sig" else c
                Xs = X[:, cc]
                Xw = np.hstack([Xs, wuT])
                if skip_ref and mom == "sig" and st in SKIP_SETS and (lab, st) in skip_ref:
                    p, th = skip_ref[(lab, st)]["p"], skip_ref[(lab, st)]["th"]
                else:
                    p, th = cross_fit(Xs, y, t, yr, have)
                pw = np.full(len(T), np.nan)
                wg = []
                for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
                    tr = have & (yr == tr_y)
                    te = have & (yr == te_y)
                    if y[tr].sum() < 5:
                        continue
                    bw, _, _ = L.fit(Xw[tr], y[tr], t[tr], qs=(5,), theta=False)  # beside: the warm-up age as a control (968-B)
                    gi = bw.feature_importance("gain")
                    wg.append(100 * gi[-1] / max(gi.sum(), 1e-12))
                    pw[te] = bw.predict(Xw[te])
                cell = []
                for yy in ("2025", "2026"):
                    m = have & (yr == yy) & np.isfinite(p)
                    a = L.auc(y[m], p[m])
                    lo, hi = L.Boot(y[m], p[m], np.arange(m.sum())).ci()  # every set (PS amendment 2 item 6)
                    cell.append(f"{L.f3(a)} [{L.f3(lo)}; {L.f3(hi)}]")
                pooled = ""
                if st in ("N", "A") and mom == "sig":
                    pp = np.full(len(T), np.nan)
                    for m_ in sorted(set(mo[have])):
                        te = have & (mo == m_)
                        tr = have & (mo != m_)
                        b, _, _ = L.fit(Xs[tr], y[tr], t[tr], qs=(5,), theta=False)
                        pp[te] = b.predict(Xs[te])
                    m = have & np.isfinite(pp)
                    lo, hi = L.Boot(y[m], pp[m], np.arange(m.sum())).ci()
                    pooled = f"{L.f3(L.auc(y[m], pp[m]))} [{L.f3(lo)}; {L.f3(hi)}]"
                sp = [L.xw(y, p, np.arange(len(T)), have & (yr == yy), exT) for yy in ("2025", "2026")]
                aw = " / ".join(L.f3(L.auc(y[m_w], pw[m_w])) for m_w in (have & (yr == yy) & np.isfinite(pw) for yy in ("2025", "2026")))
                dc, unclear = wu_rule(y, p, pw, yr, have)
                W.append(f"| {mom} | {lab} | {st} | {cell[0]} | {cell[1]} | {pooled} | {aw} · {np.mean(wg) if wg else np.nan:.1f} | {dc[0]} / {dc[1]} | "
                         f"{'не ясно: данные' if unclear else '—'} | {sp[0]} | {sp[1]} |")
                res[(mom, lab, st)] = dict(p=p, th=th, unclear=unclear)
                if mom == "sig" and st in SKIP_SETS:
                    scores[(lab, st)] = dict(p=p, th=th)
    return res, scores


def coming_frames(F, T):
    """the frames of the stop-coming models: per trade the good frames after the entry and before the exit (R), their trade index (A)."""
    out = np.array([F.S[j]["out"] for j in T])
    yr = np.array([F.S[j]["yr"] for j in T])
    R, A = [], []
    for a, j in enumerate(T):
        r = F.S[j]
        rr = F.rows(j)
        ok = (F.tau[rr] > r["t"]) & (F.tau[rr] + 4 < (r["exit"] or 0)) & ~F.bad[rr]
        R.append(rr[ok])
        A.append(np.full(ok.sum(), a))
    R, A = np.concatenate(R), np.concatenate(A)
    return dict(out=out, yr=yr, R=R, A=A, fo=out[A], fy=yr[A], exF=F.exact[np.array(T)[A]],
                inW=F.tau[R] <= np.array([F.S[T[a]]["t"] for a in A]) + POST)


def coming_fit(F, D, y, trn_pop, sel, st, gaps=None, key=None, rec=None, saved=None):
    """cross-year frame model of the set st (all training frames of the year, min leaf on the positives) -> (p over the frames, {test year: θ}).
    gaps (a list) gets the in-sample vs test AUC rows of the descriptive pass. rec (a dict, the fires pass) keeps the fit: rec[key] = scores of the test
    frames p, scores of the training frames pin (the in-sample side of the gap table), θ. saved (a dict, the descriptive pass) = the fires pass's rec
    loaded from q1-scores.npz: a key found there is NOT refitted. One code path for the fires pass and the descriptive pass."""
    R, fy = D["R"], D["fy"]
    if saved is not None and key in saved:
        sv = saved[key]
        if gaps is not None:
            for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
                trn = np.flatnonzero(sel & trn_pop & (fy == tr_y))
                ta = sel & (fy == te_y) & trn_pop
                gaps.append((st, tr_y, te_y, L.auc(y[trn], sv["pin"][trn]), L.auc(y[ta], sv["p"][ta])))
        return sv["p"], sv["th"]
    p = np.full(len(R), np.nan)
    pin = np.full(len(R), np.nan)
    th = {}
    c = F.cols(st)
    for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
        trn = np.flatnonzero(sel & trn_pop & (fy == tr_y))
        te = sel & (fy == te_y)
        b, thq, _ = L.fit(F.X[R[trn]][:, c], y[trn], F.tau[R[trn]], child_of="pos")
        p[te] = b.predict(F.X[R[te]][:, c])
        th[te_y] = thq
        if gaps is not None or rec is not None:
            pin[trn] = b.predict(F.X[R[trn]][:, c])
        if gaps is not None:
            ta = te & trn_pop
            gaps.append((st, tr_y, te_y, L.auc(y[trn], pin[trn]), L.auc(y[ta], p[ta])))
    if rec is not None:
        rec[key] = dict(p=p, pin=pin, th=th)
    return p, th


def frame_hash(F, T, D):
    """identity of the frame set a stored fit belongs to: the trade list (symbol, signal) and the frame indices R / their trade index A."""
    h = hashlib.sha256()
    h.update(repr([(F.S[j]["sym"], int(F.S[j]["t"])) for j in T]).encode())
    h.update(np.ascontiguousarray(D["R"]).tobytes())
    h.update(np.ascontiguousarray(D["A"]).tobytes())
    return h.hexdigest()


def digest(a):
    return hashlib.sha256(np.ascontiguousarray(a).tobytes()).hexdigest()


def write_scores(path, rec, fh):
    """q1-scores.npz: per fit key (lab, range, set) the test-frame scores, the training-frame scores and θ[test year][q 2 / 5 / 10] as float64, plus the frame-set
    hash and a digest of every array; atomic."""
    arrs = {}
    for (lab, rng_, st), v in rec.items():
        nm = f"{lab}|{rng_}|{st}"
        arrs[f"p|{nm}"], arrs[f"pin|{nm}"] = v["p"], v["pin"]
        arrs[f"th|{nm}"] = np.array([[v["th"][yy][q] for q in (2, 5, 10)] for yy in ("2025", "2026")])
    tmp = path + ".tmp"
    with open(tmp, "wb") as fo:
        np.savez_compressed(fo, meta=np.array(fh), digests=np.array(json.dumps({k: digest(a) for k, a in arrs.items()})), **arrs)
    os.replace(tmp, path)


def load_scores(path, fh):
    """-> (saved {key: dict(p, pin, th)}, note). saved None when the file is absent, belongs to other frames or an array does not match its digest."""
    if not os.path.exists(path):
        return None, "no q1-scores.npz"
    z = np.load(path, allow_pickle=False)
    if str(z["meta"]) != fh:
        return None, "q1-scores.npz belongs to another trade list / frame set (hash differs)"
    dg = json.loads(str(z["digests"]))
    arrs = {k: z[k] for k in z.files if k not in ("meta", "digests")}
    bad = [k for k, a in arrs.items() if dg.get(k) != digest(a)] + [k for k in dg if k not in arrs]
    if bad:
        return None, f"q1-scores.npz: {len(bad)} arrays fail their digest (first: {bad[0]})"
    saved = {}
    for k in arrs:
        if k.startswith("p|"):
            lab, rng_, st = k[2:].split("|")
            t = arrs[f"th|{lab}|{rng_}|{st}"]
            saved[(lab, rng_, st)] = dict(p=arrs[k], pin=arrs[f"pin|{lab}|{rng_}|{st}"],
                                          th={yy: {q: float(t[i, j]) for j, q in enumerate((2, 5, 10))} for i, yy in enumerate(("2025", "2026"))})
    return saved, "ok"


def first_fires_q(F, D, ma, p, th_q):
    """first fire per trade at the score threshold: {trade index: τ}."""
    first = {}
    for i in np.flatnonzero(ma & (p >= th_q)):
        a_ = int(D["A"][i])
        if a_ not in first or F.tau[D["R"][i]] < first[a_]:
            first[a_] = int(F.tau[D["R"][i]])
    return first


def coming_labels(D, lab):
    y = D["fo"] == "stop" if lab == "stop" else D["fo"] == "loss"
    trn_pop = np.ones(len(D["R"]), bool) if lab == "stop" else D["fo"] != "stop"
    return y, trn_pop


def stop_fires(F, T, sets=FIRE_SETS, D=None, rec=None):
    """the fires pass, Q1d: {(lab, range, set, q, year): {trade index: first fire τ}} for the sets of the engine cells; no CIs, no tables.
    rec (a dict) collects every fit for q1-scores.npz."""
    D = D or coming_frames(F, T)
    fires = {}
    for lab in ("stop", "small"):
        y, trn_pop = coming_labels(D, lab)
        for rng_ in ("W", "WW"):
            sel = D["inW"] if rng_ == "W" else np.ones(len(D["R"]), bool)
            for st in sets:
                p, th = coming_fit(F, D, y, trn_pop, sel, st, key=(lab, rng_, st), rec=rec)
                for yy in ("2025", "2026"):
                    ma = sel & (D["fy"] == yy)
                    for q in (2, 5, 10):
                        fires[(lab, rng_, st, q, yy)] = first_fires_q(F, D, ma, p, th[yy][q])
    return fires


def stop_coming(F, T, W, sets=None, D=None, saved=None):
    """per frame after the entry, cross-year; frames W = (t, t + 3 min], WW = (t, exit]. Labels: stop = the trade ends in a stop (all trades'
    frames); small = the trade ends in a small minus, trained on the frames of non-stop trades (small vs win; two-axis critic A7: the lot-2
    cut's second cost line, PS amendment 2), scored on every trade's frames. Training on ALL frames of the training year (critic FIX 5);
    2 000 bootstrap draws for every set (FIX 6). Adverse move (mid − signal-frame mid, bps) as a baseline score beside.
    The descriptive pass: tables + the fires of every set; the fits of the fires pass (saved) are loaded, not refitted (main compares the fires to q1-fires.pkl)."""
    D = D or coming_frames(F, T)
    out, yr, R, A, fo, fy, exF, inW = (D[k] for k in ("out", "yr", "R", "A", "fo", "fy", "exF", "inW"))
    sets = sets or list(MAIN_SETS) + [f"T+{f}" for f in F.families()]
    if os.environ.get("TK968_Q1D_ONLY"):  # critic Q1/Q2 FIX 5 beside run: main sets only
        sets = list(MAIN_SETS)
    fires = {}
    tot = {y_: collections.Counter(out[yr == y_]) for y_ in ("2025", "2026")}
    # adverse-move baseline: mid at the frame vs the signal-frame mid (shorts: mid up = adverse)
    ix = F.ix
    Nn = np.array([float(r["N"]) for r in F.S])
    mid = (1 + F.X[:, ix["bbL_N"]].astype(float) * Nn[F.s] / 1e4) * (1 + F.X[:, ix["spread_bps"]].astype(float) / 2e4)  # mid ÷ L (as q2.py)
    k0 = np.array([F.at(j, F.S[j]["t"]) for j in T])
    adv = np.where(k0[A] >= 0, 1e4 * (mid[R] / mid[np.maximum(k0[A], 0)] - 1), np.nan)
    for lab in ("stop", "small"):
        y, trn_pop = coming_labels(D, lab)
        W.append(f"\n## Q1d — {lab} coming, per frame after the entry (cross-year; AUC frames, setup-bootstrap CI; first fire per trade at θ_q)\n")
        if lab == "small":
            W.append("Label small minus vs win; trained and AUC-read on the frames of non-stop trades; fires counted on every trade.\n")
        W.append("| range | set | AUC 2025 [CI] | AUC 2026 [CI] | q 5 %: 2025 stops / small / wins with a fire | 2026 | 2025 exact / warm | "
                 "2026 exact / warm |\n|---|---|---|---|---|---|---|---|")
        gaps = []  # PS amendment 2 item 13: training-year (in-sample) vs test-year AUC per set
        for rng_ in ("W", "WW"):
            sel = inW if rng_ == "W" else np.ones(len(R), bool)
            for st in ["adverse"] + sets:
                th = {}
                if st == "adverse":
                    p = adv
                else:
                    g_ = []
                    p, th = coming_fit(F, D, y, trn_pop, sel, st, gaps=g_, key=(lab, rng_, st), saved=saved)
                    gaps += [(rng_,) + g for g in g_]
                cells, fc = [], []
                for yy in ("2025", "2026"):
                    m = sel & trn_pop & (fy == yy)
                    a = L.auc(y[m], p[m])
                    lo, hi = L.Boot(y[m], p[m], A[m]).ci()
                    cells.append(f"{L.f3(a)} [{L.f3(lo)}; {L.f3(hi)}]")
                    if st == "adverse":
                        fc.append("—")
                        continue
                    ma = sel & (fy == yy)
                    for q in (2, 5, 10):
                        fires[(lab, rng_, st, q, yy)] = first_fires_q(F, D, ma, p, th[yy][q])
                    cnt = collections.Counter(out[a_] for a_ in fires[(lab, rng_, st, 5, yy)])
                    fc.append(f"{cnt['stop']}/{tot[yy]['stop']} · {cnt['loss']}/{tot[yy]['loss']} · {cnt['win']}/{tot[yy]['win']}")
                sp = [L.xw(y, p, A, sel & trn_pop & (fy == yy), exF) for yy in ("2025", "2026")]
                W.append(f"| {rng_} | {st} | {cells[0]} | {cells[1]} | {fc[0]} | {fc[1]} | {sp[0]} | {sp[1]} |")
        W.append(f"\nQ1d {lab}: training-year vs test-year AUC per set (min leaf = max(15, 1 % of positive rows), PS amendment 2 item 13):\n")
        W.append("| range | set | train → test | AUC train (in-sample) | AUC test | gap |\n|---|---|---|---|---|---|")
        for rng_, st, tr_y, te_y, a_tr, a_te in gaps:
            W.append(f"| {rng_} | {st} | {tr_y} → {te_y} | {L.f3(a_tr)} | {L.f3(a_te)} | {L.f3(a_tr - a_te)} |")
    return fires


def fires_payload(F, T, scores, fires):
    return dict(T=T, keys=[(F.S[j]["sym"], F.S[j]["t"]) for j in T], skip=scores, stopfires=fires)


def write_atomic(obj, path):
    """pickle to path.tmp, then rename: a consumer (cells.py, the chain) never reads a half-written q1-fires.pkl."""
    tmp = path + ".tmp"
    with open(tmp, "wb") as fo:
        pickle.dump(obj, fo)
    os.replace(tmp, path)


def same_array(a, b):
    return a.shape == b.shape and bool(np.array_equal(a, b, equal_nan=True))


def compare_fires(ref, scores, fires):
    """R1: the descriptive pass vs the fires pass, BIT-equal on the N / A scores (p, θ) and on every fire dict of the fires pass. -> list of differences."""
    diff = []
    for k, r in ref["skip"].items():
        if k not in scores:
            diff.append(f"skip {k}: missing")
        elif not same_array(r["p"], scores[k]["p"]) or r["th"] != scores[k]["th"]:
            diff.append(f"skip {k}: p / θ differ")
    for k, r in ref["stopfires"].items():
        if k not in fires:
            diff.append(f"fires {k}: missing")
        elif fires[k] != r:
            diff.append(f"fires {k}: {len(r)} vs {len(fires[k])} fires, {len(set(r.items()) ^ set(fires[k].items()))} differ")
    return diff


def label_tables(W, text):
    """the label goes on top and on the Q1c / Q1d headings (the tables with the N / A scores and the fires)."""
    for i, w in enumerate(W):
        if w.startswith("\n## Q1c") or w.startswith("\n## Q1d"):
            W[i] = w.rstrip("\n") + " " + text + "\n"
    W.insert(1, text + "\n")


def main(d, outd):
    os.makedirs(outd, exist_ok=True)
    F = L.Frames(d)
    T = [j for j, r in enumerate(F.S) if r["ev"] == "trade" and r["src"] == "engine"]
    W = [f"# TK-968 Q1 — separation of stops / small minuses / wins (PS-1267 + PS-1268)\n",
         f"Setups with features {len(F.S)} (errors {len(F.err)}: " + ", ".join(f"{k} {v}" for k, v in collections.Counter(e['err'][:20] for e in F.err).items()) +
         f"); frames {len(F.tau)} (bad {int(F.bad.sum())}); engine trades {len(T)}: " +
         " · ".join(f"{y} " + " / ".join(f"{k} {v}" for k, v in sorted(collections.Counter(F.S[j]['out'] for j in T if F.S[j]['yr'] == y).items()))
                    for y in ("2025", "2026")) + "\n"]
    if os.environ.get("TK968_Q1D_ONLY"):  # Q1d alone -> q1d-<tag>.md (no moments needed)
        stop_coming(F, T, W)
        open(f"{outd}/q1d-{os.environ['TK968_Q1D_ONLY']}.md", "w").write("\n".join(W) + "\n")
        print("q1d done", flush=True)
        return
    mode = os.environ.get("TK968_Q1_PASS", "both")
    assert mode in ("fires", "desc", "both", "path", "price"), f"TK968_Q1_PASS={mode!r}: fires | desc | both | path | price"
    M = moments(F, T)
    if mode == "price":  # the critic of the Q1 D9 read: the trade-level price baseline at + 60 s / + 3 min beside the Q1c e60 / e180 models -> q1-price.md; nothing else is refitted
        import q1path
        q1path.run_price(F, T, M, outd)
        return
    if mode == "path":  # amendment 14 (R6): the 3 minutes before the signal as a path -> q1-path.md; no pickle / sidecar is read or written
        import q1path
        q1path.run(F, T, M, outd)
        return
    if os.environ.get("TK968_Q1C_ONLY"):  # re-run of Q1c alone (CIs for every set) -> q1c.md; no fires file touched
        models(F, T, M, W)
        open(f"{outd}/q1c.md", "w").write("\n".join(W) + "\n")
        print("q1c done", flush=True)
        return
    pk = f"{outd}/q1-fires.pkl"
    D = coming_frames(F, T)
    fh = frame_hash(F, T, D)
    sp = f"{outd}/q1-scores.npz"
    if mode in ("fires", "both"):  # the decision fits only: what the engine cells read
        scores = skip_scores(F, T, M)
        rec = {}
        fires = stop_fires(F, T, D=D, rec=rec)
        write_scores(sp, rec, fh)  # the sidecar first, the pickle last: a pickle on disk = the pass is complete
        write_atomic(fires_payload(F, T, scores, fires), pk)
        print("q1 fires pass done", flush=True)
        if mode == "fires":
            return
    ref = None
    if os.path.exists(pk):  # the fires pass decides; the descriptive pass never rewrites q1-fires.pkl / q1-scores.npz
        ref = pickle.load(open(pk, "rb"))
        assert ref["T"] == T and ref["keys"] == [(F.S[j]["sym"], F.S[j]["t"]) for j in T], "q1-fires.pkl trade list differs from the frames"
    saved, note = load_scores(sp, fh) if ref else (None, "no q1-fires.pkl")
    single(F, T, M, W)
    shapes_table(F, W)
    res, scores_d = models(F, T, M, W, skip_ref=ref["skip"] if ref else None)
    fires_d = stop_coming(F, T, W, D=D, saved=saved)
    if ref is None:
        label_tables(W, "**NO FIRES PASS FILE: the equality with q1-fires.pkl was not checked**")
        print("q1 desc: no q1-fires.pkl to compare", flush=True)
    else:
        diff = compare_fires(ref, scores_d, fires_d)
        if saved is None:
            diff.insert(0, f"the Q1d fits of the fires pass could not be loaded ({note}); this pass refitted them (a multi-thread fit is not bit-reproducible)")
        if diff:
            label_tables(W, f"**DESCRIPTIVE PASS DIFFERS FROM THE FIRES PASS (q1-fires.pkl decides; {len(diff)} differences, first: {diff[0]})**")
            print("q1 desc != fires:", *diff[:10], sep="\n  ", flush=True)
        else:
            W.insert(1, f"The N / A trade scores (q1-fires.pkl) and the Q1d scores / θ of sets {', '.join(FIRE_SETS)} (q1-scores.npz: frame-set hash and array digests verified) "
                        f"of this pass are the fires pass's own, loaded, not refitted; the fires re-derived from them equal q1-fires.pkl.\n")
    open(f"{outd}/q1.md", "w").write("\n".join(W) + "\n")
    print("q1 done", flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
