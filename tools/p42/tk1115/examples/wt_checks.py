"""The constant and split weights of the stake-weight proof (TK-1115 part L, `prove.sh` section 6): five columns whose money the engine's arithmetic fixes, so the lane's reading of the `wt` axis can be checked without a trade list.

    w_ones   1 on every signal                      money of a trade = the engine's own: every box equals the `one` box (bytes, but the id)
    w_half   0.5 on every signal                    every net = exactly half of the `one` net
    w_zero   0 on every signal                      every net = 0
    w_even   1 on the signals of an even second, else 0
    w_odd    1 - w_even                             w_even + w_odd = 1: the two nets add up to the `one` net (to float rounding)
"""
import numpy as np

SCALE = {"w_ones": 1000000, "w_half": 1000000, "w_zero": 1000000, "w_even": 1000000, "w_odd": 1000000}


def feature(w):
    even = ((w.sig_ms // 1000) % 2 == 0).astype(np.float64)
    one = np.ones(w.n)
    return {"w_ones": one, "w_half": 0.5 * one, "w_zero": 0.0 * one, "w_even": even, "w_odd": 1.0 - even}
