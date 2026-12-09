#!/usr/bin/env python3
"""TK-968 amendments 14 / 14a / 14b (q1path.py) tests: hand counts of the window statistics (before and after the signal), the pooled share reference (14a FIX 1),
the window rule, the warm → warm restriction, the pass / blind / «no better» rules (14a FIX 2, 14b), and the whole mode on the planted / shuffled synthetic sets of test968.py
(with a patch that keeps part of the trades open at signal + 3 min).

  python3 test_q1path.py <features.tsv of a real pass> <work dir>
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import q1path as P  # noqa: E402

OK = True


def check(name, cond, detail=""):
    global OK
    OK &= bool(cond)
    print(("PASS " if cond else "FAIL ") + name + (" — " + detail if detail else ""), flush=True)


def synth(t):
    tau = np.arange(t - 240_000, t + 240_001, 250, dtype=np.int64)  # 4 min before … 4 min after the signal, a frame every 250 ms
    return tau


def test_window_stats():
    t = 10_000_000
    tau = synth(t)
    n = len(tau)
    sec = (tau - (t - 180_000)) / 1000.0  # seconds into the BEFORE window
    X = np.zeros((n, 5))
    X[:, 0] = sec  # a ramp
    X[:, 1] = 7.0  # a constant
    X[:, 2] = ((tau > t - 45_000) & (tau <= t)).astype(float)  # a flag on the last 45 s before the signal
    X[:, 3] = np.where(tau > t - 90_000, sec, np.nan)  # NaN in the first half of the window
    X[:, 4] = np.where((tau <= t - 180_000) | (tau > t), 1e9, 1.0)  # huge outside the window only
    bad = np.zeros(n, bool)
    bad[(tau > t - 100_000) & (tau <= t - 99_000)] = True  # 4 bad frames
    X[bad, 1] = 1e9
    inwin = (tau > t - 180_000) & (tau <= t) & ~bad
    w0 = sec[inwin]
    ref = np.array([np.median(w0), 7.0, 0.0, 100.0, 1.0])  # the reference medians (any pooled values; here the window's own for the ramp)
    v, nfr, nf, nl = P.window_stats(X, tau, bad, t, ref)
    nF = 5
    mean, slope, share = v[:nF], v[nF:2 * nF], v[2 * nF:]
    check("window: frames (signal − 3 min, signal], good only", nfr == int(inwin.sum()) == 716 and nf == 240 and nl == 240, f"{nfr} frames, first {nf}, last {nl}")
    last, first = w0[w0 > 120.0], w0[w0 <= 60.0]
    check("ramp: mean and slope = mean(last 60 s) − mean(first 60 s) (hand)", abs(mean[0] - w0.mean()) < 1e-9 and abs(slope[0] - (last.mean() - first.mean())) < 1e-9, f"mean {mean[0]:.4f} slope {slope[0]:.4f}")
    check("share is counted against the GIVEN reference: ramp vs its own median = 0,5 (hand)", abs(share[0] - 0.5) < 1e-12)
    check("constant: mean 7, slope 0, share above the reference 7 = 0", mean[1] == 7.0 and slope[1] == 0.0 and share[1] == 0.0)
    check("flag on the last 45 s: mean 180 / 716, slope 0,75, share above the reference 0 = 180 / 716 (hand)", abs(mean[2] - 180 / 716) < 1e-12 and abs(slope[2] - 0.75) < 1e-12 and
          abs(share[2] - 180 / 716) < 1e-12)
    check("NaN in half of the window: mean over the finite frames; slope NaN when a part has no finite frame", abs(mean[3] - np.nanmean(np.where(inwin, X[:, 3], np.nan))) < 1e-9 and np.isnan(slope[3]))
    check("values outside the window never enter", mean[4] == 1.0 and slope[4] == 0.0 and share[4] == 0.0)
    # 14a FIX 1: the pooled reference makes `share` mean something — a window that sat higher than the pooled level has share 1,0, not ≈ 0,5
    Xs = X.copy()
    Xs[:, 0] = sec + 1000.0
    v2, *_ = P.window_stats(Xs, tau, bad, t, ref)
    check("14a FIX 1: a constant-shifted copy of the ramp: share 0,5 against its own median, 1,0 against the unshifted pooled reference", abs(share[0] - 0.5) < 1e-12 and v2[2 * nF] == 1.0,
          f"{share[0]:.3f} -> {v2[2 * nF]:.3f}")
    own = np.array([np.median(Xs[inwin][:, c]) for c in range(nF)])
    v3, *_ = P.window_stats(Xs, tau, bad, t, own)
    check("14a FIX 1: against its own window median the shifted copy is back at ≈ 0,5 (the degenerate version the critic removed)", abs(v3[2 * nF] - 0.5) < 0.01, f"{v3[2 * nF]:.3f}")
    check("window rule: no frames in the last 60 s -> no path", P.window_stats(X[tau <= t - 70_000], tau[tau <= t - 70_000], bad[tau <= t - 70_000], t, ref) is None)
    sparse = np.arange(0, n, 8)
    check("window rule: fewer than 100 good frames -> no path", P.window_stats(X[sparse], tau[sparse], bad[sparse], t, ref) is None)
    # 14b: the window AFTER the signal (signal, signal + 3 min]
    Xp = np.zeros((n, 2))
    Xp[:, 0] = np.where(tau > t, (tau - t) / 1000.0, 1e9)  # a ramp after the signal, huge before it
    Xp[:, 1] = np.where((tau > t + 180_000), 1e9, 3.0)
    refp = np.array([90.0, 3.0])
    vp, nfp, nfp1, nfp2 = P.window_stats(Xp, tau, np.zeros(n, bool), t, refp, kind="post")
    wp = ((tau - t) / 1000.0)[(tau > t) & (tau <= t + 180_000)]
    check("14b window (signal, signal + 3 min]: frames, mean, slope, share against the reference (hand)", nfp == 720 and nfp1 == 240 and nfp2 == 240 and abs(vp[0] - wp.mean()) < 1e-9 and
          abs(vp[2] - (wp[wp > 120].mean() - wp[wp <= 60].mean())) < 1e-9 and abs(vp[4] - np.mean(wp > 90.0)) < 1e-12 and vp[1] == 3.0, f"mean {vp[0]:.3f} slope {vp[2]:.3f} share {vp[4]:.3f}")


def test_pooled_ref():
    rng = np.random.default_rng(5)
    w = [rng.normal(loc=m, size=(300, 3)).astype(np.float32) for m in (0.0, 0.0, 5.0, 5.0)]
    w[1][:, 2] = np.nan  # an all-NaN feature in a window
    yrs = ["2025", "2025", "2026", "2026"]
    ref = P.pooled_ref(w + [None], yrs + ["2026"], 3)
    exp25 = np.nanmedian(np.concatenate([w[0], w[1]]).astype(np.float64), 0)
    exp26 = np.nanmedian(np.concatenate([w[2], w[3]]).astype(np.float64), 0)
    check("pooled reference = the per-year median over ALL window frames of all trades with a path (label-free), a missing window ignored", np.array_equal(ref["2025"], exp25) and
          np.array_equal(ref["2026"], exp26) and ref["2026"][0] > 3.0 > ref["2025"][0], f"2025 {np.round(ref['2025'], 2)} 2026 {np.round(ref['2026'], 2)}")


def test_fit_and_rule():
    rng = np.random.default_rng(3)
    n = 400
    yr = np.array(["2025"] * (n // 2) + ["2026"] * (n // 2))
    y = rng.random(n) < 0.25
    X = rng.normal(size=(n, 12))
    X[:, 0] += 3.0 * y
    t = np.arange(n)
    ok = np.ones(n, bool)
    ok[::7] = False
    p, g = P.cross_fit_gain(X, y, t, yr, ok, want_gain=True)
    check("warm → warm mask: no score for a trade outside the mask, scores for the others", np.isnan(p[~ok]).all() and np.isfinite(p[ok]).all() and len(g) == 2, f"{int(np.isfinite(p).sum())} scored")
    c25, c26 = P.read_cell(y, p, yr, ok, "2025"), P.read_cell(y, p, yr, ok, "2026")
    check("planted column: AUC CI above 0,5 in both years -> passes", c25[1] > 0.5 and c26[1] > 0.5 and P.passes(c25, c26), f"{P.cell_txt(c25)} / {P.cell_txt(c26)}")
    check("the mask restricts the read", c25[3] == int((ok & (yr == "2025")).sum()))
    ys = rng.permutation(y)
    ps, _ = P.cross_fit_gain(X[:, 1:], ys, t, yr, ok)
    s25, s26 = P.read_cell(ys, ps, yr, ok, "2025"), P.read_cell(ys, ps, yr, ok, "2026")
    check("shuffled labels: not a pass", not P.passes(s25, s26), f"{P.cell_txt(s25)} / {P.cell_txt(s26)}")
    check("a CI wholly BELOW 0,5 (a reversed model) is never a pass", not P.passes((0.3, 0.2, 0.4, 100, 20), (0.3, 0.2, 0.4, 100, 20)) and not P.passes((0.7, 0.6, 0.8, 100, 20), (0.5, 0.45, 0.6, 100, 20)))
    check("beats: the paired CI lower bound above 0 in both years", P.beats([(0.1, 0.02, 0.2, 100), (0.1, 0.01, 0.2, 100)]) and not P.beats([(0.1, 0.02, 0.2, 100), (0.0, -0.05, 0.2, 100)]) and
          not P.beats([(0.1, np.nan, 0.2, 100), (0.1, 0.01, 0.2, 100)]))


def synth_results(lo=(0.55, 0.55), kfmt=None, n=(400, 400), k=(100, 100)):
    """the GATE results of every (set, label): path AUC CI low `lo` per test year (0,45 = no pass), n and positives per year (kfmt overrides per label)."""
    res = {}
    for st in P.SETS:
        for lab in P.LABELS_POST:
            kk = (kfmt or {}).get(lab, k)
            nn = (kfmt or {}).get(lab + "_n", n)
            res[(st, lab)] = [(0.7, lo[0], 0.85, nn[0], kk[0]), (0.7, lo[1], 0.85, nn[1], kk[1])]
    return res


def set_diffs(res, lo, comps):
    return {key + (c,): [(0.05, lo, 0.1, 100), (0.05, lo, 0.1, 100)] for key in res for c in comps}


def synth_fsplit(res, exact=(60, 20, 0.7, 0.05), warm=(60, 20, 0.7, 0.05), pooled=(120, 40, 0.7, 0.05), comps=("val", "price")):
    """the 2026 format split of every cell: (n, positives, AUC, Δ point vs every comparison) per subset."""
    # optional v[4] = the subset AUC CI, v[5] = the paired Δ CI (default point ± 0,04 / ± 0,03: wholly on the point's side of 0,5 / 0 for the defaults used here)
    mk = lambda v: dict(n=v[0], k=v[1], auc=v[2], delta={c: v[3] for c in comps}, ci=v[4] if len(v) > 4 else (v[2] - 0.04, v[2] + 0.04),  # noqa: E731
                        dci={c: (v[5] if len(v) > 5 else (v[3] - 0.03, v[3] + 0.03)) for c in comps})
    return {key: dict(exact=mk(exact), warm=mk(warm), pooled=mk(pooled)) for key in res}


def test_power_and_format():
    a = P.min_visible_auc(255, 25)
    check("14c 4a (critic PASS): the smallest AUC the rule finds at 80 % power, 25 positives of 255 = 0,5 + 2,80 · sqrt(256 / (12 · 25 · 230)) (hand)",
          abs(a - (0.5 + 2.80 * np.sqrt(256 / (12 * 25 * 230)))) < 1e-12 and 0.66 < a < 0.68, f"{a:.4f}")
    a50 = P.min_visible_auc(255, 25, z=1.96)
    check("14c 4a: the 50 % line beside = 0,5 + 1,96 · SE0 (hand)", abs(a50 - (0.5 + 1.96 * np.sqrt(256 / (12 * 25 * 230)))) < 1e-12 and 0.61 < a50 < 0.63, f"{a50:.4f}")
    check("power (80 %): 100 positives of 400 can see below 0,60, 10 of 40 cannot", P.min_visible_auc(400, 100) < P.POWER_REF < P.min_visible_auc(40, 10), f"{P.min_visible_auc(400, 100):.3f} / {P.min_visible_auc(40, 10):.3f}")
    ok = synth_fsplit({("N", "loss"): 1})[("N", "loss")]
    check("14c: a format subset on the same side with the same Δ sign decides nothing", P.format_flag(ok) == ([], []))
    bad = synth_fsplit({("N", "loss"): 1}, exact=(60, 20, 0.45, 0.05))[("N", "loss")]
    r, n_ = P.format_flag(bad)
    check("14c: exact 2026 (n 60, 20 positives) with the AUC CI wholly on the other side of 0,5 than the pooled -> a reason", len(r) == 1 and "exact 2026" in r[0] and "wholly on the other side" in r[0], str(r))
    cross = synth_fsplit({("N", "loss"): 1}, exact=(60, 20, 0.45, 0.05, (0.35, 0.56)))[("N", "loss")]
    rc, nc = P.format_flag(cross)
    check("14c (critic PASS): the same point 0,45 with a CI crossing 0,5 -> no reason, a printed note only", rc == [] and len(nc) == 1 and "CI crosses 0,5" in nc[0], str(nc))
    bad2 = synth_fsplit({("N", "loss"): 1}, warm=(60, 20, 0.7, -0.05))[("N", "loss")]
    r2, _ = P.format_flag(bad2)
    check("14c: warm 2026 with the paired Δ CI wholly opposite to the pooled -> a reason per comparison", len(r2) == 2 and all("wholly opposite" in x for x in r2), str(r2))
    crossd = synth_fsplit({("N", "loss"): 1}, warm=(60, 20, 0.7, -0.05, (0.66, 0.74), (-0.12, 0.02)))[("N", "loss")]
    rd, nd = P.format_flag(crossd)
    check("14c (critic PASS): an opposite Δ sign with a CI crossing 0 -> no reason, a note per comparison", rd == [] and len(nd) == 2 and all("CI crosses 0" in x for x in nd), str(nd))
    small = synth_fsplit({("N", "loss"): 1}, exact=(20, 8, 0.2, -0.5))[("N", "loss")]
    r3, n3 = P.format_flag(small)
    check("14c: a subset below n 30 / 15 positives decides nothing and says «мало для проверки формата»", r3 == [] and len(n3) == 1 and "мало для проверки формата" in n3[0], str(n3))
    thin = synth_fsplit({("N", "loss"): 1}, exact=(60, 14, 0.2, -0.5))[("N", "loss")]
    check("14c: 14 positives (< 15) is also too small", P.format_flag(thin)[0] == [])


def test_decide():
    words = {"val": "passes, no better than the values at + 3 min", "price": "passes, no better than the price at + 3 min"}
    res = synth_results(kfmt={"stop": (10, 8), "stop_n": (300, 300)})
    dif = set_diffs(res, 0.02, words)
    lines, info = P.decide(res, dif, synth_fsplit(res), words, P.LABELS_POST)
    txt = "\n".join(lines)
    check("14c: stop with < 15 positives reads «проверка слепа» (never a pass); loss and rem pass and beat both comparisons in both years", info["blind"] == {"stop": True, "loss": False, "rem": False} and
          "стопы: проверка слепа" in txt and ("N", "stop") not in info["clear"] and ("N", "loss") in info["clear"] and ("A", "rem") in info["clear"] and all(info["better"][("N", "loss")].values()) and
          not info["flag"][("N", "loss")][0], txt.split("\n")[0][:120])
    check("14c: the power lines are in the rule text, per label, with the smallest visible AUC", "Power (14c 4a):" in txt and txt.count("the smallest AUC the rule finds at 80 % power") == 3 and txt.count("(50 %: ") == 3, "")
    dif2 = set_diffs(res, -0.01, words)
    lines, info = P.decide(res, dif2, synth_fsplit(res), words, P.LABELS_POST)
    txt = "\n".join(lines)
    check("14c: passes but the paired CI is not above 0 in both years -> «passes, no better than …» for both comparisons",
          "passes, no better than the values at + 3 min" in txt and "passes, no better than the price at + 3 min" in txt and not any(info["better"][("N", "loss")].values()))
    dif3 = dict(dif2)
    for key in res:
        dif3[key + ("val",)] = [(0.05, 0.02, 0.1, 100)] * 2
        dif3[key + ("price",)] = [(0.05, 0.02, 0.1, 100), (0.05, -0.02, 0.1, 100)]  # the price: above 0 in 2025 only
    lines, info = P.decide(res, dif3, synth_fsplit(res), words, P.LABELS_POST)
    check("14c: beats the values, not the price in ONE year -> the price line fails (both years are required)", info["better"][("N", "loss")] == {"val": True, "price": False})
    fs = synth_fsplit(res, exact=(60, 20, 0.45, 0.05))
    lines, info = P.decide(res, set_diffs(res, 0.02, words), fs, words, P.LABELS_POST)
    txt = "\n".join(lines)
    check("14c: a passing cell whose big 2026 format subset is on the other side -> «не ясно: формат»; not an add", "не ясно: формат" in txt and info["flag"][("N", "loss")][0])
    lines, info = P.decide(res, set_diffs(res, 0.02, words), synth_fsplit(res, exact=(20, 8, 0.2, -0.5)), words, P.LABELS_POST)
    check("14c: a small format subset: no «не ясно: формат», the note «мало для проверки формата»", "не ясно: формат" not in "\n".join(lines) and "мало для проверки формата" in "\n".join(lines))
    # no pass: power decides the wording
    res0 = synth_results(lo=(0.45, 0.45))
    lines, info = P.decide(res0, {}, synth_fsplit(res0), words, P.LABELS)
    txt = "\n".join(lines)
    check("no pass with power (100 of 400): «не отделяет» for both labels", info["seen"] == ["stop", "loss"] and txt.count("**не отделяет**") == 2 and info["lab_ru"] == "стопы / минусы", txt.split("\n")[-1][:100])
    res1 = synth_results(lo=(0.45, 0.45), kfmt={"stop": (20, 20), "stop_n": (300, 300)})
    lines, info = P.decide(res1, {}, synth_fsplit(res1), words, P.LABELS)
    txt = "\n".join(lines)
    check("14c: a stop «no pass» below power (20 of 300: smallest visible AUC > 0,60) reads «проверка слепа», not «не отделяет»; only minuses could see",
          info["seen"] == ["loss"] and "стопы: no pass — **проверка слепа**" in txt and info["lab_ru"] == "минусы" and "стопы: no pass — **не отделяет**" not in txt, txt.split("\n")[-2][:140])
    res2 = synth_results(lo=(0.45, 0.45), kfmt={"stop": (10, 8), "stop_n": (300, 300), "loss": (12, 9), "loss_n": (300, 300)})
    lines, info = P.decide(res2, {}, synth_fsplit(res2), words, ("stop", "loss"))
    check("both labels blind -> nothing seen", info["seen"] == [])


def test_search_and_monthly():
    class Fk:
        pass
    nF = 4
    Fk.X = np.zeros((1, nF))
    Fk.names = [f"f{i}" for i in range(nF)]
    rng = np.random.default_rng(11)
    n = 300
    yr = np.array(["2025"] * (n // 2) + ["2026"] * (n // 2))
    y = rng.random(n) < 0.3
    Pm = rng.normal(size=(n, 3 * nF))
    Pm[:, 2] += 1.2 * y  # path feature 2 (f2 · mean) separates in both years
    W = []
    P.search_table(Fk, W, Pm, np.ones(n, bool), yr, {"stop": y}, "test")
    row = next(l for l in W if l.startswith("| stop |"))
    cols = [c.strip() for c in row.strip("|").split("|")]
    check("14c 4d: the search table finds the planted path feature and names it; the shuffled null finds fewer", int(cols[1]) >= 1 and "f2 · mean" in cols[5] and float(cols[2]) < int(cols[1]), row[:200])
    W2 = []
    P.search_table(Fk, W2, Pm, np.ones(n, bool), yr, {"stop": rng.permutation(y)}, "test")
    cols2 = [c.strip() for c in next(l for l in W2 if l.startswith("| stop |")).strip("|").split("|")]
    check("14c 4d: with shuffled labels the found count is at the null level (share of shuffles ≥ found is not small)", float(cols2[4]) > 0.05, str(cols2[1:5]))
    mo = np.array([f"2025-0{1 + i % 6}" for i in range(n // 2)] + [f"2026-0{1 + i % 6}" for i in range(n // 2)])
    Xs = rng.normal(size=(n, 8))
    Xs[:, 0] += 2.0 * y
    p = P.month_blocked(Xs, y, np.arange(n), mo, np.ones(n, bool))
    c = P.read_pooled(y, p, np.ones(n, bool), draws=200)
    check("14c 4c: the month-blocked read scores every trade out of fold and finds the planted column", np.isfinite(p).all() and c[1] > 0.5, P.cell_txt(c))
    # out of fold: a trade of month m never sees its own month in training (a one-month-only label leak would give AUC 1,0 for a month-unique score)
    leak = np.zeros((n, 1))
    for i, m_ in enumerate(mo):
        leak[i, 0] = y[mo == m_].mean() + 0.0
    pl = P.month_blocked(np.hstack([leak, rng.normal(size=(n, 3))]), y, np.arange(n), mo, np.ones(n, bool))
    cl = P.read_pooled(y, pl, np.ones(n, bool), draws=200)
    check("14c 4c: a feature that is the month's own base rate (a leak if the month were in training) does not reach AUC 1", cl[0] < 0.75, P.cell_txt(cl))




def patch_exits(d):
    """keep the stops (built: close at + 240 s), 12 of the 15 small minuses per year and all 15 wins open at signal + 3 min (exit patched to + 600 s); the other 3 small minuses
    per year stay closed at + 60 s (excluded). 15 survivors of the negative class = the PS-1267 min leaf: a leaf of pure wins is possible."""
    rows = [json.loads(l) for l in open(f"{d}/info.jsonl")]
    seen = {}
    for r in rows:
        if r["ev"] != "trade":
            continue
        if r["out"] == "win":
            r["exit"] = str(int(r["t"]) + 600_000)
        elif r["out"] == "loss":
            c = seen.get(r["day"][:4], 0)
            seen[r["day"][:4]] = c + 1
            if c < 12:
                r["exit"] = str(int(r["t"]) + 600_000)
    with open(f"{d}/info.jsonl", "w") as fo:
        for r in rows:
            fo.write(json.dumps(r) + chr(10))





def test_mode(fe_path, work):
    import test968 as T9  # noqa: E402  (its import shortens the bootstrap to 100 draws: the CIs are not checked here)
    import q1
    for kind, shuffled in (("planted", False), ("shuffled", True)):
        d = f"{work}/{kind}"
        T9.build(fe_path, d, shuffled=shuffled)
        patch_exits(d)
        os.environ["TK968_Q1_PASS"] = "path"
        q1.main(d, f"{d}/q")
        os.environ.pop("TK968_Q1_PASS")
        md = open(f"{d}/q/q1-path.md", encoding="utf-8").read()
        pre, post = md.split("## After the entry")[0], md.split("## After the entry")[1]
        files = sorted(os.listdir(f"{d}/q"))
        check(f"{kind}: the mode writes q1-path.md and no pickle / sidecar", files == ["q1-path.md"], str(files))
        check(f"{kind}: both sections, the pooled-share table, the trials lines, gate + beside formats, the comparison rows",
              "## Before the signal" in pre and "`share` of three features" in pre and "`share` of three features" in post and "8 fits in the gate" in pre and "24 fits and 24 AUC reads" in post and
              "### all windows: the GATE" in pre and "### warm → warm: printed beside, decides nothing" in pre and "### all windows: the GATE" in post and pre.count("**path**") == 8 and
              post.count("**path**") == 12 and post.count("plain feature values at signal + 3 min") == 12 and post.count("price baseline") >= 12, "")
        check(f"{kind}: 14c prints — format split, month-blocked read, search table, the power lines, the training-year-median note (both sections)",
              all(x in pre and x in post for x in ("2026 test year by window format", "Pooled month-blocked read", "Search table", "Power (14c 4a):", "an engine cell would need the training-year median")), "")
        check(f"{kind}: 14b survivors table with the reach column, the base rates (stop / loss / rem) and the rem label",
              "Survivors only" in post and "| 2025 | small minuses | 3 · " in post and "| 2026 | small minuses | 3 · " in post and "| 2025 | stops | 0 · " in post and "| 2025 | wins | 0 · " in post and
              "share of the class $ still open" in post and "rem < 0 rate" in post and "| rem | " in post, "")
        check(f"{kind}: stop label with 10 positives is «проверка слепа» in both sections", "стопы: проверка слепа" in pre and "стопы: проверка слепа" in post, "")
        if not shuffled:
            check("planted before: the loss label separates (gate = all windows), «проходит, но не лучше признаков у сигнала» (the planted column is in the Q1c features), no format doubt",
                  "**The path separates (gate: all windows, both years):" in pre and "проходит, но не лучше признаков у сигнала" in pre and "путь добавляет к текущим признакам" not in pre and "**не ясно: формат**" not in pre,
                  pre.split("The rule before the signal")[1][:700].replace(chr(10), " "))
            check("planted after: the loss and rem labels separate, no better than the values and the price at + 3 min, no stage 2",
                  "**The path separates (gate: all windows, both years):" in post and "· rem" in post.split("The path separates")[1][:200] and
                  "passes, no better than the values at + 3 min" in post and "passes, no better than the price at + 3 min" in post and "Stage 2 may be written" not in post,
                  post.split("The rule after the entry")[1][:900].replace(chr(10), " "))
        else:
            check("shuffled: 25 of 40 trades cannot see an AUC below 0,60 -> «проверка слепа» for both labels (the power rule), never «не отделяет»",
                  "**проверка слепа: ни один ярлык не может увидеть эффект" in pre and "**проверка слепа: ни один ярлык среди выживших" in post and "не отделяет" not in md.replace("не отделяет стопы / минусы", ""),
                  pre.split("The rule before the signal")[1][-420:].replace(chr(10), " "))


class FakeF:
    """one setup, frames every second from signal − 10 s to signal + 200 s; the mid rises with the best bid (bbL_N); a bad frame can be placed."""
    ix = {"bbL_N": 0, "spread_bps": 1}

    def __init__(self, t, bad_at=()):
        self.tau = np.arange(t - 10_000, t + 200_001, 1000, dtype=np.int64)
        self.X = np.zeros((len(self.tau), 2))
        self.X[:, 0] = 0.1 + 0.001 * ((self.tau - t) / 1000.0)
        self.bad = np.isin(self.tau, [t + b for b in bad_at])
        self.S = [{"t": t, "N": 50.0}]

    def at(self, j, t):
        k = int(np.searchsorted(self.tau, t, "right")) - 1
        while k >= 0 and self.bad[k]:
            k -= 1
        return k


def test_price_mode(work):
    import q1
    t = 5_000_000
    mid = lambda b: 1 + b * 50.0 / 1e4  # noqa: E731
    f = FakeF(t)
    a60, a180 = P.price_score(f, [0], 60_000)[0], P.price_score(f, [0], 180_000)[0]
    check("price baseline hand count: 1e4 · (mid(signal + dt) / mid(signal) − 1), mid = 1 + bbL_N · N / 1e4 (+ 60 s and + 3 min)",
          abs(a60 - 1e4 * (mid(0.16) / mid(0.1) - 1)) < 1e-9 and abs(a180 - 1e4 * (mid(0.28) / mid(0.1) - 1)) < 1e-9 and a60 > 0, f"{a60:.4f} / {a180:.4f} bps")
    fb = FakeF(t, bad_at=(60_000,))
    check("the last GOOD frame at or before signal + dt (a bad frame at + 60 s -> the frame at + 59 s)", abs(P.price_score(fb, [0], 60_000)[0] - 1e4 * (mid(0.159) / mid(0.1) - 1)) < 1e-9)
    d = f"{work}/planted"  # built and patched by test_mode (the stops and the wins stay open, 3 small minuses per year close at + 60 s)
    os.environ["TK968_Q1_PASS"] = "price"
    q1.main(d, f"{d}/qprice")
    os.environ.pop("TK968_Q1_PASS")
    md = open(f"{d}/qprice/q1-price.md", encoding="utf-8").read()
    rows = [l for l in md.split(chr(10)) if l.startswith("| stop |") or l.startswith("| loss |")]
    check("price mode: only q1-price.md is written (no pickle, sidecar, q1.md)", sorted(os.listdir(f"{d}/qprice")) == ["q1-price.md"], str(sorted(os.listdir(f"{d}/qprice"))))
    check("price mode: both moments, 2 labels × 2 test years each = 8 rows, the three sets and the paired Δ columns", "## + 60 s" in md and "## + 3 min" in md and len(rows) == 8 and
          all(r.count("|") == 10 for r in rows) and "Δ set T − price [CI]" in md, f"{len(rows)} rows")
    pr = [float(r.split("|")[3].split("[")[0].strip().replace(",", ".").replace("−", "-")) for r in rows]
    check("planted: the price baseline separates stops and losses (AUC > 0,9 in every row)", min(pr) > 0.9, str(pr))


def main(fe_path, work):
    for t in (test_window_stats, test_pooled_ref, test_fit_and_rule, test_power_and_format, test_decide, test_search_and_monthly):
        print(f"--- {t.__name__}", flush=True)
        t()
    print("--- test_mode", flush=True)
    test_mode(fe_path, work)
    print("--- test_price_mode", flush=True)
    test_price_mode(work)
    print("ALL PASS" if OK else "SOME FAIL")
    return OK


if __name__ == "__main__":
    sys.exit(0 if main(sys.argv[1], sys.argv[2]) else 1)
