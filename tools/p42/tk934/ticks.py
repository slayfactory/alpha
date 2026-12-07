"""TK-934: read one day of the Rust tick store (format v2, `src/breakout/store.rs`; the decode of `tools/p42/tk671_ticks.py`, vectorised with numpy).
Block A = zstd of [first price i64, gcd u64, then per trade varint zigzag((price − prev)/gcd) and varint((off − prev) << 1 | bm)], off = ms from the UTC midnight."""
import datetime as dt
import os
import struct

import numpy as np
import zstandard

ROOTS = ["/data/p42-tk599/tick-store", "/data/tk904/w/ticks"]
_memo = {}


def _varints(b):
    ends = np.nonzero(b < 0x80)[0]
    starts = np.concatenate([[0], ends[:-1] + 1])
    lens = ends - starts + 1
    vals = np.zeros(len(ends), np.uint64)
    low = (b & 0x7F).astype(np.uint64)
    for j in range(int(lens.max()) if len(lens) else 0):
        m = lens > j
        vals[m] |= low[starts[m] + j] << np.uint64(7 * j)
    return vals


def day(sym, date):
    """(t abs ms int64, price e8 int64) of one UTC day; None — no file / inexact prices / broken."""
    k = (sym, date)
    if k in _memo:
        return _memo[k]
    out = None
    for r in ROOTS:
        p = f"{r}/{sym}/{sym}-{date}.tk"
        if not os.path.exists(p):
            continue
        with open(p, "rb") as f:
            head = f.read(96)
            if head[:4] != b"TK42":
                continue
            ver, size, ms_, mns, n = struct.unpack_from("<IQqII", head, 4)
            raw_a, comp_a, flags = struct.unpack_from("<III", head, 64)
            if ver != 2 or flags & 1:
                continue
            body = f.read(comp_a)
        raw = np.frombuffer(zstandard.ZstdDecompressor().decompress(body, max_output_size=raw_a), np.uint8)
        px0, g = struct.unpack_from("<qQ", raw.tobytes()[:16])
        v = _varints(raw[16:])
        if len(v) != 2 * n:
            continue
        dp, dt_ = v[0::2], v[1::2]
        d = (dp >> np.uint64(1)).astype(np.int64) ^ -(dp & np.uint64(1)).astype(np.int64)
        px = px0 + np.cumsum(d * np.int64(g))
        off = np.cumsum((dt_ >> np.uint64(1)).astype(np.int64))
        base = int(dt.datetime.fromisoformat(date).replace(tzinfo=dt.timezone.utc).timestamp() * 1000)
        out = (base + off, px)
        break
    if len(_memo) > 64:
        _memo.clear()
    _memo[k] = out
    return out


def first_after(sym, t):
    """(ms, price e8) of the first trade with time > t (abs ms), looking up to the next day; None — no ticks."""
    for k in range(2):
        date = dt.datetime.fromtimestamp(t / 1000 + k * 86400, dt.timezone.utc).strftime("%Y-%m-%d")
        d = day(sym, date)
        if d is None:
            return None
        i = np.searchsorted(d[0], t, "right")
        if i < len(d[0]):
            return int(d[0][i]), int(d[1][i])
    return None
