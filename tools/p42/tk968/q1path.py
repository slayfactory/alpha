#!/usr/bin/env python3
"""TK-968 amendments 14 / 14a / 14b (R6, the owner's own question «за 3 минуты до сетапа сам сетап и после 3 минуты»): does the PATH of the pressure features over the
3 minutes BEFORE the signal (14, 14a) and over the 3 minutes AFTER it (14b) separate stops / small minuses from wins better than the features at the
corresponding moment? Trade level, cross-year, sets N and A, decision fits without wu_min. Run as a mode of q1.py:

  TK968_Q1_PASS=path python3 q1.py <feat out dir> <out dir>        -> <out dir>/q1-path.md      (no pickle, no sidecar is touched)

Per trade and per feature, over the good frames of the window (before: (signal − 3 min, signal]; after: (signal, signal + 3 min], only trades still open at
signal + 3 min, as q1's post_max / post_min): mean · slope = mean of the last 60 s − mean of the first 60 s · share = the share of the trade's finite window
frames strictly above the feature's POOLED median (14a FIX 1: the median over all window frames of all trades of the same year with a path, label-free, per
year; the feature's own window median makes the share ≈ 0,5 for every non-flat feature). Window rule: ≥ 100 good frames and ≥ 10 in each 60 s end part, else the
trade has no path and leaves every row of the pass (printed per year).
Models: LightGBM with the PS-1267 parameters (lib968.fit, one thread), train one year -> predict the other (2025 -> 2026, 2026 -> 2025), labels stop and
loss (= not a win, as Q1c), AUC of the test year with the setup-level bootstrap CI (2 000 draws). «all windows» = every trade with a path; «warm → warm» = train
and test restricted to the trades of the warm-replayed window format (not snapshot-anchored) on both sides.
Comparisons on the SAME trades and folds. Before: the Q1c features (value at the signal + max over [signal − 3 min, signal)) — the paired path − (a) rule of 14a —
and the same + min. After: the plain feature values at signal + 3 min (the paired path − values rule) and the price baseline (the trade's own adverse move at
signal + 3 min vs the signal-frame mid, bps, a short's P&L = its negative; no model): the path must beat both.
A label with < 15 positives in a test year of either format is «blind» (стопы: проверка слепа), never «не отделяет», never a pass.
"""
import os
import warnings

import numpy as np

import lib968 as L

WIN, TAIL = 180_000, 60_000
MIN_FR, MIN_END, MIN_POS = 100, 10, 15
STATS = ("mean", "slope", "share above the pooled median")
SETS = ("N", "A")
LABELS = ("stop", "loss")
LAB_RU = {"stop": "стопы", "loss": "минусы"}
FORMATS = ("all windows", "warm → warm")
YEARS = (("2025", "2026"), ("2026", "2025"))  # (train year, test year)
NBLOCKS = {"path": 3, "q1c": 2, "vmm": 3, "val": 1}


def window_frames(X, tau, bad, lo, hi):
    """the good frames with lo < τ ≤ hi: (frames float32, mask of the first 60 s, mask of the last 60 s) or None when the window rule fails."""
    ok = (tau > lo) & (tau <= hi) & ~bad
    tw = tau[ok]
    first, last = tw <= lo + TAIL, tw > hi - TAIL
    if len(tw) < MIN_FR or int(first.sum()) < MIN_END or int(last.sum()) < MIN_END:
        return None
    return X[ok], first, last


def stats_from_window(w, first, last, ref):
    """[mean | slope | share] of one window (frames × nF); ref = the pooled median per feature that `share` is counted against."""
    w = w.astype(np.float64)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        mean = np.nanmean(w, 0)
        slope = np.nanmean(w[last], 0) - np.nanmean(w[first], 0)
    fin = np.isfinite(w)
    cnt = fin.sum(0)
    with np.errstate(invalid="ignore", divide="ignore"):
        share = np.where(cnt > 0, ((w > ref) & fin).sum(0) / np.maximum(cnt, 1), np.nan)
    return np.concatenate([mean, slope, share])


def window_stats(X, tau, bad, t, ref, kind="pre"):
    """the path vector of one setup (X frames × features, frame times tau in ms, bad flags, signal time t) or None; -> (vector, frames, first, last)."""
    lo, hi = (t - WIN, t) if kind == "pre" else (t, t + WIN)
    r = window_frames(X, tau, bad, lo, hi)
    if r is None:
        return None
    return stats_from_window(r[0], r[1], r[2], ref), len(r[0]), int(r[1].sum()), int(r[2].sum())


def pooled_ref(wins, yrs, nF):
    """14a FIX 1: per year the median of every feature over ALL window frames of all trades of that year with a path (label-free); {year: (nF,)}."""
    ref = {}
    for y in sorted(set(yrs)):
        ws = [w for w, yy in zip(wins, yrs) if w is not None and yy == y]
        r = np.full(nF, np.nan)
        if ws:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                for c in range(nF):
                    r[c] = np.nanmedian(np.concatenate([w[:, c] for w in ws]).astype(np.float64))
        ref[y] = r
    return ref


def path_matrix(F, T, kind="pre", alive=None):
    """(trades × 3 nF) path features of the engine trades (NaN rows where the window rule fails or the trade is not in `alive`), the has-path mask, the window
    frame counts and the pooled per-year reference medians."""
    nF = F.X.shape[1]
    yr = [F.S[j]["yr"] for j in T]
    wins, fl = [], []
    for a, j in enumerate(T):
        r = None
        if alive is None or alive[a]:
            t = F.S[j]["t"]
            rr = F.rows(j)
            r = window_frames(F.X[rr], F.tau[rr], F.bad[rr], *((t - WIN, t) if kind == "pre" else (t, t + WIN)))
        wins.append(None if r is None else r[0])
        fl.append(r)
    ref = pooled_ref(wins, yr, nF)
    P = np.full((len(T), 3 * nF), np.nan)
    has = np.zeros(len(T), bool)
    nfr = np.zeros(len(T), int)
    for a, r in enumerate(fl):
        if r is None:
            continue
        P[a] = stats_from_window(r[0], r[1], r[2], ref[yr[a]])
        has[a], nfr[a] = True, len(r[0])
    return P, has, nfr, ref


def set_cols(F, st, kind):
    """column indices of the set st in a block matrix of nF-wide blocks: 'path' = mean | slope | share, 'q1c' = [sig | pre], 'vmm' = [sig | pre | pre_min], 'val' = one block."""
    c, nF = F.cols(st), F.X.shape[1]
    return [b * nF + i for b in range(NBLOCKS[kind]) for i in c]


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


def beats(diff):
    """the paired difference path − comparison: the CI lower bound above 0 in both test years."""
    return bool(len(diff) == 2 and all(np.isfinite(d[1]) and d[1] > 0 for d in diff))


def block(F, W, reps, comps, scores, base, warm, out, yr, t, draws=2000):
    """the fits and tables of one window. reps = {name: (matrix, kind)} with 'path' first; comps = the representations the paired difference is taken against;
    scores = {name: (label, score vector)} baselines without a model (read like a fit, also compared). -> (results[(fmt, st, lab)], diffs[(fmt, st, lab, comp)], gains)."""
    results, diffs, gains = {}, {}, {}
    names = list(comps) + list(scores)
    for fmt, mask in zip(FORMATS, (base, base & warm)):
        W.append(f"\n### {fmt}: AUC of the test year [setup-bootstrap CI] · trades (positives)\n")
        W.append("| set | label | features | AUC 2025 (model on 2026) | AUC 2026 (model on 2025) | " + " | ".join(f"path − {n}, 2025 [CI] | path − {n}, 2026 [CI]" for n in names) + " |\n|" +
                 "---|" * (5 + 2 * len(names)))
        for st in SETS:
            for lab in LABELS:
                y = (out == "stop") if lab == "stop" else (out != "win")
                ps, cells = {}, {}
                for nm, (Xm, kind, _) in reps.items():
                    p, g = cross_fit_gain(Xm[:, set_cols(F, st, kind)], y, t, yr, mask, want_gain=(nm == "path"))
                    ps[nm] = p
                    cells[nm] = [read_cell(y, p, yr, mask, yy, draws) for yy in ("2025", "2026")]
                    if nm == "path":
                        gains[(fmt, st, lab)] = g
                for nm, (_, sc) in scores.items():
                    ps[nm] = np.where(mask, sc, np.nan)
                    cells[nm] = [read_cell(y, ps[nm], yr, mask, yy, draws) for yy in ("2025", "2026")]
                results[(fmt, st, lab)] = cells["path"]
                dtxt = []
                for nm in names:
                    ds = []
                    for yy in ("2025", "2026"):
                        m = mask & (yr == yy) & np.isfinite(ps["path"]) & np.isfinite(ps[nm])
                        ds.append(L.paired_diff_ci(y[m], ps[nm][m], ps["path"][m], np.arange(int(m.sum())), draws=draws))
                    diffs[(fmt, st, lab, nm)] = ds
                    dtxt += [f"{L.f3(d[0])} [{L.f3(d[1])}; {L.f3(d[2])}]" for d in ds]
                W.append(f"| {st} | {lab} | **path** (mean, slope, share) | {cell_txt(cells['path'][0])} | {cell_txt(cells['path'][1])} | " + " | ".join(dtxt) + " |")
                for nm in list(reps)[1:] + list(scores):
                    lbl = reps[nm][2] if nm in reps else scores[nm][0]
                    W.append(f"| {st} | {lab} | {lbl} | {cell_txt(cells[nm][0])} | {cell_txt(cells[nm][1])} |" + " |" * (2 * len(names)))
    return results, diffs, gains


def gain_table(F, W, gains):
    W.append("\nWhere the path model's gain sits (share of the total split gain by statistic, mean of the two directions; descriptive, no verdict):\n")
    W.append("| format | set | label | " + " | ".join(STATS) + " |\n|---|---|---|---|---|---|")
    for (fmt, st, lab), g in gains.items():
        if not g:
            continue
        k = len(F.cols(st))
        tot = np.mean([np.array([x[b * k:(b + 1) * k].sum() for b in range(3)]) / max(x.sum(), 1e-12) for x in g], 0)
        W.append(f"| {fmt} | {st} | {lab} | " + " | ".join(f"{100 * v:.0f} %" for v in tot) + " |")


def decide(results, diffs, kind, comp_words):
    """the rules of 14 / 14a / 14b, written before the run. results[(fmt, set, label)] = [cell 2025, cell 2026] (auc, lo, hi, n, positives),
    diffs[(fmt, set, label, comparison)] = [paired path − comparison per test year]. comp_words = {comparison: the «passes, no better than …» line}.
    -> (lines, dict(blind, clear, format_only, better))."""
    pos = {lab: {fmt: tuple(results[(fmt, SETS[0], lab)][i][4] for i in (0, 1)) for fmt in FORMATS} for lab in LABELS}
    blind = {lab: min(k for fmt in FORMATS for k in pos[lab][fmt]) < MIN_POS for lab in LABELS}
    lines, clear, format_only, better, fails = [], [], [], {}, {}
    for lab in LABELS:
        if blind[lab]:
            lines.append(f"- {LAB_RU[lab]}: проверка слепа (positives per test year 2025 / 2026: " + " · ".join(f"{fmt} {pos[lab][fmt][0]} / {pos[lab][fmt][1]}" for fmt in FORMATS) +
                         f"; < {MIN_POS}): neither a pass nor a negative reading")
    for st in SETS:
        for lab in LABELS:
            if blind[lab]:
                continue
            pa, pw = (passes(*results[(fmt, st, lab)]) for fmt in FORMATS)
            lines.append(f"- set {st} · {lab}: all windows {'CI above 0,5 in both years' if pa else 'no'} · warm → warm {'CI above 0,5 in both years' if pw else 'no'}")
            if pa and pw:
                clear.append((st, lab))
                better[(st, lab)] = {c: all(beats(diffs[(fmt, st, lab, c)]) for fmt in FORMATS) for c in comp_words}
                fails[(st, lab)] = {c: [fmt for fmt in FORMATS if not beats(diffs[(fmt, st, lab, c)])] for c in comp_words}
            elif pa:
                format_only.append((st, lab))
    seen = [lab for lab in LABELS if not blind[lab]]
    lab_ru = " / ".join(LAB_RU[lab] for lab in seen)
    verdict = None
    if clear:
        verdict = "clear"
        names = ", ".join(f"{s} · {l}" for s, l in clear)
        lines.append(f"\n**The path separates: {names} — the AUC CI is above 0,5 in both years in both formats.**")
        for (st, lab), bt in better.items():
            for c, ok in bt.items():
                lines.append(f"- {st} · {lab} vs {c}: " + (f"the paired path − {c} CI is above 0 in both years in both formats" if ok else f"**{comp_words[c]}** (the paired CI does not stay above 0 in both years in both formats; failed on: "
                                    + ", ".join(fails[(st, lab)][c]) + f"; warm → warm n per test year 2025 / 2026: {results[(FORMATS[-1], st, lab)][0][3]} / {results[(FORMATS[-1], st, lab)][1][3]})"))
    elif format_only:
        verdict = "format"
        lines.append(f"\n**не ясно: данные — {', '.join(f'{s} · {l}' for s, l in format_only)}: the CI is above 0,5 in both years on all windows but not warm → warm (the format control does not confirm it); no engine cell.**")
    else:
        verdict = "none"
    return lines, dict(blind=blind, clear=clear, format_only=format_only, better=better, verdict=verdict, seen=seen, lab_ru=lab_ru)


def best_line(results, seen, tag):
    """the best (set, label, format) by the weaker CI lower bound, among the labels that could see."""
    cand = [(k, v) for k, v in results.items() if k[2] in seen]
    if not cand:
        return ""
    (fmt_b, st_b, lab_b), (c25, c26) = max(cand, key=lambda kv: float(np.nan_to_num(np.fmin(kv[1][0][1], kv[1][1][1]), nan=-1.0)))
    return (f" Best by the weaker lower bound: {st_b} · {lab_b} ({fmt_b}): AUC 2025 {L.f3(c25[0])} (CI low {L.f3(c25[1])}), AUC 2026 {L.f3(c26[0])} (CI low {L.f3(c26[1])}).")


def survivors_table(F, T, W, out, yr, t, alive):
    """14b (critic note 2): per year the trades closed before signal + 3 min (excluded) and the survivors, by class on separate lines, n · $ (the pnl field × 5 as Q1b)."""
    pnl = np.array([float(F.S[j]["pnl"]) * 5 if F.S[j]["pnl"] not in (None, "") else 0.0 for j in T])
    cls = np.array([{"win": "wins", "loss": "small minuses", "stop": "stops"}.get(o, o) for o in out])
    W.append("\nSurvivors only: the trades still open at signal + 3 min enter the read; the trades closed before it are excluded and listed here, one line per class and year "
             "(n · $, $ = the pnl field × 5 as Q1b).\n")
    W.append("| year | class | closed before signal + 3 min (excluded) n · $ | still open at signal + 3 min (read) n · $ |\n|---|---|---|---|")
    for y in ("2025", "2026"):
        for c in ("stops", "small minuses", "wins"):
            m = (yr == y) & (cls == c)
            W.append(f"| {y} | {c} | {int((m & ~alive).sum())} · {pnl[m & ~alive].sum():+.0f} | {int((m & alive).sum())} · {pnl[m & alive].sum():+.0f} |")


def price_score(F, T):
    """the price baseline of 14b: the trade's own adverse move at the last good frame at or before signal + 3 min vs the signal-frame mid, bps (mid ÷ L as
    q1.stop_coming: a short loses when the mid rises); NaN where a frame is missing."""
    ix = F.ix
    sc = np.full(len(T), np.nan)
    for a, j in enumerate(T):
        t = F.S[j]["t"]
        k0, k3 = F.at(j, t), F.at(j, t + WIN)
        if k0 < 0 or k3 < 0:
            continue
        mid = lambda k: (1 + float(F.X[k, ix["bbL_N"]]) * float(F.S[j]["N"]) / 1e4) * (1 + float(F.X[k, ix["spread_bps"]]) / 2e4)  # noqa: E731
        sc[a] = 1e4 * (mid(k3) / mid(k0) - 1)
    return sc


def share_check(F, W, P, has, yr, ref, tag):
    """14a FIX 1: print that `share` is not ≈ 0,5 everywhere — the pooled reference median and p10 / median / p90 of the trades' `share` per year for one depth, one tape
    and one TK-950 feature (the first of each family)."""
    nF = F.X.shape[1]
    W.append(f"\n`share` of three features ({tag}; the reference median is pooled per year over all window frames of all trades with a path):\n")
    W.append("| feature | family | year | pooled reference median | share p10 | share median | share p90 | trades |\n|---|---|---|---|---|---|---|---|")
    for fam in ("depth", "tape", "tk950"):
        nm = next((n for n in F.names if F.fam[n] == fam), None)
        if nm is None:
            continue
        c = F.names.index(nm)
        for y in ("2025", "2026"):
            v = P[has & (yr == y), 2 * nF + c]
            v = v[np.isfinite(v)]
            q = np.percentile(v, [10, 50, 90]) if len(v) else [np.nan] * 3
            W.append(f"| {nm} | {fam} | {y} | {ref[y][c]:.4g} | {q[0]:.3f} | {q[1]:.3f} | {q[2]:.3f} | {len(v)} |")


def run(F, T, M, outd, draws=2000):
    """the pass: M = moments(F, T) of q1.py (value at the signal / max / min before it, values at signal + 3 min, for the comparison rows)."""
    out = np.array([F.S[j]["out"] for j in T])
    yr = np.array([F.S[j]["yr"] for j in T])
    t = np.array([F.S[j]["t"] for j in T], np.int64)
    ex = np.array([int(F.S[j]["exit"]) if F.S[j].get("exit") else 0 for j in T], np.int64)
    warm = ~F.exact[T]
    nF = F.X.shape[1]
    W = ["# TK-968 Q1 path — the 3 minutes before the signal (amendments 14 / 14a) and the 3 minutes after it (14b); sets N / A, trade level, cross-year\n",
         "Per trade and feature over the good frames of the window: mean · slope (mean of the last 60 s − mean of the first 60 s) · share of the frames above the feature's "
         f"POOLED median (per year, over all window frames of all trades with a path). Window rule: ≥ {MIN_FR} good frames and ≥ {MIN_END} in each 60 s end part. Fits without "
         "wu_min, PS-1267 parameters, one thread; AUC of the test year with the setup-level bootstrap CI (2 000 draws); stop = the trade ends in a stop, loss = not a win "
         f"(as Q1c). A label with < {MIN_POS} positives in a test year of either format is «проверка слепа».\n"]
    # ------------------------------------------------------------------------------------------------------------------- before the signal (14 / 14a)
    P, has, nfr, ref = path_matrix(F, T, "pre")
    reps = {"path": (P, "path", ""), "q1c": (np.hstack([M["sig"], M["pre"]]), "q1c", "current (a): value at the signal + max over the 3 min (Q1c)"),
            "vmm": (np.hstack([M["sig"], M["pre"], M["pre_min"]]), "vmm", "beside: value + max + min over the 3 min")}
    base = has & np.isfinite(reps["q1c"][0]).any(1)  # the same trades in every row
    W.append("\n## Before the signal: the 3 minutes (signal − 3 min, signal] (amendments 14, 14a)\n")
    W.append("| year | trades | with a path | excluded (window rule) | stops / small / wins (with a path) | warm format | snapshot-anchored (exact) |\n|---|---|---|---|---|---|---|")
    for y in ("2025", "2026"):
        m = base & (yr == y)
        W.append(f"| {y} | {int((yr == y).sum())} | {int(m.sum())} | {int((yr == y).sum()) - int(m.sum())} | {int((m & (out == 'stop')).sum())} / {int((m & (out == 'loss')).sum())} / "
                 f"{int((m & (out == 'win')).sum())} | {int((m & warm).sum())} | {int((m & ~warm).sum())} |")
    ncols = {st: len(F.cols(st)) for st in SETS}
    W.append(f"\nFeatures: set N {ncols['N']} × 3 = {3 * ncols['N']}, set A {ncols['A']} × 3 = {3 * ncols['A']} path features; frames in the window: median "
             f"{int(np.median(nfr[base])) if base.any() else 0}, min {int(nfr[base].min()) if base.any() else 0}.\n")
    share_check(F, W, P, has, yr, ref, "before the signal")
    W.append("\nTrials: 2 sets × 2 labels × 2 directions = 8 fits per window format, 2 formats (all windows, warm → warm) = 16 fits and 16 AUC reads of the path "
             "(the rule reads 4 (set, label) cells × 2 test years × 2 formats). The comparison representations are fitted and read the same way and are not trials "
             "of the hypothesis. No selection among the fits is made: every fit is printed.")
    res, dif, gains = block(F, W, reps, ["q1c"], {}, base, warm, out, yr, t, draws)
    gain_table(F, W, gains)
    W.append("\n### The rule before the signal (written before the run, amendments 14 / 14a)\n")
    lines, info = decide(res, dif, "pre", {"q1c": "проходит, но не лучше признаков у сигнала"})
    W += lines
    if info["verdict"] == "clear":
        adds = [k for k, bt in info["better"].items() if all(bt.values())]
        W.append("\n" + (f"**путь добавляет к текущим признакам: {', '.join(f'{s} · {l}' for s, l in adds)}** — engine cells from the path may be written by a separate amendment before any "
                         "engine run." if adds else "") + ("" if adds else "No (set, label) that passes adds to the current features: any engine cell reuses the Q1c cells, not the path."))
    elif info["verdict"] == "none":
        if info["seen"]:
            W.append(f"\n**путь за 3 минуты не отделяет {info['lab_ru']}** — no (set, label) that could see has the AUC CI above 0,5 in both years." + best_line(res, info["seen"], "pre") +
                     " No engine cell, no further path variants without a new amendment.")
        else:
            W.append("\n**проверка слепа: ни один ярлык не набирает 15 положительных в тестовом году — путь за 3 минуты не читается.**")
    # ---------------------------------------------------------------------------------------------------------------- after the entry (14b)
    alive = (ex > t + WIN)  # still open at signal + 3 min (q1's post_max / post_min rule)
    Pp, hasp, nfrp, refp = path_matrix(F, T, "post", alive=alive)
    adv = price_score(F, T)
    e180 = M["e180"]
    repsb = {"path": (Pp, "path", ""), "val": (e180, "val", "plain feature values at signal + 3 min")}
    baseb = hasp & alive & np.isfinite(e180).any(1) & np.isfinite(adv)
    W.append("\n## After the entry: the 3 minutes (signal, signal + 3 min], trades still open at signal + 3 min (amendment 14b)\n")
    survivors_table(F, T, W, out, yr, t, alive)
    W.append("\n| year | survivors | with a path and a price | excluded by the window rule or a missing frame | stops / small / wins (read) | warm format | snapshot-anchored (exact) |\n|---|---|---|---|---|---|---|")
    for y in ("2025", "2026"):
        m = baseb & (yr == y)
        n_alive = int((alive & (yr == y)).sum())
        W.append(f"| {y} | {n_alive} | {int(m.sum())} | {n_alive - int(m.sum())} | {int((m & (out == 'stop')).sum())} / {int((m & (out == 'loss')).sum())} / {int((m & (out == 'win')).sum())} | "
                 f"{int((m & warm).sum())} | {int((m & ~warm).sum())} |")
    share_check(F, W, Pp, hasp, yr, refp, "after the entry")
    W.append("\nTrials of 14b stage 1: the same 16 fits / 16 AUC reads of the path as in 14 (2 sets × 2 labels × 2 directions × 2 formats); the plain values at + 3 min and the price "
             "baseline are comparisons, not trials. The trials of any stage-2 action are counted together with P-3 (add-on 341…352 / 361 / 362, stop-be 301…312, the exit / cut families "
             "21…52) in the stage-2 amendment.")
    resb, difb, gainsb = block(F, W, repsb, ["val"], {"price": ("price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model", adv)},
                               baseb, warm, out, yr, t, draws)
    gain_table(F, W, gainsb)
    W.append("\n### The rule after the entry (written before the run, amendment 14b)\n")
    linesb, infob = decide(resb, difb, "post", {"val": "passes, no better than the values at + 3 min", "price": "passes, no better than the price at + 3 min"})
    W += linesb
    if infob["verdict"] == "clear":
        ok = [k for k, bt in infob["better"].items() if all(bt.values())]
        W.append("\n" + (f"**Stage 2 may be written (its own amendment, the cell list, causal at signal + 3 min): {', '.join(f'{s} · {l}' for s, l in ok)}** — the path beats the plain values and the price "
                         "baseline in both years in both formats." if ok else "No (set, label) that passes beats both the plain values and the price at + 3 min: no stage 2."))
    elif infob["verdict"] == "none":
        if infob["seen"]:
            W.append(f"\n**путь первых 3 минут после входа не отделяет {infob['lab_ru']}** — no (set, label) that could see has the AUC CI above 0,5 in both years." + best_line(resb, infob["seen"], "post") +
                     " No stage 2.")
        else:
            W.append("\n**проверка слепа: ни один ярлык среди выживших не набирает 15 положительных в тестовом году — путь после входа не читается. No stage 2.**")
    open(f"{outd}/q1-path.md", "w", encoding="utf-8").write("\n".join(W) + "\n")
    print("q1 path done", flush=True)
    return res, resb
