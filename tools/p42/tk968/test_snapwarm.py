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
