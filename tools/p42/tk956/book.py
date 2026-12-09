#!/usr/bin/env python3
"""TK-956: replay of the trimmed store (extract.py) — the book within the band, in integer ticks.

  for tau, b, a in replay(cols, taus): …   b / a: dict tick -> q (int, ×10^qd) at the moment just before tau (rows with t < tau applied)

Rules (extract.py): at every anchor an_t the levels outside [an_lo, an_hi] are dropped (before the rows of that ms); rs_i = a reset
(provider snapshot) before that row; enter rows (b_f = 2) set a level as any other row; q = 0 deletes.
"""
import numpy as np


def replay(c, taus):
    bt, bk, bq, bb = c["b_t"].tolist(), c["b_k"].tolist(), c["b_q"].tolist(), c["b_bid"].tolist()
    at, alo, ahi = c["an_t"].tolist(), c["an_lo"].tolist(), c["an_hi"].tolist()
    rs = set(c["rs_i"].tolist())
    b, a = {}, {}
    i, j, n, na = 0, 0, len(bt), len(at)
    for tau in taus:
        while True:
            nt = bt[i] if i < n else None
            ta = at[j] if j < na else None
            if ta is not None and ta < tau and (nt is None or ta <= nt):
                lo, hi = alo[j], ahi[j]
                for d in (b, a):
                    for k in [k for k in d if k < lo or k > hi]:
                        del d[k]
                j += 1
                continue
            if nt is None or nt >= tau:
                break
            if i in rs:
                b, a = {}, {}
            d = b if bb[i] else a
            if bq[i] == 0:
                d.pop(bk[i], None)
            else:
                d[bk[i]] = bq[i]
            i += 1
        yield tau, b, a


def mid(b, a):
    if not b or not a:
        return None
    return (max(b) + min(a)) / 2
