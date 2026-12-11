"""TK-990 tape reader: the format-v2 `.tk` day-file decoder + a per-coin day store. Decoder lines are copied UNCHANGED from the TK-985 `ev_tape.py`
(branch origin/bb/tk-985-v1-thr_drjrqdjfes, `_decode_a`, `_decode_q`, `read_day_file`, `Store`); the store is proven (owner 19.11: no zip cross-check, no size / mtime test).
Days >= 14.11.2026 are NEVER opened (isolation C4)."""
from __future__ import annotations

import datetime as dt
import os
import struct

import numpy as np

try:  # the decoder is jitted on srv
    import numba
    _jit = numba.njit(cache=True)
except Exception:  # pragma: no cover
    def _jit(f):
        return f

DAY_MS = 86_400_000
UTC = dt.timezone.utc
HEAD_LEN = 96
F_PX_INEXACT, F_QTY_BAD, F_QTY_F64 = 1, 2, 4
LAST_MS = int(dt.datetime(2026, 11, 14, tzinfo=UTC).timestamp() * 1000)
ROOT25 = os.environ.get("P42_TICKS25", "/data/tk904/w/ticks")
ROOT26 = os.environ.get("P42_TICKS26", "/data/p42-tk599/tick-store")
JAN26 = int(dt.datetime(2026, 1, 1, tzinfo=UTC).timestamp() * 1000) // DAY_MS


@_jit
def _decode_a(raw, n, day_base):
    """Block A -> (t absolute ms, price e8, bm 0/1, ok). (tk701_tape.py, unchanged)"""
    t = np.empty(n, np.int64)
    p = np.empty(n, np.int64)
    bm = np.empty(n, np.uint8)
    m = raw.shape[0]
    if m < 16:
        return t, p, bm, False
    px = np.int64(0)
    g = np.int64(0)
    for j in range(8):
        px |= np.int64(raw[j]) << np.int64(8 * j)
        g |= np.int64(raw[8 + j]) << np.int64(8 * j)
    i = 16
    off = np.int64(0)
    for k in range(n):
        z = np.uint64(0)
        s = 0
        while True:
            if i >= m or s > 63:
                return t, p, bm, False
            c = raw[i]
            i += 1
            z |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        d = np.int64(z >> np.uint64(1)) ^ -np.int64(z & np.uint64(1))
        px += d * g
        w = np.uint64(0)
        s = 0
        while True:
            if i >= m or s > 63:
                return t, p, bm, False
            c = raw[i]
            i += 1
            w |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        off += np.int64(w >> np.uint64(1))
        if off >= 86_400_000:
            return t, p, bm, False
        t[k] = day_base + off
        p[k] = px
        bm[k] = np.uint8(w & np.uint64(1))
    return t, p, bm, i == m


@_jit
def _decode_q(raw, n, step):
    """Block Q -> quantity as an integer in units of 10^-qty_dec (varint x step), ok. (tk701_tape.py, unchanged)"""
    q = np.empty(n, np.uint64)
    m = raw.shape[0]
    i = 0
    for k in range(n):
        z = np.uint64(0)
        s = 0
        while True:
            if i >= m or s > 63:
                return q, False
            c = raw[i]
            i += 1
            z |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        q[k] = z * np.uint64(step)
    return q, i == m


def read_day_file(path: str, day: int):
    """One `.tk` day -> (t ms, price e8, notional, taker_buy) or None (missing / not v2 / flagged / bad block). No zip, no size / mtime test."""
    import pyarrow as pa
    try:
        with open(path, "rb") as f:
            head = f.read(HEAD_LEN)
            if len(head) < HEAD_LEN or head[:4] != b"TK42":
                return None
            ver, _size, _ms, _mn, n = struct.unpack_from("<IQqII", head, 4)
            if ver != 2:
                return None
            raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
            qty_step, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
            if flags & (F_PX_INEXACT | F_QTY_BAD | F_QTY_F64) or qty_dec > 18:
                return None
            body = f.read(comp_a)
            qbody = f.read(comp_q)
        if len(body) != comp_a or len(qbody) != comp_q:
            return None
        t, p, bm, ok = _decode_a(np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8), n, day * DAY_MS)
        if not ok:
            return None
        q, ok = _decode_q(np.frombuffer(pa.decompress(qbody, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8), n, qty_step)
        if not ok:
            return None
    except (OSError, pa.ArrowInvalid):
        return None
    qty = q.astype(np.float64) / (10.0 ** qty_dec)
    return t, p, p.astype(np.float64) / 1e8 * qty, bm == 0


class Store:
    """Days of one coin from the primary root of a window family (other root as the fallback per day); LRU by day. `status[d]` = 'ok' | 'missing' | 'bad' | 'iso'."""

    def __init__(self, primary: str = ROOT25, secondary: str = ROOT26, keep: int = 3, reader=read_day_file):
        self.roots, self.keep, self.reader = (primary, secondary), keep, reader
        self.cache: dict = {}
        self.order: list = []
        self.status: dict = {}

    def day(self, sym: str, d: int):
        key = (sym, d)
        if key in self.cache:
            return self.cache[key]
        date = (dt.date(1970, 1, 1) + dt.timedelta(days=int(d))).isoformat()
        if d * DAY_MS >= LAST_MS:
            v, st = None, "iso"                         # never opened
        else:
            v, st = None, "missing"
            for root in self.roots:
                path = f"{root}/{sym}/{sym}-{date}.tk"
                if os.path.exists(path):
                    v = self.reader(path, d)
                    st = "ok" if v is not None else "bad"
                    if v is not None:
                        break
        self.status[key] = st
        self.cache[key] = v
        self.order.append(key)
        while len(self.order) > self.keep:
            self.cache.pop(self.order.pop(0), None)
        return v

    def span(self, sym: str, a: int, b: int):
        """Trades with a <= t < b (b clipped to the isolation line): (T, P, V, B, ok_days dict day -> bool)."""
        b = min(b, LAST_MS)
        ts, ps, vs, bs, okd = [], [], [], [], {}
        for d in (range(a // DAY_MS, (b - 1) // DAY_MS + 1) if b > a else ()):
            x = self.day(sym, d)
            okd[d] = x is not None
            if x is None:
                continue
            t, p, v, bb = x
            i0, i1 = np.searchsorted(t, a, "left"), np.searchsorted(t, b, "left")
            ts.append(t[i0:i1]); ps.append(p[i0:i1]); vs.append(v[i0:i1]); bs.append(bb[i0:i1])
        if not ts:
            return np.empty(0, np.int64), np.empty(0, np.int64), np.empty(0), np.empty(0, bool), okd
        return np.concatenate(ts), np.concatenate(ps), np.concatenate(vs), np.concatenate(bs), okd
