"""The market-state example of the idea lane (TK-1115 part L): the state of the whole market at the moment of a signal, which no producer family can compute (a family sees its own coin's ticks and BTC minute closes).

    mkt_breadth60   how many distinct coins signalled in the 60 minutes BEFORE this signal (rows strictly earlier in time; the same millisecond does not count)
    mkt_flow60      the sum of `pre_flow15_kusd` (taker-sell flow of the 15 minutes before each of those signals, thousand USD) of those earlier signals

Both are functions of the earlier rows only, so the prefix probe passes; rows whose 60-minute look-back starts before the first signal of the window are unknown (NaN): the window's first hour has no full history.
Convention, not a claim: a signal count is the market's breadth only as far as the signal set sees it.
"""
import numpy as np

LOOKBACK_MS = 60 * 60 * 1000
SCALE = {"mkt_breadth60": 1, "mkt_flow60": 1}


def feature(w):
    t = w.sig_ms  # sorted ascending (the lane sorts the rows by (sig_ms, sym))
    n = w.n
    flow = w.cols["pre_flow15_kusd"]
    lo = np.searchsorted(t, t - LOOKBACK_MS, side="left")
    hi = np.searchsorted(t, t, side="left")  # the first row not earlier than this one: rows [lo, hi) are strictly earlier
    cs = np.concatenate([[0.0], np.cumsum(np.nan_to_num(flow, nan=0.0))])
    breadth = np.array([len(set(w.sym[lo[i]:hi[i]])) for i in range(n)], dtype=np.float64)
    mflow = cs[hi] - cs[lo]
    full = (t - LOOKBACK_MS) >= (t[0] if n else 0)
    breadth[~full] = np.nan
    mflow[~full] = np.nan
    return {"mkt_breadth60": breadth, "mkt_flow60": mflow}
