"""TK-976: tick store v2 reader (vendored from tools/p42/tk973/tk973.py @ 0a6f965cf, branch bb/tk-973-0-3-btc-v1, unchanged logic).
Handoff 10.12: optional quantity (block Q after block A, `src/breakout/store.rs` `parse_head` / `decode_qty`): `Ticks(sym, qty=True)`
→ span() also returns qty (float64, base units = varint · qty_step / 10^qty_dec)."""
import datetime as dt
import os
import struct

import numba
import numpy as np

TICKS = os.environ.get("TK976_TICKS", "/data/p42-tk599/tick-store")
DAY_MS = 86_400_000
F_PX_INEXACT = 1


@numba.njit(cache=True)
def _decode(raw, n, day_base):
    t = np.empty(n, np.int64)
    p = np.empty(n, np.int64)
    sd = np.empty(n, np.int8)       # aggressor: +1 buyer is taker (bm = 0), −1 seller is taker (bm = 1)
    m = raw.shape[0]
    if m < 16:
        return t, p, sd, np.int64(0), False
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
                return t, p, sd, g, False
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
                return t, p, sd, g, False
            c = raw[i]
            i += 1
            w |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        off += np.int64(w >> np.uint64(1))
        t[k] = day_base + off
        p[k] = px
        sd[k] = -1 if (w & np.uint64(1)) else 1
    return t, p, sd, g, i == m


@numba.njit(cache=True)
def _decode_q(raw, n, step):
    """block Q: one LEB128 varint per trade, value · step (units 10^-qty_dec); ok = every byte consumed."""
    q = np.empty(n, np.int64)
    m = raw.shape[0]
    i = 0
    for k in range(n):
        z = np.int64(0)
        s = 0
        while True:
            if i >= m or s > 63:
                return q, False
            c = raw[i]
            i += 1
            z |= np.int64(c & 0x7F) << np.int64(s)
            if c < 0x80:
                break
            s += 7
        q[k] = z * step
    return q, i == m


class Ticks:
    """Day cache of (t ms, p e8, tick = GCD of the day's price steps) from the tick store (format v2, src/breakout/store.rs)."""

    def __init__(self, sym, keep=3, qty=False):
        self.sym, self.keep, self.c, self.qty = sym, keep, {}, qty
        self.bad = 0

    def day(self, a):
        if a in self.c:
            return self.c[a]
        if len(self.c) >= self.keep:
            self.c.pop(min(self.c))
        v = self._read(a)
        self.c[a] = v
        return v

    def _read(self, a):
        import pyarrow as pa
        date = (dt.date(1970, 1, 1) + dt.timedelta(days=a)).isoformat()
        path = f"{TICKS}/{self.sym}/{self.sym}-{date}.tk"
        try:
            with open(path, "rb") as f:
                head = f.read(96)
                if len(head) < 96 or head[:4] != b"TK42":
                    self.bad += 1
                    return None
                ver, _, _, _, n = struct.unpack_from("<IQqII", head, 4)
                raw_a, comp_a, flags, qdec = struct.unpack_from("<IIII", head, 64)
                qstep, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
                if ver != 2 or flags & F_PX_INEXACT:
                    self.bad += 1
                    return None
                body = f.read(comp_a)
                qb = f.read(comp_q) if self.qty else b""
            raw = np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8)
            t, p, sd, g, ok = _decode(raw, n, a * DAY_MS)
            if not ok or g <= 0:
                self.bad += 1
                return None
            if not self.qty:
                return t, p, sd, int(g)
            if comp_q == 0 or len(qb) != comp_q:
                self.bad += 1
                return None
            rq = np.frombuffer(pa.decompress(qb, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8)
            q, okq = _decode_q(rq, n, np.int64(qstep))
            if not okq:
                self.bad += 1
                return None
            return t, p, sd, int(g), q.astype(np.float64) / 10.0 ** qdec
        except FileNotFoundError:
            return None

    def span(self, t0, t1):
        """Prints with t0 ≤ t < t1 → (t, p, aggressor side, tick[, qty]) or None if a needed day is missing."""
        a0, a1 = t0 // DAY_MS, (t1 - 1) // DAY_MS
        ts, ps, ss, qs, g = [], [], [], [], 0
        for a in range(a0, a1 + 1):
            v = self.day(a)
            if v is None:
                return None
            t, p, sd, gg = v[:4]
            g = max(g, gg)
            i, j = np.searchsorted(t, t0, "left"), np.searchsorted(t, t1, "left")
            ts.append(t[i:j])
            ps.append(p[i:j])
            ss.append(sd[i:j])
            if self.qty:
                qs.append(v[4][i:j])
        if self.qty:
            return np.concatenate(ts), np.concatenate(ps), np.concatenate(ss), g, np.concatenate(qs)
        return np.concatenate(ts), np.concatenate(ps), np.concatenate(ss), g
