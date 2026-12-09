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


def synth_results(lo=(0.55, 0.55), k=(40, 40), kfmt=None, passes_fmt=(True, True)):
    """results / diffs of every (format, set, label): path AUC CI low `lo` per year (0,45 = no pass), positives k per year; kfmt overrides per label; passes_fmt per format."""
    res, dif = {}, {}
    for fi, fmt in enumerate(P.FORMATS):
        for st in P.SETS:
            for lab in P.LABELS:
                kk = (kfmt or {}).get(lab, k)
                l_ = lo if passes_fmt[fi] else (0.45, 0.45)
                res[(fmt, st, lab)] = [(0.7, l_[0], 0.85, 100, kk[0]), (0.7, l_[1], 0.85, 100, kk[1])]
    return res, dif


def set_diffs(dif, res, lo, comps):
    for key in res:
        for c in comps:
            dif[key + (c,)] = [(0.05, lo, 0.1, 100), (0.05, lo, 0.1, 100)]


def test_decide():
    words = {"val": "passes, no better than the values at + 3 min", "price": "passes, no better than the price at + 3 min"}
    res, dif = synth_results(kfmt={"stop": (10, 8)})
    set_diffs(dif, res, 0.02, words)
    lines, info = P.decide(res, dif, "post", words)
    txt = "\n".join(lines)
    check("14b: stop with < 15 positives reads «проверка слепа» (never a pass, never «не отделяет»); loss passes and beats both comparisons", info["blind"] == {"stop": True, "loss": False} and
          "стопы: проверка слепа" in txt and ("N", "stop") not in info["clear"] and ("N", "loss") in info["clear"] and all(info["better"][("N", "loss")].values()) and
          "не отделяет" not in txt, txt.split("\n")[0][:160])
    set_diffs(dif, res, -0.01, words)
    lines, info = P.decide(res, dif, "post", words)
    txt = "\n".join(lines)
    check("14b: passes but the paired CI does not stay above 0 -> «passes, no better than the values at + 3 min» and «… the price at + 3 min»",
          "passes, no better than the values at + 3 min" in txt and "passes, no better than the price at + 3 min" in txt and not any(info["better"][("N", "loss")].values()))
    dif2 = dict(dif)
    for key in res:
        dif2[key + ("val",)] = [(0.05, 0.02, 0.1, 100)] * 2  # beats the values ...
        dif2[key + ("price",)] = [(0.05, -0.02, 0.1, 100)] * 2  # ... not the price
    lines, info = P.decide(res, dif2, "post", words)
    txt = "\n".join(lines)
    check("14b: beats the values but not the price -> only the price line fails", info["better"][("N", "loss")] == {"val": True, "price": False} and "passes, no better than the price at + 3 min" in txt and
          "passes, no better than the values at + 3 min" not in txt)
    res0, dif0 = synth_results(lo=(0.45, 0.45), kfmt={"stop": (10, 8)})
    lines, info = P.decide(res0, dif0, "pre", {"q1c": "проходит, но не лучше признаков у сигнала"})
    check("no pass, the stop label blind -> verdict none, only «минусы» could see (the line names minuses, not stops)", info["verdict"] == "none" and info["seen"] == ["loss"] and info["lab_ru"] == "минусы" and
          "стопы: проверка слепа" in "\n".join(lines))
    res1, dif1 = synth_results(lo=(0.45, 0.45))
    lines, info = P.decide(res1, dif1, "pre", {"q1c": "x"})
    check("no pass, nothing blind -> both labels named", info["verdict"] == "none" and info["lab_ru"] == "стопы / минусы")
    res2, dif2_ = synth_results(passes_fmt=(True, False))
    lines, info = P.decide(res2, dif2_, "pre", {"q1c": "x"})
    check("passes on all windows only -> «не ясно: данные», no clear cell", info["verdict"] == "format" and not info["clear"] and "не ясно: данные" in "\n".join(lines))
    res3, dif3 = synth_results(kfmt={"stop": (10, 8), "loss": (12, 9)})
    lines, info = P.decide(res3, dif3, "pre", {"q1c": "x"})
    check("both labels blind -> nothing seen", info["seen"] == [] and info["verdict"] == "none")
    res4, dif4 = synth_results(kfmt={"stop": (40, 14)})
    res5, dif5 = synth_results(kfmt={"stop": (40, 15)})
    set_diffs(dif4, res4, 0.02, ["q1c"])
    set_diffs(dif5, res5, 0.02, ["q1c"])
    check("14 positives in ONE test year is blind (< 15), 15 is not", P.decide(res4, dif4, "pre", {"q1c": "x"})[1]["blind"]["stop"] and not P.decide(res5, dif5, "pre", {"q1c": "x"})[1]["blind"]["stop"])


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
        check(f"{kind}: both sections, the pooled-share table, the trials lines, both formats, the comparison rows",
              "## Before the signal" in pre and "`share` of three features" in pre and "`share` of three features" in post and "16 fits and 16 AUC reads" in pre and
              "### all windows" in pre and "### warm → warm" in pre and "### all windows" in post and pre.count("**path**") == 8 and post.count("**path**") == 8 and
              post.count("plain feature values at signal + 3 min") == 8 and post.count("price baseline") >= 8, "")
        check(f"{kind}: 14b survivors table: closed before + 3 min listed by class and year (3 small minuses per year closed, stops / wins open)",
              "Survivors only" in post and "| 2025 | small minuses | 3 · " in post and "| 2026 | small minuses | 3 · " in post and "| 2025 | stops | 0 · " in post and "| 2025 | wins | 0 · " in post, "")
        check(f"{kind}: stop label with 10 positives is «проверка слепа» in both sections", "стопы: проверка слепа" in pre and "стопы: проверка слепа" in post, "")
        if not shuffled:
            check("planted before: the loss label separates and the rule says «проходит, но не лучше признаков у сигнала» (the planted column is also in the Q1c features)",
                  "**The path separates:" in pre and "проходит, но не лучше признаков у сигнала" in pre and "путь добавляет к текущим признакам" not in pre, pre.split("The rule before the signal")[1][:600].replace(chr(10), " "))
            check("planted after: the loss label separates, no better than the values and the price at + 3 min, no stage 2",
                  "**The path separates:" in post and "passes, no better than the values at + 3 min" in post and "passes, no better than the price at + 3 min" in post and
                  "Stage 2 may be written" not in post, post.split("The rule after the entry")[1][:700].replace(chr(10), " "))
        else:
            check("shuffled: «путь за 3 минуты не отделяет минусы» before and «… после входа не отделяет минусы» after, the stop label named blind, never «не отделяет стопы»",
                  "**путь за 3 минуты не отделяет минусы**" in pre and "**путь первых 3 минут после входа не отделяет минусы**" in post and "не отделяет стопы" not in md,
                  pre.split("The rule before the signal")[1][-420:].replace(chr(10), " "))


def main(fe_path, work):
    for t in (test_window_stats, test_pooled_ref, test_fit_and_rule, test_decide):
        print(f"--- {t.__name__}", flush=True)
        t()
    print("--- test_mode", flush=True)
    test_mode(fe_path, work)
    print("ALL PASS" if OK else "SOME FAIL")
    return OK


if __name__ == "__main__":
    sys.exit(0 if main(sys.argv[1], sys.argv[2]) else 1)
