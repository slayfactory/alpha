"""TK-1052 gate G1 (causality unit tests of the flag builder `rows52`): a planted burst after D + N must not change NB(N), at or before D + N must; PMpost counts only evaluation prints in (D + 10 s, D + N].
Synthetic taker-sell prints: background 1 print / 5 s (BURST = 1,0, far under the cut 3,0956), planted blocks of 12 prints 1 ms apart. Run: python -m pytest tools/p42/tk1052/test_rows52.py -q
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rows52 as R  # noqa: E402

D = 1_800_000_000_000
CUT = 3.0955882352941173
BG = [D + k * 5000 for k in range(-14, 25)]               # (D - 70 s, D + 120 s]: 5-s spacing


def stream(blocks=(), drop_bg=()):
    """sorted print times: background minus the ranges in drop_bg (lo, hi] plus 12-print blocks ending at each time in `blocks`."""
    ts = [t for t in BG if not any(lo < t <= hi for lo, hi in drop_bg)]
    for end in blocks:
        ts += [end - 11 + k for k in range(12)]
    return np.array(sorted(ts), dtype=np.int64)


def test_background_never_bursts():
    assert R.first_burst(stream(), D, CUT) is None
    assert R.is_nb(None, D, 30_000) == 1


def test_burst_after_dn_does_not_change_nb():
    for n in R.NS:
        t_end = D + 1000 * n + 12                          # all 12 planted prints at >= D + N + 1 ms
        t1 = R.first_burst(stream([t_end]), D, CUT)
        assert t1 is None or t1 > D + 1000 * n      # N = 120: the planted block lies beyond the 120-s probe span
        assert R.is_nb(t1, D, 1000 * n) == R.is_nb(None, D, 1000 * n) == 1


def test_burst_before_dn_counts_and_the_boundary_is_inclusive():
    for n in R.NS:
        t1 = R.first_burst(stream([D + 1000 * n - 1]), D, CUT)
        assert t1 is not None and t1 <= D + 1000 * n - 1
        assert R.is_nb(t1, D, 1000 * n) == 0
        # the flag flips exactly at the evaluation print t1: at N = t1 - D the burst counts, one ms earlier it does not
        assert R.is_nb(t1, D, t1 - D) == 0
        assert R.is_nb(t1, D, t1 - D - 1) == 1


def test_planted_print_after_dn_never_changes_the_flag():
    base = stream([D + 25_000])
    for n in R.NS:
        t_a = R.first_burst(base, D, CUT)
        late = np.sort(np.concatenate([base, D + 1000 * n + 1 + np.arange(5)]))
        t_b = R.first_burst(late, D, CUT)
        assert R.is_nb(t_a, D, 1000 * n) == R.is_nb(t_b, D, 1000 * n)


def test_pmpost_window_opens_after_d_plus_10_s():
    quiet = [(D + 10_000, D + 19_999)]                     # no other print right after the planted block, so its numerator window rolls out by D + 20 s
    for end, counts in ((D + 1000, False), (D + 10_000, False), (D + 10_001, True), (D + 12_000, True)):
        ts = stream([end], drop_bg=quiet if end <= D + 10_000 else ())
        tp = R.first_burst(ts, D, CUT, R.POST_LO)
        assert (tp is not None and tp > D + R.POST_LO) == counts, (end - D, tp)
        assert (R.is_nb(tp, D, 60_000) == 0) == counts


def test_state_price_uses_prints_up_to_dn_only():
    t = np.array([D + 1, D + 30_000, D + 30_001], dtype=np.int64)
    p = np.array([10, 20, 30], dtype=np.int64)
    assert R.state_px(t, p, D + 30_000) == 20
    assert R.state_px(t, p, D + 30_001) == 30
    assert R.state_px(t, p, D) is None


def test_cell_lines_count_and_ids():
    a, b = R.cell_lines()
    assert len(a) == 9 and len(b) == 2 + 18 + 2 and a[0].startswith("x_e25_cn ") and b[0] == a[0]
    ids = [c[2] for c in R.cell_table()]
    assert len(ids) == len(set(ids)) == 24 and R.EMPTY_XX not in ids and R.EMPTY_XBE not in ids
