#!/usr/bin/env python3
"""TK-955: integer replay of the Binance USDT-M L2 book (CryptoHFTData hour files) that emits only the ±VIEW of the mid.

Prices are ints in 1e-8 units (PX), sizes ints in 1e-3 units (QX) — exact for Binance USDT-M (checked per file: round trip of every
row). The full book is replayed (snapshots, diffs, chain rule exactly as tk930/l2.Book); after every message the «view» — bids at
p >= (1 − VIEW)·mid and asks at p <= (1 + VIEW)·mid, mid = (best bid + best ask) / 2 of the full book — is kept exact in the
consumer's copy with as few rows as possible (t, k, p, q): k 0 = ask level, 1 = bid level (q = 0 — deleted), 2 = reset (clear: a
checkpoint snapshot, a missing hour, a keyframe). No «leave» rows: a level that drops out of the view stays (stale) in the consumer's
copy; a level is emitted when it changes inside the view or enters the view with a value the copy does not hold. Invariant: every
copy level inside the current view equals the book, every stale level lies outside it (bids below lo, asks above hi), so the copy's
best bid / ask are the book's and `trim()` of the copy by its own mid is exactly the view (validate955.py checks it against tk930/l2).

A chain break (gap) restarts the book (clear + reset row), as a new replay start: CHFT hour files carry no snapshots, the book is
«warm», and a deletion lost in a gap leaves a phantom level for ever (sample STBL 25.09: a bid 2,4 % above the ask for hours after the
17:34 break, the mid and the view wrong). The TK-930 coverage rule already marks 30 min after a break unverified. `crossed` counts the
messages after which best bid >= best ask (a quality flag; 0 expected).
"""
import numpy as np
import pyarrow as pa
import pyarrow.compute as pc

import chft

PX, QX = 10 ** 8, 10 ** 3
VIEW_PM = 15  # ±1,5 % of the mid (owner 07.12: «хотя полтора давай 2 много»)
COLS = ["event_time", "event_type", "final_update_id", "prev_final_update_id", "side", "price", "quantity"]


def to_int(col, scale):
    """decimal string column -> int64 in 1/scale units; raises if a value is not exact at that scale."""
    f = pc.cast(col, pa.float64()).to_numpy(zero_copy_only=False)
    i = np.rint(f * scale).astype(np.int64)
    if not np.array_equal(i / scale, f) and not np.allclose(i / scale, f, rtol=1e-15, atol=0):
        raise ValueError(f"values not exact at 1/{scale}")
    return i


def load_book(path):
    """-> dict t, snap, u, pu (float, NaN = none), bid, p (int 1e-8), q (int 1e-3), in file order."""
    t = chft.read(path, COLS)
    return dict(t=t.column("event_time").to_numpy(), snap=pc.equal(t.column("event_type"), "snapshot").to_numpy(zero_copy_only=False),
                u=pc.cast(t.column("final_update_id"), pa.float64()).to_numpy(zero_copy_only=False),
                pu=pc.cast(t.column("prev_final_update_id"), pa.float64()).to_numpy(zero_copy_only=False),
                bid=pc.equal(t.column("side"), "bid").to_numpy(zero_copy_only=False), p=to_int(t.column("price"), PX), q=to_int(t.column("quantity"), QX))


def messages(d):
    """start indices of messages: a new message where u or the snapshot flag changes (tk930/l2 rule)."""
    u, s = d["u"], d["snap"]
    if not len(u):
        return np.zeros(1, np.int64)
    ch = np.ones(len(u), bool)
    ch[1:] = (u[1:] != u[:-1]) | (s[1:] != s[:-1])
    return np.append(np.flatnonzero(ch), len(u))


class IntBook:
    def __init__(self, view_pm=VIEW_PM, restart_on_gap=True):
        self.restart_on_gap = restart_on_gap
        self.crossed = 0
        self.b, self.a = {}, {}
        self.bb = self.ba = None
        self.g = 0  # gcd of every price seen (the price step in 1e-8 units)
        self.last_u = None
        self.cur_u, self.in_snap, self.after_snap = None, False, False
        self.gaps, self.snaps = [], []
        self.vb, self.va = {}, {}  # the emitted view
        self.lo = self.hi = None
        self.kb, self.ka = 1000 - view_pm, 1000 + view_pm
        self.out = []  # (t, k, p, q)

    # -- best price upkeep (scan a few steps, else the dict)
    def _best_bid(self, p):
        b, g = self.b, self.g or 1
        for x in range(p - g, p - 64 * g, -g):
            if x in b:
                return x
        return max(b) if b else None

    def _best_ask(self, p):
        a, g = self.a, self.g or 1
        for x in range(p + g, p + 64 * g, g):
            if x in a:
                return x
        return min(a) if a else None

    def clear(self, t):
        self.b, self.a, self.bb, self.ba = {}, {}, None, None
        self.reset_view(t)

    def reset_view(self, t):
        self.vb, self.va = {}, {}
        self.lo = self.hi = None
        self.out.append((t, 2, 0, 0))

    def add_g(self, prices):
        g = int(np.gcd.reduce(prices)) if len(prices) else 0
        self.g = int(np.gcd(self.g, g)) if self.g else g

    def message(self, t, snap, u, pu, bids, ps, qs):
        """apply one message (rows bids / ps / qs: python lists) -> emits the view's changes."""
        full = False
        if snap:
            if not self.in_snap or u != self.cur_u:
                self.b, self.a, self.bb, self.ba = {}, {}, None, None
                self.snaps.append(t)
                self.after_snap = True
                self.reset_view(t)
                full = True
            self.in_snap, self.cur_u = True, u
        else:
            if u != self.cur_u or self.in_snap:
                if self.last_u is not None and pu == pu and pu != self.last_u and not (self.after_snap and pu < self.last_u <= u):
                    self.gaps.append(t)
                    if self.restart_on_gap:
                        self.clear(t)
                self.after_snap = False
            self.in_snap, self.cur_u = False, u
        self.last_u = u
        b, a = self.b, self.a
        cb, ca = [], []
        for bid, p, q in zip(bids, ps, qs):
            if bid:
                cb.append(p)
                if q == 0:
                    if b.pop(p, None) is not None and p == self.bb:
                        self.bb = self._best_bid(p)
                else:
                    b[p] = q
                    if self.bb is None or p > self.bb:
                        self.bb = p
            else:
                ca.append(p)
                if q == 0:
                    if a.pop(p, None) is not None and p == self.ba:
                        self.ba = self._best_ask(p)
                else:
                    a[p] = q
                    if self.ba is None or p < self.ba:
                        self.ba = p
        if self.bb is not None and self.ba is not None and self.bb >= self.ba:
            self.crossed += 1
        self.view(t, cb, ca, full)

    def bounds(self):
        if self.bb is None or self.ba is None:
            return self.lo, self.hi
        s = self.bb + self.ba
        return -((-self.kb * s) // 2000), (self.ka * s) // 2000

    def _range(self, x0, x1, side, view):
        """prices p with x0 <= p < x1 that are in the book side or the view (enumerate the grid when short, else the dicts)."""
        g = self.g or 1
        n = (x1 - x0) // g + 1
        if n <= len(side) + len(view):
            s = -(-x0 // g) * g
            return [p for p in range(s, x1, g) if p in side or p in view]
        return [p for p in side if x0 <= p < x1] + [p for p in view if x0 <= p < x1]

    def view(self, t, cb, ca, full=False):
        lo, hi = self.bounds()
        if lo is None:
            return
        b, a, vb, va, out = self.b, self.a, self.vb, self.va, self.out
        if full or self.lo is None:
            cb, ca = list(b), list(a)
        else:
            if lo < self.lo:  # bids enter the view
                cb = cb + self._range(lo, self.lo, b, vb)
            if hi > self.hi:  # asks enter the view
                ca = ca + self._range(self.hi + 1, hi + 1, a, va)
        self.lo, self.hi = lo, hi
        for p in cb:
            if p < lo:
                continue
            nq, oq = b.get(p), vb.get(p)
            if nq != oq:
                out.append((t, 1, p, nq or 0))
                if nq is None:
                    del vb[p]
                else:
                    vb[p] = nq
        for p in ca:
            if p > hi:
                continue
            nq, oq = a.get(p), va.get(p)
            if nq != oq:
                out.append((t, 0, p, nq or 0))
                if nq is None:
                    del va[p]
                else:
                    va[p] = nq

    def keyframe(self, t):
        """reset + the whole view at t (the start of an output hour: a reader can start there)."""
        self.reset_view(t)
        self.view(t, [], [], full=True)


def trim(b, a, view_pm=VIEW_PM):
    """a consumer copy (int dicts) -> (bids, asks) of the ±view of its own mid; ({}, {}) when a side is empty."""
    if not b or not a:
        return {}, {}
    s = max(b) + min(a)
    lo, hi = -((-(1000 - view_pm) * s) // 2000), ((1000 + view_pm) * s) // 2000
    return {p: q for p, q in b.items() if p >= lo}, {p: q for p, q in a.items() if p <= hi}


class ViewReplay:
    """the consumer: apply emitted rows (t, k, p, q) in order; the copy (with stale levels) after every row with t < until —
    pass it through trim() for the view."""

    def __init__(self, t, k, p, q):
        self.rows = list(zip(t.tolist(), k.tolist(), p.tolist(), q.tolist()))
        self.i = 0
        self.b, self.a = {}, {}

    def apply(self, until):
        rows, n, i = self.rows, len(self.rows), self.i
        b, a = self.b, self.a
        while i < n:
            t, k, p, q = rows[i]
            if t >= until:
                break
            if k == 2:
                b.clear()
                a.clear()
            else:
                side = b if k == 1 else a
                if q == 0:
                    side.pop(p, None)
                else:
                    side[p] = q
            i += 1
        self.i = i
        return b, a
