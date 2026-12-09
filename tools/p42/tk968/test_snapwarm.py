"""TK-968 968-A: hand-counted checks of the snapwarm.py helpers (stored vs warm statistics)."""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import snapwarm as S  # noqa: E402


def test_cmp_stats_hand_counted():
    xs = np.array([10.0, 10.0, 10.0, 10.0, 10.0, 0.0, np.nan, 5.0])
    xw = np.array([10.0, 12.0, 8.0, 5.0, 20.0, 0.0, 3.0, np.nan])
    r = S.cmp_stats(xs, xw)
    assert r["n"] == 6 and r["only_s"] == 1 and r["only_w"] == 1
    # 10→10 no, 10→12 (exactly 20 %: not >), 10→8 (exactly 20 %: not >), 10→5 yes, 10→20 yes, 0→0 no: 2 of 6
    assert abs(r["d20"] - 2 / 6) < 1e-12


def test_cmp_stats_counts():
    xs = np.array([10.0, 10.0, 10.0, 10.0, 10.0, 0.0])
    xw = np.array([10.0, 12.0, 8.0, 5.0, 20.0, 0.0])
    r = S.cmp_stats(xs, xw)
    assert r["n"] == 6 and abs(r["d20"] - 2 / 6) < 1e-12
    assert abs(r["ratio"] - 1.0) < 1e-12  # ratios over stored > 0: 1, 1,2, 0,8, 0,5, 2 -> median 1
    z = S.cmp_stats(np.zeros(6), np.array([0, 0, 0, 1.0, 0, 2.0]))
    assert abs(z["d20"] - 2 / 6) < 1e-12 and np.isnan(z["ratio"])  # stored = 0: any change counts


def test_cmp_stats_spearman_separates_scale_shift_from_rank_loss():
    rng = np.random.default_rng(7)
    xs = rng.lognormal(size=200)
    shifted = S.cmp_stats(xs, 2.0 * xs)  # a pure scale shift: ratio 2, ranks untouched
    assert abs(shifted["ratio"] - 2.0) < 1e-9 and abs(shifted["rho"] - 1.0) < 1e-12 and shifted["d20"] == 1.0
    lost = S.cmp_stats(xs, rng.permutation(xs))  # the same values, ranks lost
    assert abs(lost["ratio"] - 1.0) < 3.0 and abs(lost["rho"]) < 0.2
    assert np.isnan(S.cmp_stats(xs[:5], xs[:5])["rho"])  # < 10 setups: no ρ
    ties = S.cmp_stats(np.array([0.0] * 20 + [1.0] * 20), np.array([0.0] * 20 + [3.0] * 20))
    assert abs(ties["rho"] - 1.0) < 1e-12  # ties by average ranks


def test_family_class_rule_5b():
    assert S.family_class([0.5, 0.6, 0.7], [1.0, 1.1, 0.9], [0.9, 0.9, 0.9])[0] == "rank lost"  # ρ < 0,8 whatever the ratio
    assert S.family_class([0.95, 0.9, 0.97], [1.6, 1.4, 1.5], [0.9, 0.9, 0.9])[0] == "scale shift"  # ρ ≥ 0,8, ratio 1,5 outside 0,8…1,25
    assert S.family_class([0.95, 0.9], [1.0, 1.1], [0.6, 0.7])[0] == "share > 50 %"
    assert S.family_class([0.95, 0.9], [1.0, 1.1], [0.1, 0.2])[0] == "stable"
    assert S.family_class([0.9], [1.25], [0.1])[0] == "stable" and S.family_class([0.9], [0.79], [0.1])[0] == "scale shift"
    assert S.family_class([np.nan], [np.nan], [np.nan])[0] == "stable"


def test_wall_shares_counts_phantom_walls_with_the_same_rule():
    ix = {"P_norm": 0, "P": 1}
    # stored: 4 walls (P_norm ≥ 3); warm: one of them missed (4 → 1), one phantom (stored 1 → warm 5)
    Xs = np.array([[4.0, 40.0], [4.0, 40.0], [4.0, 40.0], [4.0, 40.0], [1.0, 10.0], [1.0, 10.0]])
    Xw = np.array([[4.0, 40.0], [4.0, 40.0], [4.0, 40.0], [1.0, 10.0], [5.0, 50.0], [1.0, 10.0]])
    r = S.wall_shares(Xs, Xw, ix, 3, 0.5)
    assert (r["n_s"], r["miss_n"], r["miss_d"]) == (4, 1, 1) and (r["n_w"], r["ph_n"], r["ph_d"]) == (4, 1, 1)
    assert r["shares"] == [0.25, 0.25, 0.25, 0.25] and r["larger"] == 0.25
    # a normal that fell with the book: P_norm holds, P in $ is missed; a phantom only in P_norm
    Xs2 = np.array([[4.0, 100.0]] * 4)
    Xw2 = np.array([[4.0, 30.0], [4.0, 100.0], [4.0, 100.0], [4.0, 100.0]])
    r2 = S.wall_shares(Xs2, Xw2, ix, 3, 0.5)
    assert r2["miss_n"] == 0 and r2["miss_d"] == 1 and r2["larger"] == 0.25


def test_agree_5c_applies_only_where_the_stored_ci_excludes_half():
    assert S.agree_5c(0.52, (0.45, 0.60), 0.50, (-0.1, 0.1)).startswith("n/a")  # stored CI has 0,5: two noise values «agree»
    assert S.agree_5c(0.70, (0.60, 0.80), 0.68, (-0.05, 0.04)) == "agree"
    assert S.agree_5c(0.70, (0.60, 0.80), 0.60, (-0.15, -0.02)) == "differ"
    assert S.agree_5c(0.70, (0.60, 0.80), 0.66, (0.01, 0.1)) == "differ"  # |Δ| < 0,05 but the CI excludes 0
    assert S.agree_5c(0.30, (0.20, 0.40), 0.31, (-0.05, 0.05)) == "agree"  # below 0,5 counts too


def test_blows_up_and_fired_shares():
    assert S.blows_up([0.14, 0.215, 0.36])[0] == "yes" and S.blows_up([0.055, 0.11, 0.17])[0] == "no"
    assert S.blows_up([0.14, 0.11, 0.17])[0] == "no"  # only one q ≥ 1,5 × q
    r = S.blows_up([0.075, 0.15, 0.30])[1]
    assert all(abs(x - 1.5) < 1e-9 for x in r)
    c, sh, n = S.fired([0.9, 0.5, 0.1, np.nan, 0.6], {5: 0.8, 10: 0.55, 20: 0.4})
    assert (c, n) == ([1, 2, 3], 4) and sh == [0.25, 0.5, 0.75]


def test_reading_note_5b_is_a_fixed_line():
    assert "same reading» means the H1–H3 AUC reading only" in S.NOTE_5B and "не ясно: данные" in S.NOTE_5B and "\n" not in S.NOTE_5B


def test_flip_stats():
    fs = np.array([1, 1, 0, 0, np.nan, 1.0])
    fw = np.array([1, 0, 1, 0, 1, np.nan])
    r = S.flip_stats(fs, fw)
    assert r == dict(n=4, on_s=2, on_w=2, flips=2, up=1, down=1)


def test_wall_miss():
    ps = np.array([5.0, 5.0, 5.0, 2.0, 2.0, np.nan, 4.0])
    pw = np.array([5.0, 2.0, 0.0, 6.0, 1.0, 9.0, 3.9])
    r = S.wall_miss(ps, pw, 3, 0.5)
    assert r["n"] == 4  # walls: 5, 5, 5, 4
    assert r["miss"] == 2 and r["zero"] == 1  # warm < 0,5 × stored: 2 < 2,5 and 0; 3,9 vs 2 no
    assert r["below"] == 2 and r["extra"] == 1 and r["n_non"] == 2  # 2 → 6 shows a wall the stored book does not have


def test_wall_miss_measure_in_dollars_gated_on_normal_units():
    # the wall is gated on P_norm (stored >= 3); the measure is P in $: the normal fell with the book, so P_norm holds while the $ wall is missed
    pn_s, pn_w = np.array([4.0, 4.0, 4.0, 2.0]), np.array([4.0, 4.0, 5.0, 2.0])
    p_s, p_w = np.array([100.0, 100.0, 100.0, 50.0]), np.array([100.0, 30.0, 40.0, 50.0])
    a = S.wall_miss(pn_s, pn_w, 3, 0.5)
    b = S.wall_miss(p_s, p_w, 3, 0.5, gs=pn_s, gw=pn_w)
    assert a["n"] == b["n"] == 3 and a["miss"] == 0 and b["miss"] == 2 and b["below"] == 0 and b["extra"] == 0


def test_find_dropped_lists_every_lost_window_by_class_and_symbol():
    ex = [dict(sym="AUSDT", t=11, anchor=10, ev="trade", out="win"), dict(sym="BUSDT", t=21, anchor=20, ev="touch", out=""),
          dict(sym="CUSDT", t=31, anchor=30, ev="nofill", out=""), dict(sym="DUSDT", t=41, anchor=40, ev="trade", out="stop"),
          dict(sym="EUSDT", t=51, anchor=50, ev="touch", out=""), dict(sym="FUSDT", t=61, anchor=60, ev="trade", out="loss")]
    wm = [dict(sym="AUSDT", anchor=10, t=11, status="ok"), dict(sym="BUSDT", anchor=20, status="error", why="boom"),
          dict(sym="CUSDT", anchor=30, t=31, status="ok"), dict(sym="DUSDT", anchor=40, t=41, status="ok"),
          dict(sym="EUSDT", anchor=50, t=51, status="ok")]  # FUSDT has no meta line (the process was killed); i = the line number
    errs = [dict(i=3, err="park no frames")]  # DUSDT: feat.py error on meta line 3
    have = {("AUSDT", 11), ("EUSDT", 51)}  # C has a meta line but no features and no error record
    d = S.find_dropped(ex, wm, errs, have)
    got = {x["sym"]: (x["cls"], x["why"].split(":")[0]) for x in d}
    assert got == {"BUSDT": ("touch", "extract error"), "CUSDT": ("nofill", "no features in the warm pass"), "DUSDT": ("stop", "feature error"),
                   "FUSDT": ("loss", "no warm meta line (the extractor process was killed or never reached it)")}
    assert S.find_dropped(ex, wm, errs, {(r["sym"], r["t"]) for r in ex}) == []


def test_dropped_header_count_and_rows():
    class P:
        n_exact, pairs = 366, range(363)
        dropped = [dict(sym="BTCUSDT", cls="touch", anchor=5, why="x"), dict(sym="ETHUSDT", cls="win", anchor=7, why="y"), dict(sym="AUSDT", cls="touch", anchor=1, why="z")]
    h = S.dropped_header(P)
    assert h.startswith("**Dropped windows: 3 of 366 stored exact windows**") and "touch 2, win 1" in h and "the 363 windows present in both passes" in h
    assert "| touch | AUSDT | 1 | z |" in h and h.index("AUSDT") < h.index("BTCUSDT")
    P.dropped = []
    assert S.dropped_header(P).startswith("**Dropped windows: 0 of 366") and "|" not in S.dropped_header(P)


def test_control_equal_and_unequal(tmp_path):
    import json
    rng = np.random.default_rng(3)
    for d in ("s", "c"):
        (tmp_path / d / "f").mkdir(parents=True)
    X = rng.normal(size=(6, 4)).astype(np.float32)
    X[2, 1] = np.nan
    base = dict(tau=np.arange(6) * 250, X=X, XE=X[:, :2], X9=X[:, :3], bad=np.zeros(6, bool))
    other = dict(base, X=X.copy())
    other["X"][4, 2] += 1.0  # one cell of 24 + 12 + 18 differs
    np.savez(tmp_path / "s" / "f" / "0.npz", **base)
    np.savez(tmp_path / "c" / "f" / "0.npz", **other)
    rec = lambda i: dict(i=i, sym="AUSDT", t=1000, ev="trade", src="engine", out="win", normL=5.0)  # noqa: E731
    for d in ("s", "c"):
        (tmp_path / d / "info.jsonl").write_text(json.dumps(rec(0)) + "\n")
        (tmp_path / d / "meta.jsonl").write_text(json.dumps(dict(sym="AUSDT", t=1000, tick=1e-4, D=9, n_norm=1000, status="ok", cov=dict(exact=True))) + "\n")
    S.control(str(tmp_path / "s"), str(tmp_path / "c"), str(tmp_path / "s" / "meta.jsonl"), str(tmp_path / "c" / "meta.jsonl"), str(tmp_path / "r.md"))
    t = (tmp_path / "r.md").read_text(encoding="utf-8")
    assert "| 54 |" in t and "cells 54 " in t  # 24 + 12 + 18 cells; one differs (the NaN cell is equal on both sides)
    assert "within eps 98 % (53)" in t and "bit-equal 98 % (53)" in t and "every cell within eps in 0 setups" in t
    S.control(str(tmp_path / "s"), str(tmp_path / "s"), str(tmp_path / "s" / "meta.jsonl"), str(tmp_path / "s" / "meta.jsonl"), str(tmp_path / "r2.md"))
    assert "every cell within eps in 1 setups" in (tmp_path / "r2.md").read_text(encoding="utf-8")


def test_paired_auc_and_rank_corr():
    rng = np.random.default_rng(1)
    y = np.array([True] * 30 + [False] * 70)
    a = rng.normal(size=100) + 1.5 * y
    b = a + rng.normal(scale=0.01, size=100)
    sa, sb, ca, cb, cd = S.paired_auc(y, a, b)
    assert sa > 0.8 and abs(sa - sb) < 0.02 and cd[0] <= 0 <= cd[1] + 0.02 and ca[0] < sa < ca[1]
    assert S.rank_corr(a, b) > 0.99 and abs(S.rank_corr([1, 2, 3, 4], [4, 3, 2, 1]) + 1) < 1e-12
    assert np.isnan(S.paired_auc(y[:5], a[:5], b[:5])[0])


# ---------------------------------------------------------------- amendment 13 (Fable U8 / U9, FIX 32 / 33)
def _brute_auc(y, x):
    """pairwise Mann-Whitney AUC with ties = 0,5, no shared code with lib968."""
    p, n = x[y], x[~y]
    return float(np.mean([(a > b) + 0.5 * (a == b) for a in p for b in n]))


def test_all_features_line_is_unselected_and_hand_counted():
    y = np.array([True] * 4 + [False] * 6)
    f0 = np.arange(10.0)[::-1]  # AUC 1, the same on both sides
    f1w = np.arange(10.0)  # warm reversed: AUC 0 -> |Δ| = 1
    f2 = np.array([1.0, 0, 1, 0, 1, 0, 1, 0, 1, 0])  # ties, AUC 0,5
    f3 = np.full(10, 3.0)  # constant: AUC 0,5 both
    f4 = np.where(np.arange(10) < 5, np.nan, 1.0)  # < 10 common rows: left out
    Xs = np.column_stack([f0, f0, f2, f3, f4])
    Xw = np.column_stack([f0, f1w, f2, f3, f4])
    r = S.all_features_line(y, Xs, Xw)
    assert r["n"] == 4
    a = [_brute_auc(y, f0), _brute_auc(y, f0), _brute_auc(y, f2), 0.5]
    b = [_brute_auc(y, f0), _brute_auc(y, f1w), _brute_auc(y, f2), 0.5]
    assert a == [1.0, 1.0, 0.5, 0.5] and b == [1.0, 0.0, 0.5, 0.5]
    assert abs(r["mean_d"] - 0.25) < 1e-12 and abs(r["max_d"] - 1.0) < 1e-12 and r["big"] == 1
    assert abs(r["corr"] - np.corrcoef(a, b)[0, 1]) < 1e-12
    # |AUC − 0,5| ≥ 0,1: stored f0 and f1; warm f0 and f1 (AUC 0); the same sign in both: f0 only
    assert (r["sep_s"], r["sep_w"], r["both"]) == (2, 2, 1)
    # too few usable features -> no correlation from 2 points
    two = S.all_features_line(y, Xs[:, :2], Xw[:, :2])
    assert two["n"] == 2 and np.isnan(two["corr"]) and np.isnan(two["mean_d"]) and two["n_inf"] == 0
    # the informative subset (stored or warm |AUC − 0,5| ≥ 0,05): f0 and f1 only (f2, f3 sit at 0,5); 2 features -> no correlation, mean |ΔAUC| = (0 + 1) / 2
    assert r["n_inf"] == 2 and np.isnan(r["corr_inf"]) and abs(r["mean_d_inf"] - 0.5) < 1e-12
    # a feature informative on the WARM side only is in the subset (stored or warm): 5 columns, three of them informative
    g1 = np.arange(10.0)[::-1]
    Xs2 = np.column_stack([f0, f0, g1, f3, f3, f2])
    Xw2 = np.column_stack([f0, f1w, g1, f3, f0, f2])  # column 4: stored AUC 0,5, warm AUC 1
    r2 = S.all_features_line(y, Xs2, Xw2)
    assert r2["n"] == 6 and r2["n_inf"] == 4  # columns 0, 1, 2 (stored) and 4 (warm only)
    a2, b2 = [1.0, 1.0, 1.0, 0.5], [1.0, 0.0, 1.0, 1.0]  # informative columns 0, 1, 2, 4: AUC stored 1, 1, 1, 0,5 · warm 1, 0, 1, 1
    assert abs(r2["corr_inf"] - np.corrcoef(a2, b2)[0, 1]) < 1e-12 and abs(r2["mean_d_inf"] - (0 + 1 + 0 + 0.5) / 4) < 1e-12


def test_table_g_reading_uses_only_the_unselected_line():
    ok = dict(n=40, corr=0.97, mean_d=0.01, max_d=0.2, big=1, sep_s=3, sep_w=3, both=3)
    assert S.g_reading(ok, False) == "not format-dependent"
    assert S.g_reading(ok, True).startswith("no difference seen") and "never confirms" in S.g_reading(ok, True)  # a stop label never confirms agreement
    assert S.g_reading(dict(ok, corr=0.79), False) == "format-dependent" and S.g_reading(dict(ok, corr=0.8), False) == "not format-dependent"
    assert S.g_reading(dict(ok, mean_d=0.05), False) == "format-dependent" and S.g_reading(dict(ok, mean_d=0.0499), True).startswith("no difference")
    assert S.g_reading(dict(ok, mean_d=0.2), True) == "format-dependent"  # a stop label can show a difference
    assert S.g_reading(dict(ok, n=2), False).startswith("не ясно") and S.g_reading(dict(ok, corr=np.nan), False).startswith("не ясно")
    # critic of PS-1301: fewer than 10 informative features -> «не ясно: нет сигнала» instead of «format-dependent» (and instead of an agreement)
    ok2 = dict(ok, n_inf=10, corr_inf=0.5, mean_d_inf=0.1)
    assert S.g_reading(ok2, False) == "not format-dependent" and S.g_reading(dict(ok2, corr=0.3), False) == "format-dependent"  # 10 informative: the line decides
    assert S.g_reading(dict(ok2, corr=0.3, n_inf=9), False).startswith("не ясно: нет сигнала")
    assert S.g_reading(dict(ok2, n_inf=9), True).startswith("не ясно: нет сигнала") and S.g_reading(dict(ok2, n_inf=0, corr=0.1), False).startswith("не ясно: нет сигнала")
    assert S.g_reading(dict(ok2, n=2, n_inf=0), False).startswith("не ясно: данные")  # too few features at all keeps its own reading


def test_table_g_selection_bias_does_not_reach_the_decision():
    # U8: 60 features with NO format change (warm = the same features + another noise draw); the top 8 by the stored |AUC − 0,5| shift towards 0,5
    # (regression to the mean) — a false «warm − stored < 0» — while the unselected line carries no shift
    rng = np.random.default_rng(11)
    n = 60
    y = rng.random(n) < 0.3
    base = rng.normal(size=(n, 60))
    Xs = base + 0.6 * rng.normal(size=(n, 60))
    Xw = base + 0.6 * rng.normal(size=(n, 60))
    a = np.array([S.L.auc(y, Xs[:, c]) for c in range(60)])
    b = np.array([S.L.auc(y, Xw[:, c]) for c in range(60)])
    top = np.argsort(-np.abs(a - 0.5))[:8]
    assert np.mean(np.abs(b[top] - 0.5)) < np.mean(np.abs(a[top] - 0.5)) - 0.02  # the selection shows up in the top 8
    line = S.all_features_line(y, Xs, Xw)
    assert line["n"] == 60 and abs(line["mean_d"] - np.mean(np.abs(b - a))) < 1e-12
    assert abs(float(np.mean(np.abs(b - 0.5)) - np.mean(np.abs(a - 0.5)))) < 0.02  # no such shift on the unselected set


def test_wall_miss_counts_stored_walls_without_a_warm_value():
    ps = np.array([5.0, 5.0, 5.0, 5.0, 2.0, np.nan])
    pw = np.array([5.0, 1.0, np.nan, np.nan, 2.0, 7.0])
    r = S.wall_miss(ps, pw, 3, 0.5)
    assert (r["n"], r["miss"]) == (2, 1)  # both frames: walls 5 -> 5 and 5 -> 1
    assert (r["n_all"], r["nowarm"]) == (4, 2)  # every stored wall 4; two have no warm value


def test_wall_shares_upper_line_and_the_largest_of_six():
    ix = {"P_norm": 0, "P": 1}
    # 6 stored walls: 0 and 1 missed (5 → 1), 2 no warm frame, 3 a warm frame with an undefined value, 4 and 5 hold; 8 = phantom (stored 1, warm 5)
    Xs = np.array([[5.0, 50.0]] * 6 + [[1.0, 10.0]] * 3)
    Xw = np.array([[1.0, 10.0], [1.0, 10.0], [np.nan, np.nan], [np.nan, np.nan], [5.0, 50.0], [5.0, 50.0], [1.0, 10.0], [1.0, 10.0], [5.0, 50.0]])
    frame_w = np.array([True, True, False, True, True, True, True, True, True])
    r = S.wall_shares(Xs, Xw, ix, 3, 0.5, frame_w)
    assert (r["n_s"], r["miss_n"], r["miss_d"]) == (4, 2, 2) and (r["n_w"], r["ph_n"]) == (3, 1)
    assert (r["n_all_n"], r["nowarm_n"], r["noframe"]) == (6, 2, 1)
    assert r["shares"][:2] == [0.5, 0.5] and abs(r["shares"][2] - 1 / 3) < 1e-12
    assert r["upper"] == [4 / 6, 4 / 6]  # (2 missed + 2 with no warm value) ÷ 6 stored walls
    assert abs(r["larger"] - 4 / 6) < 1e-12  # the upper line is the largest of the six
    r2 = S.wall_shares(Xs, Xw, ix, 3, 0.5)  # without the mask the frame count is not computed; the rest is the same
    assert r2["noframe"] is None and r2["upper"] == r["upper"]
    r3 = S.wall_shares(Xs[:2], Xs[:2], ix, 3, 0.5, np.ones(2, bool))  # nothing missing: the upper lines equal the plain shares
    assert r3["upper"] == [0.0, 0.0] and r3["larger"] == 0.0 and r3["noframe"] == 0
    assert all(u >= m for u, m in zip(r["upper"], r["shares"][:2]))


def test_tape_gate_passes_only_at_exactly_zero():
    names = S.TAPE_FEATS
    ix = {n: i for i, n in enumerate(names)}
    rng = np.random.default_rng(5)
    Xs = rng.uniform(1, 9, size=(30, len(names)))
    g = S.tape_gate(Xs, Xs.copy(), ix)
    assert [r["name"] for r in g] == list(names) and all(r["share"] == 0.0 and r["n"] == 30 and r["ratio"] == 1.0 for r in g)
    assert S.tape_gate_verdict({"a": g, "b": g}) == ("PASS", 0.0, "")
    Xw = Xs.copy()
    Xw[3, ix["sell60"]] *= 1.5  # one setup of 30 beyond 20 % in one feature
    v, mx, why = S.tape_gate_verdict({"a": g, "b": S.tape_gate(Xs, Xw, ix)})
    assert v == "FAIL" and abs(mx - 1 / 30) < 1e-12 and "noise floor" in why
    Xw = Xs.copy()
    Xw[3, ix["sell60"]] *= 1.19  # within 20 %: not counted (the gate is the share of |Δ| > 20 %)
    assert S.tape_gate_verdict({"a": S.tape_gate(Xs, Xw, ix)})[0] == "PASS"
    # a feature that is not in the list fails the gate (never skipped); so does a feature with no setup finite on both sides
    ix2 = {n: i for i, n in enumerate(names[:-1])}
    v, mx, why = S.tape_gate_verdict({"a": S.tape_gate(Xs[:, :-1], Xs[:, :-1], ix2)})
    assert v == "FAIL" and "imb1_10" in why
    Xn = Xs.copy()
    Xn[:, ix["ntr3"]] = np.nan
    v, mx, why = S.tape_gate_verdict({"a": S.tape_gate(Xs, Xn, ix)})
    assert v == "FAIL" and "ntr3" in why


# a small synthetic stored / warm pair of feature passes: exercises Pair (the cuts assert) and the tables of the report
_FEATS = [("P_norm", "walls"), ("ZL_norm", "walls"), ("ZL_P", "walls"), ("ntr3", "tape"), ("sell60", "tape"), ("buy60", "tape"), ("sell3_ns", "tape"),
          ("spread_bps", "top"), ("bbL_N", "top"), ("imb1_10", "top")]
_CUTS = {"blink_bids": 1.5, "blink_asks": 2.5, "quiet": 3.5}
_NSET, _NFR = 12, 721


def _write_dir(d, X, bad, cuts):
    import json
    d.mkdir(parents=True)
    rows, tau, s = [], [], []
    for j in range(_NSET):
        t = 10_000_000 + 1_000_000 * j
        rows.append(dict(i=j, sym=f"S{j}USDT", t=t, anchor=t - 5_400_000, day="2026-09-01", ev="trade" if j < 10 else "touch", src="engine",
                         out=("win", "stop", "loss", "win", "win")[j % 5] if j < 10 else "", exact=True, normL="10.0", N="2.0", wu_min=90, exit=t + 60_000))
        tau.append(t - 180_000 + 250 * np.arange(_NFR))
        s.append(np.full(_NFR, j, np.int32))
    (d / "info.jsonl").write_text("\n".join(json.dumps(r) for r in rows) + "\n")
    (d / "features.tsv").write_text("name\tfamily\n" + "\n".join(f"{n}\t{f}" for n, f in _FEATS) + "\n")
    np.savez(d / "frames.npz", X=X.astype(np.float32), tau=np.concatenate(tau), s=np.concatenate(s), bad=bad,
             cuts=np.array([cuts["blink_bids"], cuts["blink_asks"], cuts["quiet"]]))
    (d / "meta.jsonl").write_text("\n".join(json.dumps(dict(sym=r["sym"], t=r["t"], anchor=r["anchor"], status="ok", w0=r["t"] - 6_000_000, cov={})) for r in rows) + "\n")


def _make_pair(tmp, warm_cuts=None, tweak=None):
    rng = np.random.default_rng(2)
    n = _NSET * _NFR
    X = np.zeros((n, len(_FEATS) + len(S.L.SHAPES)))
    X[:, 3:10] = rng.uniform(1, 9, size=(n, 7))  # tape and top of the book
    sid = np.repeat(np.arange(_NSET), _NFR)
    X[:, 0] = np.where(sid < 6, 5.0, 1.0)  # P_norm: setups 0–5 are stored walls
    X[:, 1], X[:, 2] = 0.5 * X[:, 0], 0.5
    Xw, bad_w = X.copy(), np.zeros(n, bool)
    Xw[sid < 2, 0] = 1.0  # walls 0, 1 missed in the warm book
    bad_w[sid == 2] = True  # wall 2: no warm frame (the whole window unverified)
    Xw[sid == 3, 0] = np.nan  # wall 3: a warm frame with an undefined value
    Xw[sid == 8, 0] = 5.0  # a phantom wall (stored 1)
    if tweak:
        tweak(Xw, sid)
    _write_dir(tmp / "s", X, np.zeros(n, bool), _CUTS)
    _write_dir(tmp / "w", Xw, bad_w, warm_cuts or _CUTS)
    return S.Pair(str(tmp / "s"), str(tmp / "w"), str(tmp / "w" / "meta.jsonl"))


def test_pair_asserts_equal_shape_flag_cuts(tmp_path):
    import pytest
    P = _make_pair(tmp_path / "ok")
    assert len(P.pairs) == _NSET and P.Fw.cuts == P.Fs.cuts == _CUTS and P.n_exact == _NSET
    # Frames ignores `cuts=` when frames.npz exists: a warm cache with other cuts must stop the run, not pass silently
    with pytest.raises(AssertionError) as e:
        _make_pair(tmp_path / "bad", warm_cuts=dict(_CUTS, quiet=9.9))
    assert "cuts" in str(e.value) and "delete the cache" in str(e.value)


def test_report_c2_upper_line_and_the_tape_gate_in_the_tables(tmp_path):
    P = _make_pair(tmp_path)
    W = []
    S.tables(P, W)
    t = "\n".join(W)
    assert "## A2. Tape-family gate" in t and "**Tape-family gate: PASS**" in t and "(must be 0 %)" in t
    # rule 5(a) cell: stored walls 0–5 (6), both frames 4 (0, 1, 4, 5), no warm value 2 (setup 2 no frame, setup 3 undefined), phantom wall 8
    assert "stored walls 4 with both frames, 6 in all (2 with no warm value on P_norm, of them 1 with no warm frame at the moment); warm walls 3" in t
    assert "the two upper lines 67 % · 67 %" in t and "rule 5(a) reads the largest of the six: 67 %" in t
    assert "UPPER P_norm: (missed + no warm) ÷ all stored walls" in t
    assert P.rule5a["larger"] == 4 / 6 and P.tape_gate[0] == "PASS"
    # a change in a tape feature of one setup fails the gate and says what follows
    P2 = _make_pair(tmp_path / "f", tweak=lambda Xw, sid: Xw.__setitem__((sid == 7, 4), Xw[sid == 7, 4] * 1.5))
    W2 = []
    S.tables(P2, W2)
    t2 = "\n".join(W2)
    assert "**Tape-family gate: FAIL**" in t2 and "not read until the cause of this difference is found" in t2 and P2.tape_gate[0] == "FAIL"
