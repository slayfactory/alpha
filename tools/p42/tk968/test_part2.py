#!/usr/bin/env python3
"""TK-968 part-2 logic tests (Fable third pass FIX 25 / 27 / 31, speed items 1–2, R1 equality, R2 helpers, R4 gate, T4 rule) on synthetic data, planted
values and hand counts. Needs numpy + lightgbm (srv: /data/tk943/venv/bin/python); a few seconds.

  python3 test_part2.py
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import lib968 as L  # noqa: E402
import q1  # noqa: E402
import q2b  # noqa: E402
import cells  # noqa: E402

OK = True


def check(name, cond, detail=""):
    global OK
    OK &= bool(cond)
    print(("PASS " if cond else "FAIL ") + name + (" — " + detail if detail else ""), flush=True)


def test_at_count():
    rng = np.random.default_rng(1)
    n_set = 200
    gv = np.arange(n_set)
    tv = rng.integers(0, 10 ** 9, n_set)  # random calendar: must not matter
    m = np.ones(n_set, bool)
    sc = rng.normal(size=n_set)
    sc[:120] = 1.0  # 120 setups tied at the top plateau
    ff, info = q2b.at_count(sc, m, gv, tv, 30)
    check("at_count: plateau of 120 ties crossing n = 30 -> saturated, no fires", info["sat"] and ff == {} and info["ties"] == 120 and info["n_ge"] >= 120,
          f"{info}")
    perm = rng.permutation(n_set)
    ff2, info2 = q2b.at_count(sc, m, gv, tv[perm], 30)
    check("at_count: the calendar order does not change the reading (no time tie-break)", info2["sat"] and ff2 == {} and info2["n_ge"] == info["n_ge"])
    sc2 = rng.normal(size=n_set)
    ff, info = q2b.at_count(sc2, m, gv, tv, 30)
    top = set(np.argsort(-sc2)[:30].tolist())
    check("at_count: continuous scores -> exactly the n largest per-setup maxima", set(ff) == top and not info["cross"] and info["n_ge"] == 30, f"{info}")
    sc3 = rng.normal(size=n_set)
    order = np.argsort(-sc3)
    sc3[order[39:43]] = sc3[order[39]]  # ranks 40..43 tied at the n = 40 threshold: group of 4 = 10 % of 40 -> read in full
    ff, info = q2b.at_count(sc3, m, gv, tv, 40)
    check("at_count: crossing group of 4 = 10 % of n -> read in full (43 setups), not saturated", (not info["sat"]) and info["cross"] and len(ff) == 43 and info["ties"] == 4,
          f"{info}")
    sc4 = sc3.copy()
    sc4[order[39:44]] = sc4[order[39]]
    ff, info = q2b.at_count(sc4, m, gv, tv, 40)
    check("at_count: crossing group of 5 > 10 % of 40 -> «не читается: насыщение»", info["sat"] and ff == {}, f"{info}")
    # several frames per setup: the per-setup MAX decides; first fire per setup = its earliest frame at >= θ
    g2 = np.repeat(np.arange(50), 3)
    t2 = np.tile(np.array([10, 20, 30]), 50)
    s2 = rng.normal(size=150)
    ff, info = q2b.at_count(s2, np.ones(150, bool), g2, t2, 10)
    mx = s2.reshape(50, 3).max(1)
    exp = {int(j): int(t2[3 * j + np.argmax(s2[3 * j:3 * j + 3] >= np.sort(mx)[::-1][9])]) for j in np.flatnonzero(mx >= np.sort(mx)[::-1][9])}
    check("at_count: first fire per setup at the n-th largest per-setup max", ff == exp and len(ff) == 10)


def test_margin_cause():
    import lightgbm as lgb
    rng = np.random.default_rng(2)
    nf = 6
    names = [f"f{i}" for i in range(nf)]
    Xtr = rng.uniform(0, 1, size=(20000, nf))
    ytr = (Xtr[:, 0] + 0.3 * rng.normal(size=20000) > 0.8).astype(float)
    b = lgb.train(dict(objective="binary", num_leaves=7, max_depth=3, learning_rate=0.1, verbose=-1, seed=1, num_threads=1), lgb.Dataset(Xtr, ytr), 60)
    Xte = rng.uniform(0, 1, size=(20000, nf))
    Xte[:3000, 0] = rng.uniform(3, 6, 3000)  # feature f0 far out of the training range on 15 % of the test frames
    lines = L.margin_cause(b, Xtr, Xte, names, "2025", "2026", top=4)
    txt = "\n".join(lines)
    check("margin_cause: names the single out-of-range feature (f0) as the cause", "**Cause: f0" in txt and "Largest single carrier: f0" in txt, lines[-2][:140])
    Xin = rng.uniform(0, 1, size=(20000, nf))
    lines2 = L.margin_cause(b, Xtr, Xin, names, "2025", "2026", top=4)
    check("margin_cause: test frames inside the training range -> no single feature named", "**Cause" not in "\n".join(lines2), lines2[-1][:110])


def test_boot_bitequal():
    rng = np.random.default_rng(3)
    for name, n, pos_frac, ng, ties in (("few positives (eat-like)", 6000, 0.01, 120, True), ("balanced", 3000, 0.5, 90, True),
                                        ("many positives (swap orientation)", 3000, 0.8, 80, False)):
        y = rng.random(n) < pos_frac
        grp = rng.integers(0, ng, n)
        p = rng.normal(size=n) + 0.5 * y
        if ties:
            p = np.round(p, 1)
            p[rng.random(n) < 0.3] = 0.0  # a plateau
        p[rng.random(n) < 0.02] = np.nan
        b1, b2 = L.Boot(y, p, grp, draws=300, seed=7), L.Boot(y, p, grp, draws=300, seed=7)
        v_ref, v_pair = b1.values("ref"), b2.values("pair")
        check(f"Boot pair == ref, every draw bit-equal ({name})", v_ref == v_pair and len(v_ref) > 250, f"{len(v_ref)} draws, max |Δ| "
              f"{max(abs(a - b) for a, b in zip(v_ref, v_pair)) if len(v_ref) == len(v_pair) else 'len'}")
        c1, c2 = b1.ci(method="ref"), b2.ci(method="pair")  # the second call continues the RNG stream: same on both paths
        check(f"Boot second CI (same RNG stream) bit-equal ({name})", c1 == c2, f"{c1} vs {c2}")


def test_null_bitequal():
    rng0 = np.random.default_rng(4)
    n = 260
    X = rng0.normal(size=(n, 40)).astype(np.float32)
    X[:, :6] = np.round(X[:, :6], 0)  # ties
    X[rng0.random((n, 40)) < 0.05] = np.nan
    X[:, 7] = np.nan  # an all-NaN column
    X[:, 8] = 1.0  # a constant column
    yr = np.where(np.arange(n) % 2 == 0, "2025", "2026")
    yy = rng0.random(n) < 0.3
    sg = (yr == "2025")
    A = {}
    for y_ in ("2025", "2026"):
        m = yr == y_
        A[y_] = (m, yy[m], None)
    r_new, r_old = np.random.default_rng(968), np.random.default_rng(968)
    new = q1.null_counts(A, X, r_new, draws=60)
    old = []
    for _ in range(60):  # the loop of the first version, verbatim
        aa = {}
        for y_ in ("2025", "2026"):
            m, y2, _ = A[y_]
            ys = r_old.permutation(y2)
            aa[y_] = np.array([L.auc(ys, X[m, c]) for c in range(X.shape[1])])
        old.append(int(((np.abs(aa["2025"] - 0.5) >= 0.1) & (np.abs(aa["2026"] - 0.5) >= 0.1) & (np.sign(aa["2025"] - 0.5) == np.sign(aa["2026"] - 0.5))).sum()))
    check("single(): rank-once null counts bit-equal to the per-call auc loop (60 draws × 40 columns with ties / NaN / constant)", new == old and sum(old) > 0,
          f"mean {np.mean(old):.2f}")
    # the AUC matrix itself, element by element
    Y = (rng0.random((25, n)) < 0.4).astype(float)
    M = q1.rank_auc_matrix(Y, X)
    ref = np.array([[L.auc(Y[d] > 0, X[:, c]) for c in range(X.shape[1])] for d in range(25)])
    check("rank_auc_matrix == auc element by element (bitwise, NaN positions equal)", np.array_equal(M, ref, equal_nan=True))


def test_fit_inner():
    rng = np.random.default_rng(5)
    X = rng.normal(size=(3000, 5))
    y = (X[:, 0] + rng.normal(size=3000) > 1.2)
    order = rng.permutation(3000)
    b, th, inner = L.fit(X, y, order, qs=(2, 5), raw=True)
    ho = L.holdout_idx(order)
    ph = inner.predict(X[ho], raw_score=True)
    check("fit returns the inner model; θ_q = the raw-margin quantile of the INNER model on the held-out 25 %",
          inner.num_trees() == L.TREES and th[2] == float(np.quantile(ph, 0.98)) and th[-5] == float(np.quantile(ph, 0.05)), f"θ2 {th[2]:.3f}")
    full_ho = b.predict(X[ho], raw_score=True)
    check("the full model's in-sample scores on the hold-out sit higher than the inner model's (the U7 bias the fix removes)",
          np.mean(full_ho) > np.mean(ph) and np.quantile(full_ho, 0.98) > th[2], f"{np.quantile(full_ho, 0.98):.3f} > {th[2]:.3f}")
    b2, th2, in2 = L.fit(X, y, order, qs=(2, 5), raw=True, theta=False)
    check("theta=False: no inner fit, the booster predicts bit-identically", in2 is None and th2 == {} and np.array_equal(b.predict(X, raw_score=True), b2.predict(X, raw_score=True)))
    b3, th3, _ = L.fit(X, y, order, qs=(2, 5))
    check("raw=False keeps the probability-space θ of the first version", abs(th3[2] - float(np.quantile(_.predict(X[ho]), 0.98))) == 0.0 if _ is not None else False)


def test_paired_wu():
    rng = np.random.default_rng(6)
    n = 800
    y = rng.random(n) < 0.3
    p0 = rng.normal(size=n) + 0.2 * y
    p1 = p0 + 0.9 * y  # the control with wu separates far better
    yr = np.array(["2025"] * (n // 2) + ["2026"] * (n - n // 2))
    have = np.ones(n, bool)
    cells_, flag = q1.wu_rule(y, p0, p1, yr, have)
    check("wu rule: the AUC falls without wu and the CI excludes 0 -> «не ясно: данные»", flag, f"{cells_}")
    d, lo, hi, nn = L.paired_diff_ci(y, p0, p0 + 1e-9 * rng.normal(size=n), np.arange(n))
    check("paired CI of identical scores: difference ≈ 0, CI contains 0", abs(d) < 0.01 and lo <= 0 <= hi, f"{d:.4f} [{lo:.4f}; {hi:.4f}]")
    cells2, flag2 = q1.wu_rule(y, p0, p0, yr, have)
    check("wu rule: no change without wu -> not flagged", not flag2, f"{cells2}")
    cells3, flag3 = q1.wu_rule(y, p1, p0, yr, have)  # the AUC RISES without wu -> difference < 0 -> not flagged
    check("wu rule: AUC rises without wu -> not flagged", not flag3, f"{cells3}")


def test_causal_cells():
    rng = np.random.default_rng(7)
    ns, fr = 120, 6  # setups, frames each; the setups on days 0..39 (3 per day)
    g_ = np.repeat(np.arange(ns), fr)
    day0 = np.repeat(np.arange(ns) // 3, fr)
    t_ = day0 * 86_400_000 + np.tile(np.arange(fr) * 60_000, ns)
    day = t_ // 86_400_000
    eat = np.full(ns, 2 ** 62, np.int64)
    thru = np.full(ns, 2 ** 62, np.int64)
    eat[:] = (np.arange(ns) // 3) * 86_400_000 + 2 * 60_000 + 30_000  # the eat after frame 2 of every setup (frames 3, 4, 5 are post-eat)
    # scores: low before the eat, a high score only on the post-eat frames -> every first fire is a late fire
    p = rng.normal(size=ns * fr)
    post = np.tile(np.arange(fr) >= 3, ns)
    p[post] += 6.0
    idx0 = np.arange(ns * fr)
    first, ths, tie_sh, late_sh, live, late_after, idx = cells.causal_year(p, idx0, g_, t_, day, 20, eat, thru)
    check("FIX 27: > 20 % of the first fires after the eat -> the live-state frame set (not eaten, not through)", late_sh > 0.2 and live and late_after == 0 and
          all(t_[i] < eat[g_[i]] for i in idx), f"late share on the causal set {100 * late_sh:.0f} %, fires {len(first)}")
    p2 = rng.normal(size=ns * fr)
    p2[~post] += 6.0  # the high scores are live-state ones: no switch
    first2, _, _, late2, live2, _, idx2 = cells.causal_year(p2, idx0, g_, t_, day, 20, eat, thru)
    check("FIX 27: no late fires -> the causal set is kept, nothing refit", late2 <= 0.2 and not live2 and len(idx2) == len(idx0), f"late share {100 * late2:.0f} %")
    p3 = np.where(rng.random(ns * fr) < 0.5, 5.0, rng.normal(size=ns * fr))  # half the frames on one plateau
    _, _, tie3, _, _, _, _ = cells.causal_year(p3, idx0, g_, t_, day, 20, eat * 0 + 2 ** 62, thru)
    check("FIX 25 (b): θ_d on a plateau -> the tie share of the pool exceeds 10 % (cell «не читается: насыщение»)", tie3 > cells.TIE_FRAC, f"tie share max {100 * tie3:.0f} %")
    _, _, tie4, _, _, _, _ = cells.causal_year(rng.normal(size=ns * fr), idx0, g_, t_, day, 20, eat * 0 + 2 ** 62, thru)
    check("FIX 25 (b): continuous raw scores -> no ties at θ_d", tie4 <= cells.TIE_FRAC, f"tie share max {100 * tie4:.1f} %")


def test_r4_gate():
    rng = np.random.default_rng(8)
    ns = 80
    gl, tl, fyl, wl, yl = [], [], [], [], []
    t_s = np.arange(ns) * 10_000_000
    teat = {}
    sr_f, park_good, park_bad = [], [], []
    for j in range(ns):
        eat = j % 4 == 0  # 25 % base rate
        if eat:
            teat[j] = int(t_s[j] + 3500)
        for k, dt in enumerate((-2000, 1000, 2000, 3000)):  # the first frame is BEFORE the signal (not live state)
            gl.append(j)
            tl.append(int(t_s[j] + dt))
            fyl.append("2025" if j < ns // 2 else "2026")
            wl.append(True)
            yl.append(bool(eat and 0 < teat[j] - (t_s[j] + dt) <= 2000))
            # SR fires at frame dt = 2000 on 20 of 40 setups per year: 5 of the 10 eat setups + 15 others -> precision 0,25
            sr_f.append(dt == 2000 and ((j % 4 == 0 and (j // 4) % 2 == 0) or j % 4 == 1 or (j % 4 == 3 and (j // 4) % 2 == 0)))
            park_good.append(5.0 if (eat and dt >= 2000) else rng.normal())  # the park finds all 10 eat setups at the first frame inside the 2 s
            park_bad.append(5.0 if (not eat and dt >= 2000) else rng.normal())  # anti-informative
    gv, tv, fyv, wv, yv = (np.array(a) for a in (gl, tl, fyl, wl, yl))
    sr = {(1, 0.1): np.array(sr_f)}
    pick_l = q2b.pick_live(sr, wv, fyv, gv, tv, t_s, teat)
    scores = {(st, "pos"): np.array(park_good) for st in ("T", "N", "A")}
    lines, yes = q2b.r4_gate(["T", "N", "A"], scores, sr, pick_l, wv, fyv, gv, tv, t_s, teat, yv)
    check("R4 gate: park precision > SR at equal counts in both years -> «yes» first line", yes and lines[0] == "yes", lines[0] + " | " + lines[2][:150])
    scores_b = {(st, "pos"): np.array(park_bad) for st in ("T", "N", "A")}
    lines, yes = q2b.r4_gate(["T", "N", "A"], scores_b, sr, pick_l, wv, fyv, gv, tv, t_s, teat, yv)
    check("R4 gate: a random park -> «no» + the wording + the not-checked list", (not yes) and lines[0] == "no" and
          lines[1] == "не проверено движком: парк не предсказывает съедание лучше простого правила" and "TK-950 0 of 96" in lines[2] and "TK-953 0 of 48" in lines[2],
          lines[0] + " | " + lines[1])
    sat = {(st, "pos"): np.where(np.array(park_good) > 4, 1.0, 0.0) + 0.0 * np.array(park_bad) for st in ("T", "N", "A")}  # a plateau: ties at θ
    sat = {k: np.where(v > 0.5, 1.0, 0.0) for k, v in sat.items()}
    sat = {k: np.where(np.arange(len(v)) % 3 == 0, 1.0, 0.0) for k, v in sat.items()}  # 1/3 of the frames tied at the top
    lines, yes = q2b.r4_gate(["T", "N", "A"], sat, sr, pick_l, wv, fyv, gv, tv, t_s, teat, yv)
    check("R4 gate: saturated park (a plateau crossing N) never passes", (not yes) and any("насыщение" in l for l in lines), "; ".join(l[:90] for l in lines[2:5]))


def main():
    for t in (test_at_count, test_margin_cause, test_boot_bitequal, test_null_bitequal, test_fit_inner, test_paired_wu, test_causal_cells, test_r4_gate):
        print(f"--- {t.__name__}", flush=True)
        t()
    print("ALL PASS" if OK else "SOME FAIL")
    return OK


if __name__ == "__main__":
    sys.exit(0 if main() else 1)
