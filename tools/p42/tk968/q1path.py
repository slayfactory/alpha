#!/usr/bin/env python3
"""TK-968 amendments 14 / 14a / 14b / 14c (R6, the owner's own question «за 3 минуты до сетапа сам сетап и после 3 минуты»): does the PATH of the pressure features
over the 3 minutes BEFORE the signal (14, 14a) and over the 3 minutes AFTER it (14b) separate stops / small minuses from wins better than the features at the
corresponding moment? Trade level, cross-year, sets N and A, decision fits without wu_min. Run as a mode of q1.py:

  TK968_Q1_PASS=path python3 q1.py <feat out dir> <out dir>        -> <out dir>/q1-path.md      (no pickle, no sidecar is touched)

Per trade and per feature, over the good frames of the window (before: (signal − 3 min, signal]; after: (signal, signal + 3 min], only trades still open at
signal + 3 min, as q1's post_max / post_min): mean · slope = mean of the last 60 s − mean of the first 60 s · share = the share of the trade's finite window
frames strictly above the feature's POOLED median (14a FIX 1: the median over all window frames of all trades of the same year with a path, label-free, per
year). Window rule: ≥ 100 good frames and ≥ 10 in each 60 s end part, else the trade has no path and leaves every row of the pass (printed per year).
Models: LightGBM with the PS-1267 parameters (lib968.fit, one thread), train one year -> predict the other (2025 -> 2026, 2026 -> 2025), labels stop and loss
(= not a win, as Q1c; 14b adds «remaining P&L after + 3 min < 0»), AUC of the test year with the setup-level bootstrap CI (2 000 draws).
14c (the rule): the GATE is the pooled set («all windows») in both test years — a pass = the AUC CI low above 0,5 in both years; «adds / beats» = the paired CI
path − comparison above 0 in both years. The window FORMAT is a print beside: in the 2026 test year the exact and the warm trades are listed separately (n,
positives, AUC, the paired Δ); a format subset with n ≥ 30 and ≥ 15 positives whose AUC CI lies WHOLLY on the other side of 0,5 than the pooled one, or whose paired Δ CI lies wholly
opposite (14c-1), turns the pass into «не ясно: формат»; a crossing CI and a smaller subset decide nothing. The «warm → warm» fits (train AND test on warm trades) are printed beside and
decide nothing. A label with < 15 positives in a test year is «проверка слепа» and never a pass; the power line states the smallest AUC the rule finds at 80 % power (14c-1; 50 % line beside)
(Hanley–McNeil, 0,5 + 2,80 · SE0; 50 %: 0,5 + 1,96 · SE0) and a «no pass» of a label whose smallest visible AUC exceeds 0,60 in a test year reads «проверка слепа», not «не отделяет».
Printed beside, deciding nothing: the pooled month-blocked read (both years, leave one month out), the single-feature search table with 200 label shuffles.
Comparisons on the SAME trades and folds. Before: the Q1c features (value at the signal + max over [signal − 3 min, signal)) and the same + min. After: the plain
feature values at signal + 3 min and the price baseline (the trade's own adverse move at signal + 3 min vs the signal-frame mid, bps; no model).
"""
import os
import warnings

import numpy as np

import lib968 as L

WIN, TAIL = 180_000, 60_000
MIN_FR, MIN_END, MIN_POS = 100, 10, 15
STATS = ("mean", "slope", "share above the pooled median")
STATS_SHORT = ("mean", "slope", "share")
SETS = ("N", "A")
LABELS = ("stop", "loss")  # the labels of the window before the signal; 14b adds «rem»
LABELS_POST = ("stop", "loss", "rem")
LAB_RU = {"stop": "стопы", "loss": "минусы", "rem": "остаток после + 3 мин < 0"}
FORMATS = ("all windows", "warm → warm")  # the first is the gate, the second a print beside
YEARS = (("2025", "2026"), ("2026", "2025"))  # (train year, test year)
NBLOCKS = {"path": 3, "q1c": 2, "vmm": 3, "val": 1}
POWER_REF = 0.60  # 14c: the smallest AUC the rule is meant to find; a label that cannot see it in a test year is blind for a «no pass»
FMT_MIN_N, FMT_MIN_POS = 30, 15  # 14c: the 2026 format subset that can say «не ясно: формат»
SEARCH_THR, SEARCH_DRAWS = 0.07, 200  # 14c 4d
MULT, POS_USD = 5.0, 1500.0  # money = the pnl field × 5 (Q1b, tight_stop.py); the P-42 position $1 500


def min_visible_auc(n, k, z=2.80):
    """14c 4a (critic 14c-prereg PASS): the smallest AUC the rule finds with 80 % power at k positives among n: 0,5 + 2,80 · SE0 (z = 1,96 + 0,84);
    z = 1,96 = the 50 % line (CI low just above 0,5), printed beside. SE0 = sqrt((n + 1) / (12 k (n − k))) (Hanley–McNeil, null AUC 0,5)."""
    if k < 1 or n - k < 1:
        return np.nan
    return 0.5 + z * float(np.sqrt((n + 1) / (12.0 * k * (n - k))))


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




def month_blocked(Xs, y, t, mo, mask):
    """14c 4c: leave one month out over both years pooled -> the out-of-fold scores of the trades in `mask`."""
    p = np.full(len(y), np.nan)
    for m_ in sorted(set(mo[mask])):
        te, tr = mask & (mo == m_), mask & (mo != m_)
        if y[tr].sum() < 5 or (~y[tr]).sum() < 5:
            continue
        b, _, _ = L.fit(Xs[tr], y[tr], t[tr], theta=False)
        p[te] = b.predict(Xs[te])
    return p


def read_pooled(y, p, mask, draws=2000):
    """AUC of the trades in `mask` (both years pooled) with the setup-level CI -> (auc, lo, hi, n, positives)."""
    m = mask & np.isfinite(p)
    if m.sum() < 3 or y[m].all() or not y[m].any():
        return np.nan, np.nan, np.nan, int(m.sum()), int(y[m].sum())
    lo, hi = L.Boot(y[m], p[m], np.arange(int(m.sum())), draws=draws).ci()
    return L.auc(y[m], p[m]), lo, hi, int(m.sum()), int(y[m].sum())


def point_diff(y, p_path, p_comp):
    """AUC(path) − AUC(comparison) on the trades where both are finite (NaN when a class is empty)."""
    m = np.isfinite(p_path) & np.isfinite(p_comp)
    if m.sum() < 3 or y[m].all() or not y[m].any():
        return np.nan
    return L.auc(y[m], p_path[m]) - L.auc(y[m], p_comp[m])


def format_split(y, ps, yr, mask, exT, names):
    """14c: the 2026 test trades split by window format (the pooled model's scores): n, positives, AUC of the path, the paired Δ point estimate vs every comparison;
    + the pooled 2026 values. 2025 is warm only: nothing to split."""
    out = {}
    for nm, sub in (("exact", exT), ("warm", ~exT)):
        m = mask & (yr == "2026") & sub & np.isfinite(ps["path"])
        ok = m.sum() >= 3 and 0 < int(y[m].sum()) < int(m.sum())
        ci = L.Boot(y[m], ps["path"][m], np.arange(int(m.sum())), draws=2000).ci() if ok else (np.nan, np.nan)
        dci = {c: (L.paired_diff_ci(y[m], ps[c][m], ps["path"][m], np.arange(int(m.sum())))[1:3] if ok else (np.nan, np.nan)) for c in names}
        out[nm] = dict(n=int(m.sum()), k=int(y[m].sum()), auc=L.auc(y[m], ps["path"][m]) if ok else np.nan, ci=ci,
                       delta={c: point_diff(y[m], ps["path"][m], ps[c][m]) for c in names}, dci=dci)
    m = mask & (yr == "2026") & np.isfinite(ps["path"])
    ok = m.sum() >= 3 and 0 < int(y[m].sum()) < int(m.sum())
    out["pooled"] = dict(n=int(m.sum()), k=int(y[m].sum()), auc=L.auc(y[m], ps["path"][m]) if ok else np.nan, delta={c: point_diff(y[m], ps["path"][m], ps[c][m]) for c in names})
    return out


def ci_txt(ci):
    return "" if ci is None else f" [{L.f3(ci[0])}; {L.f3(ci[1])}]"


def format_flag(fs):
    """14c: -> (reasons the pass reads «не ясно: формат», notes). A 2026 format subset with n ≥ 30 and ≥ 15 positives decides: its AUC CI wholly on the other side of 0,5 than the pooled
    2026 one, or its paired Δ CI wholly opposite to the pooled Δ (14c-1); a crossing CI is a note. Smaller subsets: «мало для проверки формата», nothing decided."""
    reasons, notes = [], []
    pool = fs["pooled"]
    for nm in ("exact", "warm"):
        s = fs[nm]
        if s["n"] < FMT_MIN_N or s["k"] < FMT_MIN_POS:
            notes.append(f"{nm}: мало для проверки формата (n {s['n']}, positives {s['k']})")
            continue
        # critic 14c-prereg PASS: the flag fires only when the subset's CI lies WHOLLY on the other side; a crossing CI is printed and decides nothing
        lo, hi = s["ci"]
        if np.isfinite(pool["auc"]) and np.isfinite(lo) and ((pool["auc"] > 0.5 and hi < 0.5) or (pool["auc"] < 0.5 and lo > 0.5)):
            reasons.append(f"{nm} 2026: AUC {L.f3(s['auc'])} [{L.f3(lo)}; {L.f3(hi)}] lies wholly on the other side of 0,5 than the pooled {L.f3(pool['auc'])} (n {s['n']}, positives {s['k']})")
        elif np.isfinite(s["auc"]) and np.isfinite(pool["auc"]) and (s["auc"] - 0.5) * (pool["auc"] - 0.5) < 0:
            notes.append(f"{nm} 2026: AUC {L.f3(s['auc'])} [{L.f3(lo)}; {L.f3(hi)}] on the other side of 0,5, CI crosses 0,5 — «знак другой, CI пересекает — формат не проверен», decides nothing")
        for c, d in s["delta"].items():
            dlo, dhi = s["dci"][c]
            pd = pool["delta"][c]
            if np.isfinite(pd) and np.isfinite(dlo) and ((pd > 0 and dhi < 0) or (pd < 0 and dlo > 0)):
                reasons.append(f"{nm} 2026: paired Δ path − {c} {L.f3(d)} [{L.f3(dlo)}; {L.f3(dhi)}] lies wholly opposite to the pooled {L.f3(pd)} (n {s['n']}, positives {s['k']})")
            elif np.isfinite(d) and np.isfinite(pd) and d * pd < 0:
                notes.append(f"{nm} 2026: paired Δ path − {c} {L.f3(d)} [{L.f3(dlo)}; {L.f3(dhi)}] opposite sign, CI crosses 0 — «знак другой, CI пересекает — формат не проверен», decides nothing")
    return reasons, notes


def block(F, W, reps, comps, scores, base, exT, labvec, yr, t, mo, draws=2000):
    """the fits and tables of one window. reps = {name: (matrix, kind, label)} with 'path' first; comps = the representations the paired difference is taken against;
    scores = {name: (label, score vector)} baselines without a model; labvec = {label: bool vector}. FORMATS[0] (all windows) is the gate and also gets the 2026 format
    split and the pooled month-blocked read; FORMATS[1] (warm → warm) is printed beside. -> (results[(fmt, st, lab)], diffs[(fmt, st, lab, comp)], gains, fsplit[(st, lab)])."""
    results, diffs, gains, fsplit = {}, {}, {}, {}
    names = list(comps) + list(scores)
    for fmt, mask in zip(FORMATS, (base, base & ~exT)):
        W.append(f"\n### {fmt}: " + ("the GATE — AUC of the test year [setup-bootstrap CI] · trades (positives)" if fmt == FORMATS[0] else
                                     "printed beside, decides nothing — train AND test on warm trades only; AUC of the test year [CI] · trades (positives)") + "\n")
        W.append("| set | label | features | AUC 2025 (model on 2026) | AUC 2026 (model on 2025) | " + " | ".join(f"path − {n}, 2025 [CI] | path − {n}, 2026 [CI]" for n in names) + " |\n|" +
                 "---|" * (5 + 2 * len(names)))
        mbrows = []
        for st in SETS:
            for lab in labvec:
                y = labvec[lab]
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
                if fmt == FORMATS[0]:
                    fsplit[(st, lab)] = format_split(y, ps, yr, mask, exT, names)
                    mp = {"path": month_blocked(reps["path"][0][:, set_cols(F, st, reps["path"][1])], y, t, mo, mask)}
                    c0 = list(comps)[0]
                    mp[c0] = month_blocked(reps[c0][0][:, set_cols(F, st, reps[c0][1])], y, t, mo, mask)
                    for nm, (_, sc) in scores.items():
                        mp[nm] = np.where(mask, sc, np.nan)
                    dm = L.paired_diff_ci(y[mask & np.isfinite(mp["path"]) & np.isfinite(mp[c0])], mp[c0][mask & np.isfinite(mp["path"]) & np.isfinite(mp[c0])],
                                          mp["path"][mask & np.isfinite(mp["path"]) & np.isfinite(mp[c0])], np.arange(int((mask & np.isfinite(mp["path"]) & np.isfinite(mp[c0])).sum())), draws=draws)
                    mbrows.append((st, lab, {k: read_pooled(y, v, mask, draws) for k, v in mp.items()}, dm, c0))
        if mbrows:
            W.append("\n#### Pooled month-blocked read (both years pooled, leave one month out) — printed beside the cross-year fits, decides nothing, not a trial\n")
            W.append("| set | label | path | " + list(comps)[0] + " | " + "".join(f"{n} | " for n in scores) + "paired path − " + list(comps)[0] + " [CI] · n |\n|" +
                     "---|" * (4 + len(scores)) + "---|")
            for st, lab, rd, dm, c0 in mbrows:
                W.append(f"| {st} | {lab} | {cell_txt(rd['path'])} | {cell_txt(rd[c0])} | " + "".join(f"{cell_txt(rd[n])} | " for n in scores) + f"{L.f3(dm[0])} [{L.f3(dm[1])}; {L.f3(dm[2])}] · {dm[3]} |")
    # 14c: the 2026 format split (print beside; may turn a pass into «не ясно: формат»)
    W.append("\n#### 2026 test year by window format (the pooled model's scores) — printed beside; 2025 is warm only. A subset with n ≥ 30 and ≥ 15 positives whose AUC CI lies WHOLLY on the "
             "other side of 0,5 / whose paired Δ CI lies wholly opposite to the pooled Δ turns a pass into «не ясно: формат»; a crossing CI is printed only; a smaller subset decides nothing.\n")
    W.append("| set | label | subset | n | positives | AUC path [CI] | " + " | ".join(f"Δ path − {n} [CI]" for n in names) + " | status |\n|" + "---|" * (7 + len(names)))
    for (st, lab), fs in fsplit.items():
        reasons, notes = format_flag(fs)
        for nm in ("pooled", "exact", "warm"):
            s = fs[nm]
            small = nm != "pooled" and (s["n"] < FMT_MIN_N or s["k"] < FMT_MIN_POS)
            W.append(f"| {st} | {lab} | {'2026 pooled' if nm == 'pooled' else '2026 ' + nm} | {s['n']} | {s['k']} | {L.f3(s['auc'])}{ci_txt(s.get('ci'))} | " +
                     " | ".join(L.f3(s["delta"][c]) + ci_txt(s.get("dci", {}).get(c)) for c in names) +
                     f" | {'мало для проверки формата' if small else ('decides' if nm != 'pooled' else '')} |")
    return results, diffs, gains, fsplit


def gain_table(F, W, gains):
    W.append("\nWhere the path model's gain sits (share of the total split gain by statistic, mean of the two directions; descriptive, no verdict):\n")
    W.append("| format | set | label | " + " | ".join(STATS) + " |\n|---|---|---|---|---|---|")
    for (fmt, st, lab), g in gains.items():
        if not g:
            continue
        k = len(F.cols(st))
        tot = np.mean([np.array([x[b * k:(b + 1) * k].sum() for b in range(3)]) / max(x.sum(), 1e-12) for x in g], 0)
        W.append(f"| {fmt} | {st} | {lab} | " + " | ".join(f"{100 * v:.0f} %" for v in tot) + " |")


def search_table(F, W, Pm, base, yr, labvec, tag, seed=968):
    """14c 4d (search mode, В-263): per path feature the single-feature AUC in each year; the features with the same sign and |AUC − 0,5| ≥ 0,07 in both years; their count
    under 200 label shuffles within year (the same rank-once AUC matrix as Q1a). Printed, decides nothing."""
    from q1 import rank_auc_matrix
    nF = F.X.shape[1]
    nm = [f"{F.names[c]} · {STATS_SHORT[b]}" for b in range(3) for c in range(nF)]
    rng = np.random.default_rng(seed)
    W.append(f"\n#### Search table ({tag}): single path features, the AUC within each year (value vs label, no model); «found» = the same sign and |AUC − 0,5| ≥ {SEARCH_THR:.2f} in both years; "
             f"{3 * nF} features × {len(labvec)} labels; the null = the same count after {SEARCH_DRAWS} label shuffles within year. Printed, decides nothing.\n")
    W.append("| label | found | null mean | null p95 | share of shuffles with ≥ found | best features (AUC 2025 / 2026) |\n|---|---|---|---|---|---|")
    for lab, y in labvec.items():
        A, X, Ysh = {}, {}, {}
        for yy in ("2025", "2026"):
            m = base & (yr == yy)
            X[yy] = Pm[m]
            yl = y[m]
            A[yy] = rank_auc_matrix(yl.astype(float)[None, :], X[yy])[0] if 0 < yl.sum() < len(yl) else np.full(3 * nF, np.nan)
            Ysh[yy] = np.stack([rng.permutation(yl) for _ in range(SEARCH_DRAWS)]).astype(float)

        def sep(a25, a26):
            return (np.abs(a25 - 0.5) >= SEARCH_THR) & (np.abs(a26 - 0.5) >= SEARCH_THR) & (np.sign(a25 - 0.5) == np.sign(a26 - 0.5))
        found = sep(A["2025"], A["2026"])
        null = sep(rank_auc_matrix(Ysh["2025"], X["2025"]), rank_auc_matrix(Ysh["2026"], X["2026"])).sum(1)
        best = np.argsort(-np.where(found, np.fmin(np.abs(A["2025"] - 0.5), np.abs(A["2026"] - 0.5)), -1))[:min(5, int(found.sum()))]
        W.append(f"| {lab} | {int(found.sum())} | {null.mean():.1f} | {np.percentile(null, 95):.0f} | {(1 + int((null >= found.sum()).sum())) / (1 + SEARCH_DRAWS):.3f} | " +
                 ("; ".join(f"{nm[i]} ({A['2025'][i]:.3f} / {A['2026'][i]:.3f})" for i in best) if len(best) else "none") + " |")


def power_lines(results, labels):
    """14c 4a: per label the positives and the smallest AUC the rule finds at 80 % power per test year (all windows) and the readings that follow from it."""
    lines, weak, pos = [], {}, {}
    for lab in labels:
        cs = results[(SETS[0], lab)]
        pos[lab] = (cs[0][4], cs[1][4])
        amin = [min_visible_auc(c[3], c[4]) for c in cs]
        a50 = [min_visible_auc(c[3], c[4], z=1.96) for c in cs]
        weak[lab] = bool(any(np.isfinite(a) and a > POWER_REF for a in amin))
        lines.append(f"- {LAB_RU[lab]}: positives {cs[0][4]} of {cs[0][3]} (2025) / {cs[1][4]} of {cs[1][3]} (2026); base rate {100 * cs[0][4] / max(cs[0][3], 1):.1f} % / "
                     f"{100 * cs[1][4] / max(cs[1][3], 1):.1f} %; the smallest AUC the rule finds at 80 % power {L.f3(amin[0])} / {L.f3(amin[1])} (50 %: {L.f3(a50[0])} / {L.f3(a50[1])}; Hanley–McNeil)" +
                     (f" — above {L.f3(POWER_REF)}: a «no pass» reads «проверка слепа»" if weak[lab] else f" — not above {L.f3(POWER_REF)}"))
    return lines, weak, pos


def decide(results, diffs, fsplit, comp_words, labels):
    """the rules of 14 / 14a / 14b / 14c (written before the run); results / diffs are the GATE (all windows) ones: results[(st, lab)] = [cell 2025, cell 2026],
    diffs[(st, lab, comparison)] = [paired path − comparison per test year]. -> (lines, info)."""
    lines, clear, better, flag = [], [], {}, {}
    pl, weak, pos = power_lines(results, labels)
    lines.append("Power (14c 4a):")
    lines += pl
    blind = {lab: min(pos[lab]) < MIN_POS for lab in labels}
    lines.append("")
    for lab in labels:
        if blind[lab]:
            lines.append(f"- {LAB_RU[lab]}: проверка слепа ({pos[lab][0]} / {pos[lab][1]} positives per test year, < {MIN_POS}): neither a pass nor a negative reading")
    for st in SETS:
        for lab in labels:
            if blind[lab]:
                continue
            ok = passes(*results[(st, lab)])
            lines.append(f"- set {st} · {lab}: gate (all windows) " + ("AUC CI above 0,5 in both years: " + " / ".join(f"{L.f3(c[0])} [{L.f3(c[1])}; {L.f3(c[2])}]" for c in results[(st, lab)]) if ok else "no pass"))
            if ok:
                clear.append((st, lab))
                better[(st, lab)] = {c: beats(diffs[(st, lab, c)]) for c in comp_words}
                flag[(st, lab)] = format_flag(fsplit[(st, lab)])
    seen = [lab for lab in labels if not blind[lab] and not weak[lab]]
    lab_ru = " / ".join(LAB_RU[lab] for lab in seen)
    if clear:
        lines.append(f"\n**The path separates (gate: all windows, both years): {', '.join(f'{s} · {l}' for s, l in clear)}.**")
        for (st, lab), bt in better.items():
            reasons, notes = flag[(st, lab)]
            for c, ok in bt.items():
                d = diffs[(st, lab, c)]
                dtxt = " / ".join(f"{L.f3(x[0])} [{L.f3(x[1])}; {L.f3(x[2])}]" for x in d)
                lines.append(f"- {st} · {lab} vs {c}: paired path − {c} 2025 / 2026 {dtxt} — " + ("above 0 in both years" if ok else f"**{comp_words[c]}** (the paired CI is not above 0 in both years)"))
            if reasons:
                lines.append(f"- {st} · {lab}: **не ясно: формат** — " + "; ".join(reasons))
            for n_ in notes:
                lines.append(f"- {st} · {lab}: {n_}")
    for lab in labels:  # the labels with no pass: the reading depends on what the rule could see
        if not blind[lab] and not any(l == lab for _, l in clear):
            lines.append(f"- {LAB_RU[lab]}: no pass — " + ("**проверка слепа** (the smallest visible AUC is above " + L.f3(POWER_REF) + " in a test year)" if weak[lab] else "**не отделяет**"))
    return lines, dict(blind=blind, weak=weak, clear=clear, better=better, flag=flag, seen=seen, lab_ru=lab_ru)


def best_line(results, labels):
    """the best (set, label) by the weaker CI lower bound (all windows), among the given labels."""
    cand = [(k, v) for k, v in results.items() if k[1] in labels]
    if not cand:
        return ""
    (st_b, lab_b), (c25, c26) = max(cand, key=lambda kv: float(np.nan_to_num(np.fmin(kv[1][0][1], kv[1][1][1]), nan=-1.0)))
    return f" Best by the weaker lower bound: {st_b} · {lab_b}: AUC 2025 {L.f3(c25[0])} (CI low {L.f3(c25[1])}), AUC 2026 {L.f3(c26[0])} (CI low {L.f3(c26[1])})."


def survivors_table(F, T, W, out, yr, t, alive):
    """14b (critic note 2): per year the trades closed before signal + 3 min (excluded) and the survivors, by class on separate lines, n · $ (the pnl field × 5 as Q1b);
    + the reach line (share of the class $ still open at + 3 min)."""
    pnl = np.array([float(F.S[j]["pnl"]) * MULT if F.S[j]["pnl"] not in (None, "") else 0.0 for j in T])
    cls = np.array([{"win": "wins", "loss": "small minuses", "stop": "stops"}.get(o, o) for o in out])
    W.append("\nSurvivors only: the trades still open at signal + 3 min enter the read; the trades closed before it are excluded and listed here, one line per class and year "
             "(n · $, $ = the pnl field × 5 as Q1b).\n")
    W.append("| year | class | closed before signal + 3 min (excluded) n · $ | still open at signal + 3 min (read) n · $ | share of the class $ still open |\n|---|---|---|---|---|")
    for y in ("2025", "2026"):
        for c in ("stops", "small minuses", "wins"):
            m = (yr == y) & (cls == c)
            tot, op = pnl[m].sum(), pnl[m & alive].sum()
            W.append(f"| {y} | {c} | {int((m & ~alive).sum())} · {pnl[m & ~alive].sum():+.0f} | {int((m & alive).sum())} · {op:+.0f} | {100 * op / tot if tot else float('nan'):.0f} % |")
    W.append("\nReach (14b § 1): the + 3 min moment holds the share of the stop $ and of the small-minus $ shown in the last column; the small-minus line can only be cut earlier.")


def price_score(F, T, dt=WIN):
    """the price baseline of 14b: the trade's own adverse move at the last good frame at or before signal + dt (3 min; the price print also + 60 s) vs the signal-frame
    mid, bps (mid ÷ L as q1.stop_coming: a short loses when the mid rises); NaN where a frame is missing."""
    ix = F.ix
    sc = np.full(len(T), np.nan)
    for a, j in enumerate(T):
        t = F.S[j]["t"]
        k0, k3 = F.at(j, t), F.at(j, t + dt)
        if k0 < 0 or k3 < 0:
            continue
        mid = lambda k: (1 + float(F.X[k, ix["bbL_N"]]) * float(F.S[j]["N"]) / 1e4) * (1 + float(F.X[k, ix["spread_bps"]]) / 2e4)  # noqa: E731
        sc[a] = 1e4 * (mid(k3) / mid(k0) - 1)
    return sc


def share_check(F, W, P, has, yr, ref, tag):
    """14a FIX 1: print that `share` is not ≈ 0,5 everywhere — the pooled reference median and p10 / median / p90 of the trades' `share` per year for one depth, one tape
    and one TK-950 feature (the first of each family)."""
    nF = F.X.shape[1]
    W.append(f"\n`share` of three features ({tag}; the reference median is pooled per year over all window frames of all trades with a path — it uses the TEST year's later trades too: "
             "an engine cell would need the training-year median, 14c 4e):\n")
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


def gate_view(results, diffs):
    """the gate's slice of block()'s output: FORMATS[0] only."""
    f0 = FORMATS[0]
    return ({(st, lab): v for (fm, st, lab), v in results.items() if fm == f0}, {(st, lab, c): v for (fm, st, lab, c), v in diffs.items() if fm == f0})


def run(F, T, M, outd, draws=2000):
    """the pass: M = moments(F, T) of q1.py (value at the signal / max / min before it, values at signal + 3 min, for the comparison rows)."""
    out = np.array([F.S[j]["out"] for j in T])
    yr = np.array([F.S[j]["yr"] for j in T])
    mo = np.array([F.S[j]["mo"] for j in T])
    t = np.array([F.S[j]["t"] for j in T], np.int64)
    ex = np.array([int(F.S[j]["exit"]) if F.S[j].get("exit") else 0 for j in T], np.int64)
    exT = F.exact[T]
    nF = F.X.shape[1]
    W = ["# TK-968 Q1 path — the 3 minutes before the signal (amendments 14 / 14a / 14c) and the 3 minutes after it (14b / 14c); sets N / A, trade level, cross-year\n",
         "Per trade and feature over the good frames of the window: mean · slope (mean of the last 60 s − mean of the first 60 s) · share of the frames above the feature's "
         f"POOLED median (per year, over all window frames of all trades with a path). Window rule: ≥ {MIN_FR} good frames and ≥ {MIN_END} in each 60 s end part. Fits without "
         "wu_min, PS-1267 parameters, one thread; AUC of the test year with the setup-level bootstrap CI (2 000 draws); stop = the trade ends in a stop, loss = not a win "
         f"(as Q1c). Gate (14c) = all windows, both test years; the window format and the month-blocked read are printed beside. A label with < {MIN_POS} positives in a test year "
         "is «проверка слепа».\n"]
    # ------------------------------------------------------------------------------------------------------------------- before the signal (14 / 14a / 14c)
    P, has, nfr, ref = path_matrix(F, T, "pre")
    reps = {"path": (P, "path", ""), "q1c": (np.hstack([M["sig"], M["pre"]]), "q1c", "current (a): value at the signal + max over the 3 min (Q1c)"),
            "vmm": (np.hstack([M["sig"], M["pre"], M["pre_min"]]), "vmm", "beside: value + max + min over the 3 min")}
    base = has & np.isfinite(reps["q1c"][0]).any(1)  # the same trades in every row
    labvec = {"stop": out == "stop", "loss": out != "win"}
    W.append("\n## Before the signal: the 3 minutes (signal − 3 min, signal] (amendments 14, 14a, 14c)\n")
    W.append("| year | trades | with a path | excluded (window rule) | stops / small / wins (with a path) | warm format | snapshot-anchored (exact) |\n|---|---|---|---|---|---|---|")
    for y in ("2025", "2026"):
        m = base & (yr == y)
        W.append(f"| {y} | {int((yr == y).sum())} | {int(m.sum())} | {int((yr == y).sum()) - int(m.sum())} | {int((m & (out == 'stop')).sum())} / {int((m & (out == 'loss')).sum())} / "
                 f"{int((m & (out == 'win')).sum())} | {int((m & ~exT).sum())} | {int((m & exT).sum())} |")
    ncols = {st: len(F.cols(st)) for st in SETS}
    W.append(f"\nFeatures: set N {ncols['N']} × 3 = {3 * ncols['N']}, set A {ncols['A']} × 3 = {3 * ncols['A']} path features; frames in the window: median "
             f"{int(np.median(nfr[base])) if base.any() else 0}, min {int(nfr[base].min()) if base.any() else 0}.\n")
    share_check(F, W, P, has, yr, ref, "before the signal")
    W.append("\nTrials: 2 sets × 2 labels × 2 directions = 8 fits in the gate (all windows) and 8 more beside (warm → warm, printed, deciding nothing); the rule reads 4 (set, label) cells × 2 "
             "test years. The comparison representations are fitted and read the same way and are not trials of the hypothesis; the month-blocked fits and the search table are printed "
             "beside and are not trials of the rule.")
    res, dif, gains, fsplit = block(F, W, reps, ["q1c"], {}, base, exT, labvec, yr, t, mo, draws)
    gain_table(F, W, gains)
    search_table(F, W, P, base, yr, labvec, "before the signal")
    W.append("\n### The rule before the signal (written before the run, amendments 14 / 14a / 14c)\n")
    rg, dg = gate_view(res, dif)
    lines, info = decide(rg, dg, fsplit, {"q1c": "проходит, но не лучше признаков у сигнала"}, LABELS)
    W += lines
    if info["clear"]:
        adds = [k for k in info["clear"] if all(info["better"][k].values()) and not info["flag"][k][0]]
        W.append("\n" + (f"**путь добавляет к текущим признакам: {', '.join(f'{s} · {l}' for s, l in adds)}** — engine cells from the path may be written by a separate amendment before any "
                         "engine run (an engine cell needs the training-year median as the share reference)." if adds else
                         "No (set, label) that passes adds to the current features without a format doubt: any engine cell reuses the Q1c cells, not the path."))
    elif info["seen"]:
        W.append(f"\n**путь за 3 минуты не отделяет {info['lab_ru']}** — no (set, label) that could see has the AUC CI above 0,5 in both years." + best_line(rg, info["seen"]) +
                 " No engine cell, no further path variants without a new amendment.")
    else:
        W.append("\n**проверка слепа: ни один ярлык не может увидеть эффект в тестовом году — путь за 3 минуты не читается.**")
    # ---------------------------------------------------------------------------------------------------------------- after the entry (14b / 14c)
    alive = (ex > t + WIN)  # still open at signal + 3 min (q1's post_max / post_min rule)
    Pp, hasp, nfrp, refp = path_matrix(F, T, "post", alive=alive)
    adv = price_score(F, T)
    e180 = M["e180"]
    pnl_usd = np.array([float(F.S[j]["pnl"]) * MULT if F.S[j]["pnl"] not in (None, "") else np.nan for j in T])
    rem = pnl_usd - (-POS_USD * adv / 1e4)  # the final $ − the $ marked at + 3 min (the mid vs the signal-frame mid, a $ 1 500 position): what the trade makes AFTER + 3 min (оценка)
    repsb = {"path": (Pp, "path", ""), "val": (e180, "val", "plain feature values at signal + 3 min")}
    baseb = hasp & alive & np.isfinite(e180).any(1) & np.isfinite(adv) & np.isfinite(rem)
    labvecb = {"stop": out == "stop", "loss": out != "win", "rem": np.where(np.isfinite(rem), rem < 0, False)}
    W.append("\n## After the entry: the 3 minutes (signal, signal + 3 min], trades still open at signal + 3 min (amendments 14b, 14c)\n")
    survivors_table(F, T, W, out, yr, t, alive)
    W.append("\n| year | survivors | with a path and a price | excluded by the window rule or a missing frame | stops / small / wins (read) | warm format | snapshot-anchored (exact) |\n|---|---|---|---|---|---|---|")
    for y in ("2025", "2026"):
        m = baseb & (yr == y)
        n_alive = int((alive & (yr == y)).sum())
        W.append(f"| {y} | {n_alive} | {int(m.sum())} | {n_alive - int(m.sum())} | {int((m & (out == 'stop')).sum())} / {int((m & (out == 'loss')).sum())} / {int((m & (out == 'win')).sum())} | "
                 f"{int((m & ~exT).sum())} | {int((m & exT).sum())} |")
    W.append("\nBase rates among the survivors read (the bar the model must beat; the label «rem» = the remaining P&L after + 3 min < 0, the final $ − the $ marked at + 3 min):\n")
    W.append("| year | stop rate | loss (not a win) rate | rem < 0 rate | n |\n|---|---|---|---|---|")
    for y in ("2025", "2026"):
        m = baseb & (yr == y)
        n = max(int(m.sum()), 1)
        W.append(f"| {y} | {100 * labvecb['stop'][m].sum() / n:.1f} % | {100 * labvecb['loss'][m].sum() / n:.1f} % | {100 * labvecb['rem'][m].sum() / n:.1f} % | {int(m.sum())} |")
    share_check(F, W, Pp, hasp, yr, refp, "after the entry")
    W.append("\nTrials of 14b stage 1: 2 sets × 3 labels (stop, loss, rem) × 2 directions = 12 fits in the gate (all windows) and 12 beside (warm → warm): 24 fits and 24 AUC reads of the path "
             "printed, 12 of them decide. The plain values at + 3 min and the price baseline are comparisons, not trials. The trials of any stage-2 action are counted together with P-3 "
             "(add-on 341…352 / 361 / 362, stop-be 301…312, the exit / cut families 21…52) in the stage-2 amendment.")
    resb, difb, gainsb, fsplitb = block(F, W, repsb, ["val"], {"price": ("price baseline: adverse move at signal + 3 min vs the signal-frame mid, bps (a short's P&L = its negative); no model", adv)},
                                        baseb, exT, labvecb, yr, t, mo, draws)
    gain_table(F, W, gainsb)
    search_table(F, W, Pp, baseb, yr, labvecb, "after the entry")
    W.append("\n### The rule after the entry (written before the run, amendments 14b / 14c)\n")
    rgb, dgb = gate_view(resb, difb)
    linesb, infob = decide(rgb, dgb, fsplitb, {"val": "passes, no better than the values at + 3 min", "price": "passes, no better than the price at + 3 min"}, LABELS_POST)
    W += linesb
    if infob["clear"]:
        ok = [k for k in infob["clear"] if all(infob["better"][k].values()) and not infob["flag"][k][0]]
        W.append("\n" + (f"**Stage 2 may be written (its own amendment, the cell list, causal at signal + 3 min; exit all and add ×1,5 only): {', '.join(f'{s} · {l}' for s, l in ok)}** — the path beats the "
                         "plain values and the price baseline in both years (gate: all windows), no format doubt." if ok else
                         "No (set, label) that passes beats both the plain values and the price at + 3 min without a format doubt: no stage 2."))
    elif infob["seen"]:
        W.append(f"\n**путь первых 3 минут после входа не отделяет {infob['lab_ru']}** — no (set, label) that could see has the AUC CI above 0,5 in both years." + best_line(rgb, infob["seen"]) + " No stage 2.")
    else:
        W.append("\n**проверка слепа: ни один ярлык среди выживших не может увидеть эффект в тестовом году — путь после входа не читается. No stage 2.**")
    open(f"{outd}/q1-path.md", "w", encoding="utf-8").write("\n".join(W) + "\n")
    print("q1 path done", flush=True)
    return rg, rgb


PRICE_MOMENTS = (("e60", 60_000, "+ 60 s"), ("e180", 180_000, "+ 3 min"))
PRICE_SETS = ("T", "N", "A")


def run_price(F, T, M, outd, draws=2000):
    """TK968_Q1_PASS=price (critic of the Q1 D9 read): the trade-level price baseline beside the Q1c e60 / e180 models, nothing else refitted. Per moment (+ 60 s, + 3 min), label
    (stop, loss = not a win) and test year: the AUC of the trade's own adverse move (bps at the last good frame at or before signal + dt vs the signal-frame mid; the definition of
    the 14b price row; single variable, no model) with the setup-bootstrap CI, beside the cross-year models of the sets T / N / A on the plain feature values at that moment
    (the Q1c e60 fits; e180 the same fit at + 3 min), and the paired CI of AUC(model) − AUC(price). Output <out dir>/q1-price.md."""
    out = np.array([F.S[j]["out"] for j in T])
    yr = np.array([F.S[j]["yr"] for j in T])
    t = np.array([F.S[j]["t"] for j in T], np.int64)
    W = ["# TK-968 Q1 price baseline — the trade's own price at + 60 s and + 3 min against the Q1c e60 / e180 models (critic of the Q1 D9 read)\n",
         "Score = the adverse move in bps at the last good frame at or before signal + dt against the signal-frame mid (mid ÷ L as Q1d; a short loses when the mid rises, so a trade's own "
         "P&L is the negative) — the price row of amendment 14b. Single variable, no model. The models are Q1c's: cross-year LightGBM (PS-1267, no wu_min, one thread) on the plain "
         "feature values at that moment, the open trades only; the trades are those with a model row (value finite) AND a price. AUC of the test year with the setup-level bootstrap CI "
         "(2 000 draws) · trades (positives); Δ = the paired CI of AUC(model) − AUC(price) on the same trades.\n"]
    for mom, dt, nm in PRICE_MOMENTS:
        adv = price_score(F, T, dt)
        X = M[mom]
        have = np.isfinite(X).any(1)  # the Q1c rows of this moment: trades still open at it
        ok = have & np.isfinite(adv)
        W.append(f"\n## {nm} (the open trades: {int((have & (yr == '2025')).sum())} in 2025 / {int((have & (yr == '2026')).sum())} in 2026; with a price {int((ok & (yr == '2025')).sum())} / "
                 f"{int((ok & (yr == '2026')).sum())})\n")
        W.append("| label | test year | price baseline | " + " | ".join(f"set {st} model" for st in PRICE_SETS) + " | " + " | ".join(f"Δ set {st} − price [CI]" for st in PRICE_SETS) + " |\n|" +
                 "---|" * (3 + 2 * len(PRICE_SETS)))
        for lab, y in (("stop", out == "stop"), ("loss", out != "win")):
            ps = {}
            for st in PRICE_SETS:
                ps[st], _ = cross_fit_gain(X[:, F.cols(st)], y, t, yr, have)  # trained on the Q1c rows exactly as Q1c; read below on the rows that also have a price
            for yy in ("2025", "2026"):
                cells = [read_cell(y, adv, yr, ok, yy, draws)] + [read_cell(y, ps[st], yr, ok, yy, draws) for st in PRICE_SETS]
                dd = []
                for st in PRICE_SETS:
                    m = ok & (yr == yy) & np.isfinite(ps[st])
                    d = L.paired_diff_ci(y[m], adv[m], ps[st][m], np.arange(int(m.sum())), draws=draws)
                    dd.append(f"{L.f3(d[0])} [{L.f3(d[1])}; {L.f3(d[2])}]")
                W.append(f"| {lab} | {yy} | " + " | ".join(cell_txt(c) for c in cells) + " | " + " | ".join(dd) + " |")
    W.append("\nReading rule: none (a print). The question it answers: how much of the e60 / e180 separation of Q1c is the price the trade has already made.")
    open(f"{outd}/q1-price.md", "w", encoding="utf-8").write("\n".join(W) + "\n")
    print("q1 price done", flush=True)
