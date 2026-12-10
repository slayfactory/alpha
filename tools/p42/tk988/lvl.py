#!/usr/bin/env python3
"""TK-988: the level and NATR tables of the prereg (§ Data), from the closed 1-min bars of `/data/bars/m42`.

For a decision time t (ms): m = t // 60000, closed minutes ≤ j = m − index0 − 1.
  L_hi / L_lo   the extreme of the 60 closed minutes j − 59 … j; `age` = j − (index of the bar that set it); the prereg wants age ≥ 5
  natr          NATR(30) % = mean true range of closed bars j − 29 … j / close of bar j · 100 (needs all 31 bars present)
  okh           share of the 60 bars present (≥ 0,9 required)
  cprev         close of the last closed bar (the base «approach from a close further than 100 bps»)
Same formulas as `tools/p42/h368/desc.py` (`bars`, `roll_ext`, natr1) — imported, not copied.
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "h368"))
sys.path.insert(0, os.environ.get("P42", os.path.join(HERE, "..")))
import desc  # noqa: E402


class Levels:
    def __init__(self, m0, h, l, c, ok):
        n = len(h)
        self.m0, self.n = m0, n
        okc = np.r_[0, np.cumsum(ok)]
        self.hi, self.hiidx = desc.roll_ext(h, 60, 1.0)
        self.lo, self.loidx = desc.roll_ext(l, 60, -1.0)
        pc1 = np.r_[np.nan, c[:-1]]
        tr1 = np.maximum(h - l, np.maximum(np.abs(h - pc1), np.abs(l - pc1)))
        cs = np.r_[0, np.cumsum(np.nan_to_num(tr1))]
        natr = np.full(n, np.nan)
        natr[30:] = (cs[31:] - cs[1:-30]) / 30 / c[30:] * 100
        self.natr = natr
        self.okh = np.zeros(n)
        self.okh[59:] = (okc[60:] - okc[:n - 59]) / 60.0
        # all 31 bars (j − 30 … j) present
        okw = np.zeros(n, bool)
        okw[30:] = (okc[31:] - okc[:n - 30]) == 31
        self.okw = okw
        self.c = c
        self.h, self.l, self.ok = h, l, ok

    def at(self, t):
        """arrays for decision times t (ms): j, valid, L_hi, age_hi, L_lo, age_lo, natr, cprev."""
        j = t // 60000 - self.m0 - 1
        v = (j >= 60) & (j < self.n)
        jj = np.clip(j, 0, self.n - 1)
        valid = v & (self.okh[jj] >= 0.9) & self.okw[jj] & np.isfinite(self.natr[jj])
        return dict(valid=valid, hi=self.hi[jj], agehi=jj - self.hiidx[jj], lo=self.lo[jj], agelo=jj - self.loidx[jj], natr=self.natr[jj],
                    cprev=self.c[jj])


    def fwd(self, t, d, L, N, P):
        """minute-bar forward move after t (the 60 minutes m+1 … m+60): signed bps from P to the extreme, and whether it reaches L + d·N (F5)."""
        j = t // 60000 - self.m0
        if j + 61 >= self.n or j < 0:
            return np.nan, False
        e = self.h[j + 1:j + 61].max() if d == 1 else self.l[j + 1:j + 61].min()
        return d * (e - P) / P * 1e4, bool(d * (e - (L + d * N)) >= 0)


def load(sym, m42=None):
    if m42:
        desc.M42 = m42
    m0, h, l, c, ok = desc.bars(sym)
    return Levels(m0, h, l, c, ok)
