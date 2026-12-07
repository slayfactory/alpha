#!/usr/bin/env python3
"""TK-930 (copied for TK-932): replay of the Binance USDT-M futures L2 book from CryptoHFTData hourly files.

Rows of one hour file are applied in their published order. An update message = all rows with the same final_update_id (u);
chain rule: its prev_final_update_id (pu) must equal the u of the previous message — a mismatch is a gap (lost changes; the book
is unverified from there). A snapshot (event_type snapshot) replaces the book (it starts a new chain; identical repeated copies are
harmless). Without a snapshot the book is «warm»: it holds every level that was updated since the replay start (diff rows carry
the absolute quantity of a level), levels that never changed since the start are missing (measured by validate.py).
"""
import numpy as np

import chft

COLS = ["event_time", "event_type", "final_update_id", "prev_final_update_id", "side", "price", "quantity"]


def load(path):
    """-> dict of numpy arrays: t (event ms), snap (bool), u, pu, bid (bool), px, qty — in file order."""
    import pyarrow as pa
    import pyarrow.compute as pc

    t = chft.read(path, COLS)
    f64 = lambda c: pc.cast(t.column(c), pa.float64()).to_numpy(zero_copy_only=False)  # noqa: E731
    return dict(
        t=t.column("event_time").to_numpy(),
        snap=pc.equal(t.column("event_type"), "snapshot").to_numpy(zero_copy_only=False),
        u=f64("final_update_id"),
        pu=f64("prev_final_update_id"),
        bid=pc.equal(t.column("side"), "bid").to_numpy(zero_copy_only=False),
        px=f64("price"),
        qty=f64("quantity"),
    )


class Book:
    def __init__(self):
        self.b, self.a = {}, {}
        self.last_u = None  # u of the last applied message
        self.gaps = []  # event ms of every chain break
        self.snaps = []  # event ms of every snapshot applied
        self.t = None
        self.after_snap = False

    def best(self):
        bb = max(self.b) if self.b else None
        ba = min(self.a) if self.a else None
        return bb, ba

    def run(self, d, until=None):
        """Apply the rows of one loaded hour (dict of load()) from where the last call stopped up to event ms `until` (exclusive)."""
        if "_L" not in d:  # python lists once per loaded hour (run() is called many times with a moving `until`)
            d["_L"] = tuple(d[k].tolist() for k in ("t", "snap", "u", "pu", "bid", "px", "qty"))
            d["_cur"] = (None, False)
        tl, sl, ul, pul, bl, pl, ql = d["_L"]
        i = d.get("_i", 0)
        m = len(tl)
        cur_u, in_snap = d["_cur"]
        while i < m:
            ti = tl[i]
            if until is not None and ti >= until:
                break
            if sl[i]:
                if not in_snap or ul[i] != cur_u:
                    self.b, self.a = {}, {}
                    self.snaps.append(ti)
                    self.after_snap = True
                    in_snap, cur_u = True, ul[i]
                (self.b if bl[i] else self.a)[pl[i]] = ql[i]
                self.last_u = ul[i]
                i += 1
                continue
            if ul[i] != cur_u or in_snap:  # a new update message
                in_snap = False
                cur_u = ul[i]
                p_ = pul[i]
                if self.last_u is not None and p_ == p_ and p_ != self.last_u:
                    # a snapshot's lastUpdateId sits inside a message: the first message after it has U <= id <= u, so pu < id there
                    if not (self.after_snap and p_ < self.last_u <= ul[i]):
                        self.gaps.append(ti)
                self.after_snap = False
                self.last_u = ul[i]
            self.t = ti
            side = self.b if bl[i] else self.a
            if ql[i] == 0.0:
                side.pop(pl[i], None)
            else:
                side[pl[i]] = ql[i]
            i += 1
        d["_i"] = i
        d["_cur"] = (cur_u, in_snap)
        return i


def side_arrays(book, lo, hi):
    """bids / asks with lo <= price <= hi -> (bpx, bq, apx, aq) sorted by price."""
    b = sorted((p, q) for p, q in book.b.items() if lo <= p <= hi)
    a = sorted((p, q) for p, q in book.a.items() if lo <= p <= hi)
    f = lambda x: (np.array([p for p, _ in x]), np.array([q for _, q in x]))  # noqa: E731
    return (*f(b), *f(a))
