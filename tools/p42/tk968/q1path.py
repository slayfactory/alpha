#!/usr/bin/env python3
"""TK-968 amendment 14 (R6, the owner's own question «за 3 минуты до сетапа»): does the PATH of the pressure features over the 3 minutes before the
signal separate stops / small minuses from wins better than the features at / around the signal? Trade-level, cross-year, sets N and A, decision fits
without wu_min. Run as a mode of q1.py:

  TK968_Q1_PASS=path python3 q1.py <feat out dir> <out dir>        -> <out dir>/q1-path.md      (no pickle, no sidecar is touched)

Per trade and per feature, over the good frames of the window (signal − 3 min, signal]:  mean · slope = mean of the last 60 s − mean of the first 60 s ·
share of the frames above the feature's own median over the window. Window rule: ≥ 100 good frames and ≥ 10 good frames in each 60 s end part, else the
trade has no path and leaves every row of the pass (printed per year).
Models: LightGBM with the PS-1267 parameters (lib968.fit, one thread), train one year -> predict the other (2025 -> 2026, 2026 -> 2025), labels stop and
loss (= not a win, as Q1c), AUC of the test year with the setup-level bootstrap CI (2 000 draws). «all windows» = every trade; «warm → warm» = train and test
restricted to the trades of the warm-replayed window format (not snapshot-anchored) on both sides. Comparison rows on the SAME trades and fits:
the Q1c features (value at the signal + max over [signal − 3 min, signal)) and the same + min (value + max + min), not trials of the hypothesis.
"""
import os
import warnings

import numpy as np

import lib968 as L

WIN, TAIL = 180_000, 60_000
MIN_FR, MIN_END = 100, 10
STATS = ("mean", "slope", "share above own median")
SETS = ("N", "A")
LABELS = ("stop", "loss")
YEARS = (("2025", "2026"), ("2026", "2025"))  # (train year, test year)


def window_stats(X, tau, bad, t):
    """the path vector of one setup: X (frames × features) with frame times tau (ms) and bad flags; signal time t. -> (3 · nF float64 [mean | slope | share],
    frames, frames in the first 60 s, in the last 60 s) or None when the window rule fails."""
    ok = (tau > t - WIN) & (tau <= t) & ~bad
    tw = tau[ok]
    first, last = tw <= t - WIN + TAIL, tw > t - TAIL
    if len(tw) < MIN_FR or int(first.sum()) < MIN_END or int(last.sum()) < MIN_END:
        return None
    w = X[ok].astype(np.float64)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        mean = np.nanmean(w, 0)
        slope = np.nanmean(w[last], 0) - np.nanmean(w[first], 0)
        med = np.nanmedian(w, 0)
    fin = np.isfinite(w)
    cnt = fin.sum(0)
    with np.errstate(invalid="ignore", divide="ignore"):
        share = np.where(cnt > 0, ((w > med) & fin).sum(0) / np.maximum(cnt, 1), np.nan)
    return np.concatenate([mean, slope, share]), len(tw), int(first.sum()), int(last.sum())


def path_matrix(F, T):
    """(trades × 3 nF) path features of every engine trade (NaN rows where the window rule fails), the has-path mask, frame counts."""
    nF = F.X.shape[1]
    P = np.full((len(T), 3 * nF), np.nan)
    has = np.zeros(len(T), bool)
    nfr = np.zeros(len(T), int)
    for a, j in enumerate(T):
        rr = F.rows(j)
        r = window_stats(F.X[rr], F.tau[rr], F.bad[rr], F.S[j]["t"])
        if r is None:
            continue
        P[a], nfr[a] = r[0], r[1]
        has[a] = True
    return P, has, nfr


def set_cols(F, st, kind):
    """column indices of the set st in a block matrix of nF-wide blocks: kind 'path' = mean | slope | share blocks, 'q1c' = [sig | pre], 'vmm' = [sig | pre | pre_min]."""
    c, nF = F.cols(st), F.X.shape[1]
    nb = {"path": 3, "q1c": 2, "vmm": 3}[kind]
    return [b * nF + i for b in range(nb) for i in c]


def cross_fit_gain(Xs, y, t, yr, ok, want_gain=False):
    """train one year -> predict the other on the trades `ok` (both sides); no θ (nothing is fired here). -> (p, [gain vector per direction])."""
    p = np.full(len(y), np.nan)
    gains = []
    for tr_y, te_y in YEARS:
        tr, te = ok & (yr == tr_y), ok & (yr == te_y)
        if y[tr].sum() < 5 or (~y[tr]).sum() < 5:
            continue
        b, _, _ = L.fit(Xs[tr], y[tr], t[tr], theta=False)
        p[te] = b.predict(Xs[te])
        if want_gain:
            gains.append(b.feature_importance("gain"))
    return p, gains


def read_cell(y, p, yr, ok, yy, draws=2000):
    """AUC of the test year yy with the setup-level bootstrap CI -> (auc, lo, hi, n, positives)."""
    m = ok & (yr == yy) & np.isfinite(p)
    if m.sum() < 3 or y[m].all() or not y[m].any():
        return np.nan, np.nan, np.nan, int(m.sum()), int(y[m].sum())
    lo, hi = L.Boot(y[m], p[m], np.arange(int(m.sum())), draws=draws).ci()
    return L.auc(y[m], p[m]), lo, hi, int(m.sum()), int(y[m].sum())


def cell_txt(c):
    a, lo, hi, n, k = c
    return f"{L.f3(a)} [{L.f3(lo)}; {L.f3(hi)}] · {n} ({k})"


def passes(c25, c26):
    """the rule: the CI of the test-year AUC excludes 0,5 FROM ABOVE in both test years (a CI wholly below 0,5 is a reversed model, never a pass)."""
    return bool(np.isfinite(c25[1]) and np.isfinite(c26[1]) and c25[1] > 0.5 and c26[1] > 0.5)


def run(F, T, M, outd, draws=2000):
    """the pass: M = moments(F, T) of q1.py (value at the signal / max / min over the 3 min before it, for the comparison rows)."""
    out = np.array([F.S[j]["out"] for j in T])
    yr = np.array([F.S[j]["yr"] for j in T])
    t = np.array([F.S[j]["t"] for j in T], np.int64)
    warm = ~F.exact[T]
    P, has, nfr = path_matrix(F, T)
    nF = F.X.shape[1]
    reps = {"path": P, "q1c": np.hstack([M["sig"], M["pre"]]), "vmm": np.hstack([M["sig"], M["pre"], M["pre_min"]])}
    base = has & np.isfinite(reps["q1c"]).any(1)  # the same trades in every row
    W = ["# TK-968 Q1 path — the 3 minutes before the signal (amendment 14, R6; sets N / A, trade level, cross-year)\n",
         "Per trade and feature over the good frames of (signal − 3 min, signal]: mean · slope (mean of the last 60 s − mean of the first 60 s) · share of the "
         f"frames above the feature's own window median. Window rule: ≥ {MIN_FR} good frames and ≥ {MIN_END} in each 60 s end part. Fits without wu_min, PS-1267 "
         "parameters, one thread; AUC of the test year with the setup-level bootstrap CI (2 000 draws); stop = the trade ends in a stop, loss = not a win (as Q1c).\n"]
    n_all = {y: int((yr == y).sum()) for y in ("2025", "2026")}
    W.append("| year | trades | with a path | excluded (window rule) | stops / small / wins (with a path) | warm format | snapshot-anchored (exact) |\n|---|---|---|---|---|---|---|")
    for y in ("2025", "2026"):
        m = base & (yr == y)
        W.append(f"| {y} | {n_all[y]} | {int(m.sum())} | {n_all[y] - int(m.sum())} | {int((m & (out == 'stop')).sum())} / {int((m & (out == 'loss')).sum())} / "
                 f"{int((m & (out == 'win')).sum())} | {int((m & warm).sum())} | {int((m & ~warm).sum())} |")
    ncols = {st: len(F.cols(st)) for st in SETS}
    W.append(f"\nFeatures: set N {ncols['N']} × 3 = {3 * ncols['N']}, set A {ncols['A']} × 3 = {3 * ncols['A']} path features; frames in the window: median "
             f"{int(np.median(nfr[base])) if base.any() else 0}, min {int(nfr[base].min()) if base.any() else 0}.\n")
    W.append("Trials: 2 sets × 2 labels × 2 directions = 8 fits per window format, 2 formats (all windows, warm → warm) = 16 fits and 16 AUC reads of the path "
             "(the rule reads 4 (set, label) cells × 2 test years × 2 formats). The two comparison representations are fitted and read the same way and are not trials "
             "of the hypothesis. No selection among the fits is made: every fit is printed.\n")
    results, gains = {}, {}
    for fmt, mask in (("all windows", base), ("warm → warm", base & warm)):
        W.append(f"\n## {fmt}: AUC of the test year [setup-bootstrap CI] · trades (stops / losses in the label)\n")
        W.append("| set | label | features | AUC 2025 (model on 2026) | AUC 2026 (model on 2025) | path − current, 2025 [CI] | path − current, 2026 [CI] |\n|---|---|---|---|---|---|---|")
        for st in SETS:
            for lab in LABELS:
                y = (out == "stop") if lab == "stop" else (out != "win")
                cells, ps = {}, {}
                for kind in ("path", "q1c", "vmm"):
                    Xs = reps[kind][:, set_cols(F, st, kind)]
                    p, g = cross_fit_gain(Xs, y, t, yr, mask, want_gain=(kind == "path"))
                    ps[kind] = p
                    cells[kind] = [read_cell(y, p, yr, mask, yy, draws) for yy in ("2025", "2026")]
                    if kind == "path":
                        gains[(fmt, st, lab)] = g
                results[(fmt, st, lab)] = cells["path"]
                dif = []
                for yy in ("2025", "2026"):
                    m = mask & (yr == yy) & np.isfinite(ps["path"]) & np.isfinite(ps["q1c"])
                    d, lo, hi, n = L.paired_diff_ci(y[m], ps["q1c"][m], ps["path"][m], np.arange(int(m.sum())), draws=draws)
                    dif.append(f"{L.f3(d)} [{L.f3(lo)}; {L.f3(hi)}]")
                W.append(f"| {st} | {lab} | **path** (mean, slope, share) | {cell_txt(cells['path'][0])} | {cell_txt(cells['path'][1])} | {dif[0]} | {dif[1]} |")
                for kind, nm in (("q1c", "current: value at the signal + max over the 3 min (Q1c)"), ("vmm", "current: value + max + min over the 3 min")):
                    W.append(f"| {st} | {lab} | {nm} | {cell_txt(cells[kind][0])} | {cell_txt(cells[kind][1])} | | |")
    W.append("\n## Where the path model's gain sits (share of the total split gain by statistic, mean of the two directions; descriptive, no verdict)\n")
    W.append("| format | set | label | " + " | ".join(STATS) + " |\n|---|---|---|---|---|---|")
    for (fmt, st, lab), g in gains.items():
        if not g:
            continue
        k = len(F.cols(st))
        tot = np.mean([np.array([x[b * k:(b + 1) * k].sum() for b in range(3)]) / max(x.sum(), 1e-12) for x in g], 0)
        W.append(f"| {fmt} | {st} | {lab} | " + " | ".join(f"{100 * v:.0f} %" for v in tot) + " |")
    W += ["\n## The rule (written before the run, amendment 14)\n"]
    clear, format_only, best = [], [], {}
    for st in SETS:
        for lab in LABELS:
            pa, pw = passes(*results[("all windows", st, lab)]), passes(*results[("warm → warm", st, lab)])
            W.append(f"- set {st} · {lab}: all windows {'CI excludes 0,5 in both years' if pa else 'no'} · warm → warm {'CI excludes 0,5 in both years' if pw else 'no'}")
            if pa and pw:
                clear.append((st, lab))
            elif pa:
                format_only.append((st, lab))
            for fmt in ("all windows", "warm → warm"):
                c25, c26 = results[(fmt, st, lab)]
                best[(fmt, st, lab)] = (c25[0], c25[1], c26[0], c26[1])
    if clear:
        W.append(f"\n**The path separates: {', '.join(f'{s} · {l}' for s, l in clear)} — the AUC CI excludes 0,5 in both years in both formats. Engine cells may be written, "
                 "by a separate amendment, before any engine run (trials: 4 (set, label) cells read here).**")
    elif format_only:
        W.append(f"\n**не ясно: данные — {', '.join(f'{s} · {l}' for s, l in format_only)}: the CI excludes 0,5 in both years on all windows but not warm → warm "
                 "(the format control does not confirm it); no engine cell.**")
    else:
        top = max(best.items(), key=lambda kv: float(np.nan_to_num(np.fmin(kv[1][1], kv[1][3]), nan=-1.0)))
        (fmt_b, st_b, lab_b), (a25, l25, a26, l26) = top
        W.append("\n**путь за 3 минуты не отделяет стопы / минусы** — no (set, label) has the AUC CI above 0,5 in both years. Best by the weaker lower bound: "
                 f"{st_b} · {lab_b} ({fmt_b}): AUC 2025 {L.f3(a25)} (CI low {L.f3(l25)}), AUC 2026 {L.f3(a26)} (CI low {L.f3(l26)}). No engine cell.")
    open(f"{outd}/q1-path.md", "w", encoding="utf-8").write("\n".join(W) + "\n")
    print("q1 path done", flush=True)
    return results
