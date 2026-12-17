"""TK-1125 H1b kernel: the state of the same-side stack at the decision time (`wick_h1b_kernel.stack_state`) and the block of a fill that joins an under-water stack with a living burst."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h1b_kernel as hb

BIG = 1e18


def stack(rows, cap=8):
    """rows: (side, te, entry, tx, fade time) -> the arrays of the kernel."""
    a = [np.zeros(cap) for _ in range(5)]
    a[2][:] = 1.0
    for i, r in enumerate(rows):
        for k in range(5):
            a[k][i] = r[k]
    return a, len(rows)


def test_stack_state_open_positions_mark_and_alive():
    t = np.array([1_000.0, 2_000.0, 3_000.0, 4_000.0, 5_000.0])
    p = np.array([100.0, 99.0, 98.0, 97.0, 96.0])
    (ps, pt, pe, px, pf), n = stack([(1.0, 1_500.0, 99.0, 9_000.0, BIG), (1.0, 500.0, 100.0, 1_800.0, BIG), (-1.0, 1_500.0, 99.0, 9_000.0, BIG), (1.0, 3_500.0, 97.5, 9_000.0, BIG)])
    cnt, ret, alive, age = hb.stack_state(t, p, 3_100.0, 1.0, n, ps, pt, pe, px, pf)
    assert cnt == 1                                                           # the long of 1 500 is open; the long of 500 closed at 1 800; the short is the other side; the long of 3 500 is not filled by 3 100
    assert alive and abs(age - 1_600.0) < 1e-9
    assert abs(ret - (98.0 - 99.0) / 99.0 * 1e4) < 1e-6                       # the mark = the last print BEFORE 3 100 = 98.0 (not the later 97.0): a loss of 1 / 99
    cnt0, ret0, alive0, _ = hb.stack_state(t, p, 1_400.0, 1.0, n, ps, pt, pe, px, pf)
    assert cnt0 == 1 and ret0 == 0.0                                          # at 1 400 only the long of 500 is open, marked to 100.0 = at its entry: not under water
    assert hb.stack_state(t, p, 1_400.0, -1.0, n, ps, pt, pe, px, pf)[0] == 0
    pf2 = pf.copy()
    pf2[0] = 2_000.0                                                           # the burst of the open position faded at 2 000
    assert not hb.stack_state(t, p, 3_100.0, 1.0, n, ps, pt, pe, px, pf2)[2]
    assert hb.stack_state(t, p, 500.0, 1.0, n, ps, pt, pe, px, pf)[0] == 0    # at 500 there is no print before td: no mark, no stack
    assert hb.stack_state(np.array([5_000.0]), np.array([1.0]), 100.0, 1.0, n, ps, pt, pe, px, pf)[0] == 0   # no print before td: no mark, no stack


def test_closed_stack_is_never_under_water():
    t = np.array([1_000.0, 2_000.0])
    p = np.array([90.0, 80.0])
    (ps, pt, pe, px, pf), n = stack([(1.0, 100.0, 100.0, 900.0, BIG)])        # long at 100, closed at 900: the later price 80 does not matter
    cnt, ret, alive, _ = hb.stack_state(t, p, 1_500.0, 1.0, n, ps, pt, pe, px, pf)
    assert cnt == 0 and ret == 0.0 and not alive
