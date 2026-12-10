#!/usr/bin/env python3
"""TK-988: the TK-977 replay kernel (`tools/p42/tk977/book_q.py`, byte for byte in the shared outputs) + three per-query extras.

  qk  (tick index in the store frame; −2 = the best level of the OWN resting side: bids for dir +1, asks for dir −1; −1 = none)
      qsz   displayed size (coins) at tick qk on the own resting side, on the print-adjusted book (needs dir ≠ 0; amt may be 0)
      qkout the tick used (best own level when qk = −2)
      dep   notional $ of the break side (asks for dir +1) from the near best to tick qk inclusive, print-adjusted (dir ≠ 0)
  qlo, qhi  centres of the 5-level windows scanned on the raw break side qside → mw5 = the largest window $ (base: «no wall ≥ 12 500 $»)
The identity gate: outputs 0–6 equal `book_q.queries` on the same inputs.
"""
import numpy as np
from numba import njit

import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk977"))
from book_q import WORST_WIN, _find_ba, _find_bb, _walk  # noqa: E402,F401


@njit(cache=True)
def queries2(bt, bk, bq, bbid, rs, at, alo, ahi, px, koff, tr_t, tr_k, tr_q, tr_sell, tr_p, qt, qdir, qmode, qamt, qc, qside, qk, qlo, qhi):
    """TK-988 copy of tk977 `book_q.queries` + qsz / qkout / dep / mw5 (see the module doc). qt must be sorted. qamt[nq, ns]. Returns bb, ba, far, avg[nq, ns], flag[nq, ns] (0 filled, 1 remainder priced, 3 crossed / empty
    book — all priced, 2 nothing to price), zl_raw[nq], alt[nq, ns] (G2: crossed / empty book → the worst print only)."""
    nk = px.shape[0]
    QB = np.zeros(nk)
    QA = np.zeros(nk)
    nq = qt.shape[0]
    ns = qamt.shape[1]
    o_bb = np.full(nq, -1, np.int64)
    o_ba = np.full(nq, -1, np.int64)
    far = np.zeros(nq, np.bool_)
    avg = np.full((nq, ns), np.nan)
    alt = np.full((nq, ns), np.nan)
    flag = np.zeros((nq, ns), np.int8)
    zl = np.full(nq, np.nan)
    qsz = np.full(nq, np.nan)
    qkout = np.full(nq, -1, np.int64)
    dep = np.full(nq, np.nan)
    mw5 = np.full(nq, np.nan)
    n = bt.shape[0]
    na = at.shape[0]
    ntr = tr_t.shape[0]
    i = 0
    j = 0
    m = 0
    best_b = -1
    best_a = -1
    t_last = -1
    sk = np.zeros(4096, np.int64)
    sv = np.zeros(4096)
    sa = np.zeros(4096, np.bool_)
    for qi in range(nq):
        tau = qt[qi]
        while True:
            if j < na and at[j] < tau and (i >= n or at[j] <= bt[i]):
                lo = alo[j]
                hi = ahi[j]
                if lo > 0:
                    QB[:lo] = 0.0
                    QA[:lo] = 0.0
                QB[hi + 1:] = 0.0
                QA[hi + 1:] = 0.0
                if best_b >= 0 and not (lo <= best_b <= hi):
                    best_b = _find_bb(QB, hi)
                if best_a >= 0 and not (lo <= best_a <= hi):
                    best_a = _find_ba(QA, lo)
                j += 1
                continue
            if i >= n or bt[i] >= tau:
                break
            if rs[i]:
                QB[:] = 0.0
                QA[:] = 0.0
                best_b = -1
                best_a = -1
            k = bk[i]
            q = bq[i]
            if bbid[i]:
                QB[k] = q
                if q > 0:
                    if best_b < 0 or k > best_b:
                        best_b = k
                elif k == best_b:
                    best_b = _find_bb(QB, k)
            else:
                QA[k] = q
                if q > 0:
                    if best_a < 0 or k < best_a:
                        best_a = k
                elif k == best_a:
                    best_a = _find_ba(QA, k)
            t_last = bt[i]
            i += 1
        o_bb[qi] = best_b
        o_ba[qi] = best_a
        c = qc[qi]
        if c >= 2 and c + 2 < nk:
            Qs = QA if qside[qi] == 1 else QB
            s_ = 0.0
            for o in range(-2, 3):
                s_ += Qs[c + o] * px[c + o]
            zl[qi] = s_
        if qlo[qi] >= 2 and qhi[qi] >= qlo[qi] and qhi[qi] + 2 < nk:
            Qs = QA if qside[qi] == 1 else QB
            mx = 0.0
            for cc in range(qlo[qi], qhi[qi] + 1):
                s_ = 0.0
                for o in range(-2, 3):
                    s_ += Qs[cc + o] * px[cc + o]
                if s_ > mx:
                    mx = s_
            mw5[qi] = mx
        ok = best_b >= 0 and best_a >= 0 and best_b < best_a
        if ok and j > 0:
            Rk = (alo[j - 1] + ahi[j - 1]) / 2
            far[qi] = abs(Rk - (best_b + best_a) / 2) > 0.003 * (Rk + koff)
        d = qdir[qi]
        if d == 0:
            continue
        mode = qmode[qi]
        if not ok and mode == 0:
            continue
        # prints since the last book row: t_last < t < tau
        while m < ntr and tr_t[m] <= t_last:
            m += 1
        ne = 0
        mm = m
        while mm < ntr and tr_t[mm] < tau and ne < 4096:
            kk = tr_k[mm]
            if 0 <= kk < nk:
                Qs = QB if tr_sell[mm] else QA
                sk[ne] = kk
                sv[ne] = Qs[kk]
                sa[ne] = not tr_sell[mm]
                Qs[kk] = max(Qs[kk] - tr_q[mm], 0.0)
                ne += 1
            mm += 1
        Qw = QA if d == 1 else QB
        start = -1
        if ok:
            start = _find_ba(QA, best_a) if d == 1 else _find_bb(QB, best_b)
        # own resting side (the side we would queue on): bids for d = +1, asks for d = -1; qk = -2 → its best level
        Qo = QB if d == 1 else QA
        kq = qk[qi]
        if kq == -2:
            kq = best_b if d == 1 else best_a
        if kq >= 0 and kq < nk:
            qsz[qi] = Qo[kq]
            qkout[qi] = kq
            if start >= 0:
                s_ = 0.0
                kk = start
                while 0 <= kk < nk and ((kk <= kq) if d == 1 else (kk >= kq)):
                    s_ += Qw[kk] * px[kk]
                    kk += d
                dep[qi] = s_
        for z in range(ns):
            amt = qamt[qi, z]
            if not amt > 0:  # zero quantity (the entry of this variant failed → qty 0): nothing to walk, stays nan / flag 0
                continue
            if start >= 0:
                got, qty, rem = _walk(Qw, px, start, d, amt, mode)
            else:
                got, qty, rem = 0.0, 0.0, amt
            if rem <= 1e-12 * max(amt, 1.0):
                avg[qi, z] = got / qty
                alt[qi, z] = avg[qi, z]
                continue
            if mode == 0:
                continue
            # exit remainder: the worst stored level of that side vs the worst print of [tau, tau + 10 s]
            wl = np.nan
            if d == 1:
                for kk in range(nk - 1, -1, -1):
                    if QA[kk] > 0:
                        wl = px[kk]
                        break
            else:
                for kk in range(nk):
                    if QB[kk] > 0:
                        wl = px[kk]
                        break
            wp = np.nan
            mm = m
            while mm < ntr and tr_t[mm] < tau:
                mm += 1
            while mm < ntr and tr_t[mm] <= tau + WORST_WIN:
                p_ = tr_p[mm]
                if wp != wp or (d == 1 and p_ > wp) or (d == -1 and p_ < wp):
                    wp = p_
                mm += 1
            if wl != wl:
                w = wp
            elif wp != wp:
                w = wl
            else:
                w = max(wl, wp) if d == 1 else min(wl, wp)
            # G2: with a crossed / empty book the alternative prices the remainder at the worst print only
            wa = wp if start < 0 else w
            if wa == wa:
                alt[qi, z] = (got + rem * wa) / (qty + rem)
            if w != w:
                flag[qi, z] = 2
                continue
            # rem in coins (mode 1)
            avg[qi, z] = (got + rem * w) / (qty + rem)
            flag[qi, z] = 1 if start >= 0 else 3
        for e in range(ne - 1, -1, -1):
            if sa[e]:
                QA[sk[e]] = sv[e]
            else:
                QB[sk[e]] = sv[e]
    return o_bb, o_ba, far, avg, flag, zl, alt, qsz, qkout, dep, mw5
