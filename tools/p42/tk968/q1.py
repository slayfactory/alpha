#!/usr/bin/env python3
"""TK-968 Q1 (PS-1267 + PS-1268): do pressure families / the 24 TK-935 shapes separate stops, small minuses and wins — before the signal, at
the signal (= the entry: entry − signal is milliseconds), after the entry? Trades only for outcomes; the shapes table counts every setup.

  python3 q1.py <feat out dir> <out dir>

Out: q1.md (tables), q1-fires.pkl (per trade: skip scores at the signal per set × label with θ; stop-coming first fires per set × range × q).
"""
import collections
import pickle
import sys

import numpy as np

import lib968 as L

PRE, POST = 180_000, 180_000
CONTR = (("stop vs rest", lambda o: o == "stop", lambda o: True), ("small vs win", lambda o: o == "loss", lambda o: o != "stop"),
         ("stop vs small", lambda o: o == "stop", lambda o: o != "win"))
MAIN_SETS = ("T", "N", "A", "A-liq")


def moments(F, T):
    """per trade the feature rows: sig (value at the signal), pre (max over [t − 3 min, t)), e60, e180 (NaN when closed by then)."""
    nF = F.X.shape[1]
    M = {k: np.full((len(T), nF), np.nan, np.float32) for k in ("sig", "pre", "e60", "e180")}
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
        for nm, dt in (("e60", 60_000), ("e180", 180_000)):
            if r["exit"] and r["exit"] > t + dt:
                k = F.at(j, t + dt)
                if k >= 0:
                    M[nm][a] = F.X[k]
    return M


def single(F, T, M, W):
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
            # null: outcomes shuffled within year (200 draws) -> separating features by chance
            nul = []
            for _ in range(200):
                aa = {}
                for y in ("2025", "2026"):
                    m, yy, _ = A[y]
                    ys = rng.permutation(yy)
                    aa[y] = np.array([L.auc(ys, X[m, c]) for c in range(X.shape[1])])
                nul.append(int(((np.abs(aa["2025"] - 0.5) >= 0.1) & (np.abs(aa["2026"] - 0.5) >= 0.1) & (np.sign(aa["2025"] - 0.5) == np.sign(aa["2026"] - 0.5))).sum()))
            res[(mom, cn)] = dict(A={y: A[y][2] for y in A}, n={y: (int(A[y][0].sum()), int(A[y][1].sum())) for y in A}, sep=np.flatnonzero(sep),
                                  null=(float(np.mean(nul)), float(np.percentile(nul, 95))))
    # CIs for the 12 strongest (by min |AUC − 0,5| over years) per moment × contrast
    W.append("\n## Q1a — single features (trades; AUC per year with setup-bootstrap 95 % CI; separating = |AUC − 0,5| ≥ 0,10 both years, same sign)\n")
    W.append("Moments: sig = value at the signal (= the entry), pre = max over [signal − 3 min, signal), e60 / e180 = value at entry + 60 s / + 3 min "
             "(trades still open). Null = outcomes shuffled within year, 200 draws.\n")
    W.append("| moment | contrast | n 2025 (pos) | n 2026 (pos) | separating | null mean · p95 |\n|---|---|---|---|---|---|")
    for (mom, cn), r in res.items():
        W.append(f"| {mom} | {cn} | {r['n']['2025'][0]} ({r['n']['2025'][1]}) | {r['n']['2026'][0]} ({r['n']['2026'][1]}) | {len(r['sep'])} | "
                 f"{r['null'][0]:.1f} · {r['null'][1]:.0f} |")
    for (mom, cn), r in res.items():
        a25, a26 = r["A"]["2025"], r["A"]["2026"]
        strength = np.minimum(np.abs(a25 - 0.5), np.abs(a26 - 0.5)) * (np.sign(a25 - 0.5) == np.sign(a26 - 0.5))
        top = [c for c in np.argsort(-np.nan_to_num(strength)) if np.isfinite(strength[c])][:8]
        W.append(f"\n### {mom} · {cn} — top 8 by the weaker year\n\n| feature | family | AUC 2025 [CI] | AUC 2026 [CI] |\n|---|---|---|---|")
        X = M[mom]
        for c in top:
            cis = []
            for y in ("2025", "2026"):
                m = (yr == y) & np.array([dict((n, k) for n, _, k in CONTR)[cn](o) for o in out]) & np.isfinite(X).any(1)
                yy = np.array([dict((n, p) for n, p, _ in CONTR)[cn](o) for o in out[m]])
                lo, hi = L.Boot(yy, X[m, c], np.arange(m.sum())).ci()
                cis.append(f"{L.f3(r['A'][y][c])} [{L.f3(lo)}; {L.f3(hi)}]")
            W.append(f"| {F.names[c]} | {F.fam[F.names[c]]} | {cis[0]} | {cis[1]} |")
    return res


def shapes_table(F, W):
    cls = lambda r: {"win": "win", "loss": "small", "stop": "stop"}.get(r["out"], r["ev"])  # noqa: E731
    order = ["win", "small", "stop", "touch", "nofill"]
    W.append("\n## Q1b — the 24 TK-935 shapes at the signal and seen in [signal − 3 min, signal) (all setups; n (expected) by class; stops % vs trades %)\n")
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


def models(F, T, M, W):
    """cross-year trade models at the signal (value + pre max) and at e60; labels stop / loss; sets: main + T + each family."""
    out = np.array([F.S[j]["out"] for j in T])
    yr = np.array([F.S[j]["yr"] for j in T])
    t = np.array([F.S[j]["t"] for j in T], np.int64)
    mo = np.array([F.S[j]["mo"] for j in T])
    sets = list(MAIN_SETS) + [f"T+{f}" for f in F.families()]
    nF = F.X.shape[1]
    res, scores = {}, {}
    W.append("\n## Q1c — trade models, cross-year (train one year → predict the other); AUC with setup-bootstrap 95 % CI; beside: pooled month-blocked CV\n")
    W.append("| moment | label | set | AUC 2025 [CI] (model on 2026) | AUC 2026 [CI] (model on 2025) | pooled CV AUC [CI] |\n|---|---|---|---|---|---|")
    for mom in ("sig", "e60"):
        X = xmom(F, T, M, mom)
        have = np.isfinite(X).any(1)
        for lab in ("stop", "loss"):
            y = (out == "stop") if lab == "stop" else (out != "win")
            for st in sets:
                c = F.cols(st)
                cc = c + [nF + i for i in c] if mom == "sig" else c
                Xs = X[:, cc]
                p = np.full(len(T), np.nan)
                th = {}
                for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
                    tr = have & (yr == tr_y)
                    te = have & (yr == te_y)
                    if y[tr].sum() < 5:
                        continue
                    b, thq = L.fit(Xs[tr], y[tr], t[tr], qs=(5, 10, 20))
                    p[te] = b.predict(Xs[te])
                    th[te_y] = thq
                cell = []
                for yy in ("2025", "2026"):
                    m = have & (yr == yy) & np.isfinite(p)
                    a = L.auc(y[m], p[m])
                    lo, hi = L.Boot(y[m], p[m], np.arange(m.sum())).ci() if st in MAIN_SETS else (np.nan, np.nan)
                    cell.append(f"{L.f3(a)} [{L.f3(lo)}; {L.f3(hi)}]")
                pooled = ""
                if st in ("N", "A") and mom == "sig":
                    pp = np.full(len(T), np.nan)
                    for m_ in sorted(set(mo[have])):
                        te = have & (mo == m_)
                        tr = have & (mo != m_)
                        b, _ = L.fit(Xs[tr], y[tr], t[tr], qs=(5,))
                        pp[te] = b.predict(Xs[te])
                    m = have & np.isfinite(pp)
                    lo, hi = L.Boot(y[m], pp[m], np.arange(m.sum())).ci()
                    pooled = f"{L.f3(L.auc(y[m], pp[m]))} [{L.f3(lo)}; {L.f3(hi)}]"
                W.append(f"| {mom} | {lab} | {st} | {cell[0]} | {cell[1]} | {pooled} |")
                res[(mom, lab, st)] = dict(p=p, th=th)
                if mom == "sig" and st in ("N", "A"):
                    scores[(lab, st)] = dict(p=p, th=th)
    return res, scores


def stop_coming(F, T, W):
    """per frame after the entry: label = the trade ends in a stop; frames W = (t, t + 3 min], WW = (t, exit]; cross-year."""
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
    y = out[A] == "stop"
    fy = yr[A]
    inW = F.tau[R] <= np.array([F.S[T[a]]["t"] for a in A]) + POST
    sets = list(MAIN_SETS) + [f"T+{f}" for f in F.families()]
    fires = {}
    W.append("\n## Q1d — stop coming, per frame after the entry (cross-year; AUC frames, setup-bootstrap CI; first fire per trade at θ_q)\n")
    W.append("| range | set | AUC 2025 [CI] | AUC 2026 [CI] | q 5 %: 2025 stops / small / wins with a fire | 2026 |\n|---|---|---|---|---|---|")
    tot = {y_: collections.Counter(out[yr == y_]) for y_ in ("2025", "2026")}
    for rng_ in ("W", "WW"):
        sel = inW if rng_ == "W" else np.ones(len(R), bool)
        for st in sets:
            c = F.cols(st)
            p = np.full(len(R), np.nan)
            th = {}
            for tr_y, te_y in (("2025", "2026"), ("2026", "2025")):
                tr = sel & (fy == tr_y)
                te = sel & (fy == te_y)
                trn = np.flatnonzero(tr)
                trn = trn[y[trn] | (trn % 4 == 0)]  # all stop frames + every 4th other frame (TK-954)
                b, thq = L.fit(F.X[R[trn]][:, c], y[trn], F.tau[R[trn]])
                p[te] = b.predict(F.X[R[te]][:, c])
                th[te_y] = thq
            cells, fc = [], []
            for yy in ("2025", "2026"):
                m = sel & (fy == yy)
                a = L.auc(y[m], p[m])
                lo, hi = L.Boot(y[m], p[m], A[m], draws=2000 if st in MAIN_SETS else 200).ci()
                cells.append(f"{L.f3(a)} [{L.f3(lo)}; {L.f3(hi)}]")
                for q in (2, 5, 10):
                    hit = m & (p >= th[yy][q])
                    first = {}
                    for i in np.flatnonzero(hit):
                        a_ = int(A[i])
                        if a_ not in first or F.tau[R[i]] < first[a_]:
                            first[a_] = int(F.tau[R[i]])
                    fires[(rng_, st, q, yy)] = first
                f5 = fires[(rng_, st, 5, yy)]
                cnt = collections.Counter(out[a_] for a_ in f5)
                fc.append(f"{cnt['stop']}/{tot[yy]['stop']} · {cnt['loss']}/{tot[yy]['loss']} · {cnt['win']}/{tot[yy]['win']}")
            W.append(f"| {rng_} | {st} | {cells[0]} | {cells[1]} | {fc[0]} | {fc[1]} |")
    return fires


def main(d, outd):
    import os
    os.makedirs(outd, exist_ok=True)
    F = L.Frames(d)
    T = [j for j, r in enumerate(F.S) if r["ev"] == "trade" and r["src"] == "engine"]
    W = [f"# TK-968 Q1 — separation of stops / small minuses / wins (PS-1267 + PS-1268)\n",
         f"Setups with features {len(F.S)} (errors {len(F.err)}: " + ", ".join(f"{k} {v}" for k, v in collections.Counter(e['err'][:20] for e in F.err).items()) +
         f"); frames {len(F.tau)} (bad {int(F.bad.sum())}); engine trades {len(T)}: " +
         " · ".join(f"{y} " + " / ".join(f"{k} {v}" for k, v in sorted(collections.Counter(F.S[j]['out'] for j in T if F.S[j]['yr'] == y).items()))
                    for y in ("2025", "2026")) + "\n"]
    M = moments(F, T)
    single(F, T, M, W)
    shapes_table(F, W)
    res, scores = models(F, T, M, W)
    fires = stop_coming(F, T, W)
    open(f"{outd}/q1.md", "w").write("\n".join(W) + "\n")
    pickle.dump(dict(T=T, keys=[(F.S[j]["sym"], F.S[j]["t"]) for j in T], skip=scores, stopfires=fires), open(f"{outd}/q1-fires.pkl", "wb"))
    print("q1 done", flush=True)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
