"""TK-888 tape helper (srv): one symbol-day from the tick store (format v2, src/breakout/store.rs) -> arrays
t (ms, absolute UTC), px (float), qty (float, base units), sell (True = aggressor sell = buyer is maker).
Decoder copied from tools/p42/tk701_tape.py (the aggTrades zips are zeroed sparse files; the store is the only tape left)."""
import datetime as dt
import struct

import numba
import numpy as np
import pyarrow as pa

STORE = "/data/p42-tk599/tick-store"
DAY_MS = 86_400_000
EPOCH = dt.date(1970, 1, 1)


@numba.njit(cache=True)
def _dec_a(raw, n, day_base):
    t = np.empty(n, np.int64); p = np.empty(n, np.int64); bm = np.empty(n, np.uint8)
    m = raw.shape[0]
    if m < 16:
        return t, p, bm, False
    px = np.int64(0); g = np.int64(0)
    for j in range(8):
        px |= np.int64(raw[j]) << np.int64(8 * j)
        g |= np.int64(raw[8 + j]) << np.int64(8 * j)
    i = 16; off = np.int64(0)
    for k in range(n):
        z = np.uint64(0); s = 0
        while True:
            c = raw[i]; i += 1
            z |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        d = np.int64(z >> np.uint64(1)) ^ -np.int64(z & np.uint64(1))
        px += d * g
        w = np.uint64(0); s = 0
        while True:
            c = raw[i]; i += 1
            w |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        off += np.int64(w >> np.uint64(1))
        t[k] = day_base + off; p[k] = px; bm[k] = np.uint8(w & np.uint64(1))
    return t, p, bm, i == m


@numba.njit(cache=True)
def _dec_q(raw, n, step):
    q = np.empty(n, np.uint64); m = raw.shape[0]; i = 0
    for k in range(n):
        z = np.uint64(0); s = 0
        while True:
            c = raw[i]; i += 1
            z |= np.uint64(c & 0x7F) << np.uint64(s)
            if c < 0x80:
                break
            s += 7
        q[k] = z * np.uint64(step)
    return q, i == m


def load_day(sym, date):
    path = f"{STORE}/{sym}/{sym}-{date}.tk"
    d = (dt.date.fromisoformat(date) - EPOCH).days
    with open(path, "rb") as f:
        head = f.read(96)
        ver, size, ms_, mn_, n = struct.unpack_from("<IQqII", head, 4)
        raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
        qty_step, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
        body = f.read(comp_a); qbody = f.read(comp_q)
    t, p, bm, ok = _dec_a(np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8), n, d * DAY_MS)
    assert ok
    q, ok = _dec_q(np.frombuffer(pa.decompress(qbody, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8), n, qty_step)
    assert ok
    return t, p / 1e8, q.astype(np.float64) / 10.0 ** qty_dec, bm == 1


def load_range(sym, ms0, ms1):
    """ticks in [ms0, ms1] (absolute UTC ms) across the needed days"""
    d0, d1 = ms0 // DAY_MS, ms1 // DAY_MS
    parts = []
    for d in range(d0, d1 + 1):
        date = (EPOCH + dt.timedelta(days=d)).isoformat()
        try:
            parts.append(load_day(sym, date))
        except FileNotFoundError:
            pass
    if not parts:
        return None
    t = np.concatenate([x[0] for x in parts]); p = np.concatenate([x[1] for x in parts])
    q = np.concatenate([x[2] for x in parts]); s = np.concatenate([x[3] for x in parts])
    k = (t >= ms0) & (t <= ms1)
    return t[k], p[k], q[k], s[k]


def utc(ms, tz=0):
    return (dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc) + dt.timedelta(hours=tz)).strftime("%m-%d %H:%M:%S.%f")[:-3]
