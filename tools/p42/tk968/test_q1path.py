#!/usr/bin/env python3
"""TK-968 amendment 14 (q1path.py) tests: hand counts of the window statistics, the window rule, the warm → warm restriction, the pass rule, and the whole
mode on the planted / shuffled synthetic sets of test968.py.

  python3 test_q1path.py <features.tsv of a real pass> <work dir>
"""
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


def test_window_stats():
    t = 10_000_000
    tau = np.arange(t - 240_000, t + 60_001, 250, dtype=np.int64)  # 4 min before … 1 min after, a frame every 250 ms
    sec = (tau - (t - 180_000)) / 1000.0  # seconds into the window
    n = len(tau)
    X = np.zeros((n, 5))
    X[:, 0] = sec  # a ramp: value = seconds into the window
    X[:, 1] = 7.0  # a constant
    X[:, 2] = (tau > t - 45_000).astype(float)  # a binary flag, 1 on the last 45 s
    X[:, 3] = np.where(tau > t - 90_000, sec, np.nan)  # NaN in the first half of the window
    X[:, 4] = np.where((tau <= t - 180_000) | (tau > t), 1e9, 1.0)  # huge outside the window only: must not enter
    bad = np.zeros(n, bool)
    bad[(tau > t - 100_000) & (tau <= t - 99_000)] = True  # 4 bad frames: dropped
    X[bad, 1] = 1e9
    r = P.window_stats(X, tau, bad, t)
    v, nfr, nf, nl = r
    nF = 5
    mean, slope, share = v[:nF], v[nF:2 * nF], v[2 * nF:]
    inwin = (tau > t - 180_000) & (tau <= t) & ~bad
    check("window: frames (signal − 3 min, signal], good only", nfr == int(inwin.sum()) == 720 - 4 and nf == 240 and nl == 240, f"{nfr} frames, first {nf}, last {nl}")
    w0 = sec[inwin]
    last, first = w0[w0 > 120.0], w0[w0 <= 60.0]
    check("ramp: mean = the mean of the window values (hand), slope = mean(last 60 s) − mean(first 60 s) (hand)",
          abs(mean[0] - w0.mean()) < 1e-9 and abs(slope[0] - (last.mean() - first.mean())) < 1e-9, f"mean {mean[0]:.4f} slope {slope[0]:.4f}")
    check("ramp: share above the window median = 0,5 (hand: half of the frames are above the median)", abs(share[0] - np.sum(w0 > np.median(w0)) / len(w0)) < 1e-12 and abs(share[0] - 0.5) < 0.01,
          f"{share[0]:.4f}")
    check("constant: mean 7, slope 0, share above the own median 0", mean[1] == 7.0 and slope[1] == 0.0 and share[1] == 0.0)
    check("flag on the last 45 s: mean 0,25 (180 of 716 good frames up to the 4 bad ones: hand), slope = share of the last 60 s − 0, share above the median (0) = the mean",
          abs(mean[2] - 180 / 716) < 1e-12 and abs(slope[2] - 180 / 240) < 1e-12 and abs(share[2] - 180 / 716) < 1e-12, f"{mean[2]:.4f} {slope[2]:.4f} {share[2]:.4f}")
    check("NaN in half of the window: mean over the finite frames; the first-60 s part all NaN -> slope NaN", abs(mean[3] - np.nanmean(np.where(inwin, X[:, 3], np.nan))) < 1e-9 and np.isnan(slope[3]))
    check("values outside the window never enter (col 4 = 1 inside, 1e9 outside)", mean[4] == 1.0 and slope[4] == 0.0 and share[4] == 0.0)
    check("window rule: no frames in the last 60 s -> no path", P.window_stats(X[tau <= t - 70_000], tau[tau <= t - 70_000], bad[tau <= t - 70_000], t) is None)
    sparse = np.arange(0, n, 8)  # 90 frames only
    check("window rule: fewer than 100 good frames -> no path", P.window_stats(X[sparse], tau[sparse], bad[sparse], t) is None)


def test_fit_and_rule():
    rng = np.random.default_rng(3)
    n = 400
    yr = np.array(["2025"] * (n // 2) + ["2026"] * (n // 2))
    y = rng.random(n) < 0.25
    X = rng.normal(size=(n, 12))
    X[:, 0] += 3.0 * y  # a planted separating column
    t = np.arange(n)
    ok = np.ones(n, bool)
    ok[::7] = False  # trades outside the mask (the snapshot-anchored ones in warm → warm)
    p, g = P.cross_fit_gain(X, y, t, yr, ok, want_gain=True)
    check("warm → warm mask: no score for a trade outside the mask, scores for the others", np.isnan(p[~ok]).all() and np.isfinite(p[ok]).all() and len(g) == 2, f"{int(np.isfinite(p).sum())} scored")
    c25, c26 = P.read_cell(y, p, yr, ok, "2025"), P.read_cell(y, p, yr, ok, "2026")
    check("planted column: AUC CI excludes 0,5 from above in both years -> passes", c25[1] > 0.5 and c26[1] > 0.5 and P.passes(c25, c26), f"{P.cell_txt(c25)} / {P.cell_txt(c26)}")
    check("the mask restricts the read (n = trades inside the mask of the year)", c25[3] == int((ok & (yr == "2025")).sum()))
    ys = rng.permutation(y)
    ps, _ = P.cross_fit_gain(X[:, 1:], ys, t, yr, ok)
    s25, s26 = P.read_cell(ys, ps, yr, ok, "2025"), P.read_cell(ys, ps, yr, ok, "2026")
    check("shuffled labels: not a pass", not P.passes(s25, s26), f"{P.cell_txt(s25)} / {P.cell_txt(s26)}")
    check("a CI wholly BELOW 0,5 (a reversed model) is never a pass", not P.passes((0.3, 0.2, 0.4, 100, 20), (0.3, 0.2, 0.4, 100, 20)) and not P.passes((0.7, 0.6, 0.8, 100, 20), (0.5, 0.45, 0.6, 100, 20)))


def test_mode(fe_path, work):
    import test968 as T9  # noqa: E402  (its import shortens the bootstrap to 100 draws: the CIs are not checked here)
    import q1
    for kind, shuffled in (("planted", False), ("shuffled", True)):
        d = f"{work}/{kind}"
        T9.build(fe_path, d, shuffled=shuffled)
        os.environ["TK968_Q1_PASS"] = "path"
        q1.main(d, f"{d}/q")
        os.environ.pop("TK968_Q1_PASS")
        md = open(f"{d}/q/q1-path.md", encoding="utf-8").read()
        files = sorted(os.listdir(f"{d}/q"))
        check(f"{kind}: the mode writes q1-path.md and no pickle / sidecar", files == ["q1-path.md"], str(files))
        check(f"{kind}: trials line, both formats, three representations printed", "16 fits and 16 AUC reads" in md and "## all windows" in md and "## warm → warm" in md and
              md.count("current: value at the signal + max over the 3 min (Q1c)") == 8 and md.count("**path**") == 8, "")
        if not shuffled:
            check("planted: the rule reads «The path separates» for the loss label of both sets (a planted small-minus column; the stop label has 10 positives < the "
                  "PS-1267 min leaf of 15, no split is possible: the same floor as Q1c)",
                  "**The path separates:" in md and "N · loss" in md.split("**The path separates:")[1].split("—")[0] and "A · loss" in md.split("**The path separates:")[1].split("—")[0],
                  md.split("## The rule")[1][:500].replace(chr(10), " "))
        else:
            check("shuffled: the rule reads «путь за 3 минуты не отделяет стопы / минусы» with the best numbers", "**путь за 3 минуты не отделяет стопы / минусы**" in md and "CI low" in md,
                  md.split("## The rule")[1][-300:].replace("\n", " "))


def main(fe_path, work):
    for t in (test_window_stats, test_fit_and_rule):
        print(f"--- {t.__name__}", flush=True)
        t()
    print("--- test_mode", flush=True)
    test_mode(fe_path, work)
    print("ALL PASS" if OK else "SOME FAIL")
    return OK


if __name__ == "__main__":
    sys.exit(0 if main(sys.argv[1], sys.argv[2]) else 1)
