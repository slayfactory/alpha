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


def test_paired_auc_and_rank_corr():
    rng = np.random.default_rng(1)
    y = np.array([True] * 30 + [False] * 70)
    a = rng.normal(size=100) + 1.5 * y
    b = a + rng.normal(scale=0.01, size=100)
    sa, sb, ca, cb, cd = S.paired_auc(y, a, b)
    assert sa > 0.8 and abs(sa - sb) < 0.02 and cd[0] <= 0 <= cd[1] + 0.02 and ca[0] < sa < ca[1]
    assert S.rank_corr(a, b) > 0.99 and abs(S.rank_corr([1, 2, 3, 4], [4, 3, 2, 1]) + 1) < 1e-12
    assert np.isnan(S.paired_auc(y[:5], a[:5], b[:5])[0])
