#!/usr/bin/env python3
"""TK-952: CryptoHFTData Binance USDT-M orderbook hour -> best bid / ask after every diff message + chain state.

A message = consecutive rows with the same final_update_id (u). Chain rule (Binance futures diff stream): pu of a message = u of
the previous one; a mismatch = a break (≥ 1 message lost). A snapshot (event_type snapshot, hour start since 09.2026) replaces
the book; the first message after it must satisfy U <= snapshot id <= u (pu < id). After a break the book is «unverified» until
the next snapshot. Best levels are tracked with lazy heaps (O(log n) per new level), so every message gets its best.
"""
import heapq

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc

COLS = ["received_time", "event_time", "transaction_time", "event_type", "first_update_id", "final_update_id",
        "prev_final_update_id", "side", "price", "quantity"]


def load(table):
    f64 = lambda c: pc.cast(table.column(c), pa.float64()).to_numpy(zero_copy_only=False)  # noqa: E731
    i64 = lambda c: pc.fill_null(table.column(c), -1).to_numpy(zero_copy_only=False).astype(np.int64)  # noqa: E731
    return dict(
        rt=i64("received_time"), E=i64("event_time"), T=i64("transaction_time"),
        snap=pc.equal(table.column("event_type"), "snapshot").to_numpy(zero_copy_only=False),
        U=i64("first_update_id"), u=i64("final_update_id"), pu=i64("prev_final_update_id"),
        bid=pc.equal(table.column("side"), "bid").to_numpy(zero_copy_only=False),
        px=f64("price"), qty=f64("quantity"),
    )


class Book:
    def __init__(self):
        self.b, self.a = {}, {}
        self.hb, self.ha = [], []  # max-heap (negated) of bid prices, min-heap of ask prices (lazy)
        self.last_u = None
        self.verified = False  # True from a snapshot until a chain break
        self.after_snap = None  # snapshot id awaiting its first message
        self.stale = 0  # diff messages older than the snapshot they follow (skipped)

    def _set(self, bid, p, q):
        side = self.b if bid else self.a
        if q == 0.0:
            side.pop(p, None)
            return
        if p not in side:
            heapq.heappush(self.hb if bid else self.ha, -p if bid else p)
        side[p] = q

    def best(self):
        while self.hb and -self.hb[0] not in self.b:
            heapq.heappop(self.hb)
        while self.ha and self.ha[0] not in self.a:
            heapq.heappop(self.ha)
        bb = -self.hb[0] if self.hb else np.nan
        ba = self.ha[0] if self.ha else np.nan
        return bb, (self.b.get(bb, np.nan) if bb == bb else np.nan), ba, (self.a.get(ba, np.nan) if ba == ba else np.nan)

    def run_hour(self, d):
        """Apply one loaded hour; -> dict of per-message arrays (diff messages only):
        U, u, pu, E, T, rt (first row's receive ns), brk (chain break at this message), ver (book verified after it),
        bb, bq, ba, aq (best after the message)."""
        n = len(d["u"])
        sl, ul, Ul, pul, bl, pl, ql = (d[k].tolist() for k in ("snap", "u", "U", "pu", "bid", "px", "qty"))
        res = {k: [] for k in ("U", "u", "pu", "E", "T", "rt", "brk", "ver", "bb", "bq", "ba", "aq")}
        i = 0
        cur_snap = None
        nsnap = 0
        while i < n:
            if sl[i]:
                if cur_snap != ul[i]:
                    self.b, self.a, self.hb, self.ha = {}, {}, [], []
                    cur_snap = ul[i]
                    nsnap += 1
                self._set(bl[i], pl[i], ql[i])
                self.last_u = ul[i]
                self.verified = True
                self.after_snap = ul[i]
                i += 1
                continue
            cur_snap = None
            u = ul[i]
            j = i
            while j < n and not sl[j] and ul[j] == u:
                j += 1
            p_ = pul[i]
            brk = False
            if self.after_snap is not None:
                if u < self.after_snap:  # a diff older than the snapshot: already inside it, skip (Binance rule)
                    self.stale += 1
                    i = j
                    continue
                if not (Ul[i] <= self.after_snap + 1 or p_ == self.after_snap):
                    brk = True
                self.after_snap = None
            elif self.last_u is not None and p_ != self.last_u:
                brk = True
            for k in range(i, j):
                self._set(bl[k], pl[k], ql[k])
            if brk:
                self.verified = False
            self.last_u = u
            bb, bq, ba, aq = self.best()
            for k, v in (("U", Ul[i]), ("u", u), ("pu", p_), ("E", int(d["E"][i])), ("T", int(d["T"][i])), ("rt", int(d["rt"][i])),
                         ("brk", brk), ("ver", self.verified), ("bb", bb), ("bq", bq), ("ba", ba), ("aq", aq)):
                res[k].append(v)
            i = j
        out = {k: np.array(v) for k, v in res.items()}
        out["nsnap"] = nsnap
        return out
