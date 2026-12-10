"""TK-979 tick-store reader and rolling extreme — copied from TK-975 `tools/p42/tk975/tk975.py`
(branch bb/tk-975-v1-thr_24wi47jf63 @ b424c0010; verified there on the proven tick store, format v2). Only change: days ≤ 11.12.2025 are read from the TK-901 store."""
import datetime as dt
import os
import struct

import numba
import numpy as np

TICKS = os.environ.get("TK979_TICKS", "/data/p42-tk599/tick-store")        # 12.12.2025 – 07.12.2026
TICKS25 = os.environ.get("TK979_TICKS25", "/data/tk901/tick-store")       # 12.12.2024 – 11.12.2025 (TK-901)
T25_END = dt.date(2025, 12, 11)
DAY_MS = 86_400_000
F_PX_INEXACT, F_QTY_BAD, F_QTY_F64 = 1, 2, 4
HEAD_LEN = 96


@numba.njit(cache=True)
def _varint(raw, i):
    z = np.uint64(0)
    s = 0
    m = raw.shape[0]
    while True:
        if i >= m or s > 63:
            return z, -1
        c = raw[i]
        i += 1
        z |= np.uint64(c & 0x7F) << np.uint64(s)
        if c < 0x80:
            return z, i
        s += 7


@numba.njit(cache=True)
def _decode(raw, n, day_base):
    t = np.empty(n, np.int64)
    p = np.empty(n, np.int64)
    sd = np.empty(n, np.int8)       # aggressor: +1 buyer is taker (bm = 0), −1 seller is taker
    if raw.shape[0] < 16:
        return t, p, sd, np.int64(0), False
    px = np.int64(0)
    g = np.int64(0)
    for j in range(8):
        px |= np.int64(raw[j]) << np.int64(8 * j)
        g |= np.int64(raw[8 + j]) << np.int64(8 * j)
    i = 16
    off = np.int64(0)
    for k in range(n):
        z, i = _varint(raw, i)
        if i < 0:
            return t, p, sd, g, False
        px += (np.int64(z >> np.uint64(1)) ^ -np.int64(z & np.uint64(1))) * g
        w, i = _varint(raw, i)
        if i < 0:
            return t, p, sd, g, False
        off += np.int64(w >> np.uint64(1))
        t[k] = day_base + off
        p[k] = px
        sd[k] = -1 if (w & np.uint64(1)) else 1
    return t, p, sd, g, i == raw.shape[0]


@numba.njit(cache=True)
def _decode_q(raw, n, step):
    q = np.empty(n, np.float64)
    i = 0
    for k in range(n):
        z, i = _varint(raw, i)
        if i < 0:
            return q, False
        q[k] = np.float64(z * np.uint64(step))
    return q, i == raw.shape[0]


class Ticks:
    """Day cache of (t ms, p e8, aggressor side, $ per print, tick = GCD of the day's price steps), format v2."""

    def __init__(self, sym, keep=3):
        self.sym, self.keep, self.c, self.bad = sym, keep, {}, 0

    def day(self, a):
        if a not in self.c:
            if len(self.c) >= self.keep:
                self.c.pop(min(self.c))
            self.c[a] = self._read(a)
        return self.c[a]

    def _read(self, a):
        import pyarrow as pa
        date = (dt.date(1970, 1, 1) + dt.timedelta(days=a)).isoformat()
        root = TICKS25 if dt.date(1970, 1, 1) + dt.timedelta(days=a) <= T25_END else TICKS
        path = f"{root}/{self.sym}/{self.sym}-{date}.tk"
        try:
            with open(path, "rb") as f:
                head = f.read(HEAD_LEN)
                if len(head) < HEAD_LEN or head[:4] != b"TK42":
                    self.bad += 1
                    return None
                ver, _, _, _, n = struct.unpack_from("<IQqII", head, 4)
                raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
                qty_step, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
                if ver != 2 or flags & F_PX_INEXACT:
                    self.bad += 1
                    return None
                body = f.read(comp_a)
                qbody = f.read(comp_q)
            raw = np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8)
            t, p, sd, g, ok = _decode(raw, n, a * DAY_MS)
            if not ok or g <= 0:
                self.bad += 1
                return None
            usd = np.full(n, np.nan)
            if not flags & (F_QTY_BAD | F_QTY_F64) and comp_q > 0:
                q, okq = _decode_q(np.frombuffer(pa.decompress(qbody, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8), n, qty_step)
                if okq:
                    usd = p / 1e8 * q / 10.0 ** qty_dec
            return t, p, sd, usd, int(g)
        except FileNotFoundError:
            return None

    def span(self, t0, t1):
        a0, a1 = t0 // DAY_MS, (t1 - 1) // DAY_MS
        parts, g = [], 0
        for a in range(a0, a1 + 1):
            v = self.day(a)
            if v is None:
                return None
            t = v[0]
            i, j = np.searchsorted(t, t0, "left"), np.searchsorted(t, t1, "left")
            parts.append([x[i:j] for x in v[:4]])
            g = max(g, v[4])
        return tuple(np.concatenate([pp[k] for pp in parts]) for k in range(4)) + (g,)


@numba.njit(cache=True)
def roll_ext_idx(x, ok, w, need):
    """idx[m] = the latest index in [m − w, m − 1] with the max of x (−1 if fewer than `need` valid minutes). Monotonic deque."""
    n = x.shape[0]
    out = np.full(n, -1, np.int64)
    dq = np.empty(n, np.int64)
    hd, tl = 0, 0
    cnt = 0
    for m in range(n):
        # window for m is [m − w, m − 1]: add m − 1, drop m − w − 1
        a = m - 1
        if a >= 0:
            if ok[a]:
                while tl > hd and x[dq[tl - 1]] <= x[a]:
                    tl -= 1
                dq[tl] = a
                tl += 1
                cnt += 1
            r = m - w - 1
            if r >= 0 and ok[r]:
                cnt -= 1
            while tl > hd and dq[hd] < m - w:
                hd += 1
        if tl > hd and cnt >= need:
            out[m] = dq[hd]
    return out
