"""TK-1125 P2 tests: the printed size at / through a level, the windows, the sides, the metric set on a fixed capital."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_p2_fill_model as p2


def tape():
    t = np.array([0, 1, 1, 2, 3, 1500], dtype=np.int64)
    p = np.array([10.0, 9.99, 10.0, 9.98, 10.01, 9.9])
    nv = np.array([100.0, 200.0, 300.0, 400.0, 50.0, 500.0])
    return t, p, nv


def test_long_at_through_windows():
    t, p, nv = tape()
    # a long limit at 10.0 filled by the print 9.99 at t = 1 ms (index 1): prints from index 1
    T, A = p2.at_through(t, p, nv, 1, 1.0, 10.0, 1.0, 4)
    assert (T, A) == (600.0, 300.0)                    # through: 9.99 (200) + 9.98 (400); at: 10.0 (300); 10.01 is neither
    T, A = p2.at_through(t, p, nv, 1, 1.0, 10.0, 1.0, 1000)
    assert (T, A) == (600.0, 300.0)                    # the print at 1 500 ms is outside t_in + 1000
    T, A = p2.at_through(t, p, nv, 1, 1.0, 10.0, 1.0, 2000)
    assert (T, A) == (1100.0, 300.0)
    T, A = p2.at_through(t, p, nv, 1, 1.0, 10.0, 1.0, 0)
    assert (T, A) == (200.0, 300.0)                    # t <= t_in: the two prints of the ms 1 only
    T, A = p2.at_through(t, p, nv, 1, 1.0, 10.0, 1.0, 1)
    assert (T, A) == (600.0, 300.0)                    # t <= t_in + 1 reaches the print of the ms 2


def test_short_side_mirrors():
    t = np.array([0, 5, 6], dtype=np.int64)
    p = np.array([10.0, 10.02, 10.0])
    nv = np.array([10.0, 20.0, 30.0])
    T, A = p2.at_through(t, p, nv, 1, -1.0, 10.0, 5.0, 100)
    assert (T, A) == (20.0, 30.0)                      # a short limit at 10.0: through = price above it


def test_at_before_is_the_resting_time():
    t, p, nv = tape()
    assert p2.at_before(t, p, nv, 3, 10.0, 2.0, 1000) == 400.0     # prints before index 3 (t = 2): index 0 (100) + index 2 (300) at 10.0


def test_metrics_on_fixed_capital():
    # two fills: +100 bps and -50 bps on 500 $ -> +5 $, -2.5 $; capital 1 000 $
    t_in = np.array([0.0, 1000.0])
    t_out = np.array([MS_DAY0 + 1.0, MS_DAY0 + 2.0])
    m = p2.metrics(t_in, t_out, [100.0, -50.0], [500.0, 500.0], 1000.0)
    assert abs(m["net_pct"] - 0.25) < 1e-12 and abs(m["max_dd_pct"] - 0.25) < 1e-12 and m["trades"] == 2
    assert abs(m["gross_profit_pct"] - 0.5) < 1e-12 and abs(m["gross_loss_pct"] + 0.25) < 1e-12
    # half size on the loser: the drawdown halves, the net rises; best / worst in % of one position do not move
    h = p2.metrics(t_in, t_out, [100.0, -50.0], [500.0, 250.0], 1000.0)
    assert abs(h["max_dd_pct"] - 0.125) < 1e-12 and abs(h["net_pct"] - 0.375) < 1e-12 and h["best_pct"] == m["best_pct"] and h["worst_pct"] == m["worst_pct"]


class Col:
    def __init__(self, a):
        self.a = np.array(a, float)

    def to_numpy(self):
        return self.a


class Frame:
    def __init__(self, d):
        self.d = d

    def __getitem__(self, k):
        return Col(self.d[k])

    def __len__(self):
        return len(self.d["T1000"])


def test_sizes_of_the_scenarios():
    X = Frame({"T1000": [1000, 200, 30], "A1000": [0, 400, 0]})
    S = p2.sizes(X, 1000)
    assert list(S["a"]) == [500, 500, 500]
    assert list(S["b"]) == [500, 200, 30]              # capped at the printed-through size
    assert list(S["c"]) == [500, 400, 30]              # through + half of at, capped at 500
    assert list(S["d"]) == [100, 60, 0]                # 10 % of (T + A); 3 $ is under 50 $: dropped
    assert list(S["e"]) == [250, 150, 0]               # 25 %; 7.5 $ dropped


MS_DAY0 = p2.MS0 + p2.GMT4 * 0 + 3_600_000
