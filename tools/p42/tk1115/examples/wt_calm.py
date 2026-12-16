"""A stake-weight example of the idea lane (TK-1115 part L, `PLAN=wt`): the stake shrinks with the volatility of the minute bars before the signal.

    wt_calm   min(1, 20 / pre_atr1m_bps)   a weight in [0, 1] known at the signal (a native column of the table, known at the signal); a signal without the column gets no value (the engine gives it weight 0)

A weight above 1 is leverage and the engine refuses it, so the function clips at 1. A weight can only shrink a stake: the answer prints the mean weight beside the net.
"""
import numpy as np

SCALE = {"wt_calm": 1000000}


def feature(w):
    atr = w.cols["pre_atr1m_bps"]
    with np.errstate(divide="ignore", invalid="ignore"):
        wt = np.clip(20.0 / atr, 0.0, 1.0)
    return {"wt_calm": np.where(np.isfinite(atr) & (atr > 0), wt, np.nan)}
